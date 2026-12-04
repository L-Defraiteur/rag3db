//! **Le pas d'un équipier, étanche au moteur** (page
//! `docs/07-novembre-2026-everything-declarative/01-l-equipier-agent-de-code.md`, § 1) :
//! « si défaillance du moteur d'ingestion, elle ne plante jamais et se comporte comme un
//! Claude Code normal » (Lucie, 7 novembre 2026).
//!
//! Le chat tient le backend ouvert pour tout son tour ; le pas d'un équipier le prend **à
//! chaque appel d'outil** ([`Etanche`]) : une fermeture passe entre deux appels, et un
//! backend qui ne s'ouvre pas, ou qui se ferme pendant le pas, ne tue ni le pas ni le
//! lancement. Les outils de fichiers (`read_file`, `list_files`, `grep_files`,
//! `edit_file`) et `search_code` se replient alors sur le worktree de la tâche
//! ([`FileTools`]) et le disent en tête de leur retour ; `outline`, `usages`, `impact`
//! et les autres rendent « indisponible » avec la cause. Un appel qui attend (un index
//! qui tient l'écriture) n'est jamais abandonné : au-delà de `teammate.tool_wait_notice_s`,
//! la boîte le dit, et l'appel continue.
use super::chat::{OutilsDuChat, Tour};
use super::teammate::{Step, TeammateFiles};
use super::{DaemonHost, Hosted};
use crate::agent::{ToolBox, ToolInvocation};
use crate::chat::ChatSession;
use crate::llm::{ToolCall, Turn};
use crate::tools::ToolDef;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// **The tool a teammate creates a backend with** (lot 10d2b, 30 November 2026), offered to every step.
pub(crate) fn create_backend_tool_def() -> ToolDef {
    ToolDef {
        name: CREATE_BACKEND.into(),
        description: "Create a backend from a shipped template under a new name, served at once. Discover templates and read their contracts with backend_templates first. A \
                      name already taken is refused, never overwritten; a task creates a bounded number, said when reached. \
                      Gives its manifest and the id it is served under."
            .into(),
        parameters: json!({ "type": "object", "properties": {
            "template": { "type": "string", "description": "The shipped template (a folder of templates/backends)." },
            "name": { "type": "string", "description": "The new backend's name: lower case letters, digits, - and _." },
            "files": { "type": "array", "items": { "type": "string" }, "description": "Files of your tree (paths relative to it, e.g. pieces/export.xlsx) copied under the new backend's files/ — the client's data it is built for." } },
            "required": ["template", "name"], "additionalProperties": false }),
    }
}

/// Read-only discovery of the same delivered templates create_backend consumes.
fn backend_templates_tool_def() -> ToolDef {
    ToolDef {
        name: "backend_templates".into(),
        description: "Discover the shipped backend templates available to create_backend before creating anything. With no arguments list their names; query searches their names, manifests and README text. With template read a relative contract file (backend.json by default, README.md for documentation). No user configuration, workspace file or backend is opened.".into(),
        parameters: json!({"type":"object","properties":{
            "query":{"type":"string","description":"Search the delivered names, manifests and documentation."},
            "template":{"type":"string","description":"A name returned by discovery; read that template instead of searching."},
            "path":{"type":"string","description":"Contract file relative to that template's folder; defaults to backend.json. No absolute path or parent component."}
        },"additionalProperties":false}),
    }
}

/// Its name.
pub(crate) const CREATE_BACKEND: &str = "create_backend";

/// **The tool a graph's question is answered with** (Qc, 2 December 2026), offered to every step.
pub(crate) fn answer_question_tool_def() -> ToolDef {
    ToolDef {
        name: ANSWER_QUESTION.into(),
        description: "Answer a graph's question: `handle` is the one its call gave back with status question, `answer` one of \
                      its choices. The call resumes and gives its result, or its next question. An answer outside the \
                      choices is refused with their list."
            .into(),
        parameters: json!({ "type": "object", "properties": {
            "handle": { "type": "string", "description": "The question's handle." },
            "answer": { "description": "The answer, one of the question's choices when it has some." } },
            "required": ["handle", "answer"], "additionalProperties": false }),
    }
}

/// Its name.
pub(crate) const ANSWER_QUESTION: &str = "answer_question";

/// Les outils qui ont un repli sur les fichiers ; les autres disent « indisponible ».
pub(super) const FILE_TOOLS: [&str; 5] = ["read_file", "list_files", "grep_files", "edit_file", "search_code"];

