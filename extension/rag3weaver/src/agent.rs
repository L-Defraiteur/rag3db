//! La boucle d'agent : générer, exécuter les outils demandés, réinjecter,
//! recommencer — jusqu'à ce que le modèle réponde, ou qu'une borne morde.
//!
//! Elle est courte parce que tout ce qu'elle assemble existait déjà :
//!
//! - [`crate::llm`] garde l'identité des appels à travers les interruptions
//!   ([`Finish::tool_calls`] est un champ, pas le contenu d'une variante) et
//!   sait refermer un historique malformé ([`close_orphan_tool_calls`]) ;
//! - [`crate::dataflow::GraphToolRegistry`] rend **toujours** un
//!   [`Turn::tool_result`], succès ou échec, avec un message écrit pour être
//!   lu par un modèle. La moitié « réessai d'outil » d'une boucle d'agent est
//!   donc déjà faite : un `Err` remonté arrêterait la boucle, un résultat
//!   d'erreur la nourrit.
//!
//! Ce que cette couche ajoute, et qui n'existait nulle part : l'ordre des
//! tours (tous les appels avant tous les résultats), les bornes, l'annulation
//! qui laisse un historique rejouable, et l'arrêt sur erreur répétée.
//!
//! ```ignore
//! let toolbox = GraphToolBox::new(&tools, &nodes, services);
//! let agent = Agent::new(&llm, &toolbox).with_max_iterations(6);
//! let mut turns = vec![Turn::system("…"), Turn::user("cherche les livres Rust")];
//! let mut sink = StringSink::default();
//! let run = agent.run(&mut turns, &mut sink)?;
//! println!("{} — {:?} en {} tours", sink.text, run.stop, run.iterations);
//! ```

use std::sync::Arc;

use crate::llm::{
    close_orphan_tool_calls, Finish, FinishReason, Flow, GenOptions, Llm, LlmError, RetryEvent,
    TokenSink, ToolCall, Turn, Usage, INTERRUPTED_TOOL_RESULT,
};
use crate::tools::ToolDef;

pub use crate::agent_ports::{AgentPort, AgentPorts, GraphPorts};

/// Le champ texte `key` d'un élément réécrit par un port ; `fallback` s'il
/// n'y est pas.
fn text_field(v: &serde_json::Value, key: &str, fallback: &str) -> String {
    v.get(key).and_then(|s| s.as_str()).unwrap_or(fallback).to_string()
}

// ─── ToolBox ────────────────────────────────────────────────────────────────

/// Ce dont la boucle a besoin d'un outillage : le décrire, et l'exécuter.
///
/// **Pourquoi un trait plutôt que `&GraphToolRegistry` en dur.** Trois
/// raisons, la première étant la plus contraignante :
///
/// 1. **Le registre ne se suffit pas à lui-même.**
///    `GraphToolRegistry::call` exige un `&NodeRegistry` *et* un
///    `Arc<ServiceRegistry>` — deux notions du dataflow. Les mettre dans la
///    signature de [`Agent::run`] ferait entrer la base de données et le
///    catalogue dans une boucle qui ne fait qu'appeler un modèle. Le trait
///    laisse [`GraphToolBox`] les lier **une fois**, à la construction, et la
///    boucle n'en connaît plus rien.
/// 2. **Le méta-outil de composition n'a pas de nom à chercher.** Ma couche
///    expose déjà `run_definition_as_tool_content`, qui exécute un
///    `GraphDefinition` *sans* registre d'outils. Un outil qui prend un
///    graphe en argument et le fait tourner n'entre dans aucune `BTreeMap` de
///    noms ; il entre en revanche très bien dans ce trait.
/// 3. **Les outils non-graphes.** Un `ToolBox` peut être un client HTTP, un
///    serveur MCP, une fermeture ([`CallbackToolBox`]). Le doc 36 les liste
///    (`kind: http|code|mcp`) ; rien dans la boucle ne doit présumer qu'un
///    outil est un graphe.
///
/// **La portée d'un run** : ce qui doit mourir quand le run se termine.
/// La boucle en crée une par run et la VIDE à la fin — toutes voies de
/// sortie confondues, AVANT de joindre ses fils de portée. Une commande en
/// fond y enregistre sa fermeture de mort (SIGTERM puis SIGKILL sur son
/// groupe de processus, côté chantier A) : le run ne l'attend plus, et la
/// boîte reçoit « tuée à la fin du run ». (Chantier C, 10 octobre 2026.)
pub struct RunScope {
    /// `None` = la portée est déjà vidée. Une fermeture enregistrée APRÈS la
    /// vidange s'exécute immédiatement — sans quoi la course du 10 octobre :
    /// la boucle (deux tours de mock) finissait le run et vidait la portée
    /// AVANT que le fil de l'outil en fond ait enregistré sa mort ; la
    /// fermeture dormait dans la liste, l'outil attendait son message pour
    /// toujours, et le join de `thread::scope` avec lui (vu au core : deux
    /// fils en futex_wait, `blocage.txt`).
    morts: std::sync::Mutex<Option<Vec<Box<dyn FnOnce() + Send>>>>,
}

impl Default for RunScope {
    fn default() -> Self {
        Self { morts: std::sync::Mutex::new(Some(Vec::new())) }
    }
}

impl RunScope {
    /// Enregistre une fermeture jouée à la fin du run. L'ordre d'exécution
    /// est l'ordre d'enregistrement. Si la portée est DÉJÀ vidée (le run est
    /// fini), la fermeture s'exécute tout de suite : mieux vaut une mort
    /// immédiate qu'un orphelin que plus personne ne tuera.
    pub fn defer(&self, mort: Box<dyn FnOnce() + Send>) {
        let tardive = match self.morts.lock() {
            Ok(mut m) => match m.as_mut() {
                Some(v) => {
                    v.push(mort);
                    None
                }
                None => Some(mort),
            },
            // Verrou empoisonné : l'état est inconnu — tuer plutôt que
            // laisser vivre sans gardien.
            Err(_) => Some(mort),
        };
        if let Some(mort) = tardive {
            mort();
        }
    }

    /// Joue et retire toutes les fermetures, et SCELLE la portée : toute
    /// `defer` ultérieure s'exécutera immédiatement. Idempotent.
    pub fn vider(&self) {
        let prises = match self.morts.lock() {
            Ok(mut m) => m.take(),
            Err(_) => return,
        };
        for mort in prises.into_iter().flatten() {
            mort();
        }
    }
}

/// **L'invocation d'un appel d'outil** : ce que la boucle sait de CET appel
/// et que l'outillage transmet aux services du graphe (une couche par
/// appel) — la poignée (« #run-3 », la boucle numérote chaque appel du
/// run ; un outil en mode fond nomme ses journaux avec), le bus et la boîte
/// du run (un outil qui rend tout de suite y poste sa fin plus tard), et la
/// portée du run ([`RunScope`]). Services posés par [`GraphToolBox`] :
/// `"tool_handle"` (String), `"agent_bus"` (EventBus), `"agent_inbox"`
/// (String) et `"run_scope"` (Arc<RunScope>).
pub struct ToolInvocation {
    pub handle: String,
    pub bus: Option<crate::events::EventBus>,
    pub inbox: String,
    pub scope: Arc<RunScope>,
    /// L'annuaire de l'agent qui appelle, s'il a la messagerie : posé sous
    /// `"directory"` pour l'outil, qui y adresse une fin par nom
    /// ([`crate::directory::Directory::deliver`]).
    pub directory: Option<Arc<crate::directory::Directory>>,
}

/// **Le contrat, et il n'est pas négociable :** [`Self::call`] ne peut pas
/// échouer. Un outil qui explose rend un [`Turn::tool_result`] dont le
/// contenu décrit l'échec — c'est ce qui permet au modèle de se rattraper, et
/// c'est ce qui permet à [`Agent::run`] de garder l'historique bien formé.
pub trait ToolBox {
    /// Exécute un appel et rend le tour de résultat correspondant.
    ///
    /// Doit rendre un `Turn` dont `tool_call_id` vaut exactement `call.id` :
    /// c'est ce que les fournisseurs apparient, et un identifiant perdu rend
    /// la conversation irrejouable.
    fn call(&self, call: &ToolCall) -> Turn;

    /// Le même appel, **sous un run** : l'outillage qui sait le faire donne
    /// ce run pour parent à ce qu'il exécute (le graphe d'un outil publie
    /// alors `RunStarted { parent: run }`). Par défaut, l'appel simple.
    fn call_in(&self, call: &ToolCall, _run: &str) -> Turn {
        self.call(call)
    }

    /// Les outils à annoncer au modèle. Le défaut — aucun — sert un outillage
    /// qui n'expose rien (un `ToolBox` de test qui refuse tout).
    fn tool_defs(&self) -> Vec<ToolDef> {
        Vec::new()
    }

    /// Le même appel, avec l'**invocation** : la poignée de cet appel, la
    /// boîte du run et sa portée. Par défaut, l'appel d'avant — l'outillage
    /// qui sait s'en servir ([`GraphToolBox`]) la transmet aux services du
    /// graphe. (Les trois pièces de la commande en fond, chantier A.)
    fn call_with(&self, call: &ToolCall, run: &str, inv: &ToolInvocation) -> Turn {
        let _ = inv;
        self.call_in(call, run)
    }

    /// Cet outil rend-il un **accusé** tout de suite, son résultat plus tard ?
    ///
    /// Déclaré par la fiche (`%% async: true`), jamais deviné : ni le modèle
    /// ni un seuil de durée n'en décident, sinon le même outil répondrait
    /// tantôt d'un coup tantôt en deux temps, et le modèle n'apprendrait rien
    /// ([doc 10](../docs/26-aout-2026-20h29/10-outils-asynchrones.md) §4.1).
    fn is_async(&self, _tool: &str) -> bool {
        false
    }
}

/// **A tool's result, masked** (lot 5b of the auto mode, 21 November 2026; the single point agreed with archi): every
/// string of the result — its content, its `ui` and its `metadata`, recursively — goes through the secrets' mask
/// before anyone above sees it: the step's work (`StepTools`), the card, the agent's loop, `ToolCallFinished`, the
/// journal, the stream and the IDE. As close to the tools as can be, so that no reader comes before it.
pub struct MaskedTools<'a> {
    pub inner: &'a (dyn ToolBox + Sync),
    pub patterns: Arc<Vec<crate::script::secrets::Pattern>>,
}
impl MaskedTools<'_> {
    fn mask(&self, mut t: Turn) -> Turn {
        t.content = crate::script::secrets::mask_secrets(&t.content, &self.patterns).0;
        if let Some(ui) = t.ui.as_mut() {
            mask_value(ui, &self.patterns);
        }
        if let Some(m) = t.metadata.as_mut() {
            mask_value(m, &self.patterns);
        }
        t
    }
}
/// Every string of a JSON value, masked in place.
pub fn mask_value(v: &mut serde_json::Value, patterns: &[crate::script::secrets::Pattern]) {
    match v {
        serde_json::Value::String(s) => {
            let (masked, n) = crate::script::secrets::mask_secrets(s, patterns);
            if n > 0 {
                *s = masked;
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(|x| mask_value(x, patterns)),
        serde_json::Value::Object(o) => o.values_mut().for_each(|x| mask_value(x, patterns)),
        _ => {}
    }
}
impl ToolBox for MaskedTools<'_> {
    fn tool_defs(&self) -> Vec<ToolDef> { self.inner.tool_defs() }
    fn is_async(&self, tool: &str) -> bool { self.inner.is_async(tool) }
    fn call(&self, call: &ToolCall) -> Turn { self.call_in(call, "") }
    fn call_in(&self, call: &ToolCall, run: &str) -> Turn {
        self.mask(self.inner.call_in(call, run))
    }
    fn call_with(&self, call: &ToolCall, run: &str, inv: &ToolInvocation) -> Turn {
        self.mask(self.inner.call_with(call, run, inv))
    }
}

/// Bound what a tool may add to model context. Applies to any tool transport.
/// Execution has already happened; preserve a readable prefix and mark omitted
/// lines explicitly. This is a text view, not a complete structured payload.
///
/// **A too-large output, set aside** (24 Nov 2026): when a [`ToolOutputSpill`] is given, it sees each whole output
/// first; the text it gives replaces the output (the raw kept elsewhere, a cut, a summary), and `max_bytes` bounds
/// only what it leaves.
///
/// **No tool output is lost** (2 December 2026, the one rule, where the cut is made): with a `keep`
/// ([`crate::tool_outputs::OutputKeep`]), an output that is cut — by the bound or by the spill — is first kept whole on
/// disk, and the cut names its handle and the next line to read; `read_result` on an `output:` handle is answered here,
/// by lines, whatever the tools below are, and is offered to the model when they do not offer it.
/// With `search`, the wrapper also searches its own kept outputs and consumes a question named `search`
/// on other tools (unless that parameter is native). Whole outputs are ranked before their displayed cut;
/// ordinary file calls remain subject to the backend's declared graph and source.
pub struct ToolOutputLimit<'a> {
    pub inner: &'a (dyn ToolBox + Sync),
    pub max_bytes: usize,
    pub spill: Option<&'a (dyn ToolOutputSpill + Sync)>,
    pub keep: Option<&'a crate::tool_outputs::OutputKeep>,
    /// Ranking supplied by the agent's backend; absent, no output-search extension.
    pub search: Option<&'a dyn crate::tool_outputs::OutputSearch>,
}
impl ToolOutputLimit<'_> {
    fn bound(&self, call: &ToolCall, run: &str, mut result: Turn) -> Turn {
        let kept = std::cell::OnceCell::new();
        let keep_whole = || -> Option<(String, std::path::PathBuf)> {
            kept.get_or_init(|| self.keep.and_then(|k| k.keep(run, &call.name, &call.id, &result.content).ok())).clone()
        };
        if let Some(text) = self.spill.and_then(|s| s.spill(call, &result.content, &keep_whole)) {
            result.content = text;
            return result;
        }
        if result.content.len() > self.max_bytes {
            let handle = keep_whole();
            let cut = match handle {
                Some((handle, _)) => cut_with_handle(&result.content, self.max_bytes, &handle),
                None => truncate_tool_output(&result.content, self.max_bytes),
            };
            result.content = cut;
        }
        result
    }

    /// `read_result` on a kept output, answered here; `None` for any other call.
    fn read_kept(&self, call: &ToolCall) -> Option<Turn> {
        let keep = self.keep?;
        if call.name != crate::tool_outputs::READ_RESULT {
            return None;
        }
        let (handle, offset, limit) = crate::tool_outputs::read_args(&call.arguments)?;
        if !handle.starts_with(crate::tool_outputs::PREFIX) {
            return None;
        }
        let text = keep.read(&handle, offset, limit).unwrap_or_else(|e| serde_json::json!({ "ok": false, "error": e }).to_string());
        Some(Turn::tool_result(&call.id, &call.name, text))
    }
}

/// **The cut that names the whole output's handle**: the head on whole lines, then a line that says how many lines
/// remain, the handle, and the `read_result` call that reads the next line — within `max_bytes`.
fn cut_with_handle(text: &str, max_bytes: usize, handle: &str) -> String {
    let total = text.lines().count();
    // The handle's line, then the plain marker last: the page recognises a cut by that last line (toolview.tsx).
    let marker = |shown: usize| {
        format!(
            "\n[The whole output, {total} lines, is kept: read_result(handle=\"{handle}\", offset={shown}) gives the next lines.]\n... {} more lines (output truncated)\n",
            total - shown
        )
    };
    let room = max_bytes.saturating_sub(marker(total).len() + 8);
    let mut cut = room.min(text.len());
    while !text.is_char_boundary(cut) {
        cut -= 1;
    }
    if let Some(n) = text[..cut].rfind('\n') {
        cut = n + 1;
    }
    let head = &text[..cut];
    let shown = head.lines().count();
    format!("{head}{}", marker(shown))
}
impl ToolOutputLimit<'_> {
    fn error(call: &ToolCall, error: impl Into<String>) -> Turn {
        Turn::tool_result(&call.id, &call.name, serde_json::json!({"ok":false,"error":error.into()}).to_string())
    }

    fn search_kept(&self, call: &ToolCall, run: &str) -> Option<Turn> {
        let (keep, search) = (self.keep?, self.search?);
        if call.name != "search_in_files" { return None; }
        let args: serde_json::Value = serde_json::from_str(&call.arguments).ok()?;
        let paths = args["paths"].as_array()?;
        if !paths.iter().any(|p| p.as_str().is_some_and(|s| s.starts_with(crate::tool_outputs::PREFIX))) { return None; }
        let found = (|| {
            if paths.is_empty() || paths.len() > 8 { return Err("search_in_files: give one to eight output handles".to_string()); }
            let mut sources = Vec::new();
            for path in paths {
                let path = path.as_str().ok_or("search_in_files: paths must be strings")?;
                if !path.starts_with(crate::tool_outputs::PREFIX) {
                    return Err("search_in_files: search output handles separately from files (files use the backend's declared source)".into());
                }
                sources.push((path.to_string(), keep.load(path)?));
            }
            search.search(&sources, &args)
        })();
        Some(match found { Ok(text) => self.bound(call, run, Turn::tool_result(&call.id, &call.name, text)), Err(e) => Self::error(call, e) })
    }

    fn call_using(&self, call: &ToolCall, run: &str, invoke: impl FnOnce(&ToolCall) -> Turn) -> Turn {
        if let Some(t) = self.search_kept(call, run) { return t; }
        let mut clean = call.clone();
        let mut query = None;
        if self.keep.is_some() && self.search.is_some() && !self.inner.tool_defs().iter().any(|d| d.name == call.name && d.parameters["properties"].get("search").is_some()) {
            if let Ok(mut args) = serde_json::from_str::<serde_json::Value>(&call.arguments) {
                if let Some(value) = args.as_object_mut().and_then(|o| o.remove("search")) {
                    let Some(q) = value.as_str().filter(|s| !s.trim().is_empty()) else { return Self::error(call, "search must be a non-empty question string"); };
                    query = Some(q.to_string());
                    clean.arguments = args.to_string();
                }
            }
        }
        let result = self.read_kept(&clean).unwrap_or_else(|| invoke(&clean));
        if let Some(query) = query {
            // Errors are not hidden by a successful search over their text.
            if serde_json::from_str::<serde_json::Value>(&result.content).ok().is_some_and(|v| v["ok"] == false || v.get("error").is_some()) { return result; }
            let keep = self.keep.expect("query requires a keep");
            let search = self.search.expect("query requires a searcher");
            let content = (|| {
                let source = if clean.name == crate::tool_outputs::READ_RESULT {
                    match crate::tool_outputs::read_args(&clean.arguments).filter(|(h, _, _)| h.starts_with(crate::tool_outputs::PREFIX)) {
                        Some((h, _, _)) => { let text = keep.load(&h)?; (h, text) },
                        None => { let (h, _) = keep.keep(run, &clean.name, &clean.id, &result.content)?; (h, result.content.clone()) },
                    }
                } else {
                    let (h, _) = keep.keep(run, &clean.name, &clean.id, &result.content)?;
                    (h, result.content.clone())
                };
                search.search(&[source], &serde_json::json!({"query":query}))
            })();
            return match content {
                Ok(text) => { let mut found = result; found.content = text; self.bound(&clean, run, found) },
                Err(e) => Self::error(call, e),
            };
        }
        self.bound(&clean, run, result)
    }
}

impl ToolBox for ToolOutputLimit<'_> {
    fn tool_defs(&self) -> Vec<ToolDef> {
        let mut defs = self.inner.tool_defs();
        if self.keep.is_some() && !defs.iter().any(|d| d.name == crate::tool_outputs::READ_RESULT) {
            defs.push(crate::tool_outputs::read_result_def());
        }
        if self.keep.is_some() && self.search.is_some() {
            if !defs.iter().any(|d| d.name == "search_in_files") { defs.push(crate::tool_outputs::output_search_def()); }
            for d in &mut defs {
                if d.name == "search_in_files" {
                    d.description.push_str(" Also accepts output: handles kept in this chat/task, searched separately from files; returns original source lines for read_result.");
                    continue;
                }
                if let Some(props) = d.parameters.get_mut("properties").and_then(|v| v.as_object_mut()) {
                    props.entry("search".to_string()).or_insert_with(|| serde_json::json!({"type":"string","description":"Search the whole immediate output for this question instead of receiving its prefix. The original tool runs once; returns passages and output: handles/line ranges readable with read_result."}));
                }
            }
        }
        defs
    }
    fn is_async(&self, tool: &str) -> bool { self.inner.is_async(tool) }
    fn call(&self, call: &ToolCall) -> Turn { self.call_in(call, "") }
    fn call_in(&self, call: &ToolCall, run: &str) -> Turn {
        self.call_using(call, run, |c| self.inner.call_in(c, run))
    }
    fn call_with(&self, call: &ToolCall, run: &str, inv: &ToolInvocation) -> Turn {
        self.call_using(call, run, |c| self.inner.call_with(c, run, inv))
    }
}

/// **What a too-large tool output becomes** ([`ToolOutputLimit::spill`]): given the call and its whole output, the
/// text the model receives instead, or `None` to leave it to the plain bound. `keep` keeps the whole output and gives
/// its handle and its file (`None` without a keep): a spill that sets the output aside names them.
pub trait ToolOutputSpill {
    fn spill(&self, call: &ToolCall, output: &str, keep: &dyn Fn() -> Option<(String, std::path::PathBuf)>) -> Option<String>;
}