impl DaemonHost {
    /// **Le pas d'un équipier** : le backend est pris pour lire ce que le tour en
    /// annonce (ses outils, son bus, son mode) ; s'il ne s'ouvre pas, le pas part en
    /// mode fichiers, sur le manifeste préparé seul (son modèle, `models.llm`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn run_teammate_turn(
        &self,
        hosted: &Arc<Hosted>,
        backend_id: &str,
        run_id: &str,
        session: &mut ChatSession,
        message: &str,
        annule: Arc<AtomicBool>,
        arrete_par: Arc<Mutex<Option<String>>>,
        step: &Step,
        empreinte: (Arc<Mutex<super::empreintes::Empreintes>>, usize),
    ) -> Result<Value, String> {
        let ouvert = self.with_backend(hosted, |b| {
            let declares = crate::declare::DeclarationTools { backend: b, inner: &crate::backend_tools::BackendTools { backend: b } };
            let outils = OutilsDuChat::de(b, &declares, true).with_imports(self.imported_tools(b, &hosted.id));
            (b.prepared(), b.mode_declarations(), b.bus_de_publication(), outils.tool_defs(), outils.ecrivent.clone())
        });
        let racine = self.taches.lock().unwrap_or_else(|p| p.into_inner()).get(&hosted.manifest).and_then(|t| t.workspace.as_ref().map(|w| w.racine.clone()));
        let files = racine.map(|root| FileTools { root });
        let (prepared, mode, bus, mut defs, ecrivent, hors_ligne) = match ouvert {
            Ok((p, m, bus, defs, ecrivent)) => (p, m, Some(bus), defs, ecrivent, None),
            Err(cause) => {
                let p = crate::backend::PreparedBackend::load(&hosted.manifest)
                    .map_err(|e| format!("le backend ne s'ouvre pas ({cause}), et son manifeste ne se lit pas : {e}"))?;
                let defs = if files.is_some() { FileTools::defs() } else { Vec::new() };
                (Arc::new(p), Default::default(), None, defs, HashSet::from(["edit_file".to_string()]), Some(cause))
            }
        };
        // Every step may create a backend, bounded per task (lot 10d2b).
        if !defs.iter().any(|d| d.name == CREATE_BACKEND) {
            defs.push(create_backend_tool_def());
        }
        // Every step may answer a graph's question (Qc).
        if !defs.iter().any(|d| d.name == ANSWER_QUESTION) {
            defs.push(answer_question_tool_def());
        }
        // The tools of the backends this task created, by name (the data demo's lot A).
        self.defs_with_created_backends(&step.files, &mut defs);
        let notice = prepared.manifest.teammate.clone().unwrap_or_default().tool_wait_notice_s;
        let etanche = Etanche {
            host: self,
            hosted: hosted.clone(),
            defs,
            files,
            hors_ligne,
            notice: Duration::from_secs(notice),
            boite: step.files.clone(),
            repli: Mutex::new(Vec::new()),
            empreinte,
            bus: bus.clone(),
            run: run_id.to_string(),
        };
        let tour = Tour { prepared, mode, dans_une_tache: true, bus, boite: &etanche, ecrivent: &ecrivent, repli: Some(&etanche.repli) };
        self.run_chat_turn(tour, backend_id, &hosted.manifest, run_id, session, message, annule, arrete_par, Some(step))
    }
}

/// **A call that waits says so** (19 November 2026): past `notice`, `on_notice` runs once (the
/// teammate's mailbox line) and `Waiting {run, cause: "tool", what, since_ms}` goes on the bus; when
/// the call returns after it, `Resumed {run, cause, waited_ms}`. Never at each turn of a loop, and the
/// call is never abandoned. Shared by a teammate's step ([`Etanche`]) and a turn of the chat.
pub(super) fn say_the_wait<T>(notice: Duration, bus: Option<&crate::events::EventBus>, run: &str, tool: &str, on_notice: impl Fn() + Sync, f: impl FnOnce() -> T) -> T {
    let fini = AtomicBool::new(false);
    // Set once the call has said it waits: only then does its end say `Resumed`.
    let attendu = AtomicBool::new(false);
    let depart = Instant::now();
    let r = std::thread::scope(|sc| {
        sc.spawn(|| {
            while !fini.load(Ordering::SeqCst) {
                if depart.elapsed() >= notice {
                    on_notice();
                    if let Some(bus) = bus {
                        attendu.store(true, Ordering::SeqCst);
                        bus.emit(crate::events::Event::Waiting { run: run.to_string(), cause: "tool".into(), what: tool.to_string(), since_ms: depart.elapsed().as_millis() as u64, wait_ms: None });
                    }
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        let r = f();
        fini.store(true, Ordering::SeqCst);
        r
    });
    // The watcher has returned with the scope: a `Waiting` it emitted is already on the bus.
    if attendu.load(Ordering::SeqCst) {
        if let Some(bus) = bus {
            bus.emit(crate::events::Event::Resumed { run: run.to_string(), cause: "tool".into(), waited_ms: depart.elapsed().as_millis() as u64 });
        }
    }
    r
}

/// **La boîte d'outils étanche** d'un pas : le backend pris à chaque appel, le repli
/// sur les fichiers quand il manque.
pub(super) struct Etanche<'a> {
    host: &'a DaemonHost,
    hosted: Arc<Hosted>,
    defs: Vec<ToolDef>,
    files: Option<FileTools>,
    /// La cause, quand le backend ne s'est pas ouvert au départ du pas.
    hors_ligne: Option<String>,
    notice: Duration,
    boite: TeammateFiles,
    /// Les replis de ce pas, pour le journal du run.
    pub repli: Mutex<Vec<String>>,
    /// **L'empreinte de lecture de la conversation et le numéro du tour** : un pas d'équipier
    /// garde la même garde qu'un tour du chat (replace_lines exige d'avoir lu, une empreinte
    /// périmée refuse). Sans elle, un `replace_lines` sans lecture écrivait (15 novembre 2026).
    empreinte: (Arc<Mutex<super::empreintes::Empreintes>>, usize),
    /// The bus of the backend and the run of the turn, for `Waiting` and `Resumed` (19 November
    /// 2026): a call past the notice says so on the bus as well as in the mailbox.
    bus: Option<crate::events::EventBus>,
    run: String,
}

impl Etanche<'_> {
    /// L'appel par le backend, sous son verrou de lecture pour cet appel seul ; un
    /// appel qui dure au-delà du délai annoncé le dit dans la boîte, et continue.
    fn par_le_backend(&self, call: &ToolCall, f: impl FnOnce(&OutilsDuChat) -> Turn) -> Turn {
        if let Some(cause) = &self.hors_ligne {
            return self.repli_sur_fichiers(call, cause);
        }
        let r = say_the_wait(
            self.notice,
            self.bus.as_ref(),
            &self.run,
            &call.name,
            || {
                let _ = self.boite.append(
                    "host",
                    "report",
                    None,
                    // For the model too, which reads the mailbox at its frontier: in English.
                    &the_waiting_line(&call.name, self.notice.as_secs()),
                );
            },
            || {
                // The teammate's sandbox is the session's: its agent's granted roots, the v1 defaults, the protected
                // folders (it went straight to the backend, and a granted root was never mounted for it).
                crate::backend::with_call_sandbox(self.host.call_sandbox_for(&self.hosted.id), || self.host.with_backend(&self.hosted, |b| {
                    let outils = crate::backend_tools::BackendTools { backend: b };
                    let declares = crate::declare::DeclarationTools { backend: b, inner: &outils };
                    let du_chat = OutilsDuChat::de(b, &declares, true).avec_empreinte(self.empreinte.0.clone(), self.empreinte.1, b.prepared().workspace_root()).avec_les_vues(self.host.vues_de(&self.hosted.id)).with_imports(self.host.imported_tools(b, &self.hosted.id));
                    f(&du_chat)
                }))
            },
        );
        match r {
            Ok(turn) => turn,
            Err(cause) => self.repli_sur_fichiers(call, &cause),
        }
    }

    /// **Le repli** : les outils de fichiers sur le worktree de la tâche, en le
    /// disant ; les autres, « indisponible » avec la cause. Jamais une panne du pas.
    fn repli_sur_fichiers(&self, call: &ToolCall, cause: &str) -> Turn {
        self.repli.lock().unwrap_or_else(|p| p.into_inner()).push(format!("{} : {cause}", call.name));
        let texte = match (&self.files, FILE_TOOLS.contains(&call.name.as_str())) {
            (Some(files), true) => {
                let args: Value = serde_json::from_str(&call.arguments).unwrap_or(Value::Null);
                match files.call(&call.name, &args) {
                    Ok(t) => format!("index indisponible : repli sur les fichiers ({cause})\n{t}"),
                    Err(e) => json!({ "error": e, "fallback": format!("index indisponible : repli sur les fichiers ({cause})") }).to_string(),
                }
            }
            _ => json!({ "ok": false, "unavailable": format!("« {} » demande l'index, indisponible : {cause}", call.name) }).to_string(),
        };
        Turn::tool_result(&call.id, &call.name, texte)
    }
}

impl Etanche<'_> {
    #[cfg(feature = "code")]
    fn origin_created_read_tool(&self) -> Result<Option<ToolDef>,String> {
        let current = self.host.with_backend(&self.hosted, |b| {
            crate::agent::ToolBox::tool_defs(&crate::backend_tools::BackendTools {backend:b})
                .into_iter().find(|d| d.name == "invoke_created_tool")
        })?;
        // Keep initial imported/host names reserved too; an unavailable origin
        // never lends its namespace to the dispatcher as a fallback.
        Ok(current.or_else(||self.defs.iter().find(|d|d.name=="invoke_created_tool").cloned()))
    }

    #[cfg(feature = "code")]
    fn created_read_authority(&self) -> Result<crate::dataflow::invocation_nodes::InvocationAuthority,String> {
        self.host.with_backend(&self.hosted, |b| {
            let scope=self.bus.as_ref().map(|bus|bus.scope().clone())
                .unwrap_or_else(||b.bus_de_publication().scope().clone());
            crate::dataflow::invocation_nodes::InvocationAuthority {
                manifest:b.prepared().manifest_path().to_path_buf(),policy:Default::default(),scope
            }
        })
    }
}

impl Etanche<'_> {
    /// `create_backend`, served by the host for this task: bounded, and said in its mailbox.
    fn create_a_backend(&self, call: &ToolCall) -> Option<Turn> {
        #[cfg(feature = "code")]
        if call.name == "invoke_created_tool" && matches!(self.origin_created_read_tool(), Ok(None)) {
            let result=self.created_read_authority().and_then(|authority| {
                let args=serde_json::from_str(&call.arguments).map_err(|e|format!("invocation invalide : {e}"))?;
                self.host.invoke_created_read(&self.boite,&authority,args,&self.run)
            });
            return Some(match result {
                Ok(value)=>crate::backend_tools::turn_from_answer(call,value),
                Err(error)=>Turn::tool_result(&call.id,&call.name,json!({"ok":false,"error":error}).to_string()),
            });
        }
        if call.name == "backend_templates" {
            let result = (|| -> Result<Value, String> {
                let args: Value = serde_json::from_str(&call.arguments).map_err(|e| e.to_string())?;
                let params = args.as_object().ok_or("backend_templates: expected an object")?;
                for (key,value) in params {
                    if !["query","template","path"].contains(&key.as_str()) || !value.is_string() {
                        return Err(format!("backend_templates: unknown argument or non-string {key}"));
                    }
                }
                crate::code_tree::backend_templates(args["query"].as_str(),args["template"].as_str(),args["path"].as_str())
            })();
            let response = match result {
                Ok(mut value) => { value["ok"] = json!(true); value },
                Err(error) => json!({"ok":false,"error":error}),
            };
            return Some(Turn::tool_result(&call.id,&call.name,response.to_string()));
        }
        if call.name == ANSWER_QUESTION {
            let args: Value = serde_json::from_str(&call.arguments).unwrap_or(Value::Null);
            return Some(Turn::tool_result(&call.id, &call.name, self.host.answer_question_call(&args).to_string()));
        }
        if call.name != CREATE_BACKEND {
            return None;
        }
        let args: Value = serde_json::from_str(&call.arguments).unwrap_or(Value::Null);
        let rendu = match (args["template"].as_str(), args["name"].as_str()) {
            (Some(t), Some(n)) => match {
                let pieces: Vec<String> = args["files"].as_array().into_iter().flatten().filter_map(|f| f.as_str().map(str::to_string)).collect();
                self.host.create_backend_for_task_with(&self.boite, t, n, self.files.as_ref().map(|f| f.root.as_path()), &pieces)
            } {
                Ok(v) => json!({ "ok": true, "result": v }),
                Err(e) => json!({ "ok": false, "error": e }),
            },
            _ => json!({ "ok": false, "error": "create_backend: « template » and « name » are expected" }),
        };
        Some(Turn::tool_result(&call.id, &call.name, rendu.to_string()))
    }
}