/// Bound UTF-8 text including the marker, preferring complete lines. A single
/// very long line is cut at a character boundary and reports omitted bytes.
pub fn truncate_tool_output(text: &str, max_bytes: usize) -> String {
    cut_tool_output(text, max_bytes, 1.0)
}

/// **The cut of a tool output, head and tail** (24 Nov 2026, after gemini-cli's proportional truncation): within
/// `max_bytes` with its marker, `head_share` of the room for the head and the rest for the tail, each on whole lines
/// when it can; the marker says the lines and bytes left out. A `head_share` of 1 keeps the head alone
/// ([`truncate_tool_output`]).
pub fn cut_tool_output(text: &str, max_bytes: usize, head_share: f64) -> String {
    if text.len() <= max_bytes { return text.to_owned(); }
    if head_share < 1.0 {
        let marker_room = 96;
        if max_bytes > 2 * marker_room {
            let room = max_bytes - marker_room;
            let mut head = ((room as f64) * head_share.max(0.0)) as usize;
            while !text.is_char_boundary(head) { head -= 1; }
            if let Some(n) = text[..head].rfind('\n') { head = n + 1; }
            let mut tail = text.len() - (room - head.min(room));
            while !text.is_char_boundary(tail) { tail += 1; }
            if let Some(n) = text[tail..].find('\n').filter(|n| tail + n + 1 < text.len()) { tail += n + 1; }
            let tail = tail.max(head);
            let left = &text[head..tail];
            return format!("{}\n... {} lines, {} bytes left out (output cut: head and tail kept)\n{}", &text[..head], left.lines().count(), left.len(), &text[tail..]);
        }
    }
    let line_marker = format!("\n... {} more lines (output truncated)\n", text.lines().count());
    let byte_marker = format!("\n... output truncated ({} more bytes)\n", text.len());
    let reserve = line_marker.len().max(byte_marker.len());
    if max_bytes <= reserve {
        return "... output truncated".bytes().take(max_bytes).map(char::from).collect();
    }
    let mut cut = max_bytes - reserve;
    while !text.is_char_boundary(cut) { cut -= 1; }
    let marker = if let Some(last_newline) = text[..cut].rfind('\n') {
        cut = last_newline + 1;
        format!("\n... {} more lines (output truncated)\n", text[cut..].lines().count())
    } else {
        format!("\n... output truncated ({} more bytes)\n", text.len() - cut)
    };
    format!("{}{marker}", &text[..cut])
}

/// **The shape of a JSON value**, for a cut output (24 Nov 2026): its keys and the kinds of their values, an array as
/// its length and the shape of its first item, within `max_chars`.
pub fn json_shape(v: &serde_json::Value, max_chars: usize) -> String {
    fn shape(v: &serde_json::Value, depth: usize) -> String {
        use serde_json::Value as V;
        match v {
            V::Null => "null".into(),
            V::Bool(_) => "bool".into(),
            V::Number(_) => "number".into(),
            V::String(s) => format!("string({})", s.chars().count()),
            V::Array(a) if a.is_empty() => "[]".into(),
            V::Array(a) => format!("[{} × {}]", a.len(), if depth >= 4 { "…".into() } else { shape(&a[0], depth + 1) }),
            V::Object(o) if depth >= 4 => format!("{{{} keys}}", o.len()),
            V::Object(o) => {
                let mut parts: Vec<String> = o.iter().take(24).map(|(k, x)| format!("{k}: {}", shape(x, depth + 1))).collect();
                if o.len() > 24 {
                    parts.push(format!("… {} more keys", o.len() - 24));
                }
                format!("{{{}}}", parts.join(", "))
            }
        }
    }
    let s = shape(v, 0);
    if s.chars().count() > max_chars { format!("{}…", s.chars().take(max_chars).collect::<String>()) } else { s }
}

impl<T: ToolBox + ?Sized> ToolBox for &T {
    fn call(&self, call: &ToolCall) -> Turn {
        (**self).call(call)
    }
    fn is_async(&self, tool: &str) -> bool {
        (**self).is_async(tool)
    }
    fn call_in(&self, call: &ToolCall, run: &str) -> Turn {
        (**self).call_in(call, run)
    }
    fn call_with(&self, call: &ToolCall, run: &str, inv: &ToolInvocation) -> Turn {
        (**self).call_with(call, run, inv)
    }
    fn tool_defs(&self) -> Vec<ToolDef> {
        (**self).tool_defs()
    }
}

impl<T: ToolBox + ?Sized> ToolBox for Arc<T> {
    fn call(&self, call: &ToolCall) -> Turn {
        (**self).call(call)
    }
    fn is_async(&self, tool: &str) -> bool {
        (**self).is_async(tool)
    }
    fn call_with(&self, call: &ToolCall, run: &str, inv: &ToolInvocation) -> Turn {
        (**self).call_with(call, run, inv)
    }
    fn call_in(&self, call: &ToolCall, run: &str) -> Turn {
        (**self).call_in(call, run)
    }
    fn tool_defs(&self) -> Vec<ToolDef> {
        (**self).tool_defs()
    }
}

/// Les graphes-outils, liés à leur registre de nœuds et à leurs services.
///
/// C'est l'adaptateur qui referme les trois arguments de
/// [`crate::dataflow::GraphToolRegistry::call`] en un seul objet.
/// **Monter les services d'un agent sur un catalogue.**
///
/// Une seule source pour ce qu'un agent voit : la liste dont les nœuds de
/// recherche ont besoin (`register_search_services`), le catalogue lui-même,
/// et le catalogue de gabarits **synchronisé** — la bibliothèque, plus ce que
/// le projet a adopté quand sa racine est connue. Avant le 6 septembre 2026,
/// chaque test refaisait ce montage à la main, aucun code de production ne le
/// faisait, et `search(target='Template')` ne trouvait rien parce que rien
/// n'indexait les fiches.
///
/// Rend un registre **possédé** : l'appelant y ajoute ce qui lui est propre
/// (un embarqueur pour le graphe, un bus d'événements) avant de le partager.
pub fn mount_agent_services(
    catalog: &Arc<std::sync::Mutex<crate::Catalog>>,
    project: Option<&std::path::Path>,
) -> Result<crate::dataflow::ServiceRegistry, crate::catalog::CatalogError> {
    let mut services = crate::dataflow::ServiceRegistry::new();
    {
        let mut c = catalog
            .lock()
            .map_err(|_| crate::catalog::CatalogError::DbError("catalogue empoisonné".into()))?;
        c.register_search_services(&mut services);
        let sync = c.sync_templates(project)?;
        if !sync.stale.is_empty() {
            eprintln!(
                "[gabarits] {} gabarit(s) de projet pris sur une bibliothèque qui a bougé depuis : {}",
                sync.stale.len(),
                sync.stale.join(", ")
            );
        }
    }
    services.register("catalog", catalog.clone());
    Ok(services)
}

/// [`mount_agent_services`] avec une source de fichiers : la racine du projet
/// vient de son curseur (`worktree:<racine>`), la source entre dans le
/// registre pour `read`, `grep`, `edit`, `run`, `place`, `adopt` — et la
/// **porte des commandes** avec elle, en mode `Auto`, le défaut décidé le
/// 30 août 2026. Sans porte, `run` refuse tout ; le 6 septembre un agent
/// Gemini a voulu lancer `cargo test` avant d'éditer, s'est vu répondre deux
/// fois que le service était absent, et a rendu sa mission sans rien écrire.
/// Un autre mode se pose par-dessus (`register` remplace).
#[cfg(feature = "code")]
pub fn mount_agent_services_on(
    catalog: &Arc<std::sync::Mutex<crate::Catalog>>,
    source: Arc<dyn crate::code_tools::FileSource>,
) -> Result<crate::dataflow::ServiceRegistry, crate::catalog::CatalogError> {
    let cursor = source.cursor();
    let project = crate::workspace_path::worktree_root(&cursor).map(std::path::PathBuf::from);
    let mut services = mount_agent_services(catalog, project.as_deref())?;
    services.register::<Arc<dyn crate::code_tools::FileSource>>(crate::code_tools::FILE_SOURCE_SERVICE, source);
    services.register(
        crate::dataflow::run_nodes::GARDE_SERVICE,
        Arc::new(crate::commande::Garde::new(crate::commande::Mode::Auto)),
    );
    Ok(services)
}

pub struct GraphToolBox<'a> {
    tools: &'a crate::dataflow::GraphToolRegistry,
    nodes: &'a crate::dataflow::NodeRegistry,
    services: Arc<crate::dataflow::ServiceRegistry>,
    policy: crate::dataflow::NodeTypePolicy,
}

impl<'a> GraphToolBox<'a> {
    pub fn new(
        tools: &'a crate::dataflow::GraphToolRegistry,
        nodes: &'a crate::dataflow::NodeRegistry,
        services: Arc<crate::dataflow::ServiceRegistry>,
    ) -> Self {
        Self { tools, nodes, services, policy: crate::dataflow::NodeTypePolicy::All }
    }

    /// Borne les types de nœuds que les graphes-outils ont le droit
    /// d'instancier. Voir [`crate::dataflow::NodeTypePolicy`].
    pub fn with_policy(mut self, policy: crate::dataflow::NodeTypePolicy) -> Self {
        self.policy = policy;
        self
    }
}

impl ToolBox for GraphToolBox<'_> {
    fn call(&self, call: &ToolCall) -> Turn {
        self.tools
            .call_with_policy(call, self.nodes, self.services.clone(), &self.policy)
    }

    /// Une couche de services par-dessus les partagés, avec `"parent_run"` :
    /// le graphe de l'outil naît sous le run de l'agent.
    fn call_in(&self, call: &ToolCall, run: &str) -> Turn {
        let mut layer = crate::dataflow::ServiceRegistry::layered(self.services.clone());
        layer.register("parent_run", run.to_string());
        self.tools
            .call_with_policy(call, self.nodes, Arc::new(layer), &self.policy)
    }

    /// La couche de `call_in`, PLUS l'invocation : la poignée de l'appel
    /// (`"tool_handle"`), le bus et la boîte du run (`"agent_bus"`,
    /// `"agent_inbox"`) et la portée du run (`"run_scope"`) — ce qu'un nœud
    /// en mode fond lit pour nommer ses journaux, poster sa fin et
    /// enregistrer sa mort (chantier A).
    fn call_with(&self, call: &ToolCall, run: &str, inv: &ToolInvocation) -> Turn {
        let mut layer = crate::dataflow::ServiceRegistry::layered(self.services.clone());
        layer.register("parent_run", run.to_string());
        layer.register("tool_handle", inv.handle.clone());
        if let Some(bus) = &inv.bus {
            layer.register("agent_bus", bus.clone());
            layer.register("agent_inbox", inv.inbox.clone());
        }
        layer.register("run_scope", inv.scope.clone());
        if let Some(directory) = &inv.directory {
            layer.register(crate::directory::DIRECTORY_SERVICE, directory.clone());
        }
        self.tools
            .call_with_policy(call, self.nodes, Arc::new(layer), &self.policy)
    }

    fn is_async(&self, tool: &str) -> bool {
        self.tools.get(tool).is_some_and(|t| t.is_async())
    }

    /// Les fiches, résolues contre le catalogue des services quand il y en a
    /// un : les `enum` de cibles et de relations sont ceux du schéma courant.
    fn tool_defs(&self) -> Vec<ToolDef> {
        let catalog = self
            .services
            .get::<Arc<std::sync::Mutex<crate::catalog::Catalog>>>("catalog")
            .cloned();
        let guard = catalog.as_ref().and_then(|c| c.lock().ok());
        crate::tools::graph_tool_defs_with(self.tools, guard.as_deref())
    }
}

/// Outillage par fermeture — pendant de [`crate::llm::CallbackLlm`].
///
/// La fermeture rend le **contenu** du résultat ; l'appariement `id`/nom est
/// fait ici, pour qu'un outillage ad hoc ne puisse pas le rater.
pub struct CallbackToolBox {
    defs: Vec<ToolDef>,
    #[allow(clippy::type_complexity)]
    f: Box<dyn Fn(&ToolCall) -> String + Send + Sync>,
}

impl CallbackToolBox {
    pub fn new(
        defs: Vec<ToolDef>,
        f: impl Fn(&ToolCall) -> String + Send + Sync + 'static,
    ) -> Self {
        Self { defs, f: Box::new(f) }
    }
}

impl ToolBox for CallbackToolBox {
    fn call(&self, call: &ToolCall) -> Turn {
        Turn::tool_result(&call.id, &call.name, (self.f)(call))
    }
    fn tool_defs(&self) -> Vec<ToolDef> {
        self.defs.clone()
    }
}

// ─── Bornes ─────────────────────────────────────────────────────────────────

/// Ce qui empêche la boucle de tourner en silence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentLimits {
    /// **A reply cut at `max_tokens` without a tool call is relaunched** (page 19-11-2026/06 of
    /// rag3weaver-archi): this text, after [`crate::llm::cut_reply`], at most `.1` times per run. `None`
    /// by default: a cut reply ends the run as `Finished(MaxTokens)`.
    pub cut_relaunch: Option<(String, usize)>,

    /// Nombre maximal d'appels au modèle. **Borne dure, toujours active** :
    /// c'est elle qui garantit la terminaison, quoi que fasse le modèle.
    ///
    /// Huit par défaut : assez pour une recherche, une relance et une
    /// synthèse, trop peu pour qu'une boucle pathologique coûte cher.
    pub max_iterations: usize,

    /// Budget total de jetons (préremplissage **et** génération, cumulés sur
    /// tous les tours). Vérifié *avant* chaque appel : la boucle s'arrête dès
    /// que le cumul l'atteint, elle ne le dépasse donc que du dernier appel.
    ///
    /// `None` par défaut, et c'est délibéré : le coût d'un jeton dépend du
    /// modèle, et un plafond arbitraire couperait une vraie session au milieu
    /// d'une réponse — un échec plus insidieux que pas de plafond du tout,
    /// puisque `max_iterations` borne déjà la terminaison. C'est un frein de
    /// **coût**, à régler quand on connaît le modèle et le budget.
    pub token_budget: Option<usize>,

    /// Arrêter quand le même outil rend **deux fois exactement la même
    /// erreur**. Voir [`StopReason::RepeatedError`].
    pub stop_on_repeated_error: bool,

    /// Contenu posé dans les résultats fabriqués pour refermer les appels
    /// qu'une interruption a laissés orphelins.
    pub interrupted_tool_result: String,

    /// Au **dernier** appel autorisé, un tour utilisateur qui dit au modèle
    /// que c'est le dernier — et les outils lui sont retirés
    /// (`ToolChoice::None`). Sans ça, un modèle consciencieux passe ses
    /// derniers tours à re-vérifier et la boucle s'arrête sur
    /// `MaxIterations` sans réponse, mission pourtant accomplie (25 août
    /// 2026, Gemini renommant une fonction). `None` désactive.
    pub final_nudge: Option<String>,
}

/// Le texte du dernier tour, par défaut.
pub const FINAL_NUDGE: &str = "This is your last step: no more tool calls are possible. \
Answer now with what you have — what you did, what you found, what remains uncertain.";

impl Default for AgentLimits {
    fn default() -> Self {
        Self {
            max_iterations: 8,
            token_budget: None,
            stop_on_repeated_error: true,
            interrupted_tool_result: INTERRUPTED_TOOL_RESULT.to_string(),
            final_nudge: Some(FINAL_NUDGE.to_string()),
            cut_relaunch: None,
        }
    }
}

/// Pourquoi la boucle s'est arrêtée. Typé, pas une chaîne : un appelant doit
/// pouvoir distinguer « le modèle a fini » de « on l'a coupé », et une
/// interface doit savoir si elle affiche une réponse ou un fragment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopReason {
    /// Le modèle a répondu sans demander d'outil. Porte la raison de fin du
    /// dernier appel : `Eos` est une réponse finie, `MaxTokens` une réponse
    /// **tronquée** qu'il ne faut pas présenter comme complète.
    Finished(FinishReason),
    /// [`AgentLimits::max_iterations`] atteint alors que le modèle appelait
    /// encore des outils.
    MaxIterations,
    /// [`AgentLimits::token_budget`] atteint.
    TokenBudget,
    /// Un puits a rendu [`Flow::Stop`]. L'historique a été refermé : il est
    /// rejouable tel quel.
    Cancelled,
    /// Le même outil a rendu deux fois de suite exactement la même erreur.
    /// La troisième tentative aurait été du gaspillage.
    RepeatedError {
        /// Nom de l'outil qui a échoué deux fois.
        tool: String,
        /// Le contenu d'erreur, à l'identique — c'est ce qui a été comparé.
        detail: String,
    },
    /// **L'agent s'est tu de lui-même** — il a appelé [`PAUSE_DIALOGUE`]
    /// ([doc 12](../docs/26-aout-2026-20h29/12-conversations-a-plusieurs.md)).
    ///
    /// Ce n'est ni une panne ni une limite : c'est une décision. Un silence
    /// par défaillance et un silence choisi se ressemblent en sortie et n'ont
    /// rien à voir — d'où une variante à part, et le genre qui dit ce qui le
    /// réveillera.
    Paused {
        /// Envers qui. Vide : envers le fil entier.
        with: String,
        /// Le genre — c'est **la condition de réveil** (doc 12 §8.1).
        kind: PauseKind,
        /// Ce qu'un humain lit.
        reason: String,
    },
    /// **Un port a retenu ce qui le traversait**, et à ce port, retenir veut
    /// dire s'arrêter : `user_in`, `model_out`, `answer_out`, `turn_end`
    /// ([`crate::agent_ports`]). Ce n'est pas une panne : le graphe branché
    /// a décidé.
    Held {
        port: AgentPort,
    },
    /// **Un outil qui termine a été appelé et a réussi**
    /// ([`Agent::with_terminal_tools`]) : l'agent a déclaré la fin de son pas.
    /// Comme une pause, c'est une décision, pas une limite.
    Terminal {
        tool: String,
        /// Les arguments tels que le modèle les a envoyés.
        arguments: String,
        /// Ce que l'outil a rendu.
        result: String,
    },
}

/// **Pourquoi un agent se tait**, et donc ce qui le réveillera.
///
/// Le genre *est* la condition de réveil : deux genres qui se réveillent
/// pareil sont un seul genre. C'est le critère qui empêche la liste d'enfler
/// — « poliment terminé » et « travail fini » attendent tous deux un nouveau
/// message, donc c'est le même genre, et la nuance appartient au texte.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PauseKind {
    /// Plus rien à dire. Réveil : un message qui m'est adressé.
    Finished,
    /// J'attends ce run — un outil asynchrone, un enfant. Réveil : sa fin.
    /// **Fait une arête** dans le graphe d'attente.
    WaitingForRun(String),
    /// J'attends que ce participant parle. **Fait une arête**, et c'est par
    /// là qu'un cycle se forme.
    WaitingForPeer(String),
    /// J'attends une direction, de qui voudra. **Ne fait pas d'arête** : un
    /// humain n'attend pas, il vit sa vie — compter cette attente
    /// fabriquerait de faux blocages tous les quarts d'heure.
    WaitingForInstruction,
    /// Je ne peux pas continuer et je ne sais pas ce qui me débloquerait.
    /// **Rien ne me réveille** : c'est le seul genre qui doit remonter.
    /// Ce n'est pas `Finished` — l'un a la forme d'un succès, l'autre d'un
    /// échec, et les confondre cacherait ce qu'on veut voir.
    Blocked,
}

impl PauseKind {
    /// Lit un genre, avec la liste exacte en cas d'erreur — même discipline
    /// que les `%% choices:` des fiches.
    pub fn parse(s: &str, argument: Option<&str>) -> Result<Self, String> {
        match s.trim() {
            "finished" => Ok(Self::Finished),
            "waiting_for_run" => Ok(Self::WaitingForRun(argument.unwrap_or_default().to_string())),
            "waiting_for_peer" => Ok(Self::WaitingForPeer(argument.unwrap_or_default().to_string())),
            "waiting_for_instruction" => Ok(Self::WaitingForInstruction),
            "blocked" => Ok(Self::Blocked),
            other => Err(format!(
                "genre '{other}' n'est pas une valeur admise ; admises : blocked, finished, \
                 waiting_for_instruction, waiting_for_peer, waiting_for_run"
            )),
        }
    }

    /// Ce genre crée-t-il une arête dans le graphe d'attente — donc peut-il
    /// participer à un blocage circulaire (doc 12 §4) ?
    pub fn waits_on_someone(&self) -> bool {
        matches!(self, Self::WaitingForRun(_) | Self::WaitingForPeer(_))
    }

    /// Qui ou quoi est attendu, s'il y a lieu.
    pub fn awaited(&self) -> Option<&str> {
        match self {
            Self::WaitingForRun(id) | Self::WaitingForPeer(id) => Some(id),
            _ => None,
        }
    }
}

/// Le nom réservé par lequel un agent se met en pause. Intercepté par la
/// boucle **avant** l'outillage : se taire est une décision de la boucle, pas
/// un appel de graphe.
pub const PAUSE_DIALOGUE: &str = "pause_dialogue";
/// Le nom réservé par lequel un pair confirme une pause.
pub const CONFIRM_PAUSE: &str = "confirm_pause";
/// Le nom réservé par lequel un agent **écrit à un autre participant**
/// (`send(to, content, conversation?)`), annoncé par [`Agent::with_messaging`].
/// Intercepté par la boucle : le destinataire se résout dans l'annuaire de la
/// session, pas dans l'outillage.
pub const SEND: &str = "send";