impl ToolBox for Etanche<'_> {
    fn call(&self, call: &ToolCall) -> Turn {
        if let Some(t) = self.host.call_on_created_backend(&self.boite, call) {
            return t;
        }
        if let Some(t) = self.create_a_backend(call) {
            return t;
        }
        self.par_le_backend(call, |o| o.call(call))
    }
    fn call_in(&self, call: &ToolCall, run: &str) -> Turn {
        if let Some(t) = crate::events::pendant_le_run(run, || self.host.call_on_created_backend(&self.boite, call)) {
            return t;
        }
        if let Some(t) = self.create_a_backend(call) {
            return t;
        }
        self.par_le_backend(call, |o| o.call_in(call, run))
    }
    fn call_with(&self, call: &ToolCall, run: &str, inv: &ToolInvocation) -> Turn {
        if let Some(t) = crate::events::pendant_le_run(run, || self.host.call_on_created_backend(&self.boite, call)) {
            return t;
        }
        if let Some(t) = self.create_a_backend(call) {
            return t;
        }
        self.par_le_backend(call, |o| o.call_with(call, run, inv))
    }
    fn tool_defs(&self) -> Vec<ToolDef> {
        // A step can create a backend between two model generations. Reuse the
        // same task-scoped facade as at step preparation, without rebuilding
        // the step or lending a backend created by another task.
        let mut defs = self.defs.clone();
        if !defs.iter().any(|d| d.name == "backend_templates") {
            defs.push(backend_templates_tool_def());
        }
        self.host.defs_with_created_backends(&self.boite, &mut defs);
        #[cfg(feature = "code")]
        match self.origin_created_read_tool() {
            Ok(Some(def)) => {
                defs.retain(|d|d.name != "invoke_created_tool");
                defs.push(def);
            },
            Ok(None) => match self.created_read_authority() {
                Ok(authority) => if let Some(def) = self.host.created_read_tool_def(&self.boite,&authority) { defs.push(def); },
                Err(e) => eprintln!("[équipier] autorité de lecture indisponible : {e}"),
            },
            Err(e) => eprintln!("[équipier] espace des noms de l'origine indisponible : {e}"),
        }
        defs
    }
}