/// Ce qu'une exécution a coûté et comment elle s'est terminée.
///
/// L'historique n'est pas ici : [`Agent::run`] le met à jour **en place**,
/// pour qu'une session interrompue puisse être reprise en poussant un tour de
/// plus dans le même vecteur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRun {
    /// None for ordinary conversations; authoritative acceptance for a required submission.
    pub task_accepted: Option<bool>,
    /// L'identifiant du run — celui de ses événements et de sa trace.
    pub run: String,
    /// Le dernier texte émis par le modèle, quel que soit le tour.
    pub text: String,
    /// Nombre d'appels au modèle.
    pub iterations: usize,
    /// Nombre d'appels d'outils **exécutés**.
    pub tool_calls: usize,
    /// Nombre de résultats d'outils qui portaient une erreur.
    pub tool_errors: usize,
    /// Appels orphelins refermés à la sortie — non nul après une annulation
    /// au milieu d'un appel.
    pub closed_orphans: usize,
    /// Messages lus dans la boîte et injectés en tours `user`
    /// ([`Agent::with_inbox`]).
    pub messages: usize,
    /// Cumul de tous les appels : jetons, durée, **et réessais**.
    pub usage: Usage,
    /// **Le dernier appel au modèle** : ses jetons d'entrée (cache compris,
    /// `prompt_tokens`) et son heure (ms epoch) — ce que remplit le contexte au
    /// prochain appel, que la jauge du chat montre. `None` sans appel.
    pub last_call: Option<LastCall>,
    pub stop: StopReason,
    /// **Why the last model call answered nothing** (no text, no tool call), if it did not (23 Nov 2026).
    pub empty_reply: Option<String>,
    /// The conversation's tokens after this run: the base it was given and its calls (23 Nov 2026).
    pub conversation_tokens: crate::events::ConversationTokens,
}

/// Le dernier appel au modèle d'un run ([`AgentRun::last_call`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LastCall {
    /// Les jetons d'entrée de l'appel, cache compris.
    pub prompt_tokens: usize,
    /// L'heure de l'appel mesuré (ms epoch), prise à son retour.
    pub at_ms: u64,
    /// **Ce qui composait l'appel**, en caractères (le fournisseur ne rend qu'un total de
    /// jetons) : ce que la jauge du chat répartit au prorata. Absent d'un appel noté avant.
    #[serde(default)]
    pub parts: Option<PartsDeLAppel>,
}

/// Les caractères d'un appel au modèle, par sorte : les instructions (les tours système), les
/// définitions des outils (nom, description, schéma), l'historique (les tours de la personne et
/// de l'assistant, appels d'outils compris), les résultats d'outils.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PartsDeLAppel {
    pub instructions: usize,
    pub outils: usize,
    pub historique: usize,
    pub resultats: usize,
}

impl PartsDeLAppel {
    /// Mesure ce qui part au modèle : `turns` tels qu'envoyés, `tools` les définitions offertes.
    pub fn mesurer(turns: &[crate::llm::Turn], tools: &[ToolDef]) -> Self {
        let mut p = Self::default();
        for t in turns {
            let n = t.content.chars().count();
            match t.role.as_str() {
                "system" => p.instructions += n,
                "tool" => p.resultats += n,
                _ => {
                    p.historique += n + t.tool_calls.iter().map(|c| c.name.chars().count() + c.arguments.chars().count()).sum::<usize>();
                }
            }
        }
        p.outils = tools.iter().map(|d| d.name.chars().count() + d.description.chars().count() + d.parameters.to_string().chars().count()).sum();
        p
    }

    /// Les `total` jetons répartis au prorata des caractères ; la somme retombe sur `total`
    /// (le reste de l'arrondi va à la plus grosse part). `None` sans caractère.
    pub fn en_jetons(&self, total: usize) -> Option<[(&'static str, usize); 4]> {
        let parts = [("instructions", self.instructions), ("outils", self.outils), ("historique", self.historique), ("resultats", self.resultats)];
        let somme: usize = parts.iter().map(|(_, n)| n).sum();
        if somme == 0 {
            return None;
        }
        let mut jetons = parts.map(|(k, n)| (k, ((total as u128 * n as u128) / somme as u128) as usize));
        let reste = total - jetons.iter().map(|(_, n)| n).sum::<usize>();
        if let Some(i) = (0..4).max_by_key(|&i| parts[i].1) {
            jetons[i].1 += reste;
        }
        Some(jetons)
    }
}

impl AgentRun {
    /// Jetons consommés en tout — ce que borne [`AgentLimits::token_budget`].
    pub fn total_tokens(&self) -> usize {
        self.usage.prompt_tokens + self.usage.completion_tokens
    }
}

// ─── Le puits en dérivation ─────────────────────────────────────────────────

/// Laisse passer le texte vers le puits de l'appelant **et** le garde.
///
/// Les appels d'outils, eux, ne passent pas : ils ne sont jamais poussés en
/// jetons. Un `LlmNode` non streamant peut donc utiliser la boucle avec un
/// [`crate::llm::StringSink`] et n'y trouver que du texte.
///
/// `on_finish` est **avalé** : le contrat de [`TokenSink`] dit « une seule
/// fois, à la toute fin », et une boucle fait plusieurs appels. C'est
/// [`Agent::run`] qui l'appelle une fois, avec la fin du dernier appel.
struct TeeSink<'a> {
    inner: &'a mut dyn TokenSink,
    text: String,
    /// The thinking as it came, and the times of the first and last chunk (23 Nov 2026: what the provider
    /// returned, kept as it came, in the run).
    reasoning: String,
    first_ms: Option<u64>,
    last_ms: Option<u64>,
    /// Each scheduled retry of this call, for the `LlmCall` event.
    retries: Vec<crate::events::RetryRecord>,
}

impl TeeSink<'_> {
    fn chunk(&mut self) {
        let now = crate::events::maintenant_ms();
        self.first_ms.get_or_insert(now);
        self.last_ms = Some(now);
    }
}

/// A text kept in the run, bounded: its first `max` characters, and whether it was cut.
fn borne(text: &str, max: usize) -> (String, bool) {
    if text.chars().count() <= max { (text.to_string(), false) } else { (text.chars().take(max).collect(), true) }
}

impl TokenSink for TeeSink<'_> {
    fn on_reasoning(&mut self, delta: &str) -> Flow {
        self.chunk();
        self.reasoning.push_str(delta);
        self.inner.on_reasoning(delta)
    }
    fn on_token(&mut self, delta: &str) -> Flow {
        self.chunk();
        self.text.push_str(delta);
        self.inner.on_token(delta)
    }
    fn on_finish(&mut self, _reason: &Finish) {}
    fn on_retry(&mut self, event: &RetryEvent<'_>) -> Flow {
        if event.phase == crate::llm::RetryPhase::Scheduled {
            self.retries.push(crate::events::RetryRecord {
                reason: event.reason.to_string(),
                wait_ms: event.wait.as_millis() as u64,
                from_server: event.from_server,
            });
        }
        self.inner.on_retry(event)
    }
}

// ─── L'agent ────────────────────────────────────────────────────────────────

/// Un modèle, un outillage, des bornes.
pub trait CompletionCheck: Sync {
    fn accepted(&self) -> bool;
    fn instruction(&self) -> String;
}

pub struct Agent<'a> {
    /// The conversation's tokens before this run ([`Agent::with_conversation_tokens`]).
    conversation_tokens: crate::events::ConversationTokens,
    completion: Option<&'a dyn CompletionCheck>,
    llm: &'a dyn Llm,
    tools: &'a (dyn ToolBox + Sync),
    opts: GenOptions,
    /// Supplied declarations are not inferred from absence in a later catalog.
    explicit_tools: Vec<ToolDef>,
    /// Remember ownership across generations/runs, including options copied by a caller.
    catalog_tool_names: std::sync::Mutex<std::collections::HashSet<String>>,
    limits: AgentLimits,
    /// Le bus où la boucle publie ce qu'elle fait — sans jamais l'attendre.
    events: Option<crate::events::EventBus>,
    /// Le nom sous lequel elle publie.
    name: String,
    /// L'identifiant du prochain run, s'il est choisi ; sinon généré.
    run_id: Option<String>,
    /// Qui a arrêté le run, s'il a été arrêté (un tour de chat arrêté depuis
    /// l'IDE, C4) : `RunFinished` le dit, cause `requested`.
    stopped_by: Option<Arc<std::sync::Mutex<Option<String>>>>,
    /// Lire sa boîte (`run.<id>.inbox`) entre deux tours.
    inbox: bool,
    /// **Les outils qui terminent** : leur appel réussi arrête la boucle après
    /// le tour (`StopReason::Terminal`). Un outil ne peut pas arrêter la boucle
    /// qui l'appelle ; un nom déclaré ici, si (le `tour_fini` de l'équipier).
    terminal_tools: Vec<String>,
    /// Les postures de la session : où s'inscrit une pause, et où se lit un
    /// blocage. Partagées — c'est tout l'intérêt.
    postures: Option<Arc<crate::postures::Postures>>,
    /// La session : ce qu'on garde d'un tour à l'autre, et ce qu'on cesse de
    /// payer. Absente, la boucle envoie tout l'historique tel quel — c'est le
    /// comportement d'hier, et le témoin auquel on compare.
    session: Option<Arc<crate::session::Session>>,
    /// Le compteur, s'il y en a un. L'événement `Consumed` part sur le bus
    /// dans tous les cas ; celui-ci sert à totaliser **dans la session**, sans
    /// avoir à rejouer la trace.
    meter: Option<Arc<crate::meter::Meter>>,
    /// Le domaine de travail déclaré — ce que cet agent regarde, et donc ce
    /// qu'il ne regarde pas. Vide : aucun.
    domain: String,
    /// The teammate's step of this run, if it is one ([`Self::with_step`]).
    step: Option<crate::events::StepRef>,
    /// Le slug sous lequel cet agent consomme. Vide : dérivé du modèle.
    /// Paramétrable parce que c'est lui qu'une table de prix résoudra un jour,
    /// et que le nom du modèle n'est pas toujours le nom du produit vendu.
    resource: Option<String>,
    /// Qui sert : `vertex`, `openai`, `local`… Un même modèle chez deux
    /// fournisseurs n'a ni le même prix ni la même disponibilité.
    provider: String,
    /// Ce qui est branché sur les ports de la boucle. Absent : la boucle
    /// d'hier, à la lettre.
    ports: Option<&'a dyn AgentPorts>,
    /// L'annuaire de la session : à qui `send` peut écrire. Absent, `send`
    /// n'est ni annoncé ni intercepté.
    directory: Option<Arc<crate::directory::Directory>>,
    /// Ce qui identifie cet agent dans l'annuaire : deux agents ne tiennent
    /// pas le même nom.
    owner: crate::directory::Owner,
}

/// Ce qu'un port a fait d'un élément.
enum Passage {
    /// Aucun port attaché : l'élément n'a pas même été construit.
    Free,
    Held,
    Passed(serde_json::Value),
}

/// Le contenu d'un appel ou d'un résultat **retenu par un port** : ni une
/// erreur (le modèle n'a rien à corriger), ni un succès.
fn held_content(port: AgentPort) -> String {
    format!("{{\"statut\": \"retenu\", \"port\": \"{port}\"}}")
}

/// L'émetteur d'un résultat d'outil en fond, suivi de sa poignée
/// (`outil #search-1`) : c'est ce qui le distingue d'un message de pair.
const ASYNC_RESULT_FROM: &str = "outil ";

/// Le curseur sous lequel un agent lit sa boîte. Un message envoyé **avant**
/// le run n'est vu que si ce curseur a été ouvert avant
/// (`bus.cursor(&inbox_topic(id), AGENT_INBOX_CURSOR)`) ; l'agent l'ouvre
/// lui-même au début de son run.
pub const AGENT_INBOX_CURSOR: &str = "agent";

/// La première ligne du **bloc d'attentes**. Sert à le retrouver pour le
/// remplacer : il est réécrit à chaque tour, jamais empilé.
///
/// C'est un marqueur, donc il doit être stable et improbable dans du texte
/// ordinaire ; c'est aussi ce que le modèle lit en premier, donc il doit dire
/// ce qu'il est.
pub const WAITING_BLOCK: &str = "— état de la session —";

impl<'a> Agent<'a> {
    /// Les options de génération partent des défauts, **avec les outils de
    /// l'outillage déjà déclarés** : oublier de les annoncer est la faute
    /// qu'on ne veut pas avoir à diagnostiquer.
    pub fn new(llm: &'a dyn Llm, tools: &'a (dyn ToolBox + Sync)) -> Self {
        let dynamic_tools = tools.tool_defs();
        let catalog_tool_names = dynamic_tools.iter().map(|d| d.name.clone()).collect();
        Self {
            completion: None,
            llm,
            tools,
            opts: GenOptions::default().with_tools(dynamic_tools),
            explicit_tools: Vec::new(),
            catalog_tool_names: std::sync::Mutex::new(catalog_tool_names),
            limits: AgentLimits::default(),
            events: None,
            name: "agent".to_string(),
            conversation_tokens: Default::default(),
            run_id: None,
            stopped_by: None,
            inbox: false,
            terminal_tools: Vec::new(),
            postures: None,
            session: None,
            meter: None,
            step: None,
            domain: String::new(),
            resource: None,
            provider: "unknown".to_string(),
            ports: None,
            directory: None,
            owner: 0,
        }
    }

    /// Branche des sous-graphes sur les ports de la boucle
    /// ([`crate::agent_ports`]).
    pub fn with_ports(mut self, ports: &'a dyn AgentPorts) -> Self {
        self.ports = Some(ports);
        self
    }

    /// Fait passer un élément par `port`. L'élément n'est construit que si un
    /// port y est attaché ; une panne du port est dite sur le bus, et
    /// l'élément passe inchangé.
    fn pass(
        &self,
        port: AgentPort,
        run_id: &str,
        element: impl FnOnce() -> serde_json::Value,
    ) -> Passage {
        let Some(ports) = self.ports.filter(|p| p.attached(port)) else {
            return Passage::Free;
        };
        let element = element();
        match ports.on(port, element.clone(), run_id) {
            Ok(Some(v)) => Passage::Passed(v),
            Ok(None) => Passage::Held,
            Err(detail) => {
                self.emit(crate::events::CatalogEvent::Warning {
                    context: format!("agent:{}", self.name),
                    message: format!("port {port} en panne, l'élément passe inchangé : {detail}"),
                });
                Passage::Passed(element)
            }
        }
    }

    /// Require an authoritative tool receipt, independent of the model's final claim.
    pub fn with_completion_check(mut self, check: Option<&'a dyn CompletionCheck>) -> Self {
        self.completion = check;
        self
    }

    /// Partager les postures de la session.
    ///
    /// Sans elles, une pause s'arrête à ce run : personne ne peut voir qui
    /// attend qui, donc personne ne peut voir un blocage. C'est l'objet
    /// **commun** qui rend l'attente circulaire détectable.
    pub fn with_postures(mut self, postures: Arc<crate::postures::Postures>) -> Self {
        self.postures = Some(postures);
        // Se taire n'est une décision que si le modèle sait qu'elle existe.
        for def in Self::dialogue_tools() {
            if !self.opts.tools.iter().any(|d| d.name == def.name) {
                self.opts.tools.push(def.clone());
            }
            self.record_explicit_tool(def);
        }
        self
    }

    /// **Écrire aux autres participants** : `send` est annoncé, et ses
    /// destinataires se résolvent dans `directory` (un nom, un run, ou tout un
    /// fil). L'agent s'y inscrit au début de chaque run, sa boîte ouverte.
    /// Recevoir n'a pas d'outil : un message reçu est un tour `user`
    /// ([`Self::with_inbox`]).
    ///
    /// Refusé, en le nommant, si l'outillage déclare déjà un outil `send` :
    /// la boucle le masquerait en silence.
    pub fn with_messaging(mut self, directory: Arc<crate::directory::Directory>) -> Result<Self, String> {
        if self.tools.tool_defs().iter().any(|d| d.name == SEND) {
            return Err(format!(
                "with_messaging : l'outillage déclare déjà un outil « {SEND} », que la messagerie masquerait"
            ));
        }
        self.directory = Some(directory);
        self.owner = crate::directory::new_owner();
        let def = Self::send_tool();
        if !self.opts.tools.iter().any(|d| d.name == def.name) {
            self.opts.tools.push(def.clone());
        }
        self.record_explicit_tool(def);
        Ok(self)
    }

    fn record_explicit_tool(&mut self, def: ToolDef) {
        if let Some(i) = self.explicit_tools.iter().position(|d| d.name == def.name) {
            self.explicit_tools[i] = def;
        } else {
            self.explicit_tools.push(def);
        }
    }