/// **Les outils de fichiers sans index**, sur le worktree de la tâche : les mêmes
/// noms et paramètres que les graphes du gabarit `code` (`read`, `list`, `grep`,
/// `edit`, `search_workspace`), un texte pour le modèle, les chemins confinés à la
/// racine.
pub(super) struct FileTools {
    pub root: PathBuf,
}

/// Les dossiers qu'un parcours ne visite pas.
const IGNORES: [&str; 4] = [".git", "target", "node_modules", ".rag3weaver"];

impl FileTools {
    pub(super) fn defs() -> Vec<ToolDef> {
        let def = |name: &str, description: &str, parameters: Value| ToolDef { name: name.into(), description: description.into(), parameters };
        vec![
            def(
                "read_file",
                "Lire un fichier du worktree par tranche de lignes numérotées (index indisponible : lecture directe des fichiers).",
                json!({ "type": "object", "properties": {
                    "path": { "type": "string", "description": "Chemin relatif au projet." },
                    "offset": { "type": "integer", "description": "Première ligne (1-based)." },
                    "limit": { "type": "integer", "description": "Lignes au plus (plafond 2000)." },
                    "format": { "type": "string", "enum": ["markdown", "brut"] } }, "required": ["path"] }),
            ),
            def(
                "list_files",
                "Lister le worktree sous un préfixe, comme ls (index indisponible : parcours direct) : par défaut les fichiers du dossier et ses sous-dossiers, chacun avec son nombre de fichiers. La première ligne résume : fichiers et dossiers comptés, plage montrée, et la suite à demander.",
                json!({ "type": "object", "properties": {
                    "path_prefix": { "type": "string" },
                    "depth": { "type": "string", "description": "Niveaux listés : 1 (le défaut) le dossier et ses sous-dossiers, un entier n, ou `all` pour tous les fichiers." },
                    "offset": { "type": "integer", "description": "Lignes sautées : la page suivante commence à l'offset que donne la première ligne." },
                    "limit": { "type": "integer", "description": "Lignes par page, dossiers puis fichiers (plafond 2000)." } } }),
            ),
            def(
                "grep_files",
                "Chercher une expression régulière dans les fichiers du worktree (index indisponible : parcours direct).",
                json!({ "type": "object", "properties": {
                    "pattern": { "type": "string", "description": "Expression régulière (syntaxe Rust regex)." },
                    "path_prefix": { "type": "string" }, "extension": { "type": "string" },
                    "max_results": { "type": "integer" }, "context_lines": { "type": "integer" } }, "required": ["pattern"] }),
            ),
            def(
                "edit_file",
                "Modifier un fichier du worktree : remplacer un passage unique (old → new), ou écrire le fichier entier (content). L'index se mettra à jour au retour du backend.",
                json!({ "type": "object", "properties": {
                    "path": { "type": "string" }, "old": { "type": "string" }, "new": { "type": "string" },
                    "content": { "type": "string" }, "expected_hash": { "type": "string" } }, "required": ["path"] }),
            ),
            def(
                "search_code",
                "Chercher des mots dans les fichiers du worktree (index indisponible : un grep des mots de la requête, classé par mots trouvés).",
                json!({ "type": "object", "properties": {
                    "query": { "type": "string" }, "scope": { "type": "string" } }, "required": ["query"] }),
            ),
        ]
    }

    /// Le chemin d'un argument, sous la racine : ni absolu, ni `..`.
    fn chemin(&self, rel: &str) -> Result<PathBuf, String> {
        let p = Path::new(rel.trim_start_matches("./"));
        if p.is_absolute() || p.components().any(|c| !matches!(c, Component::Normal(_) | Component::CurDir)) {
            return Err(format!("« {rel} » sort du worktree de la tâche : un chemin relatif, sans ..")); 
        }
        Ok(self.root.join(p))
    }

    /// Les fichiers sous un préfixe, triés, chemins relatifs.
    fn fichiers(&self, prefixe: &str) -> Vec<String> {
        let mut v = Vec::new();
        let mut pile = vec![self.root.clone()];
        while let Some(d) = pile.pop() {
            let Ok(lecture) = std::fs::read_dir(&d) else { continue };
            for e in lecture.flatten() {
                let p = e.path();
                let nom = e.file_name().to_string_lossy().to_string();
                if p.is_dir() {
                    if !IGNORES.contains(&nom.as_str()) {
                        pile.push(p);
                    }
                } else if let Ok(rel) = p.strip_prefix(&self.root) {
                    let rel = rel.to_string_lossy().replace('\\', "/");
                    if rel.starts_with(prefixe) {
                        v.push(rel);
                    }
                }
            }
        }
        v.sort();
        v
    }

    pub(super) fn call(&self, name: &str, a: &Value) -> Result<String, String> {
        let s = |k: &str| a[k].as_str().unwrap_or_default().to_string();
        let n = |k: &str, defaut: u64, plafond: u64| a[k].as_u64().unwrap_or(defaut).min(plafond) as usize;
        match name {
            "read_file" => {
                let path = s("path");
                let texte = std::fs::read_to_string(self.chemin(&path)?).map_err(|e| format!("{path} : {e}"))?;
                let empreinte = crate::hash::content_hash(&texte);
                if s("format") == "brut" {
                    return Ok(json!({ "path": path, "content": texte, "content_hash": empreinte }).to_string());
                }
                let lignes: Vec<&str> = texte.lines().collect();
                let debut = n("offset", 1, u64::MAX).max(1);
                let fin = (debut - 1 + n("limit", 200, 2000)).min(lignes.len());
                let mut sortie = format!("# {path} — lignes {debut}–{fin} sur {} (content_hash {empreinte})\n", lignes.len());
                for (i, l) in lignes.iter().enumerate().take(fin).skip(debut - 1) {
                    sortie.push_str(&format!("{:>5}│ {l}\n", i + 1));
                }
                if fin < lignes.len() {
                    sortie.push_str(&format!("… la suite : offset {}\n", fin + 1));
                }
                Ok(sortie)
            }
            // The same contract as the `list` graph (2 December 2026): depth, offset, and the same first line.
            "list_files" => {
                let depth = match a.get("depth").filter(|v| !v.is_null()) {
                    Some(d) => crate::listing::parse_list_depth(d)?,
                    None => crate::listing::DEFAULT_LIST_DEPTH,
                };
                let page = crate::listing::ListPage { offset: n("offset", 0, u64::MAX), limit: n("limit", 200, 2000), depth };
                let prefixe = s("path_prefix");
                let mut liste = crate::listing::list_page_of(
                    self.fichiers(""),
                    Some(prefixe.as_str()).filter(|p| !p.is_empty()),
                    page,
                    self.root.display().to_string(),
                );
                for e in &mut liste.entries {
                    e.lines = Some(std::fs::read_to_string(self.root.join(&e.path)).map(|t| t.lines().count()).unwrap_or(0));
                }
                Ok(liste.to_markdown())
            }
            "grep_files" => self.grep(&s("pattern"), &s("path_prefix"), &s("extension"), n("max_results", 50, 500), n("context_lines", 0, 5)),
            "edit_file" => self.edit(&s("path"), &s("old"), &s("new"), a.get("content").and_then(Value::as_str), &s("expected_hash")),
            "search_code" => self.search(&s("query"), &s("scope")),
            autre => Err(format!("« {autre} » n'a pas de repli sur les fichiers")),
        }
    }