    fn send_tool() -> crate::tools::ToolDef {
        crate::tools::ToolDef {
            name: SEND.to_string(),
            description: "Écrire à un autre participant de la session : par son nom (ou son run), ou à \
                          tous les participants d'un fil nommé. Le message arrive dans sa boîte ; s'il \
                          répond, sa réponse arrivera dans la vôtre, comme un message."
                .to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "to": { "type": "string", "description": "Le destinataire : un nom de participant, ou un run. Vide avec 'conversation' : tous les participants du fil." },
                    "content": { "type": "string", "description": "Le message." },
                    "conversation": { "type": "string", "description": "Le fil, s'il est nommé. Facultatif." }
                },
                "required": ["content"],
            }),
        }
    }

    /// Traite `send` : résout les destinataires, écrit dans leurs boîtes, et
    /// rend le résultat d'outil. Un refus est une erreur lisible — le modèle
    /// corrige au tour suivant.
    fn handle_send(&self, call: &ToolCall, run_id: &str) -> Turn {
        let reply = |content: String| Turn::tool_result(call.id.clone(), call.name.clone(), content);
        let error = |kind: &str, detail: &str| {
            reply(serde_json::json!({"error": kind, "detail": detail}).to_string())
        };
        let (Some(directory), Some(bus)) = (&self.directory, &self.events) else {
            return error("unavailable", "pas d'annuaire ou pas de bus : personne à qui écrire");
        };
        // On n'écrit que sous son propre nom : s'il est tenu par un autre
        // agent, l'inscription a été refusée au début du run.
        if directory.resolve(&self.name).is_none_or(|r| r.run != run_id) {
            return error(
                "unavailable",
                &format!("le nom « {} » est tenu par un autre agent : cet agent ne peut pas écrire sous ce nom", self.name),
            );
        }
        let args: serde_json::Value = match serde_json::from_str(&call.arguments) {
            Ok(v) => v,
            Err(e) => return error("bad_argument", &format!("les arguments de send ne se lisent pas en JSON : {e}")),
        };
        let field = |k: &str| args.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let (to, content, conversation) = (field("to"), field("content"), field("conversation"));
        if content.trim().is_empty() {
            return error("bad_argument", "send exige un 'content' non vide");
        }
        let recipients = match directory.recipients(&self.name, &to, &conversation) {
            Ok(r) => r,
            Err(detail) => return error("unknown_recipient", &detail),
        };
        for r in &recipients {
            bus.send_in(run_id, &self.name, &r.run, &content, conversation.trim());
        }
        let names: Vec<&str> = recipients.iter().map(|r| r.name.as_str()).collect();
        reply(serde_json::json!({"envoyé": names, "fil": conversation.trim()}).to_string())
    }

    /// Les deux outils de dialogue, **annoncés au modèle**.
    ///
    /// La boucle les traite depuis le 26 au soir ; personne ne les déclarait,
    /// donc aucun modèle ne pouvait les appeler — les tests scriptaient
    /// l'appel, ce qui masquait exactement ça. Quatrième mécanisme construit
    /// et non branché de la journée, et le seul qu'une **expérience** pouvait
    /// révéler plutôt qu'une relecture.
    ///
    /// Annoncés seulement quand les postures sont partagées : c'est le signal
    /// explicite qu'on est à plusieurs, et un agent seul n'a personne envers
    /// qui se taire.
    fn dialogue_tools() -> Vec<crate::tools::ToolDef> {
        let avec = serde_json::json!({
            "type": "object",
            "properties": {
                "avec": { "type": "string", "description": "L'interlocuteur. Vide : le fil entier." },
                "genre": {
                    "type": "string",
                    "enum": ["finished", "waiting_for_run", "waiting_for_peer", "waiting_for_instruction", "blocked"],
                    "description": "Pourquoi vous vous taisez."
                },
                "raison": { "type": "string", "description": "En une phrase, ce que l'autre a besoin de savoir." }
            },
            "required": ["genre", "raison"],
        });
        vec![
            crate::tools::ToolDef {
                name: PAUSE_DIALOGUE.to_string(),
                description: "Se taire. À appeler quand vous n'avez rien à ajouter, que vous attendez \
                              un résultat, ou qu'une consigne vous manque — plutôt que de meubler. \
                              L'interlocuteur est prévenu, et n'a pas à répondre."
                    .to_string(),
                parameters: avec.clone(),
            },
            crate::tools::ToolDef {
                name: CONFIRM_PAUSE.to_string(),
                description: "Accuser réception d'une pause et s'arrêter là. Ce n'est pas une réplique : \
                              rien n'appelle de réponse, et c'est ce qui empêche une boucle de politesses."
                    .to_string(),
                parameters: avec,
            },
        ]
    }

    /// **Le rôle : ce que cet agent regarde.**
    ///
    /// Un rôle écrit en prose ne contraint rien — « tu es un reviewer sécu »
    /// n'empêche personne d'effacer une entité. Un rôle est une **enveloppe de
    /// capacités**, et son premier volet est le domaine
    /// ([doc 09 §2](../docs/27-aout-2026-13h01/09-le-terminal-a-plusieurs.md)).
    ///
    /// Il est publié sur le run, pas sur l'identité : un même agent peut
    /// travailler ailleurs demain, et son rôle se **lit dans ce qu'il a fait**.
    pub fn with_domain(mut self, domain: impl Into<String>) -> Self {
        self.domain = domain.into();
        self
    }

    /// Partager le compteur de la session.
    ///
    /// Sans lui, rien n'est perdu — l'événement `Consumed` part sur le bus de
    /// toute façon — mais il faut rejouer la trace pour totaliser. Avec, la
    /// question « ça a coûté quoi » se répond tout de suite.
    pub fn with_meter(mut self, meter: Arc<crate::meter::Meter>) -> Self {
        self.meter = Some(meter);
        self
    }

    /// Le slug de ressource et le fournisseur, pour le compteur.
    ///
    /// Le slug est **paramétrable** et pas dérivé une fois pour toutes : le
    /// nom d'un modèle n'est pas le nom du produit qu'on vend, et c'est ce
    /// slug qu'une table de prix résoudra le jour où quelqu'un facture
    /// ([doc 08](../docs/27-aout-2026-13h01/08-le-compteur.md) §3).
    pub fn with_resource(mut self, resource: impl Into<String>, provider: impl Into<String>) -> Self {
        self.resource = Some(resource.into());
        self.provider = provider.into();
        self
    }

    /// Partager la session : la politique d'absorption et la table de renvois.
    ///
    /// **L'outillage doit être enveloppé par [`crate::session::SessionTools`]**
    /// si on veut que `recall` existe — la boucle n'ajoute pas d'outil dans le
    /// dos de l'appelant. Sans lui, absorber reste correct mais devient une
    /// perte : le modèle voit un renvoi qu'il ne peut pas suivre.
    pub fn with_session(mut self, session: Arc<crate::session::Session>) -> Self {
        self.session = Some(session);
        self
    }

    /// Replace generation settings and explicitly supply additional declarations.
    /// Catalog-owned names remain dynamic even when copied through gen_options().
    /// Registered dialogue/messaging features survive settings replacement; the
    /// toolbox's guards remain the execution authority, not these declarations.
    pub fn with_gen_options(mut self, opts: GenOptions) -> Self {
        let known_explicit = self.explicit_tools.iter().map(|d| d.name.clone()).collect::<std::collections::HashSet<_>>();
        let supplied = {
            let fresh = self.tools.tool_defs();
            let mut owned = self.catalog_tool_names.lock().unwrap_or_else(|p| p.into_inner());
            owned.extend(fresh.iter().map(|d| d.name.clone()));
            opts.tools.iter().filter(|d| !owned.contains(&d.name) || known_explicit.contains(&d.name)).cloned().collect()
        };
        self.explicit_tools = supplied;
        if self.postures.is_some() {
            for def in Self::dialogue_tools() { self.record_explicit_tool(def); }
        }
        if self.directory.is_some() { self.record_explicit_tool(Self::send_tool()); }
        self.opts = opts;
        self
    }

    /// Publie chaque appel au modèle et chaque appel d'outil (arguments
    /// exacts, résultat, durée, réessais) sur le bus. Fire and forget : si
    /// personne n'écoute, rien ne se passe ; si le tampon déborde, le plus
    /// ancien est écarté — la boucle ne ralentit jamais pour son observateur.
    pub fn with_events(mut self, bus: crate::events::EventBus) -> Self {
        self.events = Some(bus);
        self
    }

    /// **The teammate's step this agent's run is the turn of**, said in its `RunStarted`.
    pub fn with_step(mut self, step: Option<crate::events::StepRef>) -> Self {
        self.step = step;
        self
    }

    /// Le nom de l'agent dans ses événements (défaut : `agent`).
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// **Qui l'arrête** : la case que remplit celui qui arrête le run (le
    /// registre des runs en vol). Remplie à la fin, `RunFinished` dit
    /// `requested` et qui, comme pour un run de graphe.
    pub fn with_stopped_by(mut self, stopped_by: Arc<std::sync::Mutex<Option<String>>>) -> Self {
        self.stopped_by = Some(stopped_by);
        self
    }

    /// L'identifiant du run — son adresse sur le bus (`run.<id>`,
    /// `run.<id>.inbox`). Généré (`agent-…`) si absent.
    /// **The conversation's tokens before this run** (23 Nov 2026): each model call says them, its own added.
    pub fn with_conversation_tokens(mut self, tokens: crate::events::ConversationTokens) -> Self {
        self.conversation_tokens = tokens;
        self
    }

    pub fn with_run_id(mut self, run_id: impl Into<String>) -> Self {
        self.run_id = Some(run_id.into());
        self
    }

    /// Lit sa boîte **entre deux tours** : avant chaque appel au modèle, les
    /// messages arrivés (`Event::Message` sur `run.<id>.inbox`) deviennent
    /// des tours `user` — `[message de <from>] <content>` — dans l'ordre
    /// d'arrivée, l'historique intact. Un message arrivé pendant un appel
    /// d'outil est vu à l'itération suivante : la latence est un tour, la
    /// granularité à laquelle l'agent raisonne. Demande `with_events`.
    pub fn with_inbox(mut self) -> Self {
        self.inbox = true;
        self
    }

    /// **Les outils qui terminent** : un appel réussi à l'un d'eux arrête la
    /// boucle à la fin du tour, comme une pause, avec
    /// [`StopReason::Terminal`]. Les autres appels du même tour ont leur
    /// résultat : l'historique reste rejouable.
    pub fn with_terminal_tools(mut self, names: Vec<String>) -> Self {
        self.terminal_tools = names;
        self
    }

    /// Les messages en attente dans la boîte, en tours `user`. Rend combien.
    /// Traite `pause_dialogue` / `confirm_pause`.
    ///
    /// Rend le résultat d'outil à coller dans l'historique, et la raison
    /// d'arrêt s'il faut s'arrêter. `confirm_pause` **n'arrête pas** : il
    /// répond à une pause reçue, il n'en déclare pas une.
    ///
    /// Le pair est prévenu par un message, pas par une réplique — c'est ce
    /// qui tue la boucle de politesses : une pause n'appelle pas de réponse
    /// (doc 12 §2.2).
    fn handle_pause(&self, call: &ToolCall, run_id: &str) -> (Turn, Option<StopReason>) {
        let args: serde_json::Value = serde_json::from_str(&call.arguments).unwrap_or_default();
        let field = |k: &str| args.get(k).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        let (with, reason) = (field("avec"), field("raison"));
        let confirming = call.name == CONFIRM_PAUSE;

        // Une raison est **obligatoire** : sans elle, la pause devient la
        // porte de sortie quand le modèle ne sait pas quoi faire, et on aura
        // des agents qui s'endorment au lieu de travailler (doc 11 §1).
        if reason.is_empty() {
            return (
                Turn::tool_result(
                    call.id.clone(),
                    call.name.clone(),
                    format!("{{\"error\":\"bad_argument\",\"detail\":\"{} exige une 'raison' : une pause sans raison n'est pas une décision\"}}", call.name),
                ),
                None,
            );
        }
        let kind = match PauseKind::parse(&field("genre"), Some(&field("attend"))) {
            Ok(k) => k,
            Err(detail) if confirming => {
                // Confirmer n'exige pas de genre : on rend celui de l'autre.
                let _ = detail;
                PauseKind::Finished
            }
            Err(detail) => {
                return (
                    Turn::tool_result(
                        call.id.clone(),
                        call.name.clone(),
                        format!("{{\"error\":\"bad_choice\",\"detail\":\"{detail}\"}}"),
                    ),
                    None,
                );
            }
        };

        if let Some(bus) = &self.events {
            let verbe = if confirming { "a confirmé la pause" } else { "a mis la communication en pause" };
            let suite = if confirming {
                String::new()
            } else {
                format!(
                    " Si tu penses devoir la clore de ton côté aussi, appelle \
                     {CONFIRM_PAUSE}(avec: \"{}\", raison: …).",
                    self.name
                )
            };
            if !with.is_empty() {
                bus.send_message(
                    run_id,
                    &self.name,
                    &with,
                    &format!("{} {verbe} — raison : {reason}.{suite}", self.name),
                );
            }
            bus.emit(crate::events::CatalogEvent::Message {
                run: run_id.to_string(),
                from: self.name.clone(),
                to: with.clone(),
                content: format!(
                    "[{}] genre={} raison={reason}",
                    if confirming { "pause confirmée" } else { "pause" },
                    serde_json::to_string(&kind).unwrap_or_default()
                ),
                conversation: String::new(),
            });
        }

        // La posture s'inscrit dans la session : c'est l'objet **commun** qui
        // rend l'attente circulaire détectable. Sans lui, une pause s'arrête
        // à ce run et personne ne peut voir qui attend qui.
        if let Some(postures) = &self.postures {
            postures.record(
                &self.name,
                crate::postures::Posture { with: with.clone(), kind: kind.clone(), reason: reason.clone() },
            );
            // Et si ça ferme une boucle, on le **dit** : un blocage annoncé
            // est un problème, un blocage silencieux est une panne.
            for cycle in postures.deadlocks() {
                if cycle.iter().any(|n| n == &self.name) {
                    let phrase = format!("blocage : {} s'attendent mutuellement", cycle.join(" → "));
                    eprintln!("[rag3weaver] {phrase}");
                    if let Some(bus) = &self.events {
                        bus.emit(crate::events::CatalogEvent::Error {
                            context: "postures".to_string(),
                            message: phrase,
                        });
                    }
                }
            }
        }

        let acquitte = format!(
            "{{\"statut\":\"{}\",\"avec\":\"{with}\",\"genre\":{},\"raison\":\"{reason}\"}}",
            if confirming { "pause confirmée" } else { "en pause" },
            serde_json::to_string(&kind).unwrap_or_default()
        );
        let turn = Turn::tool_result(call.id.clone(), call.name.clone(), acquitte);
        let stop = (!confirming).then(|| StopReason::Paused { with, kind, reason });
        (turn, stop)
    }

    /// Lance un appel d'outil **sous un run enfant**, dans un fil de portée,
    /// et poste son résultat dans la boîte de l'agent.
    ///
    /// Le fil est *scoped* : il emprunte l'outillage sans exiger `'static`,
    /// et il est joint quand le run de l'agent se termine. Un outil
    /// asynchrone travaille donc **pendant** que la boucle parle, et aucun
    /// résultat ne peut survivre à l'agent qui l'a demandé.
    ///
    /// Le résultat arrive comme un message ordinaire, préfixé de sa poignée :
    /// c'est ce qui permet au modèle de le rattacher à sa demande, trois
    /// tours plus tard s'il le faut.
    fn spawn_async_tool<'s>(
        &'s self,
        call: &ToolCall,
        run_id: &str,
        handle: &str,
        scope: &'s std::thread::Scope<'s, '_>,
        portee: Arc<RunScope>,
    ) {
        let Some(bus) = self.events.clone() else { return };
        let call = call.clone();
        let inbox = run_id.to_string();
        let child = crate::events::new_run_id(&call.name);
        let handle = handle.to_string();
        let tools = self.tools;
        let agent = self.name.clone();
        let annuaire = self.directory.clone();
        scope.spawn(move || {
            let started = std::time::Instant::now();
            let invocation = ToolInvocation {
                handle: handle.clone(),
                bus: Some(bus.clone()),
                inbox: inbox.clone(),
                scope: portee,
                directory: annuaire,
            };
            let result = tools.call_with(&call, &child, &invocation);
            // `send_message` publie **sur la boîte du destinataire** en plus
            // du sujet des messages ; `emit` seul irait dans `messages` et
            // l'agent ne le verrait jamais.
            bus.send_message(
                &child,
                &format!("{ASYNC_RESULT_FROM}{handle}"),
                &inbox,
                &format!(
                    "{handle} ({}) a rendu après {} ms :\n{}",
                    call.name,
                    started.elapsed().as_millis(),
                    result.content
                ),
            );
            let _ = &agent;
        });
    }

    fn read_inbox(&self, run_id: &str, turns: &mut Vec<Turn>) -> usize {
        let Some(bus) = &self.events else { return 0 };
        if !self.inbox {
            return 0;
        }
        let cursor = bus.cursor(&crate::events::inbox_topic(run_id), AGENT_INBOX_CURSOR);
        let mut rx = match cursor.lock() {
            Ok(rx) => rx,
            Err(_) => return 0,
        };
        let mut n = 0;
        loop {
            match rx.try_recv() {
                Ok(crate::events::Event::Message { from, content, conversation, .. }) => {
                    // **Le résultat d'un outil en fond** arrive par la boîte,
                    // signé de sa poignée : c'est un résultat d'outil, il passe
                    // par `tool_result_in`, pas par `peer_in`.
                    if let Some(handle) = from.strip_prefix(ASYNC_RESULT_FROM) {
                        let name = handle
                            .trim_start_matches('#')
                            .rsplit_once('-')
                            .map_or(handle, |(name, _)| name);
                        let content = match self.pass(AgentPort::ToolResultIn, run_id, || {
                            serde_json::json!({"id": handle, "name": name, "content": content, "async": true})
                        }) {
                            Passage::Free => content,
                            Passage::Held => held_content(AgentPort::ToolResultIn),
                            Passage::Passed(v) => text_field(&v, "content", &content),
                        };
                        turns.push(Turn::user(format!("[message de {from}] {content}")));
                        n += 1;
                        continue;
                    }
                    let (from, content) = match self.pass(AgentPort::PeerIn, run_id, || {
                        serde_json::json!({"from": from, "content": content, "conversation": conversation})
                    }) {
                        Passage::Free => (from, content),
                        Passage::Held => continue,
                        Passage::Passed(v) => {
                            (text_field(&v, "from", &from), text_field(&v, "content", &content))
                        }
                    };
                    // Le tour dit le fil, quand il est nommé : c'est ce qui
                    // permet de répondre dans le même.
                    turns.push(Turn::user(if conversation.is_empty() {
                        format!("[message de {from}] {content}")
                    } else {
                        format!("[message de {from}, fil {conversation}] {content}")
                    }));
                    n += 1;
                }
                Ok(_) => {}
                // **La boîte a débordé** : le bus a écrasé les plus anciens.
                // Ce sont des messages entiers ; leur perte se dit à l'agent
                // et sur le bus, jamais en silence.
                Err(async_broadcast::TryRecvError::Overflowed(perdus)) => {
                    let ligne = format!(
                        "[{perdus} message(s) perdu(s) dans la boîte : débordement — redemandez-les si vous les attendiez]"
                    );
                    self.emit(crate::events::CatalogEvent::Warning { context: format!("agent:{}", self.name), message: ligne.clone() });
                    turns.push(Turn::user(ligne));
                    n += 1;
                }
                Err(_) => break,
            }
        }
        n
    }

    fn emit(&self, event: crate::events::CatalogEvent) {
        if let Some(bus) = &self.events {
            bus.emit(event);
        }
    }

    pub fn with_limits(mut self, limits: AgentLimits) -> Self {
        self.limits = limits;
        self
    }

    pub fn with_max_iterations(mut self, n: usize) -> Self {
        self.limits.max_iterations = n;
        self
    }

    pub fn with_token_budget(mut self, n: usize) -> Self {
        self.limits.token_budget = Some(n);
        self
    }

    pub fn gen_options(&self) -> &GenOptions {
        &self.opts
    }
    pub fn limits(&self) -> &AgentLimits {
        &self.limits
    }

    /// Fait tourner la boucle sur `turns`, qui est mis à jour en place.
    ///
    /// **L'historique rendu est toujours bien formé** : quel que soit le
    /// chemin de sortie — y compris une erreur du modèle — chaque appel
    /// annoncé a son résultat. C'est la condition pour que la conversation
    /// reparte sans 400.
    ///
    /// `Err` est réservé aux échecs **du modèle** (transport, fenêtre de
    /// contexte) : le modèle ne peut pas s'en rattraper, et les faire passer
    /// pour un tour d'assistant mentirait. Les échecs **d'outils**, eux, ne
    /// remontent jamais : ils entrent dans la conversation.
    pub fn run(
        &self,
        turns: &mut Vec<Turn>,
        sink: &mut dyn TokenSink,
    ) -> Result<AgentRun, LlmError> {
        let run_id = self
            .run_id
            .clone()
            .unwrap_or_else(|| crate::events::new_run_id("agent"));
        let run_started = std::time::Instant::now();
        if self.inbox {
            if let Some(bus) = &self.events {
                // Ouvert avant tout le reste : ce qui arrive pendant le run
                // est vu, même pendant un appel d'outil.
                bus.cursor(&crate::events::inbox_topic(&run_id), AGENT_INBOX_CURSOR);
            }
        }
        // Inscrit à l'annuaire sous ce run : on peut lui écrire par son nom.
        if let Some(directory) = &self.directory {
            let claimed = match &self.events {
                Some(bus) => directory.claim_and_open(bus, &self.name, &run_id, self.owner),
                None => directory.claim(&self.name, &run_id, self.owner),
            };
            // Refusé : dit, et `send` le redira au modèle.
            if let Err(message) = claimed {
                self.emit(crate::events::CatalogEvent::Warning { context: format!("agent:{}", self.name), message });
            }
        }
        self.emit(crate::events::CatalogEvent::RunStarted {
            run: run_id.clone(),
            parent: None,
            kind: "agent".to_string(),
            name: self.name.clone(),
            domain: self.domain.clone(),
            scope: self.events.as_ref().map(|b| b.scope().clone()),
            target: None,
            role: None,
            step: self.step.clone(),
        });
        let outcome = self.run_inner(turns, sink, &run_id);
        // Le tour fini rend son nom : une fin adressée à ce nom attend le
        // prochain tour au lieu de tomber dans la boîte d'un run fini.
        if let Some(directory) = &self.directory {
            directory.release(&self.name, &run_id);
        }
        let cancelled_by = self.stopped_by.as_ref().and_then(|s| s.lock().unwrap_or_else(|p| p.into_inner()).clone());
        self.emit(crate::events::CatalogEvent::RunFinished {
            run: run_id,
            kind: "agent".to_string(),
            ms: run_started.elapsed().as_millis() as u64,
            ok: outcome.is_ok(),
            cause: cancelled_by.as_ref().map(|_| crate::dataflow::background::cause::REQUESTED.to_string()),
            cancelled_by,
        });
        outcome
    }

    /// **Ce que cet appel a consommé**, sur le bus et dans le compteur.
    ///
    /// La part en cache est **retirée** de l'entrée plein tarif : le
    /// fournisseur rapporte `prompt_tokens` cache compris, et laisser les deux
    /// se recouvrir compterait deux fois ce qui n'a été payé qu'une, au plein
    /// tarif en plus.
    fn meter_call(&self, run_id: &str, iteration: usize, model: &str, usage: &Usage) {
        // Le slug porte le nom du modèle sans son éditeur : Vertex nomme
        // `google/gemini-3.8-flash`, le compteur range `llm.gemini-3.8-flash`
        // (le fournisseur est dans `provider`). Chaque modèle garde son slug.
        let nom = model.rsplit('/').next().unwrap_or(model);
        let resource = self.resource.clone().unwrap_or_else(|| format!("llm.{nom}"));
        let plein = usage.prompt_tokens.saturating_sub(usage.cached_prompt_tokens);
        let c = crate::meter::Consumption::new(resource, self.provider.clone())
            .by(run_id, self.name.clone())
            .with(crate::meter::Unit::InputTokens, plein as u64)
            .with(crate::meter::Unit::CachedInputTokens, usage.cached_prompt_tokens as u64)
            // Le raisonnement est compris dans `completion_tokens` : compté à
            // part, et retiré de la sortie pour ne pas compter deux fois.
            .with(crate::meter::Unit::OutputTokens, usage.completion_tokens.saturating_sub(usage.reasoning_tokens) as u64)
            .with(crate::meter::Unit::ReasoningTokens, usage.reasoning_tokens as u64);
        if c.is_empty() {
            return;
        }
        self.emit(crate::events::CatalogEvent::Consumed {
            run: run_id.to_string(),
            agent: self.name.clone(),
            iteration,
            resource: c.resource.clone(),
            provider: c.provider.clone(),
            units: c.units.clone(),
        });
        if let Some(m) = &self.meter {
            m.record(c);
        }
    }

    /// Réduit dans l'historique ce qui n'a plus à y être en entier.
    ///
    /// Sans session, **rien** : c'est la boucle d'hier, à la lettre.
    fn absorb_history(&self, turns: &mut [Turn]) {
        let Some(session) = &self.session else { return };
        session.advance();
        let c = session.absorb(turns);
        if !c.is_noop() {
            // Une politique qui jette la moitié d'un historique sans le dire
            // se débogue à l'aveugle (doc 13 §8).
            self.emit(crate::events::CatalogEvent::TurnCompacted {
                run: self.run_id.clone().unwrap_or_else(|| self.name.clone()),
                rewritten: c.rewritten,
                kept: c.kept,
                dropped: c.dropped,
            });
        }
    }

    /// **Ce qui attend doit se voir** (doc 12 §9) : un bloc d'état, dérivé des
    /// postures au moment d'assembler, jamais un message qu'on archive.
    ///
    /// Trois choix, chacun payé :
    ///
    /// - **dérivé, donc jamais périmé** : la pause tombe, la ligne s'en va, et
    ///   personne n'a à penser à nettoyer ;
    /// - **vide quand il n'y a rien** : un bloc toujours présent apprend au
    ///   modèle à ne plus le lire ;
    /// - **en dernier**, pas en tête : il change à chaque tour, et le mettre au
    ///   début invaliderait le préfixe que le fournisseur met en cache — on
    ///   paierait la visibilité au prix de tout l'historique.
    fn refresh_waiting_block(&self, turns: &mut Vec<Turn>) {
        let Some(postures) = &self.postures else { return };
        turns.retain(|t| !(t.role == "system" && t.content.starts_with(WAITING_BLOCK)));
        let block = postures.describe_for(&self.name);
        if !block.is_empty() {
            turns.push(Turn::system(format!("{WAITING_BLOCK}\n{block}")));
        }
    }

    fn run_inner(
        &self,
        turns: &mut Vec<Turn>,
        sink: &mut dyn TokenSink,
        run_id: &str,
    ) -> Result<AgentRun, LlmError> {
        let mut run = AgentRun {
            task_accepted: self.completion.map(|_|false),
            run: run_id.to_string(),
            text: String::new(),
            iterations: 0,
            tool_calls: 0,
            tool_errors: 0,
            closed_orphans: 0,
            messages: 0,
            usage: Usage::default(),
            last_call: None,
            stop: StopReason::MaxIterations,
            empty_reply: None,
            conversation_tokens: self.conversation_tokens,
        };
        // La dernière erreur observée, `(outil, contenu)`. Remise à zéro par
        // le moindre succès : un résultat utile entre deux échecs, c'est un
        // progrès, pas une boucle.
        let mut last_error: Option<(String, String)> = None;
        let mut last_finish = Finish::eos();
        // Une pause termine le run **sans texte** : c'est tout l'objet.
        let mut paused = false;
        // **`user_in`** : le dernier tour `user` de l'appelant, une fois, avant
        // tout appel au modèle. Retenu, le run s'arrête là.
        let mut held_at_start = None;
        if let Some(i) = turns.iter().rposition(|t| t.role == "user") {
            let content = turns[i].content.clone();
            match self.pass(AgentPort::UserIn, run_id, || serde_json::json!({"content": content})) {
                Passage::Free => {}
                Passage::Held => held_at_start = Some(AgentPort::UserIn),
                Passage::Passed(v) => {
                    turns[i].content = text_field(&v, "content", &turns[i].content);
                }
            }
        }

        // Un fil de portée pour toute la boucle : les outils asynchrones y
        // travaillent pendant qu'on parle, et il est joint quand le run se
        // termine. Aucun résultat ne peut donc survivre à l'agent qui l'a
        // demandé — c'est le même choix qu'au runtime dataflow.
        // **Le contrat de complétion ne s'impose qu'à un travail commencé.** La
        // consigne était ajoutée avant chaque demande, et rappelée après chaque
        // réponse finale sans limite : « bonjour » devenait une commande de deck,
        // une question de précision tournait jusqu'au plafond (27 septembre
        // 2026). Désormais : aucune consigne d'entrée — le prompt système dit
        // quand soumettre. Au plus **un** rappel si l'agent n'a appelé aucun
        // outil (une salutation passe, un « c'est fait » inventé est relancé
        // une fois), **deux** après un travail commencé sans soumission acceptée.
        let mut completion_nudges = 0usize;
        let mut cut_relaunches = 0usize;
        // **La portée du run** : les commandes en fond y enregistrent leur
        // mort ; elle est vidée à la sortie du scope — toutes voies
        // confondues, par la garde — AVANT que les fils de portée soient
        // joints : le run ne les attend plus.
        let portee_du_run = Arc::new(RunScope::default());
        struct Vidange(Arc<RunScope>);
        impl Drop for Vidange {
            fn drop(&mut self) {
                self.0.vider();
            }
        }
        let interrupted: Result<(), LlmError> = std::thread::scope(|scope| {
        let _vidange = Vidange(portee_du_run.clone());
        loop {
            if let Some(port) = held_at_start.take() {
                run.stop = StopReason::Held { port };
                break;
            }
            if run.iterations >= self.limits.max_iterations {
                run.stop = StopReason::MaxIterations;
                break;
            }
            if self
                .limits
                .token_budget
                .is_some_and(|b| run.total_tokens() >= b)
            {
                run.stop = StopReason::TokenBudget;
                break;
            }

            // Dernier appel autorisé : le dire, et retirer les outils.
            let last_call = run.iterations + 1 >= self.limits.max_iterations;
            let mut opts = self.opts.clone();
            // **Les fiches se relisent à chaque tour.**
            //
            // `Agent::new` les calcule une fois, et les listes closes qu'elles
            // portent — les cibles de `search`, les relations — sont celles du
            // catalogue **de ce moment-là**. Un agent qui pose une entité avec
            // `place` ne pouvait donc plus la chercher : son `enum` de cibles
            // ne la contenait pas, et comme cette même liste sert à contraindre
            // le décodage, il ne pouvait pas même prononcer le nom.
            //
            // Trouvé le 30 août 2026 par le modèle lui-même, à qui on
            // demandait son avis sur la boîte à outils : *« si j'instancie un
            // template "Product", je ne peux pas chercher dedans car il ne fait
            // pas partie de l'enum. C'est bloquant. »* Il avait raison, et le
            // défaut était juste sous les deux outils qu'on venait d'ajouter.
            //
            // Explicit additions have provenance of their own; a missing old
            // catalog entry is a revocation, never evidence of a manual addition.
            {
                let mut fresh = self.tools.tool_defs();
                self.catalog_tool_names.lock().unwrap_or_else(|p| p.into_inner())
                    .extend(fresh.iter().map(|d| d.name.clone()));
                for def in &self.explicit_tools {
                    // Preserve the existing priority of the current catalog on collisions.
                    if !fresh.iter().any(|d| d.name == def.name) { fresh.push(def.clone()); }
                }
                opts.tools = fresh;
            }
            if last_call && run.iterations > 0 && self.completion.is_none_or(|c| c.accepted()) {
                if let Some(nudge) = &self.limits.final_nudge {
                    if !turns.last().is_some_and(|t| t.role == "user" && t.content == *nudge) {
                        turns.push(Turn::user(nudge.clone()));
                    }
                    opts.tool_choice = crate::llm::ToolChoice::None;
                }
            }
            // La boîte, à la frontière du tour : jamais au milieu d'un appel.
            run.messages += self.read_inbox(run_id, turns);
            // **Assembler l'invite** — les deux seules choses qui la
            // réécrivent, et elles le font ici, à un seul endroit.
            self.absorb_history(turns);
            self.refresh_waiting_block(turns);
            let mut tee = TeeSink { inner: sink, text: String::new(), retries: Vec::new(), reasoning: String::new(), first_ms: None, last_ms: None };
            let mut generated = self.llm.generate(turns, &opts, &mut tee);
            let mut text = std::mem::take(&mut tee.text);
            // **What the provider returned, as it came** (23 Nov 2026), before any cleaning of the text.
            let brut_texte = text.clone();
            let brut_reflexion = std::mem::take(&mut tee.reasoning);
            let (premier_ms, dernier_ms) = (tee.first_ms, tee.last_ms);
            let mut retry_log = std::mem::take(&mut tee.retries);

            // **Une fenêtre refusée n'est pas une fin de course.** Si une
            // session tient les contenus entiers, on serre d'un cran — tout
            // résultat d'outil devient son renvoi d'une ligne — et on
            // redemande. Rien n'est perdu : le magasin garde l'intégralité, et
            // `recall` la rend si le modèle la redemande. Sans ce rattrapage,
            // un agent sur un petit modèle s'arrêtait au troisième tour avec
            // une erreur qu'il avait pourtant de quoi éviter (28 août 2026,
            // Qwen2.5-0,5B : 2 225 jetons pour une fenêtre de 2 048).
            //
            // Une seule fois par tour : si le serrage maximal ne suffit pas,
            // c'est l'invite elle-même qui est trop grande, et le redire cent
            // fois ne la rétrécira pas.
            if let (Err(LlmError::ContextOverflow { max, got }), Some(session)) =
                (&generated, &self.session)
            {
                let (max, got) = (*max, *got);
                let c = session.absorb_under(
                    Some(crate::session::Absorb::Stale { max_chars: 0, after_turns: 0 }),
                    turns,
                );
                if !c.is_noop() {
                    self.emit(crate::events::CatalogEvent::Warning {
                        context: format!("agent:{}", self.name),
                        message: format!(
                            "fenêtre dépassée ({got} > {max}) : {} résultat(s) réduit(s) à leur renvoi, nouvel essai",
                            c.rewritten
                        ),
                    });
                    self.emit(crate::events::CatalogEvent::TurnCompacted {
                        run: run_id.to_string(),
                        rewritten: c.rewritten,
                        kept: c.kept,
                        dropped: c.dropped,
                    });
                    let mut tee = TeeSink { inner: sink, text: String::new(), retries: Vec::new(), reasoning: String::new(), first_ms: None, last_ms: None };
                    generated = self.llm.generate(turns, &opts, &mut tee);
                    text = std::mem::take(&mut tee.text);
                    retry_log.append(&mut tee.retries);
                }
            }

            let (finish, usage) = match generated {
                Ok(ok) => ok,
                Err(e) => {
                    // Même en échec, on ne laisse pas un historique impropre.
                    run.closed_orphans += close_orphan_tool_calls(
                        turns,
                        &self.limits.interrupted_tool_result,
                    );
                    return Err(e);
                }
            };

            run.iterations += 1;

            // Un appel d'outil resté **dans le texte** : certains serveurs
            // locaux ne le convertissent pas en `tool_calls` (mesuré le
            // 26 août sur Qwen3-Coder par `llama-server` — une question sur
            // cinq perdue pour cette seule raison, doc 11). Sans ce
            // rattrapage, la boucle voit « aucun outil demandé » et conclut
            // le tour alors que le modèle avait bien décidé d'agir.
            let (mut text, mut finish) = (text, finish);
            if !finish.has_tool_calls() {
                let (cleaned, recovered, diagnostics) = crate::llm::recover_tool_calls(&text);
                for detail in diagnostics {
                    self.emit(crate::events::CatalogEvent::Warning {
                        context: format!("agent:{}", self.name),
                        message: detail,
                    });
                }
                if !recovered.is_empty() {
                    // Jamais silencieux : ce qui a été rattrapé se voit dans
                    // la trace **et** dans le compteur, pour qui n'écoute pas.
                    self.emit(crate::events::CatalogEvent::Warning {
                        context: format!("agent:{}", self.name),
                        message: format!(
                            "{} appel(s) d'outil récupéré(s) dans le texte — le serveur n'a pas converti la réponse du modèle",
                            recovered.len()
                        ),
                    });
                    run.usage.recovered_calls += recovered.len() as u32;
                    // Le texte gardé dans l'historique ne contient plus
                    // l'appel : le modèle le relirait comme du contenu.
                    text = cleaned;
                    finish = finish.with_tool_calls(recovered);
                }
            }

            run.text = text.clone();
            accumulate(&mut run.usage, &usage);
            run.last_call = Some(LastCall {
                prompt_tokens: usage.prompt_tokens,
                at_ms: crate::events::maintenant_ms(),
                parts: Some(PartsDeLAppel::mesurer(&turns[..], &opts.tools)),
            });
            last_finish = finish.clone();
            let model = self.llm.name().to_string();
            run.conversation_tokens = run.conversation_tokens.plus(&usage);
            // **An empty reply says why** (23 Nov 2026), once, in words the views show as they are; the run's caller
            // keeps it too (the teammate's host line).
            let empty_reason = (text.is_empty() && finish.tool_calls.is_empty()).then(|| match &finish.reason {
                FinishReason::MaxTokens if usage.reasoning_tokens > 0 => format!(
                    "la réflexion a rempli tout le budget de sortie : coupée à la limite de sortie ({} jetons de réflexion, max_tokens={})",
                    usage.reasoning_tokens, opts.max_tokens
                ),
                FinishReason::MaxTokens => format!("le budget de sortie est épuisé : coupée à la limite de sortie (MaxTokens, max_tokens={})", opts.max_tokens),
                r => match usage.provider_finish {
                    Some(p) => format!("le modèle a fini sans rien dire (fin du fournisseur « {p} »)"),
                    None => format!("le modèle a fini sans rien dire ({r:?})"),
                },
            });
            self.emit(crate::events::CatalogEvent::LlmCall {
                run: run_id.to_string(),
                agent: self.name.clone(),
                model: model.clone(),
                iteration: run.iterations,
                prompt_tokens: usage.prompt_tokens,
                cached_prompt_tokens: usage.cached_prompt_tokens,
                cache_reported: usage.cache_reported,
                completion_tokens: usage.completion_tokens,
                ms: usage.ms,
                retries: usage.retries,
                retry_log: retry_log.clone(),
                finish: format!("{:?}", finish.reason),
                tool_calls: finish.tool_calls.len(),
                provider_finish: usage.provider_finish.map(str::to_string),
                reasoning_tokens: usage.reasoning_tokens,
                max_tokens: opts.max_tokens,
                reasoning: opts.reasoning.map(|r| format!("{r:?}")),
                empty: empty_reason.as_ref().map(|r| serde_json::json!({ "reason": r, "relaunch": self.limits.cut_relaunch.is_some() })),
                context_window: Some(self.llm.context_len()).filter(|&n| n > 0),
                conversation_tokens: run.conversation_tokens,
                // No reduction of the context exists yet: the fallow's lot moves this base.
                since_reduction: run.conversation_tokens,
                folded_windows: 0,
                raw: {
                    let (texte, t_coupe) = borne(&brut_texte, 16_384);
                    let (reflexion, r_coupe) = borne(&brut_reflexion, 16_384);
                    let appels: Vec<serde_json::Value> = finish
                        .tool_calls
                        .iter()
                        .map(|c| {
                            let (args, a_coupe) = borne(&c.arguments, 8_192);
                            serde_json::json!({ "id": c.id, "name": c.name, "arguments": args, "arguments_cut": a_coupe })
                        })
                        .collect();
                    serde_json::json!({
                        "text": texte, "text_cut": t_coupe, "reasoning": reflexion, "reasoning_cut": r_coupe,
                        "tool_calls": appels, "provider_finish": usage.provider_finish,
                        "first_chunk_ms": premier_ms, "last_chunk_ms": dernier_ms,
                    })
                },
            });
            run.empty_reply = empty_reason.map(|r| {
                format!(
                    "{r} ; réflexion demandée {:?}, fin du fournisseur « {} »",
                    opts.reasoning,
                    usage.provider_finish.unwrap_or("non dite")
                )
            });
            self.meter_call(run_id, run.iterations, &model, &usage);

            // **`model_out`** : ce que le modèle a dit, une fois l'appel compté
            // — le compteur et la trace disent ce qui a été payé, pas ce que
            // le port en a fait. Retenu : le run s'arrête, la sortie n'entre
            // pas dans l'historique.
            match self.pass(AgentPort::ModelOut, run_id, || {
                serde_json::json!({"text": text, "tool_calls": finish.tool_calls})
            }) {
                Passage::Free => {}
                Passage::Held => {
                    run.text.clear();
                    run.stop = StopReason::Held { port: AgentPort::ModelOut };
                    break;
                }
                Passage::Passed(v) => {
                    text = text_field(&v, "text", &text);
                    if let Some(calls) = v.get("tool_calls") {
                        // Chaque résultat répond à un identifiant : vide ou en
                        // double, deux résultats se confondraient.
                        let parsed = serde_json::from_value::<Vec<ToolCall>>(calls.clone())
                            .map_err(|e| e.to_string())
                            .and_then(|calls| {
                                let mut ids = std::collections::HashSet::new();
                                match calls.iter().find(|c| c.id.is_empty() || !ids.insert(c.id.as_str())) {
                                    Some(c) => Err(format!("identifiant vide ou en double : « {} »", c.id)),
                                    None => Ok(calls),
                                }
                            });
                        match parsed {
                            Ok(calls) => {
                                // La raison suit les appels : sans eux, la
                                // sortie est une réponse ; avec, une demande.
                                match (&finish.reason, calls.is_empty()) {
                                    (FinishReason::ToolCall, true) => finish.reason = FinishReason::Eos,
                                    (FinishReason::Eos, false) => finish.reason = FinishReason::ToolCall,
                                    _ => {}
                                }
                                finish.tool_calls = calls;
                            }
                            Err(e) => self.emit(crate::events::CatalogEvent::Warning {
                                context: format!("agent:{}", self.name),
                                message: format!("port model_out : appels refusés, ceux du modèle gardés ({e})"),
                            }),
                        }
                    }
                    run.text = text.clone();
                    last_finish = finish.clone();
                }
            }

            // Parler lève sa propre pause : on ne peut pas être en pause et
            // répondre en même temps (doc 12 §2.1). C'est ce qui permet à un
            // pair de réengager sans cérémonie.
            if let Some(postures) = &self.postures {
                if !text.is_empty() || finish.has_tool_calls() {
                    postures.speak(&self.name);
                }
            }

            // ── Pas d'outil demandé : c'est fini ────────────────────────
            if !finish.has_tool_calls() {
                // Un fragment abandonné reste dans l'historique : l'utilisateur
                // l'a vu, le cacher ferait mentir la conversation. Un tour vide
                // (annulation avant le premier jeton), non.
                //
                // **`answer_out`** : la réponse, pas un fragment interrompu.
                // Retenue, elle n'entre pas dans l'historique et le run
                // s'arrête là : un rappel de complétion relancerait le modèle
                // sur une réponse qu'il ne verrait plus.
                if !text.is_empty() && finish.reason != FinishReason::Cancelled {
                    match self.pass(AgentPort::AnswerOut, run_id, || serde_json::json!({"text": text})) {
                        Passage::Free => {}
                        Passage::Held => {
                            run.text.clear();
                            run.stop = StopReason::Held { port: AgentPort::AnswerOut };
                            break;
                        }
                        Passage::Passed(v) => {
                            text = text_field(&v, "text", &text);
                            run.text = text.clone();
                        }
                    }
                }
                if !text.is_empty() {
                    // The time its answer came (D3b, 30 Nov 2026): a thread orders by real times.
                    turns.push(Turn { at_ms: Some(crate::events::maintenant_ms()), ..Turn::assistant(text) });
                }
                // **A reply cut at max_tokens is relaunched** (page 19-11-2026/06 of rag3weaver-archi):
                // said in the trace (cut_reply: the cap, the reasoning, the completion), bounded.
                if finish.reason == FinishReason::MaxTokens {
                    if let Some((relance, max)) = &self.limits.cut_relaunch {
                        if cut_relaunches < *max {
                            cut_relaunches += 1;
                            turns.push(Turn::user(format!("{}. {relance}", crate::llm::cut_reply(self.opts.max_tokens, &usage))));
                            continue;
                        }
                    }
                }
                if finish.reason != FinishReason::Cancelled
                    && self.completion.is_some_and(|c| !c.accepted())
                    && completion_nudges < if run.tool_calls > 0 { 2 } else { 1 }
                {
                    completion_nudges += 1;
                    turns.push(Turn::user(self.completion.unwrap().instruction()));
                    continue;
                }
                run.stop = if finish.reason == FinishReason::Cancelled {
                    StopReason::Cancelled
                } else {
                    StopReason::Finished(finish.reason.clone())
                };
                break;
            }

            // ── Des outils : tous les appels d'abord ────────────────────
            // L'ordre est le contrat du protocole : un tour d'assistant qui
            // annonce N appels, puis N tours `tool`, sans rien entre eux.
            turns.push(Turn { at_ms: Some(crate::events::maintenant_ms()), ..Turn::assistant_with_calls(text, finish.tool_calls.clone()) });
            // Le tour qui annonce les appels : chacun y reçoit l'heure où il part.
            let announced = turns.len() - 1;

            // Interrompu **pendant** l'annonce : les appels existent, ils
            // n'ont pas tourné. On ne les exécute pas — l'utilisateur a dit
            // stop — et la fermeture d'orphelins en fin de fonction leur
            // fabriquera un résultat.
            if finish.reason == FinishReason::Cancelled {
                run.stop = StopReason::Cancelled;
                break;
            }

            // … puis tous les résultats. Un appel tronqué par `max_tokens`
            // porte des arguments en JSON invalide : on l'exécute quand même,
            // l'outillage en fait une erreur lisible, et le modèle reprend.
            let mut repeated: Option<(String, String)> = None;
            for (k, call) in finish.tool_calls.iter().enumerate() {
                // L'heure de l'appel, prise **à l'appel** (ticket « l'heure d'un
                // appel d'outil est celle de l'insertion du tour ») : écrite dans le
                // tour d'annonce, en mémoire, avant tout résultat.
                if let Some(c) = turns.get_mut(announced).and_then(|t| t.tool_calls.get_mut(k)) {
                    c.at_ms = Some(crate::events::maintenant_ms());
                }
                self.emit(crate::events::CatalogEvent::ToolCallStarted {
                    run: run_id.to_string(),
                    agent: self.name.clone(),
                    call_id: call.id.clone(),
                    tool: call.name.clone(),
                    arguments: call.arguments.clone(),
                });
                let started = std::time::Instant::now();

                // **`tool_call_out`** : l'appel annoncé reste dans l'historique
                // tel que le modèle l'a dit ; ce qui s'exécute est ce que le
                // port rend, sous le même identifiant. Retenu, il ne s'exécute
                // pas et son résultat le dit.
                let rewritten;
                let mut held_call = false;
                let call: &ToolCall = match self.pass(AgentPort::ToolCallOut, run_id, || {
                    serde_json::to_value(call).unwrap_or_default()
                }) {
                    Passage::Free => call,
                    Passage::Held => {
                        held_call = true;
                        call
                    }
                    Passage::Passed(v) => match serde_json::from_value::<ToolCall>(v) {
                        Ok(mut c) => {
                            c.id = call.id.clone();
                            // `ToolCallStarted` et l'historique disent l'appel
                            // du modèle : ce qui s'exécute vraiment doit se
                            // lire aussi, sinon la trace ment.
                            if c != *call {
                                self.emit(crate::events::CatalogEvent::Warning {
                                    context: format!("agent:{}", self.name),
                                    message: format!(
                                        "appel {} réécrit par le port tool_call_out : {} {}",
                                        call.id, c.name, c.arguments
                                    ),
                                });
                            }
                            rewritten = c;
                            &rewritten
                        }
                        Err(e) => {
                            self.emit(crate::events::CatalogEvent::Warning {
                                context: format!("agent:{}", self.name),
                                message: format!("port tool_call_out : appel illisible, gardé tel quel ({e})"),
                            });
                            call
                        }
                    },
                };

                // **Se taire est une décision de la boucle**, pas un appel de
                // graphe : on intercepte avant l'outillage. Un outil ne peut
                // pas arrêter la boucle qui l'appelle ; cette action, si.
                if !held_call && (call.name == PAUSE_DIALOGUE || call.name == CONFIRM_PAUSE) {
                    let (turn, pause) = self.handle_pause(call, run_id);
                    turns.push(turn);
                    run.tool_calls += 1;
                    if let Some(p) = pause {
                        run.stop = p;
                        paused = true;
                    }
                    continue;
                }

                // **Asynchrone** : on rend un accusé tout de suite et le vrai
                // résultat arrive plus tard dans la boîte (doc 10). Le
                // protocole impose une réponse à chaque appel dans le même
                // tour — « plus tard » ne peut donc pas vouloir dire « pas de
                // réponse », mais « une réponse qui dit que ça travaille ».
                let result = if held_call {
                    Turn::tool_result(call.id.clone(), call.name.clone(), held_content(AgentPort::ToolCallOut))
                } else if call.name == SEND && self.directory.is_some() {
                    // **Écrire est une décision de la boucle**, comme se taire :
                    // le destinataire est dans l'annuaire, pas dans l'outillage.
                    // Le résultat suit le chemin commun (trace, erreurs, ports).
                    self.handle_send(call, run_id)
                } else if self.tools.is_async(&call.name) && self.events.is_some() {
                    let handle = format!("#{}-{}", call.name, run.tool_calls + 1);
                    self.spawn_async_tool(call, run_id, &handle, scope, portee_du_run.clone());
                    Turn::tool_result(
                        call.id.clone(),
                        call.name.clone(),
                        format!(
                            "{{\"handle\": \"{handle}\", \"statut\": \"en cours\", \"outil\": \"{}\", \
                             \"suite\": \"le résultat arrivera comme message ; tu peux parler en attendant\"}}",
                            call.name
                        ),
                    )
                } else {
                    self.tools.call_with(
                        call,
                        run_id,
                        &ToolInvocation {
                            handle: format!("#{}-{}", call.name, run.tool_calls + 1),
                            bus: self.events.clone(),
                            inbox: run_id.to_string(),
                            scope: portee_du_run.clone(),
                            directory: self.directory.clone(),
                        },
                    )
                };
                // **`tool_result_in`** : ce que l'outil rend, avant que le
                // modèle le lise. Retenu, le contenu le dit.
                let result = if held_call {
                    result
                } else {
                    match self.pass(AgentPort::ToolResultIn, run_id, || {
                        serde_json::json!({
                            "id": result.tool_call_id,
                            "name": result.tool_name,
                            "content": result.content,
                        })
                    }) {
                        Passage::Free => result,
                        Passage::Held => Turn { content: held_content(AgentPort::ToolResultIn), ..result },
                        Passage::Passed(v) => {
                            Turn { content: text_field(&v, "content", &result.content), ..result }
                        }
                    }
                };
                run.tool_calls += 1;
                // **Un outil qui termine**, réussi : la boucle sortira à la fin
                // du tour, comme pour une pause.
                if !held_call && self.terminal_tools.contains(&call.name) && error_detail(&result.content).is_none() && !paused {
                    run.stop = StopReason::Terminal { tool: call.name.clone(), arguments: call.arguments.clone(), result: result.content.clone() };
                    paused = true;
                }
                if self.events.is_some() {
                    let error_kind = error_kind(&result.content);
                    // L'extrait borné du résultat (ou du refus), pour le flux.
                    let (result_excerpt, truncated) = crate::events::result_excerpt(&result.content);
                    self.emit(crate::events::CatalogEvent::ToolCallFinished {
                        run: run_id.to_string(),
                        agent: self.name.clone(),
                        call_id: call.id.clone(),
                        tool: call.name.clone(),
                        ok: error_detail(&result.content).is_none(),
                        error_kind,
                        ms: started.elapsed().as_millis() as u64,
                        bytes: result.content.len(),
                        result_excerpt,
                        truncated,
                        ui: result.ui.clone(),
                        metadata: result.metadata.clone(),
                    });
                }
                match error_detail(&result.content) {
                    Some(detail) => {
                        run.tool_errors += 1;
                        let key = (call.name.clone(), detail.to_string());
                        if self.limits.stop_on_repeated_error
                            && last_error.as_ref() == Some(&key)
                            && repeated.is_none()
                        {
                            repeated = Some(key.clone());
                        }
                        last_error = Some(key);
                    }
                    None => last_error = None,
                }
                // L'heure où le résultat est revenu, prise ici, pas à l'insertion.
                let mut result = result;
                result.at_ms = Some(crate::events::maintenant_ms());
                turns.push(result);
            }

            // Une pause a été prononcée pendant ce tour, ou un outil qui termine
            // a réussi : on sort. Les autres
            // appels du même tour ont eu leur résultat — l'historique reste
            // bien formé, il est rejouable tel quel.
            if paused {
                break;
            }

            if let Some((tool, detail)) = repeated {
                run.stop = StopReason::RepeatedError { tool, detail };
                break;
            }

            // **`turn_end`** : un tour d'outils est fini, le suivant va
            // commencer. Retenu, le run s'arrête — l'historique est bien
            // formé, il reprendra où il en est.
            if let Passage::Held = self.pass(AgentPort::TurnEnd, run_id, || {
                serde_json::json!({
                    "iteration": run.iterations,
                    "tool_calls": run.tool_calls,
                    "text": run.text,
                })
            }) {
                run.stop = StopReason::Held { port: AgentPort::TurnEnd };
                break;
            }
        }
        Ok(())
        }); // fin du fil de portée : les outils asynchrones sont joints ici
        interrupted?;
        run.task_accepted = self.completion.map(|c| c.accepted());
        // Une pause ne produit **pas** de texte : c'est ce qui la distingue
        // d'une réponse. Un agent qui répondrait « d'accord, j'attends »
        // aurait mal compris la consigne (doc 11 §1).
        if paused {
            run.text.clear();
        }

        // Une dernière lecture : un résultat arrivé pendant le dernier tour,
        // ou juste après, est **dans l'historique** plutôt que perdu.
        run.messages += self.read_inbox(run_id, turns);

        run.closed_orphans +=
            close_orphan_tool_calls(turns, &self.limits.interrupted_tool_result);
        // Le puits de l'appelant est prévenu **une seule fois**, avec la fin
        // du dernier appel — comme le veut le contrat de `TokenSink`.
        sink.on_finish(&last_finish);
        Ok(run)
    }
}