    #[cfg(feature = "code")]
    fn grep(&self, motif: &str, prefixe: &str, extension: &str, max: usize, contexte: usize) -> Result<String, String> {
        let re = regex::Regex::new(motif).map_err(|e| format!("expression illisible : {e}"))?;
        let mut trouves = Vec::new();
        let mut total = 0usize;
        for f in self.fichiers(prefixe) {
            if !extension.is_empty() && !f.ends_with(&format!(".{extension}")) {
                continue;
            }
            let Ok(texte) = std::fs::read_to_string(self.root.join(&f)) else { continue };
            let lignes: Vec<&str> = texte.lines().collect();
            for (i, l) in lignes.iter().enumerate() {
                if re.is_match(l) {
                    total += 1;
                    if trouves.len() < max {
                        let (de, a) = (i.saturating_sub(contexte), (i + contexte + 1).min(lignes.len()));
                        let bloc: Vec<String> = (de..a).map(|j| format!("{f}:{}: {}", j + 1, lignes[j])).collect();
                        trouves.push(bloc.join("\n"));
                    }
                }
            }
        }
        Ok(format!("{total} ligne(s) trouvée(s), {} rendue(s)\n{}", trouves.len(), trouves.join("\n")))
    }

    #[cfg(not(feature = "code"))]
    fn grep(&self, _: &str, _: &str, _: &str, _: usize, _: usize) -> Result<String, String> {
        Err("cet hôte est bâti sans la feature `code` : pas de grep de repli".into())
    }

    fn edit(&self, path: &str, old: &str, new: &str, content: Option<&str>, attendue: &str) -> Result<String, String> {
        let p = self.chemin(path)?;
        let avant = std::fs::read_to_string(&p).ok();
        if !attendue.is_empty() {
            let vue = avant.as_deref().map(crate::hash::content_hash).unwrap_or_default();
            if vue != attendue {
                return Err(format!("fichier changé depuis la lecture : {path} (empreinte {vue}, attendue {attendue}) ; relisez-le avant d'éditer"));
            }
        }
        let apres = match content {
            Some(c) if !c.is_empty() || old.is_empty() => {
                if !old.is_empty() {
                    return Err("content et old/new s'excluent".into());
                }
                c.to_string()
            }
            _ => {
                let texte = avant.ok_or_else(|| format!("{path} n'existe pas : écrivez-le entier par content"))?;
                match texte.matches(old).count() {
                    1 => texte.replacen(old, new, 1),
                    0 => return Err(format!("le passage à remplacer n'est pas dans {path} ; relisez-le")),
                    k => return Err(format!("le passage à remplacer est {k} fois dans {path} : élargissez-le pour qu'il soit unique")),
                }
            }
        };
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(&p, &apres).map_err(|e| format!("{path} : {e}"))?;
        Ok(format!("édité : {path} (content_hash {}) ; l'index se mettra à jour quand le backend reviendra", crate::hash::content_hash(&apres)))
    }

    /// Un grep des mots de la requête (trois lettres au moins, sans la casse), les
    /// fichiers classés par le nombre de mots distincts trouvés : le signal
    /// `grep_repli`, dit en tête.
    fn search(&self, requete: &str, scope: &str) -> Result<String, String> {
        let mots: Vec<String> = requete.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|m| m.chars().count() >= 3).map(str::to_lowercase).collect();
        if mots.is_empty() {
            return Err("la requête n'a aucun mot de trois lettres ou plus".into());
        }
        let prefixes: Vec<&str> = scope.split('|').map(str::trim).filter(|s| !s.is_empty()).collect();
        let mut classes: Vec<(usize, String, Vec<String>)> = Vec::new();
        for f in self.fichiers("") {
            if !prefixes.is_empty() && !prefixes.iter().any(|p| f.starts_with(p)) {
                continue;
            }
            let Ok(texte) = std::fs::read_to_string(self.root.join(&f)) else { continue };
            let bas = texte.to_lowercase();
            let vus = mots.iter().filter(|m| bas.contains(m.as_str())).count();
            if vus == 0 {
                continue;
            }
            let lignes: Vec<String> = texte
                .lines()
                .enumerate()
                .filter(|(_, l)| {
                    let l = l.to_lowercase();
                    mots.iter().any(|m| l.contains(m.as_str()))
                })
                .take(3)
                .map(|(i, l)| format!("  {}: {}", i + 1, l.trim()))
                .collect();
            classes.push((vus, f, lignes));
        }
        classes.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut sortie = format!("signal : grep_repli — {} fichier(s), les mots : {}\n", classes.len(), mots.join(", "));
        for (vus, f, lignes) in classes.iter().take(20) {
            sortie.push_str(&format!("- {f} ({vus}/{} mots)\n{}\n", mots.len(), lignes.join("\n")));
        }
        Ok(sortie)
    }
}