fn accumulate(total: &mut Usage, one: &Usage) {
    total.prompt_tokens += one.prompt_tokens;
    total.completion_tokens += one.completion_tokens;
    // La part servie par le cache et celle du raisonnement : sans elles, le
    // total d'un run comptait tout le cache au plein tarif (25 octobre 2026).
    total.cached_prompt_tokens += one.cached_prompt_tokens;
    // For the run: some call of it said its cache. Which ones did is in their `LlmCall` events.
    total.cache_reported |= one.cache_reported;
    total.reasoning_tokens += one.reasoning_tokens;
    total.ms += one.ms;
    total.retries += one.retries;
    total.recovered_calls += one.recovered_calls;
}

/// Le détail d'erreur d'un résultat d'outil, s'il en porte une.
///
/// La convention est celle de tout le crate : un échec est un objet JSON avec
/// un champ `error` (voir `GraphToolError::to_tool_json` et
/// [`INTERRUPTED_TOOL_RESULT`]). Un outil qui rend un tableau de résultats,
/// `{"ok":true}` ou du texte libre n'est pas une erreur.
///
/// La comparaison porte sur le **document entier** et pas seulement sur le
/// code : deux `unknown_argument` sur des arguments différents sont deux
/// erreurs différentes, et le modèle progresse peut-être entre les deux.
/// Le `kind` d'un résultat d'outil en erreur (`{"error": "bad_choice", …}`).
fn error_kind(content: &str) -> Option<String> {
    let trimmed = content.trim();
    if !trimmed.starts_with('{') {
        return None;
    }
    serde_json::from_str::<serde_json::Value>(trimmed)
        .ok()?
        .get("error")?
        .as_str()
        .map(str::to_string)
}

fn error_detail(content: &str) -> Option<&str> {
    let trimmed = content.trim();
    if !trimmed.starts_with('{') {
        return None;
    }
    let parsed: serde_json::Value = serde_json::from_str(trimmed).ok()?;
    parsed.get("error")?.as_str()?;
    Some(trimmed)
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
#[path = "agent_llm_call_tests.rs"]
mod llm_call_tests;

#[cfg(test)]
#[path = "agent_raw_call_tests.rs"]
mod raw_call_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::{CallbackLlm, CountingSink, MockLlm, StringSink};
    use std::sync::Mutex;

    /// Un modèle qui joue une suite de [`MockLlm`], un par tour, et rejoue le
    /// dernier ensuite. `MockLlm` seul annoncerait les mêmes outils à chaque
    /// tour, donc ne s'arrêterait jamais ; il reste la source du déterminisme
    /// (les identifiants d'appel viennent de `ToolCall::local`).
    fn scripted(steps: Vec<MockLlm>) -> CallbackLlm {
        assert!(!steps.is_empty());
        let steps = Mutex::new((steps, 0usize));
        CallbackLlm::new("scripted", 4096, move |turns, opts, sink| {
            let step = {
                let mut g = steps.lock().unwrap();
                let i = g.1.min(g.0.len() - 1);
                g.1 += 1;
                g.0[i].clone()
            };
            step.generate(turns, opts, sink)
        })
    }


    /// **Un outil asynchrone rend un accusé, pas un résultat** — et l'agent
    /// peut parler pendant qu'il travaille (doc 10).
    ///
    /// Trois choses vérifiées d'un coup : l'accusé porte une poignée et se
    /// distingue d'un résultat ; le vrai résultat arrive plus tard **dans la
    /// boîte**, préfixé de cette poignée ; et l'agent a produit du texte
    /// entre les deux, ce qui est tout l'objet de l'exercice.
    /// **La portée du run** (chantier C, pour la commande en fond d'A) :
    /// une mort enregistrée par un outil — via l'invocation — joue à la fin
    /// du run, AVANT que les fils de portée soient joints. L'outil
    /// asynchrone de ce test bloque sur un canal : si la vidange venait
    /// après le join, le run ne finirait jamais — sa fin PROUVE l'ordre.
    #[test]
    fn la_portee_du_run_tue_avant_de_joindre() {
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let rx = std::sync::Mutex::new(rx);
        struct FondBox {
            defs: Vec<ToolDef>,
            rx: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
            tx: std::sync::mpsc::Sender<()>,
        }
        impl ToolBox for FondBox {
            fn call(&self, call: &ToolCall) -> Turn {
                // Le « processus en fond » : il ne finit que tué.
                let _ = self.rx.lock().unwrap().recv();
                Turn::tool_result(call.id.clone(), call.name.clone(), "tuée à la fin du run".to_string())
            }
            fn call_with(&self, call: &ToolCall, run: &str, inv: &ToolInvocation) -> Turn {
                // La fermeture de mort : elle débloque le « processus ».
                let tx = self.tx.clone();
                inv.scope.defer(Box::new(move || {
                    let _ = tx.send(());
                }));
                self.call_in(call, run)
            }
            fn is_async(&self, tool: &str) -> bool {
                tool == "fond"
            }
            fn tool_defs(&self) -> Vec<ToolDef> {
                self.defs.clone()
            }
        }
        let tools = FondBox {
            defs: vec![ToolDef {
                name: "fond".to_string(),
                description: "d".to_string(),
                parameters: serde_json::json!({"type": "object", "properties": {}}),
            }],
            rx,
            tx,
        };
        let llm = scripted(vec![
            MockLlm::new("").with_tool_calls(vec![("fond", "{}")]),
            MockLlm::new("fini"),
        ]);
        let bus = crate::events::EventBus::new(64);
        let agent = Agent::new(&llm, &tools).with_events(bus.clone()).with_inbox();
        let mut turns = vec![Turn::user("lance en fond")];
        let mut sink = StringSink::default();
        // Si la vidange venait après le join, ce run bloquerait sans fin.
        let run = agent.run(&mut turns, &mut sink).unwrap();
        assert!(run.text.contains("fini"), "{}", run.text);
    }

    /// Le bras tardif de la portée, SANS course : une `defer` enregistrée
    /// après `vider()` s'exécute immédiatement, dans le fil qui l'enregistre.
    /// C'est la règle qui ferme l'interblocage du 10 octobre (la boucle
    /// vidait la portée avant que le fil de l'outil ait enregistré sa mort).
    #[test]
    fn une_defer_apres_la_vidange_s_execute_immediatement() {
        let scope = RunScope::default();
        scope.vider();
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        scope.defer(Box::new(move || {
            let _ = tx.send(());
        }));
        rx.recv_timeout(std::time::Duration::from_secs(1))
            .expect("la defer tardive doit s'exécuter immédiatement");
    }

    #[test]
    fn an_async_tool_answers_with_a_handle_and_the_result_comes_later() {
        use std::sync::atomic::{AtomicBool, Ordering};

        static STARTED: AtomicBool = AtomicBool::new(false);
        struct SlowBox(Vec<ToolDef>);
        impl ToolBox for SlowBox {
            fn call(&self, call: &ToolCall) -> Turn {
                STARTED.store(true, Ordering::SeqCst);
                std::thread::sleep(std::time::Duration::from_millis(30));
                Turn::tool_result(call.id.clone(), call.name.clone(), "trouvé : port.rs:101".to_string())
            }
            fn is_async(&self, tool: &str) -> bool {
                tool == "cherche"
            }
            fn tool_defs(&self) -> Vec<ToolDef> {
                self.0.clone()
            }
        }

        let tools = SlowBox(vec![ToolDef {
            name: "cherche".to_string(),
            description: "d".to_string(),
            parameters: serde_json::json!({"type": "object", "properties": {}}),
        }]);
        let llm = scripted(vec![
            MockLlm::new("").with_tool_calls(vec![("cherche", "{}")]),
            MockLlm::new("je regarde, deux secondes"),
        ]);
        let bus = crate::events::EventBus::new(64);
        let agent = Agent::new(&llm, &tools).with_events(bus.clone()).with_inbox();

        let mut turns = vec![Turn::user("où est merge_port_values ?")];
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();

        // 1. L'accusé : une poignée, et un statut qui ne se confond pas avec
        //    un résultat. Sans ça le modèle raconterait « voilà » pour « c'est
        //    parti », et il aurait l'air de mentir.
        let ack = turns.iter().find(|t| t.tool_call_id.is_some()).expect("un résultat d'outil");
        eprintln!("[accusé] {}", ack.content);
        assert!(ack.content.contains("#cherche-1"), "{}", ack.content);
        assert!(ack.content.contains("en cours"), "{}", ack.content);
        assert!(!ack.content.contains("port.rs:101"), "l'accusé n'est pas le résultat : {}", ack.content);

        // 2. L'agent a parlé pendant ce temps.
        assert!(run.text.contains("je regarde"), "{}", run.text);

        // 3. Le vrai résultat est arrivé, dans la boîte, sous sa poignée.
        let late = turns.iter().find(|t| t.content.contains("port.rs:101"));
        eprintln!("[tardif] {:?}", late.map(|t| t.content.clone()));
        let late = late.expect("le résultat doit finir par arriver");
        assert!(late.content.contains("#cherche-1"), "rattachable à la demande : {}", late.content);
        assert!(STARTED.load(Ordering::SeqCst));
    }

    /// **Se taire est une décision**, et raccrocher n'appelle pas de réponse.
    ///
    /// Trois choses d'un coup : la pause arrête le run sans produire de
    /// texte ; le pair reçoit une **notification** avec le mode d'emploi de
    /// `confirm_pause` — pas une réplique, donc rien qui appelle une réponse,
    /// et c'est ce qui tue la boucle de politesses ; et une pause sans raison
    /// est refusée.
    /// **The reason of each model refusal is kept** (ticket 2026-11-09, le code d'un refus du
    /// modèle n'est gardé nulle part): `LlmCall` only counted `retries`, while each `RetryEvent`
    /// carries why (« HTTP 429 »), how long and whether the wait came from the provider. The
    /// event keeps one entry per scheduled retry; the `Waiting` ticks are not logged.
    #[test]
    fn llm_call_event_keeps_each_retry_reason_and_wait() {
        let bus = crate::events::EventBus::new(64);
        let cursor = bus.cursor(crate::events::topic::AGENT, "retry-witness");
        let llm = CallbackLlm::new("refuses-then-answers", 4096, |turns, opts, sink| {
            let retry = |phase, wait_ms: u64| RetryEvent {
                phase,
                attempt: 1,
                max_attempts: 3,
                wait: std::time::Duration::from_millis(wait_ms),
                elapsed: std::time::Duration::ZERO,
                reason: "HTTP 429",
                from_server: true,
            };
            sink.on_retry(&retry(crate::llm::RetryPhase::Scheduled, 2000));
            sink.on_retry(&retry(crate::llm::RetryPhase::Waiting, 1000));
            MockLlm::new("ok").generate(turns, opts, sink)
        });
        let tools = toolbox(vec![]);
        let agent = Agent::new(&llm, &tools).with_events(bus.clone()).with_run_id("retry-run");
        let mut turns = vec![Turn::user("hello")];
        let mut sink = StringSink::default();
        agent.run(&mut turns, &mut sink).unwrap();

        let mut rx = cursor.lock().unwrap();
        let call = std::iter::from_fn(|| rx.try_recv().ok())
            .map(|e| e.to_json())
            .find(|j| j["kind"] == "LlmCall")
            .expect("an LlmCall event");
        assert_eq!(
            call["retry_log"],
            serde_json::json!([{"reason": "HTTP 429", "wait_ms": 2000, "from_server": true}]),
            "one entry per scheduled retry: {call}"
        );
    }

    #[test]
    fn an_agent_can_fall_silent_and_the_peer_is_told_not_replied_to() {
        let bus = crate::events::EventBus::new(64);
        // La boîte du pair, ouverte avant qu'on lui parle.
        let inbox = bus.cursor(&crate::events::inbox_topic("run-b"), AGENT_INBOX_CURSOR);

        let llm = scripted(vec![MockLlm::new("").with_tool_calls(vec![(
            PAUSE_DIALOGUE,
            r#"{"avec":"run-b","genre":"finished","raison":"on s'est tout dit"}"#,
        )])]);
        let tools = toolbox(vec![]);
        let agent = Agent::new(&llm, &tools).with_events(bus.clone()).with_name("run-a").with_run_id("run-a");

        let mut turns = vec![Turn::user("merci beaucoup, au revoir")];
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();

        // 1. Le run s'arrête sur une décision, pas sur une limite.
        match &run.stop {
            StopReason::Paused { with, kind, reason } => {
                assert_eq!(with, "run-b");
                assert_eq!(kind, &PauseKind::Finished);
                assert_eq!(reason, "on s'est tout dit");
            }
            other => panic!("attendu une pause, obtenu {other:?}"),
        }
        // 2. Et sans un mot : une pause n'est pas une réponse.
        assert!(run.text.is_empty(), "{:?}", run.text);

        // 3. Le pair est **prévenu**, avec de quoi confirmer s'il le veut.
        let mut rx = inbox.lock().unwrap();
        let mut recus = Vec::new();
        while let Ok(crate::events::Event::Message { content, from, .. }) = rx.try_recv() {
            recus.push(format!("{from}: {content}"));
        }
        eprintln!("[boîte de run-b] {recus:?}");
        assert_eq!(recus.len(), 1, "{recus:?}");
        assert!(recus[0].contains("mis la communication en pause"), "{recus:?}");
        assert!(recus[0].contains("on s'est tout dit"), "{recus:?}");
        assert!(recus[0].contains(CONFIRM_PAUSE), "le mode d'emploi voyage avec : {recus:?}");
    }

    /// Une pause sans raison n'est pas une décision — elle serait la porte de
    /// sortie quand le modèle ne sait pas quoi faire.
    #[test]
    fn a_pause_without_a_reason_is_refused() {
        let llm = scripted(vec![
            MockLlm::new("").with_tool_calls(vec![(PAUSE_DIALOGUE, r#"{"avec":"run-b","genre":"finished"}"#)]),
            MockLlm::new("bon, je continue alors"),
        ]);
        let tools = toolbox(vec![]);
        let agent = Agent::new(&llm, &tools).with_name("run-a");
        let mut turns = vec![Turn::user("?")];
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();

        let refus = turns.iter().find(|t| t.tool_call_id.is_some()).unwrap();
        eprintln!("[refus] {}", refus.content);
        assert!(refus.content.contains("bad_argument"), "{}", refus.content);
        assert!(!matches!(run.stop, StopReason::Paused { .. }), "la boucle continue : {:?}", run.stop);

        // Et un genre inconnu rend la liste exacte, comme les fiches.
        assert!(PauseKind::parse("waiting", None).unwrap_err().contains("waiting_for_peer"));
    }

    /// **Deux agents qui s'attendent** : chacun se tait poliment, personne
    /// n'est en faute, et rien ne se passe. Le blocage est détecté et **dit**.
    #[test]
    fn two_agents_waiting_on_each_other_are_told_they_are_stuck() {
        let postures = Arc::new(crate::postures::Postures::new());
        let tools = toolbox(vec![]);

        let pause_toward = |peer: &'static str| {
            scripted(vec![MockLlm::new("").with_tool_calls(vec![(
                PAUSE_DIALOGUE,
                Box::leak(
                    format!(r#"{{"avec":"{peer}","genre":"waiting_for_peer","attend":"{peer}","raison":"à toi"}}"#)
                        .into_boxed_str(),
                ) as &'static str,
            )])])
        };

        for (me, peer) in [("a", "b"), ("b", "a")] {
            let llm = pause_toward(peer);
            let agent = Agent::new(&llm, &tools).with_name(me).with_postures(postures.clone());
            let mut turns = vec![Turn::user("?")];
            let run = agent.run(&mut turns, &mut StringSink::default()).unwrap();
            assert!(matches!(run.stop, StopReason::Paused { .. }), "{:?}", run.stop);
        }

        let blocages = postures.deadlocks();
        eprintln!("[blocages] {blocages:?}");
        assert_eq!(blocages, vec![vec!["a".to_string(), "b".to_string()]]);

        // Et l'un des deux reparle : le blocage tombe, sans cérémonie.
        assert!(postures.speak("a"));
        assert!(postures.deadlocks().is_empty());
    }

    /// Le genre décide de ce qui réveille, donc de ce qui peut se bloquer.
    #[test]
    fn only_waiting_on_someone_can_deadlock() {
        assert!(PauseKind::WaitingForPeer("b".into()).waits_on_someone());
        assert!(PauseKind::WaitingForRun("#t-1".into()).waits_on_someone());
        // Attendre une instruction n'est pas attendre quelqu'un : un humain
        // n'attend pas, il vit sa vie. Compter cette attente fabriquerait de
        // faux blocages tous les quarts d'heure.
        assert!(!PauseKind::WaitingForInstruction.waits_on_someone());
        assert!(!PauseKind::Finished.waits_on_someone());
        // `blocked` n'attend personne — mais rien ne le réveille non plus,
        // et c'est le seul genre qui doit remonter.
        assert!(!PauseKind::Blocked.waits_on_someone());
        assert_eq!(PauseKind::WaitingForPeer("b".into()).awaited(), Some("b"));
    }

    /// Outillage qui rend ce qu'on lui dit, par nom d'outil.
    fn toolbox(replies: Vec<(&'static str, &'static str)>) -> CallbackToolBox {
        let map: Vec<(String, String)> = replies
            .into_iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect();
        CallbackToolBox::new(Vec::new(), move |call| {
            map.iter()
                .find(|(n, _)| *n == call.name)
                .map(|(_, r)| r.clone())
                .unwrap_or_else(|| r#"{"error":"unknown_tool","detail":"inconnu"}"#.into())
        })
    }

    /// Au dernier appel autorisé, le modèle reçoit le tour « dernier pas »
    /// et `ToolChoice::None` ; avant, ni l'un ni l'autre.
    #[test]
    fn the_last_call_gets_the_nudge_and_no_tools() {
        use std::sync::Arc;
        let seen: Arc<Mutex<Vec<(bool, crate::llm::ToolChoice)>>> = Arc::new(Mutex::new(Vec::new()));
        let seen2 = seen.clone();
        let llm = CallbackLlm::new("always-calls", 4096, move |turns, opts, sink| {
            let nudged = turns.last().is_some_and(|t| t.role == "user" && t.content == FINAL_NUDGE);
            seen2.lock().unwrap().push((nudged, opts.tool_choice.clone()));
            MockLlm::new("").with_tool_calls(vec![("search", "{}")]).generate(turns, opts, sink)
        });
        let toolbox = toolbox(vec![("search", "[]")]);
        let agent = Agent::new(&llm, &toolbox).with_limits(AgentLimits { max_iterations: 3, ..Default::default() });
        let mut turns = start();
        let run = agent.run(&mut turns, &mut StringSink::default()).unwrap();
        assert_eq!(run.stop, StopReason::MaxIterations);
        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 3);
        assert_eq!(seen[0], (false, crate::llm::ToolChoice::Auto));
        assert_eq!(seen[1], (false, crate::llm::ToolChoice::Auto));
        assert_eq!(seen[2], (true, crate::llm::ToolChoice::None), "last call: nudged, no tools");
        // Le tour de relance est dans l'historique, une seule fois.
        assert_eq!(turns.iter().filter(|t| t.content == FINAL_NUDGE).count(), 1);
    }

    /// **A reply cut at max_tokens is relaunched, said, and bounded** (lucivy 03, 19 Nov 2026: four
    /// steps cut at 3 930 reasoning tokens of 4 096, each ending the step).
    #[test]
    fn a_reply_cut_at_max_tokens_is_relaunched_said_and_bounded() {
        use std::sync::Arc;
        let coupe = |n: usize| {
            let calls = Arc::new(Mutex::new(0usize));
            let llm = CallbackLlm::new("coupe", 4096, move |turns, opts, sink| {
                let mut c = calls.lock().unwrap();
                *c += 1;
                if *c <= n {
                    let usage = crate::llm::Usage { completion_tokens: 4092, reasoning_tokens: 3930, ..Default::default() };
                    return Ok((crate::llm::Finish::max_tokens(), usage));
                }
                MockLlm::new("fini").generate(turns, opts, sink)
            });
            llm
        };
        let toolbox = toolbox(vec![("search", "[]")]);
        // Without the relaunch: a cut reply ends the run, said as such.
        let llm = coupe(2);
        let run = Agent::new(&llm, &toolbox).run(&mut start(), &mut StringSink::default()).unwrap();
        assert_eq!(run.stop, StopReason::Finished(crate::llm::FinishReason::MaxTokens));
        // With it: relaunched twice, then the third call answers.
        let llm = coupe(2);
        let mut turns = start();
        let limits = AgentLimits { cut_relaunch: Some(("Call a tool now, or step_done.".into(), 2)), ..Default::default() };
        let run = Agent::new(&llm, &toolbox).with_limits(limits.clone()).run(&mut turns, &mut StringSink::default()).unwrap();
        assert_eq!(run.stop, StopReason::Finished(crate::llm::FinishReason::Eos), "{turns:#?}");
        let relances: Vec<&Turn> = turns.iter().filter(|t| t.role == "user" && t.content.contains("the reply was cut at max_tokens=")).collect();
        assert_eq!(relances.len(), 2, "each cut is said in the trace: {turns:#?}");
        assert!(relances[0].content.contains("reasoning 3930 of 4092") && relances[0].content.contains("Call a tool now"), "{}", relances[0].content);
        // Bounded: three cuts with two relaunches end as MaxTokens.
        let llm = coupe(3);
        let run = Agent::new(&llm, &toolbox).with_limits(limits).run(&mut start(), &mut StringSink::default()).unwrap();
        assert_eq!(run.stop, StopReason::Finished(crate::llm::FinishReason::MaxTokens));
    }

    fn start() -> Vec<Turn> {
        vec![Turn::system("tu es utile"), Turn::user("cherche")]
    }

    /// L'invariant du protocole : chaque appel annoncé a son résultat, et le
    /// bloc de résultats suit immédiatement son tour d'assistant.
    fn assert_well_formed(turns: &[Turn]) {
        assert!(
            crate::llm::orphan_tool_calls(turns).is_empty(),
            "appels orphelins : {:?}",
            crate::llm::orphan_tool_calls(turns)
                .iter()
                .map(|c| &c.id)
                .collect::<Vec<_>>()
        );
        assert!(
            crate::llm::dangling_tool_results(turns).is_empty(),
            "résultats sans appel : {:?}",
            crate::llm::dangling_tool_results(turns)
        );
        for (i, t) in turns.iter().enumerate() {
            if t.tool_calls.is_empty() {
                continue;
            }
            let results = turns[i + 1..]
                .iter()
                .take_while(|t| t.is_tool_result())
                .count();
            assert_eq!(
                results,
                t.tool_calls.len(),
                "tour {i} : {} appels mais {results} résultats collés",
                t.tool_calls.len()
            );
        }
    }

    // ── 1. Un tour sans outil ───────────────────────────────────────

    #[test]
    fn a_plain_answer_ends_the_loop() {
        let llm = MockLlm::new("Voici la réponse.");
        let tools = toolbox(vec![]);
        let agent = Agent::new(&llm, &tools);

        let mut turns = start();
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();

        assert_eq!(run.iterations, 1);
        assert_eq!(run.tool_calls, 0);
        assert_eq!(run.stop, StopReason::Finished(FinishReason::Eos));
        assert_eq!(sink.text, "Voici la réponse.");
        assert_eq!(run.text, "Voici la réponse.");
        assert_eq!(turns.len(), 3);
        assert_eq!(turns[2].role, "assistant");
        assert!(run.usage.completion_tokens > 0);
        assert_well_formed(&turns);
    }

    /// **Un slug par modèle, sans l'éditeur** : Vertex nomme
    /// `google/gemini-3.8-flash` ; le compteur range `llm.gemini-3.8-flash`, à
    /// côté de `llm.gemini-3.5-flash`, chacun avec ses jetons.
    #[test]
    fn the_meter_slug_is_the_model_name_without_its_publisher() {
        let meter = Arc::new(crate::meter::Meter::new());
        let tools = toolbox(vec![]);
        for (nom, texte) in [("google/gemini-3.5-flash", "court"), ("google/gemini-3.8-flash", "un peu plus long")] {
            let llm = CallbackLlm::new(nom, 4096, move |t, o, s| MockLlm::new(texte).generate(t, o, s));
            let agent = Agent::new(&llm, &tools).with_meter(meter.clone());
            agent.run(&mut start(), &mut StringSink::default()).unwrap();
        }
        let totaux = meter.totals();
        let sortie = |slug: &str| totaux.get(&(slug.to_string(), crate::meter::Unit::OutputTokens)).copied();
        assert!(sortie("llm.gemini-3.5-flash").is_some_and(|n| n > 0), "{totaux:?}");
        assert!(sortie("llm.gemini-3.8-flash").is_some_and(|n| n > 0), "{totaux:?}");
        assert!(totaux.keys().all(|(slug, _)| !slug.contains('/')), "{totaux:?}");
    }

    /// **Le raisonnement est compté à part, et pas deux fois** : 50 jetons
    /// générés dont 30 de raisonnement font 20 de sortie et 30 de
    /// raisonnement, sous le slug du modèle.
    #[test]
    fn reasoning_tokens_are_metered_apart_and_not_twice() {
        let meter = Arc::new(crate::meter::Meter::new());
        let tools = toolbox(vec![]);
        let llm = CallbackLlm::new("google/gemini-3.8-flash", 4096, |t, o, s| {
            let (fin, mut u) = MockLlm::new("réponse").generate(t, o, s)?;
            u.completion_tokens = 50;
            u.reasoning_tokens = 30;
            Ok((fin, u))
        });
        Agent::new(&llm, &tools).with_meter(meter.clone()).run(&mut start(), &mut StringSink::default()).unwrap();
        let totaux = meter.totals();
        let u = |unite| totaux.get(&("llm.gemini-3.8-flash".to_string(), unite)).copied();
        assert_eq!(u(crate::meter::Unit::OutputTokens), Some(20), "{totaux:?}");
        assert_eq!(u(crate::meter::Unit::ReasoningTokens), Some(30), "{totaux:?}");
    }

    /// **Le total d'un run cumule le cache et le raisonnement** : deux appels
    /// — un outil, puis la réponse, celle-ci servie en partie par le cache et
    /// raisonnée — font un `AgentRun.usage` qui porte les deux parts.
    #[test]
    fn a_run_total_carries_cache_and_reasoning() {
        let tools = toolbox(vec![("search", "trouvé")]);
        let appels = std::sync::atomic::AtomicUsize::new(0);
        let llm = CallbackLlm::new("m", 4096, move |t, o, s| {
            let (premier, modele) = match appels.fetch_add(1, std::sync::atomic::Ordering::SeqCst) {
                0 => (true, MockLlm::new("").with_tool_calls(vec![("search", r#"{"query":"x"}"#)])),
                _ => (false, MockLlm::new("réponse")),
            };
            let (fin, mut u) = modele.generate(t, o, s)?;
            u.prompt_tokens = 100;
            u.completion_tokens = 40;
            if !premier {
                u.cached_prompt_tokens = 80;
                u.reasoning_tokens = 25;
            }
            Ok((fin, u))
        });
        let run = Agent::new(&llm, &tools).run(&mut start(), &mut StringSink::default()).unwrap();
        assert_eq!(run.iterations, 2, "{run:?}");
        assert_eq!(
            (run.usage.prompt_tokens, run.usage.cached_prompt_tokens, run.usage.completion_tokens, run.usage.reasoning_tokens),
            (200, 80, 80, 25),
            "{:?}",
            run.usage
        );
    }

    // ── 2. Un outil, puis la réponse ────────────────────────────────

    #[test]
    fn a_tool_call_then_a_final_answer() {
        let llm = scripted(vec![
            MockLlm::new("").with_tool_calls(vec![("search", r#"{"query":"rust"}"#)]),
            MockLlm::new("J'ai trouvé deux livres."),
        ]);
        let tools = toolbox(vec![("search", r#"[{"uuid":"a"},{"uuid":"b"}]"#)]);
        let agent = Agent::new(&llm, &tools);

        let mut turns = start();
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();

        assert_eq!(run.iterations, 2);
        assert_eq!(run.tool_calls, 1);
        assert_eq!(run.tool_errors, 0);
        assert_eq!(run.stop, StopReason::Finished(FinishReason::Eos));

        // system, user, assistant(appel), tool(résultat), assistant(texte)
        assert_eq!(turns.len(), 5);
        assert_eq!(turns[2].tool_calls.len(), 1);
        assert_eq!(turns[2].tool_calls[0].name, "search");
        assert!(turns[3].is_tool_result());
        assert_eq!(turns[3].tool_call_id, Some(turns[2].tool_calls[0].id.clone()));
        assert_eq!(turns[3].content, r#"[{"uuid":"a"},{"uuid":"b"}]"#);
        assert_eq!(turns[4].content, "J'ai trouvé deux livres.");

        // Le puits n'a vu que du texte : aucun JSON d'appel ni de résultat.
        assert_eq!(sink.text, "J'ai trouvé deux livres.");
        assert_well_formed(&turns);
    }

    // ── 3. Appels parallèles ────────────────────────────────────────

    #[test]
    fn parallel_calls_are_all_announced_before_all_results() {
        let llm = scripted(vec![
            MockLlm::new("").with_tool_calls(vec![
                ("search", r#"{"query":"a"}"#),
                ("search", r#"{"query":"b"}"#),
                ("other", "{}"),
            ]),
            MockLlm::new("Synthèse."),
        ]);
        let tools = toolbox(vec![("search", "[1]"), ("other", "[2]")]);
        let agent = Agent::new(&llm, &tools);

        let mut turns = start();
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();

        assert_eq!(run.tool_calls, 3);
        // system, user, assistant(3 appels), 3 × tool, assistant
        assert_eq!(turns.len(), 7);
        let announced = &turns[2].tool_calls;
        assert_eq!(announced.len(), 3);
        // Les trois résultats suivent, dans l'ordre et sans intercalation.
        for (k, call) in announced.iter().enumerate() {
            assert!(turns[3 + k].is_tool_result());
            assert_eq!(turns[3 + k].tool_call_id.as_deref(), Some(call.id.as_str()));
        }
        assert_eq!(turns[6].role, "assistant");
        // Deux appels au même outil ont des identifiants distincts.
        assert_ne!(announced[0].id, announced[1].id);
        assert_well_formed(&turns);
    }

    // ── 4. Une erreur d'outil nourrit le tour suivant ───────────────

    #[test]
    fn a_tool_error_feeds_the_next_turn() {
        let llm = scripted(vec![
            MockLlm::new("").with_tool_calls(vec![("search", "{}")]),
            MockLlm::new("Pardon, je reformule.")
                .with_tool_calls(vec![("search", r#"{"query":"rust"}"#)]),
            MockLlm::new("Voilà."),
        ]);
        // La première fois une erreur, ensuite un succès : deux erreurs
        // *différentes* n'arrêteraient pas non plus, mais ici on veut voir la
        // boucle continuer après un échec.
        let calls = Mutex::new(0usize);
        let tools = CallbackToolBox::new(Vec::new(), move |_call| {
            let mut n = calls.lock().unwrap();
            *n += 1;
            if *n == 1 {
                r#"{"error":"missing_argument","detail":"argument requis manquant : 'query'"}"#
                    .into()
            } else {
                r#"[{"uuid":"a"}]"#.into()
            }
        });
        let agent = Agent::new(&llm, &tools);

        let mut turns = start();
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();

        assert_eq!(run.iterations, 3);
        assert_eq!(run.tool_calls, 2);
        assert_eq!(run.tool_errors, 1);
        assert_eq!(run.stop, StopReason::Finished(FinishReason::Eos));
        // L'erreur est bien dans l'historique, lisible par le modèle.
        assert!(turns[3].content.contains("missing_argument"));
        assert!(turns[3].is_tool_result());
        assert_well_formed(&turns);
    }

    // ── 5. La borne d'itérations mord ───────────────────────────────

    #[test]
    fn max_iterations_stops_a_model_that_never_concludes() {
        // Un seul pas, rejoué : le modèle appelle un outil à l'infini.
        let llm = scripted(vec![
            MockLlm::new("").with_tool_calls(vec![("search", r#"{"query":"x"}"#)])
        ]);
        let tools = toolbox(vec![("search", "[]")]);
        let agent = Agent::new(&llm, &tools).with_max_iterations(3);

        let mut turns = start();
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();

        assert_eq!(run.stop, StopReason::MaxIterations);
        assert_eq!(run.iterations, 3);
        assert_eq!(run.tool_calls, 3);
        assert_eq!(run.closed_orphans, 0, "chaque appel a bien eu son résultat");
        assert_well_formed(&turns);
    }

    #[test]
    fn the_token_budget_stops_the_loop_too() {
        let llm = scripted(vec![
            MockLlm::new("un deux trois").with_tool_calls(vec![("search", "{}")])
        ]);
        let tools = toolbox(vec![("search", "[]")]);
        let agent = Agent::new(&llm, &tools)
            .with_max_iterations(100)
            .with_token_budget(12);

        let mut turns = start();
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();

        assert_eq!(run.stop, StopReason::TokenBudget);
        assert!(run.total_tokens() >= 12, "cumul : {}", run.total_tokens());
        assert!(run.iterations < 100);
        assert_well_formed(&turns);
    }

    #[test]
    fn a_zero_iteration_budget_does_nothing_at_all() {
        let llm = MockLlm::new("jamais appelé");
        let tools = toolbox(vec![]);
        let agent = Agent::new(&llm, &tools).with_max_iterations(0);
        let mut turns = start();
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();
        assert_eq!(run.iterations, 0);
        assert_eq!(run.stop, StopReason::MaxIterations);
        assert_eq!(turns.len(), 2);
    }

    // ── 6. Interruption au milieu d'un appel ────────────────────────

    #[test]
    fn an_interruption_mid_call_leaves_a_replayable_history() {
        // Le modèle annonce deux appels *et* du texte ; le puits coupe au
        // deuxième fragment. `MockLlm` annonce les appels d'emblée, comme un
        // vrai flux SSE : ils existent déjà quand l'annulation tombe.
        let llm = MockLlm::new("Je cherche tout de suite").with_tool_calls(vec![
            ("search", r#"{"query":"a"}"#),
            ("search", r#"{"query":"b"}"#),
        ]);
        let tools = toolbox(vec![("search", "[1]")]);
        let agent = Agent::new(&llm, &tools);

        let mut turns = start();
        let mut sink = CountingSink::stopping_after(2);
        let run = agent.run(&mut turns, &mut sink).unwrap();

        assert_eq!(run.stop, StopReason::Cancelled);
        assert_eq!(run.iterations, 1);
        assert_eq!(run.tool_calls, 0, "on n'exécute pas ce que l'utilisateur a coupé");
        assert_eq!(run.closed_orphans, 2);

        // system, user, assistant(2 appels), 2 résultats fabriqués
        assert_eq!(turns.len(), 5);
        assert_eq!(turns[2].tool_calls.len(), 2);
        assert!(turns[3].content.contains("interrupted"));
        assert!(turns[4].content.contains("interrupted"));
        assert_well_formed(&turns);

        // Et l'historique repart : l'utilisateur reprend la parole.
        turns.push(Turn::user("finalement, cherche 'rust'"));
        let llm2 = MockLlm::new("D'accord.");
        let agent2 = Agent::new(&llm2, &tools);
        let mut sink2 = StringSink::default();
        let run2 = agent2.run(&mut turns, &mut sink2).unwrap();
        assert_eq!(run2.stop, StopReason::Finished(FinishReason::Eos));
        assert_well_formed(&turns);
    }

    #[test]
    fn a_cancellation_without_calls_keeps_the_partial_text() {
        let llm = MockLlm::new("Je commence à répondre puis on me coupe");
        let tools = toolbox(vec![]);
        let agent = Agent::new(&llm, &tools);
        let mut turns = start();
        let mut sink = CountingSink::stopping_after(3);
        let run = agent.run(&mut turns, &mut sink).unwrap();

        assert_eq!(run.stop, StopReason::Cancelled);
        assert_eq!(turns.len(), 3);
        assert_eq!(turns[2].content, "Je commence à");
        assert_eq!(run.closed_orphans, 0);
    }

    #[test]
    fn the_caller_sink_is_finished_exactly_once() {
        let llm = scripted(vec![
            MockLlm::new("").with_tool_calls(vec![("search", "{}")]),
            MockLlm::new("fini"),
        ]);
        let tools = toolbox(vec![("search", "[]")]);
        let agent = Agent::new(&llm, &tools);
        let mut turns = start();
        let mut sink = CountingSink::default();
        agent.run(&mut turns, &mut sink).unwrap();
        // Deux appels au modèle, mais une seule fin — celle du dernier.
        assert_eq!(sink.finished, Some(Finish::eos()));
    }

    // ── 7. Erreur répétée ───────────────────────────────────────────

    #[test]
    fn the_same_error_twice_stops_the_loop() {
        let llm = scripted(vec![
            MockLlm::new("").with_tool_calls(vec![("search", "{}")])
        ]);
        let err = r#"{"error":"missing_argument","detail":"argument requis manquant : 'query'"}"#;
        let tools = toolbox(vec![("search", err)]);
        let agent = Agent::new(&llm, &tools).with_max_iterations(50);

        let mut turns = start();
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();

        match &run.stop {
            StopReason::RepeatedError { tool, detail } => {
                assert_eq!(tool, "search");
                assert_eq!(detail, err);
            }
            other => panic!("attendu RepeatedError, reçu {other:?}"),
        }
        assert_eq!(run.iterations, 2, "on s'arrête au deuxième échec identique");
        assert_eq!(run.tool_calls, 2);
        assert_well_formed(&turns);
    }

    #[test]
    fn two_different_errors_do_not_stop_the_loop() {
        let llm = scripted(vec![
            MockLlm::new("").with_tool_calls(vec![("search", "{}")])
        ]);
        let n = Mutex::new(0usize);
        let tools = CallbackToolBox::new(Vec::new(), move |_c| {
            let mut g = n.lock().unwrap();
            *g += 1;
            format!(r#"{{"error":"missing_argument","detail":"essai {}"}}"#, *g)
        });
        let agent = Agent::new(&llm, &tools).with_max_iterations(4);
        let mut turns = start();
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();
        assert_eq!(run.stop, StopReason::MaxIterations);
        assert_eq!(run.tool_errors, 4);
    }

    #[test]
    fn a_success_between_two_identical_errors_is_progress() {
        let llm = scripted(vec![
            MockLlm::new("").with_tool_calls(vec![("search", "{}")])
        ]);
        let err = r#"{"error":"execution","detail":"boum"}"#;
        let n = Mutex::new(0usize);
        let tools = CallbackToolBox::new(Vec::new(), move |_c| {
            let mut g = n.lock().unwrap();
            *g += 1;
            // erreur, succès, erreur, succès… : jamais deux de suite.
            if *g % 2 == 1 { err.to_string() } else { "[]".to_string() }
        });
        let agent = Agent::new(&llm, &tools).with_max_iterations(5);
        let mut turns = start();
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();
        assert_eq!(run.stop, StopReason::MaxIterations);
    }

    #[test]
    fn the_repeated_error_guard_can_be_switched_off() {
        let llm = scripted(vec![
            MockLlm::new("").with_tool_calls(vec![("search", "{}")])
        ]);
        let tools = toolbox(vec![("search", r#"{"error":"execution","detail":"boum"}"#)]);
        let agent = Agent::new(&llm, &tools).with_limits(AgentLimits {
            max_iterations: 3,
            stop_on_repeated_error: false,
            ..Default::default()
        });
        let mut turns = start();
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();
        assert_eq!(run.stop, StopReason::MaxIterations);
        assert_eq!(run.tool_errors, 3);
    }

    // ── Détection d'erreur ──────────────────────────────────────────

    #[test]
    fn what_counts_as_a_tool_error() {
        assert!(error_detail(r#"{"error":"execution","detail":"x"}"#).is_some());
        assert!(error_detail(INTERRUPTED_TOOL_RESULT).is_some());
        // Ce qui n'en est pas :
        assert!(error_detail(r#"[{"uuid":"a"}]"#).is_none(), "un tableau de résultats");
        assert!(error_detail(r#"{"ok":true}"#).is_none(), "un déclencheur");
        assert!(error_detail("texte libre").is_none());
        assert!(error_detail(r#"{"error":42}"#).is_none(), "`error` doit être une chaîne");
        assert!(error_detail(r#"{"errors":["a"]}"#).is_none());
        assert!(error_detail("").is_none());
    }

    // ── Erreur du modèle ────────────────────────────────────────────

    #[test]
    fn a_model_error_propagates_but_leaves_a_clean_history() {
        // Premier tour : des appels. Deuxième : le modèle casse.
        let n = Mutex::new(0usize);
        let first = MockLlm::new("").with_tool_calls(vec![("search", "{}")]);
        let llm = CallbackLlm::new("flaky", 4096, move |turns, opts, sink| {
            let mut g = n.lock().unwrap();
            *g += 1;
            if *g == 1 {
                first.generate(turns, opts, sink)
            } else {
                Err(LlmError::Model("le fournisseur ne répond plus".into()))
            }
        });
        let tools = toolbox(vec![("search", "[]")]);
        let agent = Agent::new(&llm, &tools);

        let mut turns = start();
        let mut sink = StringSink::default();
        let err = agent.run(&mut turns, &mut sink).unwrap_err();
        assert!(matches!(err, LlmError::Model(_)), "{err}");
        // L'historique reste envoyable : le premier appel a eu son résultat.
        assert_well_formed(&turns);
    }

    // ── Câblage ─────────────────────────────────────────────────────

    #[test]
    fn the_toolbox_defs_are_announced_to_the_model() {
        let (nodes, graph_tools) = crate::dataflow::builtin_graph_tools().unwrap();
        let services = Arc::new(crate::dataflow::ServiceRegistry::new());
        let toolbox = GraphToolBox::new(&graph_tools, &nodes, services);
        let llm = MockLlm::new("ok");
        let agent = Agent::new(&llm, &toolbox);

        let names: Vec<&str> =
            agent.gen_options().tools.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, crate::dataflow::graph_tool::BUILTIN_TOOL_NAMES);
        assert_eq!(agent.limits().max_iterations, 8);
        assert_eq!(agent.limits().token_budget, None);
    }

    #[test]
    fn a_graph_toolbox_turns_a_failure_into_a_readable_result() {
        // Sans services, l'exécution échoue — et ça ne remonte pas en `Err`.
        let (nodes, graph_tools) = crate::dataflow::builtin_graph_tools().unwrap();
        let services = Arc::new(crate::dataflow::ServiceRegistry::new());
        let toolbox = GraphToolBox::new(&graph_tools, &nodes, services);
        let llm = scripted(vec![
            MockLlm::new("").with_tool_calls(vec![(
                "search",
                r#"{"target":"Product","query":"rust"}"#,
            )]),
            MockLlm::new("Je n'ai pas pu chercher."),
        ]);
        let agent = Agent::new(&llm, &toolbox);

        let mut turns = start();
        let mut sink = StringSink::default();
        let run = agent.run(&mut turns, &mut sink).unwrap();
        assert_eq!(run.tool_errors, 1);
        assert_eq!(run.stop, StopReason::Finished(FinishReason::Eos));
        let v: serde_json::Value = serde_json::from_str(&turns[3].content).unwrap();
        assert!(v["error"].is_string(), "{}", turns[3].content);
        assert_well_formed(&turns);
    }

    // ── La session : ce qu'on assemble, et ce qu'on cesse de payer ──

    /// **Le bloc d'attentes est une lecture, pas un message.**
    ///
    /// Il apparaît parce qu'un pair s'est tu en attendant celui-ci, et il
    /// s'en va tout seul quand ce pair reparle — sans que personne n'ait à
    /// nettoyer quoi que ce soit (doc 12 §9.2).
    #[test]
    fn le_bloc_d_attentes_apparait_et_disparait_tout_seul() {
        use crate::postures::{Posture, Postures};
        use std::sync::Arc;

        let postures = Arc::new(Postures::new());
        postures.record(
            "chercheur",
            Posture {
                with: "indexeur".into(),
                kind: PauseKind::WaitingForPeer("indexeur".into()),
                reason: "il me faut le chemin exact".into(),
            },
        );

        let vus: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let vus2 = vus.clone();
        let llm = CallbackLlm::new("mock", 4096, move |turns, opts, sink| {
            vus2.lock().unwrap().push(
                turns.iter().filter(|t| t.content.starts_with(WAITING_BLOCK)).map(|t| t.content.clone()).collect(),
            );
            MockLlm::new("vu").generate(turns, opts, sink)
        });
        let tools = toolbox(vec![]);
        let agent = Agent::new(&llm, &tools).with_name("indexeur").with_postures(postures.clone());

        let mut turns = start();
        agent.run(&mut turns, &mut StringSink::default()).unwrap();
        let bloc = vus.lock().unwrap()[0].clone();
        assert!(bloc.contains("chercheur"), "{bloc}");
        assert!(bloc.contains("chemin exact"), "{bloc}");

        // Le pair reparle : l'attente cesse, la ligne s'en va.
        postures.speak("chercheur");
        let mut turns = start();
        agent.run(&mut turns, &mut StringSink::default()).unwrap();
        assert_eq!(vus.lock().unwrap()[1], "", "un bloc vide n'a rien à faire là");
        assert!(!turns.iter().any(|t| t.content.starts_with(WAITING_BLOCK)));
    }

    /// Il est **remplacé**, jamais empilé : dix tours d'attente ne font pas
    /// dix blocs.
    #[test]
    fn le_bloc_d_attentes_ne_s_empile_pas() {
        use crate::postures::{Posture, Postures};
        use std::sync::Arc;

        let postures = Arc::new(Postures::new());
        postures.record(
            "chercheur",
            Posture { with: "indexeur".into(), kind: PauseKind::WaitingForPeer("indexeur".into()), reason: "x".into() },
        );
        let llm = CallbackLlm::new("mock", 4096, |turns, opts, sink| {
            MockLlm::new("").with_tool_calls(vec![("search", "{}")]).generate(turns, opts, sink)
        });
        let tools = toolbox(vec![("search", "[]")]);
        let agent = Agent::new(&llm, &tools)
            .with_name("indexeur")
            .with_postures(postures)
            .with_limits(AgentLimits { max_iterations: 4, ..Default::default() });
        let mut turns = start();
        agent.run(&mut turns, &mut StringSink::default()).unwrap();
        assert_eq!(turns.iter().filter(|t| t.content.starts_with(WAITING_BLOCK)).count(), 1);
    }

    /// **Sans session, rien ne change.** C'est la promesse qui vient avant
    /// toutes les autres : le chemin simple reste le chemin simple.
    #[test]
    fn sans_session_l_historique_n_est_pas_touche() {
        let tools = gros_read();
        let llm = tour_par_tour(3);
        let agent = Agent::new(&llm, &tools).with_limits(AgentLimits { max_iterations: 4, ..Default::default() });
        let mut turns = start();
        agent.run(&mut turns, &mut StringSink::default()).unwrap();
        assert!(turns.iter().any(|t| t.content.len() == 20_000));
    }

    /// Un `read` qui rend vingt mille caractères — la taille d'un fichier
    /// qu'on lit vraiment.
    fn gros_read() -> CallbackToolBox {
        CallbackToolBox::new(
            vec![ToolDef { name: "read".into(), description: String::new(), parameters: serde_json::json!({}) }],
            |_| "y".repeat(20_000),
        )
    }

    /// Un modèle qui appelle `read` `n` fois, puis répond.
    fn tour_par_tour(n: usize) -> CallbackLlm {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let reste = AtomicUsize::new(n);
        CallbackLlm::new("mock", 4096, move |turns, opts, sink| {
            if reste.fetch_sub(1, Ordering::SeqCst) > 0 {
                MockLlm::new("").with_tool_calls(vec![("read", "{}")]).generate(turns, opts, sink)
            } else {
                MockLlm::new("fini").generate(turns, opts, sink)
            }
        })
    }

    /// **Le chiffre de vérité** (doc 13 §9.4) : une conversation de dix tours,
    /// les mêmes appels, mesurée avec et sans absorption.
    ///
    /// Ce que le test fixe, ce n'est pas un ratio — il dépend de la taille des
    /// résultats — c'est la **forme** : ça baisse beaucoup, et rien n'est
    /// perdu, puisque `recall` rend l'original au caractère près.
    #[test]
    fn dix_tours_avec_et_sans_absorption() {
        use crate::session::{Absorb, Session, SessionTools};
        use std::sync::Arc;

        fn mesure(session: Option<Arc<Session>>) -> usize {
            let inner = gros_read();
            let vu = Arc::new(Mutex::new(0usize));
            let vu2 = vu.clone();
            let llm = {
                use std::sync::atomic::{AtomicUsize, Ordering};
                let reste = AtomicUsize::new(9);
                CallbackLlm::new("mock", 4096, move |turns: &[Turn], opts: &GenOptions, sink: &mut dyn TokenSink| {
                    // Ce qu'on envoie au modèle, ce tour-ci : la seule chose
                    // qui se paie.
                    *vu2.lock().unwrap() += turns.iter().map(|t| t.content.len()).sum::<usize>();
                    if reste.fetch_sub(1, Ordering::SeqCst) > 0 {
                        MockLlm::new("").with_tool_calls(vec![("read", "{}")]).generate(turns, opts, sink)
                    } else {
                        MockLlm::new("fini").generate(turns, opts, sink)
                    }
                })
            };
            let limits = AgentLimits { max_iterations: 12, ..Default::default() };
            let mut turns = start();
            match &session {
                Some(s) => {
                    let tools = SessionTools::new(&inner, s.clone());
                    Agent::new(&llm, &tools)
                        .with_session(s.clone())
                        .with_limits(limits)
                        .run(&mut turns, &mut StringSink::default())
                        .unwrap();
                }
                None => {
                    Agent::new(&llm, &inner)
                        .with_limits(limits)
                        .run(&mut turns, &mut StringSink::default())
                        .unwrap();
                }
            }
            let n = *vu.lock().unwrap();
            n
        }

        let sans = mesure(None);
        let session = Arc::new(Session::new().with_policy(Absorb::Stale { max_chars: 2_000, after_turns: 2 }));
        let avec = mesure(Some(session.clone()));

        // Neuf résultats de 20 000 caractères, réenvoyés à chaque tour : le
        // témoin est quadratique, et c'est bien ça le problème.
        assert!(sans > 800_000, "témoin : {sans}");
        assert!(avec * 4 < sans, "avec {avec}, sans {sans}");
        // Et rien n'est perdu.
        assert_eq!(session.recall("#read-1").map(|c| c.len()), Some(20_000));
        eprintln!("[dix tours] sans absorption {sans} caractères, avec {avec}");
    }

    /// **Une fenêtre refusée n'est pas une fin de course.**
    ///
    /// Le modèle refuse tant que l'invite dépasse sa fenêtre ; l'agent serre
    /// d'un cran et redemande. Ce qui est vérifié ici : il redemande **une**
    /// fois, la deuxième invite est vraiment plus petite, le tour aboutit, et
    /// le contenu entier reste rappelable — l'absorption est une vue, pas une
    /// perte.
    /// **Les fiches se relisent à chaque tour.**
    ///
    /// Le défaut, trouvé le 30 août 2026 par le modèle à qui on demandait son
    /// avis sur la boîte à outils : les listes closes d'une fiche — les cibles
    /// de `search` — étaient figées à la construction de l'agent. Poser une
    /// entité avec `place` puis la chercher était donc impossible, et pas
    /// seulement improbable : cette liste sert aussi à contraindre le décodage,
    /// donc le modèle ne pouvait pas prononcer le nom.
    #[test]
    fn les_fiches_suivent_le_catalogue_qui_bouge() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        /// Une boîte dont la surface grandit entre deux tours, comme le fait
        /// un catalogue quand l'agent y pose une entité.
        struct Grandissante {
            tours: AtomicUsize,
        }
        impl ToolBox for Grandissante {
            fn call(&self, call: &ToolCall) -> Turn {
                Turn::tool_result(&call.id, &call.name, "{}")
            }
            fn tool_defs(&self) -> Vec<ToolDef> {
                // `Agent::new` lit déjà les fiches une fois : le compteur
                // avance donc d'un cran avant même le premier tour.
                let n = self.tours.fetch_add(1, Ordering::Relaxed);
                let mut defs = vec![ToolDef {
                    name: "search".into(),
                    description: "cherche".into(),
                    parameters: serde_json::json!({"type":"object","properties":{}}),
                }];
                if n > 1 {
                    defs.push(ToolDef {
                        name: "apparu_ensuite".into(),
                        description: "posé pendant la course".into(),
                        parameters: serde_json::json!({"type":"object","properties":{}}),
                    });
                }
                defs
            }
        }

        let vus: Arc<std::sync::Mutex<Vec<Vec<String>>>> = Arc::default();
        let temoin = vus.clone();
        let llm = CallbackLlm::new("test", 8192, move |turns: &[Turn], opts: &GenOptions, sink: &mut dyn crate::llm::TokenSink| {
            temoin.lock().unwrap().push(opts.tools.iter().map(|d| d.name.clone()).collect());
            // Premier tour : un appel d'outil, pour qu'il y en ait un second.
            if turns.iter().all(|t| !t.is_tool_result()) {
                let call = crate::llm::ToolCall::new("1", "search", "{}");
                let fin = Finish::tool_call(vec![call]);
                sink.on_finish(&fin);
                return Ok((fin, crate::llm::Usage::default()));
            }
            sink.on_finish(&Finish::eos());
            Ok((Finish::eos(), crate::llm::Usage::default()))
        });

        let tools = Grandissante { tours: AtomicUsize::new(0) };
        let mut agent = Agent::new(&llm, &tools);
        agent.limits.max_iterations = 4;
        let mut turns = vec![Turn::user("va")];
        let mut sink = crate::llm::StringSink::default();
        let _ = agent.run(&mut turns, &mut sink).expect("course");

        let vus = vus.lock().unwrap().clone();
        assert!(vus.len() >= 2, "il faut deux tours pour voir la différence : {vus:?}");
        assert!(!vus[0].contains(&"apparu_ensuite".to_string()), "au premier tour il n'existe pas");
        assert!(
            vus[1].contains(&"apparu_ensuite".to_string()),
            "au second tour l'agent doit le voir : {:?}",
            vus[1]
        );
    }

    #[test]
    fn une_fenetre_refusee_fait_serrer_puis_reessayer() {
        use crate::session::{Absorb, Session, SessionTools};
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;

        let inner = gros_read();
        let session = Arc::new(Session::new().with_policy(Absorb::Whole));
        // La fenêtre, en caractères pour rester lisible : le mock refuse tout
        // ce qui la dépasse, exactement comme `BurnLlm::generate`.
        const FENETRE: usize = 5_000;
        let essais = Arc::new(AtomicUsize::new(0));
        let tailles = Arc::new(Mutex::new(Vec::new()));

        let llm = {
            let essais = essais.clone();
            let tailles = tailles.clone();
            CallbackLlm::new("mock", 4096, move |turns: &[Turn], opts: &GenOptions, sink: &mut dyn TokenSink| {
                let taille: usize = turns.iter().map(|t| t.content.len()).sum();
                tailles.lock().unwrap().push(taille);
                if taille > FENETRE {
                    return Err(LlmError::ContextOverflow { max: FENETRE, got: taille });
                }
                match essais.fetch_add(1, Ordering::SeqCst) {
                    0 => MockLlm::new("").with_tool_calls(vec![("read", "{}")]).generate(turns, opts, sink),
                    _ => MockLlm::new("fini").generate(turns, opts, sink),
                }
            })
        };

        let tools = SessionTools::new(&inner, session.clone());
        let mut turns = start();
        let run = Agent::new(&llm, &tools)
            .with_session(session.clone())
            .with_limits(AgentLimits { max_iterations: 6, ..Default::default() })
            .run(&mut turns, &mut StringSink::default())
            .expect("le tour doit aboutir après le serrage");
        assert_eq!(run.text, "fini");

        // Trois invites : la première (courte, appelle l'outil), la deuxième
        // (refusée — le résultat de 20 000 caractères est entier), la
        // troisième (le même tour, serré, acceptée).
        let tailles = tailles.lock().unwrap().clone();
        assert_eq!(tailles.len(), 3, "{tailles:?}");
        assert!(tailles[1] > FENETRE, "la deuxième doit être refusée : {tailles:?}");
        assert!(tailles[2] <= FENETRE, "la troisième doit passer : {tailles:?}");
        assert!(tailles[2] * 10 < tailles[1], "le serrage doit être franc : {tailles:?}");

        // Et rien n'est perdu : le magasin garde l'intégralité.
        assert_eq!(session.recall("#read-1").map(|c| c.len()), Some(20_000));
    }
}

#[cfg(test)]
#[path = "agent_catalog_refresh_tests.rs"]
mod catalog_refresh_tests;