/// **The mailbox line of a call that waits** (for the model too, which reads the mailbox at its frontier: in English).
/// Its cause as far as the host can say: a command still running for `run_command` and `wait_output` (the night's
/// essays of 21 Nov. 2026: `cargo check` was said to wait for an index), an index holding the write for the others.
pub(crate) fn the_waiting_line(tool: &str, secs: u64) -> String {
    let cause = match tool {
        "run_command" | "wait_output" => "the command is still running",
        _ => "an index is probably holding the write",
    };
    format!("\"{tool}\" has been waiting for {secs} s ({cause}); the call goes on, nothing is abandoned")
}

/// **The fallback without an index follows `list_files`'s contract** (2 December 2026): the same tool name, so the same
/// depth (1 by default, an integer, `all`; 0 refused), the same `offset`, and the same first line.
#[cfg(test)]
mod list_files_fallback_tests {
    use super::FileTools;
    use serde_json::json;

    #[test]
    fn the_fallback_list_files_lists_like_ls_and_pages_with_the_same_first_line() {
        let d = tempfile::tempdir().unwrap();
        for i in 1..=3 {
            let dir = d.path().join(format!("docs/d{i}"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("a.md"), "# a\n").unwrap();
            std::fs::write(dir.join("b.md"), "# b\nsecond\n").unwrap();
        }
        let tools = FileTools { root: d.path().to_path_buf() };
        let first = |t: &str| t.lines().next().unwrap_or("").to_string();
        let docs = tools.call("list_files", &json!({"path_prefix": "docs/"})).unwrap();
        assert_eq!(first(&docs), "6 files in 3 folders under `docs/` · depth 1: 3 folders and 0 files · showing 1–3 of 3", "{docs}");
        assert!(docs.contains("- `docs/d1/` — 2 files"), "{docs}");
        let page = tools.call("list_files", &json!({"path_prefix": "docs/", "depth": "all", "limit": 2, "offset": 2})).unwrap();
        assert_eq!(first(&page), "6 files in 3 folders under `docs/` · depth all: 6 files · showing 3–4 of 6 · truncated — next: offset=4", "{page}");
        assert!(page.contains("- `docs/d2/a.md` (1 lines)") && page.contains("- `docs/d2/b.md` (2 lines)"), "{page}");
        let zero = tools.call("list_files", &json!({"depth": 0})).unwrap_err();
        assert!(zero.contains("`all`"), "{zero}");
    }
}

#[cfg(all(test, unix, feature = "code"))]
#[path = "created_backend_call_tests.rs"]
mod created_backend_call_tests;

#[cfg(all(test, unix, feature = "code", feature = "rag3db-native"))]
#[path = "delegated_created_backend_tests.rs"]
mod delegated_created_backend_tests;
#[cfg(all(test, unix, feature = "code"))]
#[path = "created_declared_reads_tests.rs"]
mod created_declared_reads_tests;

/// Test-bench collector binds the existing task toolbox, never a target Backend.call.
#[cfg(all(test, feature="code", feature="rag3db-native", feature="openai-llm", feature="navigateur", target_os="linux"))]
pub(super) fn collector_task_call(host:&DaemonHost, task_id:&str, files:TeammateFiles, call:&ToolCall, run:&str)->Result<(Vec<ToolDef>,Turn),String>{
    let hosted=host.hosted_by_id(task_id)?;
    let (defs,bus)=host.with_backend(&hosted,|b|{
        let inner=crate::backend_tools::BackendTools{backend:b};let declared=crate::declare::DeclarationTools{backend:b,inner:&inner};
        let tools=OutilsDuChat::de(b,&declared,true).with_imports(host.imported_tools(b,&hosted.id));
        let defs=tools.tool_defs();let bus=b.bus_de_publication();(defs,bus)
    })?;
    let tools=Etanche{host,hosted,defs,files:None,hors_ligne:None,notice:Duration::from_secs(60),boite:files,repli:Mutex::new(Vec::new()),empreinte:(Arc::new(Mutex::new(Default::default())),0),bus:Some(bus),run:run.into()};
    let offered=tools.tool_defs();
    let invocation=ToolInvocation{handle:format!("#{}",call.id),bus:None,inbox:task_id.into(),scope:Arc::new(crate::agent::RunScope::default()),directory:None};
    Ok((offered,tools.call_with(call,run,&invocation)))
}
