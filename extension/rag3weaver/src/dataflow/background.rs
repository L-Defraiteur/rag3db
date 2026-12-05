//! **Lancer un graphe en fond** (page
//! `docs/12-octobre-2026-recherche/03-lancer-en-fond.md`) : la primitive de
//! l'exécuteur ([`DataflowRuntime::spawn`]) et le registre des runs vivants
//! ([`Registry`], dont [`Registry::alive`] est le `--qui` du graphe).
//!
//! Un run lancé tourne sur un fil à lui, hors de tout `thread::scope`, sous
//! l'exécuteur concurrent (le seul où l'annulation atteint chaque nœud). Sa
//! référence est rendue tout de suite ; sa fin est écrite **une fois** dans
//! la boîte de son appelant, signée `outil #<poignée>` comme les outils en
//! fond de la boucle d'agent, et dite sur le bus (`RunFinished` et sa cause).
//! Il survit à son parent, sauf [`Tie::WithParent`].

use std::any::Any;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::graph::DataflowGraph;
use super::concurrent::Outer;
use super::node::{CancelCause, CancelToken, Stopped};
use super::port::{PortKind, PortValue};
pub use super::stream::{TryRecv, TrySend};
use super::stream::{ChannelId, StreamHub, WorkerId};
use super::runtime::{DataflowOutput, DataflowRuntime};
use super::services::ServiceRegistry;

/// La clé de service d'un registre propre (les tests) ; sans elle, le
/// registre du processus.
pub const BACKGROUND_SERVICE: &str = "background";

/// La clé de service de l'annuaire (posée par la boucle d'agent).
pub use crate::directory::DIRECTORY_SERVICE;

/// **Les causes d'arrêt** (page 12-octobre-2026-recherche/05, §2.4), en
/// identifiants : la trace (`RunFinished.cause`), le message de fin et `--qui`
/// les disent telles quelles.
pub mod cause {
    /// L'arrêt demandé par son parent ou son appelant (`Registry::cancel`).
    pub const REQUESTED: &str = "requested";
    /// Le parent d'un enfant lancé `WithParent` a fini ou a été annulé.
    pub const PARENT_FINISHED: &str = "parent_finished";
    /// La durée, puis la grâce, sont passées.
    pub const TIMEOUT: &str = "timeout";
    /// L'hôte s'arrête (`Registry::cancel_all`).
    pub const HOST_STOPPED: &str = "host_stopped";
}

/// Ce qui tourne en fond.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Une commande (`run` en fond, chantier A).
    Command,
    /// Un graphe ([`DataflowRuntime::spawn`]).
    Graph,
    /// A question a graph puts (`AskNode`, 29 November 2026), open until it is answered or its delay passes.
    Question,
}

/// Une ligne du `--qui` : un run vivant.
#[derive(Debug, Clone)]
pub struct Alive {
    pub kind: Kind,
    pub handle: String,
    pub run: String,
    pub parent: Option<String>,
    pub caller: Option<String>,
    pub tool: String,
    /// Les premiers caractères du message initial.
    pub message: String,
    pub age: Duration,
}

/// Une entrée du registre. Ce qui la fait vivre et ce qui l'arrête est donné
/// par celui qui l'inscrit : un fil de graphe, ou une commande.
pub(crate) struct Entry {
    pub(crate) kind: Kind,
    pub(crate) run: String,
    pub(crate) parent: Option<String>,
    pub(crate) caller: Option<String>,
    pub(crate) tool: String,
    pub(crate) message: String,
    pub(crate) started: Instant,
    pub(crate) is_alive: Box<dyn Fn() -> bool + Send + Sync>,
    pub(crate) stop: Box<dyn Fn() + Send + Sync>,
    pub(crate) payload: Option<Arc<dyn Any + Send + Sync>>,
    /// Les poignées des flux d'un run lancé avec eux.
    live: Option<Live>,
    /// La cause de l'arrêt demandé, et qui l'a demandé ; la première gagne.
    cause: Mutex<Option<(String, String)>>,
    /// Unique in the process: tells apart two entries under the same handle, one after the other.
    id: u64,
}

impl Entry {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        kind: Kind,
        run: String,
        parent: Option<String>,
        caller: Option<String>,
        tool: String,
        message: String,
        is_alive: Box<dyn Fn() -> bool + Send + Sync>,
        stop: Box<dyn Fn() + Send + Sync>,
        payload: Option<Arc<dyn Any + Send + Sync>>,
    ) -> Self {
        static IDS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let id = IDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Self { kind, run, parent, caller, tool, message, started: Instant::now(), is_alive, stop, payload, live: None, cause: Mutex::new(None), id }
    }

    fn with_live(mut self, live: Option<Live>) -> Self {
        self.live = live;
        self
    }

    fn cause(&self) -> Option<(String, String)> {
        self.cause.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }
}

/// **Le registre des runs vivants**, par poignée (sans le `#`).
#[derive(Default)]
pub struct Registry {
    entries: Mutex<BTreeMap<String, Arc<Entry>>>,
    /// **The ends delivered, kept** (29 November 2026, `ListenNode`): by handle, with when, within the bounds of the
    /// declared table `dataflow/background_ends.json`; every reader reads them, none consumes them.
    ends: Mutex<std::collections::VecDeque<KeptEnd>>,
    /// **The handles given and not inscribed yet** (29 November 2026): two launches at the same level of a graph asked
    /// for a free handle at once and got the same one, a waiting node then reading one's end as the other's.
    reserved: Mutex<std::collections::HashSet<String>>,
}

/// An end kept: its handle, the run that launched it, when, and what was delivered.
struct KeptEnd {
    handle: String,
    parent: Option<String>,
    at: Instant,
    end: Value,
}

/// Who launched a handle, as a waiting node reads it: the run that launched it, or none known.
#[derive(Debug, Clone, PartialEq)]
pub enum Launcher {
    /// The run that launched it (`None`: launched outside a run).
    Run(Option<String>),
    /// No such handle is running or kept.
    Unknown,
}

/// The bounds of the ends kept: how many, how old (`dataflow/background_ends.json`, the user's copy in its place).
fn end_bounds() -> (usize, Duration) {
    static BOUNDS: OnceLock<(usize, Duration)> = OnceLock::new();
    *BOUNDS.get_or_init(|| {
        let config = crate::code_tree::Roots::of_user().ok().map(|r| r.config);
        let table = super::table_node::read_table("dataflow/background_ends.json", config.as_deref()).map(|(v, _)| v).unwrap_or_default();
        (table["keep"].as_u64().unwrap_or(512) as usize, Duration::from_secs(table["keep_seconds"].as_u64().unwrap_or(3600)))
    })
}

/// Le registre du processus.
pub fn registry() -> Arc<Registry> {
    static R: OnceLock<Arc<Registry>> = OnceLock::new();
    R.get_or_init(Default::default).clone()
}

/// Le registre des services, sinon celui du processus.
pub fn registry_of(services: &ServiceRegistry) -> Arc<Registry> {
    services.get::<Arc<Registry>>(BACKGROUND_SERVICE).cloned().unwrap_or_else(registry)
}

/// The registry of a node's services, else the process's.
pub fn registry_of_ctx(ctx: &super::node::NodeContext) -> Arc<Registry> {
    ctx.service::<Arc<Registry>>(BACKGROUND_SERVICE).cloned().unwrap_or_else(registry)
}

/// The handle without its `#`, nor the number of its question (`#q@17` → `q`).
fn bare(handle: &str) -> &str {
    let h = handle.trim_start_matches('#');
    match h.rsplit_once('@') {
        Some((name, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => h,
    }
}

/// The number of the question a handle names (`#q@17` → 17), when it ends by one.
fn numbered(handle: &str) -> Option<u64> {
    handle.rsplit_once('@').and_then(|(_, n)| n.bytes().all(|b| b.is_ascii_digit()).then(|| n.parse().ok()).flatten())
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, Arc<Entry>>> {
        self.entries.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Une poignée libre : `base`, ou `base-<n>` si elle est prise.
    pub(crate) fn free_handle(&self, base: &str) -> String {
        static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let base = bare(base);
        // Neither a living handle, nor one being inscribed, nor one whose end is kept: a waiting node would read the
        // other's end as its own. Chosen and reserved under one lock.
        let mut reserved = self.reserved.lock().unwrap_or_else(|p| p.into_inner());
        let taken = self.lock().contains_key(base) || reserved.contains(base) || self.kept(base).is_some();
        let handle = if taken { format!("{base}-{}", N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) } else { base.to_string() };
        reserved.insert(handle.clone());
        handle
    }

    /// Une poignée est-elle rangée (vivante ou finie) ? Le `#` de tête est
    /// facultatif, comme partout ici.
    pub fn contains(&self, handle: &str) -> bool {
        self.lock().contains_key(bare(handle))
    }

    pub(crate) fn insert(&self, handle: &str, entry: Entry) {
        self.lock().insert(bare(handle).to_string(), Arc::new(entry));
        self.reserved.lock().unwrap_or_else(|p| p.into_inner()).remove(bare(handle));
    }

    pub(crate) fn remove(&self, handle: &str) {
        self.lock().remove(bare(handle));
    }

    /// Keeps the end of `handle` (`{handle, statut, résultat | erreur, cause}`) with the run that launched it, within
    /// the declared bounds.
    pub(crate) fn keep_end(&self, handle: &str, parent: Option<String>, end: Value) {
        let (keep, age) = end_bounds();
        let mut ends = self.ends.lock().unwrap_or_else(|p| p.into_inner());
        ends.retain(|e| e.handle != bare(handle) && e.at.elapsed() <= age);
        ends.push_back(KeptEnd { handle: bare(handle).to_string(), parent, at: Instant::now(), end });
        while ends.len() > keep {
            ends.pop_front();
        }
    }

    fn kept(&self, handle: &str) -> Option<(Option<String>, Value)> {
        let (_, age) = end_bounds();
        let ends = self.ends.lock().unwrap_or_else(|p| p.into_inner());
        ends.iter().rev().find(|e| e.handle == bare(handle) && e.at.elapsed() <= age).map(|e| (e.parent.clone(), e.end.clone()))
    }

    /// **The end of `handle`, if kept, and whether it still lives — in one look**: the living held meanwhile, in the
    /// order of the closings (which keep the end, then leave the living, under the same lock), so that an end between
    /// two reads is never missed by both (2 December 2026).
    pub fn end_and_living(&self, handle: &str) -> (Option<Value>, bool) {
        let entries = self.lock();
        let living = entries.contains_key(bare(handle));
        let end = self.kept(handle).map(|(_, v)| v);
        drop(entries);
        (end, living)
    }

    /// **The end of `handle`, if it is kept**: read, not consumed.
    pub fn end_of(&self, handle: &str) -> Option<Value> {
        self.kept(handle).map(|(_, v)| v)
    }

    /// **Opens a question** (`AskNode`): a handle from `base`, living until it is answered or closed, launched by the run
    /// `parent`. Its `#handle`.
    pub fn open_question(&self, base: &str, parent: Option<String>, question: &str) -> String {
        let handle = self.free_handle(base);
        let entry = Entry::new(Kind::Question, format!("question:{handle}"), parent, None, "AskNode".into(), question.to_string(), Box::new(|| true), Box::new(|| {}), None);
        self.insert(&handle, entry);
        format!("#{handle}")
    }

    /// [`Self::open_question`] within `most` open questions of the run `parent`.
    pub fn open_question_within(&self, base: &str, parent: Option<String>, question: &str, most: usize) -> Result<String, String> {
        let open = self.lock().values().filter(|e| e.kind == Kind::Question && e.parent == parent).count();
        if open >= most {
            return Err(format!("{open} questions are already open for this execution, the most it may hold ({most})"));
        }
        Ok(self.open_question(base, parent, question))
    }

    /// Closes the question of `handle` with `end` (`{statut, résultat | erreur, …}`), kept as its end; `false` when it
    /// is not an open question.
    fn close_question(&self, handle: &str, end: Value) -> bool {
        self.close_question_if(handle, None, end)
    }

    /// [`Self::close_question`], only if its entry is the one of `token` when one is given — checked under the lock.
    fn close_question_if(&self, handle: &str, token: Option<u64>, mut end: Value) -> bool {
        // Its end kept before it leaves the living, the living held meanwhile (30 November 2026): a waiting node never
        // sees it neither living nor kept, which it would say lost. The living, then the ends: the order everywhere.
        let mut entries = self.lock();
        let parent = match entries.get(bare(handle)) {
            Some(e) if e.kind == Kind::Question && token.is_none_or(|t| e.id == t) => e.parent.clone(),
            _ => return false,
        };
        end["handle"] = json!(format!("#{}", bare(handle)));
        self.keep_end(handle, parent, end);
        entries.remove(bare(handle));
        true
    }

    /// **Stops `handle`, whatever it is** (a listening node's losers, 29 November 2026): an open question is closed as
    /// cancelled, any other launch cancelled by its cancellation token (a command with its process tree) — [`Self::cancel`].
    pub fn cancel_or_close(&self, handle: &str, cause: &str, by: Option<&str>) -> Result<(), String> {
        if self.close_question(handle, json!({ "statut": "annulé", "cause": cause })) {
            return Ok(());
        }
        self.cancel(handle, cause, by)
    }

    /// **The answer to the question of `handle`** (`AskNode`), by an agent: [`Self::answer_by`].
    pub fn answer(&self, handle: &str, answer: Value) -> Result<(), String> {
        self.answer_by(handle, answer, json!({ "kind": "agent" }))
    }

    /// **The answer to the question of `handle`, with its author** (`by`, set by the host from who answered, never read
    /// from a client), kept as its end: a listening node reads it, an accord gate reads who gave it.
    pub fn answer_by(&self, handle: &str, answer: Value, by: Value) -> Result<(), String> {
        // Its own question only: a handle that names its question's number is given to that question or refused.
        let token = numbered(handle);
        if self.close_question_if(handle, token, json!({ "statut": "terminé", "résultat": answer, "by": by })) {
            return Ok(());
        }
        if token.is_some() && self.question_token(handle).is_some() {
            return Err(format!(
                "{handle}: this question is no longer open — a later question took its handle, and your answer was not given to it"
            ));
        }
        Err(match self.end_of(handle) {
            Some(_) => format!("{handle}: this question has already been answered, or its delay has passed"),
            None => format!("{handle}: no question is open under this handle"),
        })
    }

    /// **Marks the kept end of `handle` with `mark`, once**: `true` the first time, `false` after, or without a kept end
    /// (an accord serves one application).
    pub fn consume_end_once(&self, handle: &str, mark: &str) -> bool {
        let mut ends = self.ends.lock().unwrap_or_else(|p| p.into_inner());
        match ends.iter_mut().rev().find(|e| e.handle == bare(handle)) {
            Some(e) if e.end.get(mark).is_none() => {
                e.end[mark] = json!(true);
                true
            }
            _ => false,
        }
    }

    /// Past its delay, the question of `handle` takes `default`, said as such; without one, it ends unanswered.
    pub fn close_unanswered(&self, handle: &str, default: Option<Value>) {
        self.close_unanswered_because(handle, default, None);
    }

    /// **Which question lives under `handle`**: a token of its entry, the same for as long as that question lives, and
    /// another for a question opened later under the same handle.
    pub fn question_token(&self, handle: &str) -> Option<u64> {
        self.lock().get(bare(handle)).filter(|e| e.kind == Kind::Question).map(|e| e.id)
    }

    /// [`Self::close_unanswered`], only if the question under `handle` is still the one of `token` (its delay's timer
    /// closes its own question, never one opened since under the same handle). Without a default, the question is
    /// lost at its deadline, not an execution failure; its explicit end is kept for the listener.
    pub fn close_unanswered_own(&self, handle: &str, token: u64, default: Option<Value>) {
        let end = match default {
            Some(d) => json!({ "statut": "terminé", "résultat": d, "défaut": true }),
            None => json!({ "statut": "perdu", "erreur": "no answer within the delay, and no default" }),
        };
        self.close_question_if(handle, Some(token), end);
    }

    /// [`Self::close_unanswered`], saying why when it is not the delay (`why`, for the report).
    pub fn close_unanswered_because(&self, handle: &str, default: Option<Value>, why: Option<&str>) {
        let mut end = match default {
            Some(d) => json!({ "statut": "terminé", "résultat": d, "défaut": true }),
            None => json!({ "statut": "échoué", "erreur": why.unwrap_or("no answer within the delay, and no default") }),
        };
        if let Some(w) = why {
            end["pourquoi"] = json!(w);
        }
        self.close_question(handle, end);
    }

    /// **Who launched `handle`**: the run of a living or a kept one, else unknown.
    pub fn launcher_of(&self, handle: &str) -> Launcher {
        if let Some(e) = self.lock().get(bare(handle)) {
            return Launcher::Run(e.parent.clone());
        }
        self.kept(handle).map_or(Launcher::Unknown, |(p, _)| Launcher::Run(p))
    }

    /// Ce qu'une entrée porte pour celui qui l'a inscrite (une commande en
    /// fond y range sa `Suivie`).
    pub fn payload<T: Send + Sync + 'static>(&self, handle: &str) -> Option<Arc<T>> {
        self.lock().get(bare(handle)).and_then(|e| e.payload.clone()).and_then(|p| p.downcast::<T>().ok())
    }

    fn find(&self, who: &str) -> Option<(String, Arc<Entry>)> {
        let entries = self.lock();
        if let Some(e) = entries.get(bare(who)) {
            return Some((bare(who).to_string(), e.clone()));
        }
        entries.iter().find(|(_, e)| e.run == who).map(|(h, e)| (h.clone(), e.clone()))
    }

    /// **Les runs vivants**, du plus ancien au plus récent : le `--qui`.
    pub fn alive(&self) -> Vec<Alive> {
        let entries: Vec<(String, Arc<Entry>)> = self.lock().iter().map(|(h, e)| (h.clone(), e.clone())).collect();
        let mut out: Vec<(Instant, Alive)> = entries
            .into_iter()
            .filter(|(_, e)| (e.is_alive)())
            .map(|(handle, e)| {
                (
                    e.started,
                    Alive {
                        kind: e.kind,
                        handle: format!("#{handle}"),
                        run: e.run.clone(),
                        parent: e.parent.clone(),
                        caller: e.caller.clone(),
                        tool: e.tool.clone(),
                        message: e.message.clone(),
                        age: e.started.elapsed(),
                    },
                )
            })
            .collect();
        out.sort_by_key(|(t, _)| *t);
        out.into_iter().map(|(_, a)| a).collect()
    }

    /// Le `--qui` en texte, une ligne par run vivant.
    pub fn qui(&self) -> String {
        let alive = self.alive();
        if alive.is_empty() {
            return "aucun run en fond".to_string();
        }
        alive
            .iter()
            .map(|a| {
                format!(
                    "{} {} ({}) · parent {} · appelant {} · {} · {:.1} s · « {} »",
                    a.handle,
                    a.run,
                    match a.kind {
                        Kind::Command => "commande",
                        Kind::Graph => "graphe",
                        Kind::Question => "question",
                    },
                    a.parent.as_deref().unwrap_or("—"),
                    a.caller.as_deref().unwrap_or("—"),
                    a.tool,
                    a.age.as_secs_f64(),
                    a.message
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Combien de runs de cet outil vivent.
    pub fn alive_of(&self, tool: &str) -> usize {
        self.lock().values().filter(|e| e.tool == tool && (e.is_alive)()).count()
    }

    /// **Arrête un run** désigné par sa poignée ou son run, avec sa cause.
    /// `by` (un run ou un nom) n'arrête que ses propres enfants : ceux dont il
    /// est le parent ou l'appelant ; `None` est l'hôte.
    pub fn cancel(&self, who: &str, cause: &str, by: Option<&str>) -> Result<(), String> {
        let Some((handle, e)) = self.find(who) else {
            return Err(format!("aucun run en fond « {who} »"));
        };
        if let Some(by) = by {
            if e.parent.as_deref() != Some(by) && e.caller.as_deref() != Some(by) {
                return Err(format!("#{handle} n'est pas un enfant de « {by} » : il n'est pas arrêté"));
            }
        }
        if !(e.is_alive)() {
            return Err(format!("#{handle} a déjà fini"));
        }
        e.cause
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get_or_insert_with(|| (cause.to_string(), by.unwrap_or("host").to_string()));
        (e.stop)();
        Ok(())
    }

    /// **Arrête un run au nom d'un tiers qui a l'autorité de l'hôte** (l'IDE,
    /// C4) : pas de contrôle de parenté, et `name` est dit comme auteur de
    /// l'arrêt (cause `requested`).
    pub fn cancel_on_behalf(&self, who: &str, name: &str) -> Result<(), String> {
        let Some((handle, e)) = self.find(who) else {
            return Err(format!("aucun run en fond « {who} »"));
        };
        if !(e.is_alive)() {
            return Err(format!("#{handle} a déjà fini"));
        }
        e.cause
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get_or_insert_with(|| (cause::REQUESTED.to_string(), name.to_string()));
        (e.stop)();
        Ok(())
    }

    /// Arrêté parce que son parent a fini ou a été annulé (`WithParent`).
    fn cancel_by_parent(&self, handle: &str) -> Result<(), String> {
        let Some((_, e)) = self.find(handle) else {
            return Err(format!("aucun run en fond « {handle} »"));
        };
        if !(e.is_alive)() {
            return Ok(());
        }
        let parent = e.parent.clone().unwrap_or_else(|| "parent".into());
        e.cause.lock().unwrap_or_else(|p| p.into_inner()).get_or_insert_with(|| (cause::PARENT_FINISHED.to_string(), parent));
        (e.stop)();
        Ok(())
    }

    /// **Les poignées des flux d'un run lancé**, pour son parent ou son
    /// appelant seulement : une boucle d'agent les reprend à chaque tour (un
    /// tour qui finit ne ferme rien).
    pub fn live(&self, who: &str, by: &str) -> Result<Live, String> {
        let Some((handle, e)) = self.find(who) else {
            return Err(format!("aucun run en fond « {who} »"));
        };
        if e.parent.as_deref() != Some(by) && e.caller.as_deref() != Some(by) {
            return Err(format!("#{handle} n'est pas un enfant de « {by} » : ses flux ne lui sont pas donnés"));
        }
        e.live.clone().ok_or_else(|| format!("#{handle} a été lancé sans flux"))
    }

    /// Note la cause d'une fin sans l'arrêter (l'entrée fermée à l'échéance).
    fn note_cause(&self, handle: &str, cause: &str, by: &str) {
        if let Some(e) = self.lock().get(bare(handle)) {
            e.cause.lock().unwrap_or_else(|p| p.into_inner()).get_or_insert_with(|| (cause.to_string(), by.to_string()));
        }
    }

    /// **L'hôte s'arrête** : tout ce qui vit est arrêté, cause `host_stopped`.
    pub fn cancel_all(&self) -> usize {
        let vivants = self.alive();
        vivants.iter().filter(|a| self.cancel(&a.handle, cause::HOST_STOPPED, None).is_ok()).count()
    }

    fn cause_of(&self, handle: &str) -> Option<(String, String)> {
        self.lock().get(bare(handle)).and_then(|e| e.cause())
    }
}

/// Le lien d'un run lancé à son parent.
#[derive(Clone, Default)]
pub enum Tie {
    /// Le défaut : le parent qui finit ou qui est annulé ne le touche pas.
    #[default]
    Detached,
    /// Annulé avec son parent (cause `parent`) : à l'annulation du parent
    /// (`cancel`), et à la fin de la portée de son run (`scope`, le run d'un
    /// agent) quand il en a une.
    WithParent { cancel: Option<CancelToken>, scope: Option<Arc<crate::agent::RunScope>> },
}

impl Tie {
    /// Lié au run du nœud `ctx` : son annulation, et la portée de son run si
    /// la boucle d'agent la donne (`run_scope`).
    pub fn with_parent_of(ctx: &super::node::NodeContext) -> Self {
        Tie::WithParent {
            cancel: Some(ctx.cancellation()),
            scope: ctx.service::<Arc<crate::agent::RunScope>>("run_scope").cloned(),
        }
    }
}

/// Les bornes que l'exécuteur tient (page 03, §2.5).
#[derive(Clone, Default)]
pub struct Limits {
    /// Au-delà, le run est annulé (cause `durée`). Un run à flux d'entrée voit
    /// d'abord son entrée fermée (il finit proprement), puis il est annulé
    /// après `grace` s'il n'a pas fini (page 12-octobre-2026-recherche/04).
    pub max_duration: Option<Duration>,
    /// Combien de runs de cet outil à la fois ; un de trop est refusé.
    pub max_alive: Option<usize>,
    /// Le délai entre l'entrée fermée à l'échéance et l'annulation (10 s par
    /// défaut) : un enfant pris dans un long appel au modèle ne lit pas son
    /// entrée.
    pub grace: Option<Duration>,
}

/// Le délai de grâce par défaut, entre l'entrée fermée et l'annulation.
pub const DEFAULT_GRACE: Duration = Duration::from_secs(10);

/// **Les flux d'un run lancé** (page 12-octobre-2026-recherche/04) : ce qui ne
/// doit rien perdre passe par un port, jamais par le bus.
#[derive(Clone, Default)]
pub struct Streams {
    /// L'entrée que l'appelant nourrit, `(nœud, port)` libre, de genre `Open` :
    /// le run vit tant qu'elle est ouverte.
    pub input: Option<(String, String)>,
    /// La sortie que l'appelant lit, `(nœud, port)` de flux.
    pub output: Option<(String, String)>,
}

/// **Le flux d'entrée d'un run lancé**, côté appelant. Ses clones partagent
/// tout : la chute d'une poignée ne ferme rien ; le flux se ferme par
/// [`LiveIn::close`], par l'annulation, par la durée, ou à la fin du run.
#[derive(Clone)]
pub struct LiveIn {
    hub: StreamHub<PortValue>,
    worker: WorkerId,
    chan: ChannelId,
    closed: Arc<std::sync::atomic::AtomicBool>,
    /// Un acteur à lui (une poignée passée à un autre fil) : il quitte le hub
    /// à sa fermeture.
    own: bool,
}

impl LiveIn {
    /// Bloque tant que le canal est plein : le refoulement traverse la
    /// frontière. `Err` : le run a fini (`NoReader`) ou est annulé.
    pub fn send(&self, v: PortValue) -> Result<(), Stopped> {
        self.hub.send(self.worker, &[self.chan], v)
    }

    /// Sans attendre : `Full(v)` rend la valeur si le canal est plein. C'est
    /// la forme d'une boucle d'agent, qui ne bloque pas son tour.
    pub fn try_send(&self, v: PortValue) -> Result<(), TrySend<PortValue>> {
        self.hub.try_send(&[self.chan], v)
    }

    /// Au plus `d`, puis `Full(v)`.
    pub fn send_timeout(&self, v: PortValue, d: Duration) -> Result<(), TrySend<PortValue>> {
        self.hub.send_timeout(self.worker, &[self.chan], v, d)
    }

    /// **Ferme le flux** : l'entrée du run voit sa fin, il finit. Une fois
    /// pour toutes les poignées ; les suivantes ne font rien. L'appelant reste
    /// inscrit au hub : il peut encore lire la sortie (un enfant qui attend
    /// d'écrire pour lui n'est pas interbloqué) ; il le quitte à la fin du run.
    pub fn close(&self) {
        if !self.closed.swap(true, std::sync::atomic::Ordering::SeqCst) {
            self.hub.release_sender(self.chan);
        }
        if self.own {
            self.hub.worker_done(self.worker);
        }
    }

    /// **Pour un autre fil** : la même entrée, sous un acteur à lui dans le
    /// hub. Les poignées rendues par `spawn` et par le registre sont **un**
    /// acteur, celui d'un appelant à un seul fil (une boucle d'agent) : s'il
    /// attend une lecture pendant que l'enfant attend son entrée, c'est un
    /// interblocage, et il est dit. Un appelant qui envoie depuis un fil et lit
    /// depuis un autre passe l'entrée à son fil d'envoi par cette méthode :
    /// le lecteur qui attend n'est alors plus pris pour tout l'appelant.
    /// Cet acteur quitte le hub à [`Self::close`].
    pub fn for_another_thread(&self) -> LiveIn {
        let worker = self.hub.worker("appelant (un autre fil)");
        LiveIn { worker, own: true, ..self.clone() }
    }

    pub fn is_closed(&self) -> bool {
        self.closed.load(std::sync::atomic::Ordering::SeqCst)
    }
}

/// **Le flux de sortie d'un run lancé**, côté appelant.
#[derive(Clone)]
pub struct LiveOut {
    hub: StreamHub<PortValue>,
    worker: WorkerId,
    chan: ChannelId,
}

impl LiveOut {
    /// `Ok(Some(v))` un élément, `Ok(None)` le run a fini son flux, `Err` il a
    /// été annulé (et voici pourquoi).
    pub fn recv(&self) -> Result<Option<PortValue>, CancelCause> {
        self.hub.recv_any(self.worker, &[self.chan]).map(|o| o.map(|(_, v)| v)).map_err(|c| c.0)
    }

    /// Sans attendre : `Err(Empty)` rien pour l'instant. La boucle d'agent le
    /// lit à la frontière du tour, et **le vide avant chaque envoi**.
    pub fn try_recv(&self) -> Result<Option<PortValue>, TryRecv> {
        self.hub.try_recv(&[self.chan]).map(|o| o.map(|(_, v)| v))
    }

    /// Au plus `d`, puis `Err(Empty)`.
    pub fn recv_timeout(&self, d: Duration) -> Result<Option<PortValue>, TryRecv> {
        self.hub.recv_timeout(self.worker, &[self.chan], d).map(|o| o.map(|(_, v)| v))
    }
}

/// Les deux poignées d'un run lancé avec ses flux.
#[derive(Clone, Default)]
pub struct Live {
    pub input: Option<LiveIn>,
    pub output: Option<LiveOut>,
}

impl std::fmt::Debug for Live {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Live {{ entrée: {}, sortie: {} }}", self.input.is_some(), self.output.is_some())
    }
}

/// Le rendu de la sortie d'un run fini, pour le message de fin.
pub type Render = Box<dyn FnOnce(&DataflowOutput) -> Value + Send>;

/// Ce qu'on lance, et pour qui.
#[derive(Default)]
pub struct Spawn {
    /// Ce qui est lancé, pour la trace et les bornes par outil.
    pub tool: String,
    /// Posé sur l'entrée libre `message`, sinon sur la seule entrée libre.
    pub message: Option<PortValue>,
    /// L'appelant : son nom dans l'annuaire, ou un run. Sa fin y est écrite.
    pub caller: Option<String>,
    /// Le run qui lance (le parent, dans la trace).
    pub parent_run: Option<String>,
    /// La poignée donnée à l'appelant (`#outil-n`) ; sinon `#<tool>`.
    pub handle: Option<String>,
    pub tie: Tie,
    pub limits: Limits,
    /// Le rendu du résultat ; sans lui, les sorties de texte ou de JSON du
    /// graphe, en objet `nœud.port`.
    pub render: Option<Render>,
    /// Les flux que l'appelant nourrit et lit (le second temps).
    pub streams: Streams,
}

/// Ce que l'appelant reçoit tout de suite.
#[derive(Debug, Clone)]
pub struct Launched {
    pub run: String,
    pub handle: String,
    /// Les poignées des flux, si le lancement en a demandé ; aussi tenues par
    /// le registre ([`Registry::live`]), pour un appelant qui vit plus d'un
    /// tour.
    pub live: Option<Live>,
}

fn head(text: &str, n: usize) -> String {
    let mut s: String = text.chars().take(n).collect();
    if text.chars().count() > n {
        s.push('…');
    }
    s
}

fn message_text(v: &PortValue) -> String {
    if let Some(s) = v.downcast::<String>() {
        return s.clone();
    }
    if let Some(j) = v.downcast::<Value>() {
        return match j {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
    }
    String::new()
}

/// Le rendu par défaut : chaque port de texte ou de JSON, en `nœud.port`.
fn default_render(out: &DataflowOutput) -> Value {
    let mut obj = serde_json::Map::new();
    for (node, port) in out.port_keys() {
        if let Some(v) = out.get(&node, &port) {
            if let Some(s) = v.downcast::<String>() {
                obj.insert(format!("{node}.{port}"), json!(s));
            } else if let Some(j) = v.downcast::<Value>() {
                obj.insert(format!("{node}.{port}"), j.clone());
            }
        }
    }
    Value::Object(obj)
}

/// Où poser le message : l'entrée libre `message`, sinon la seule entrée
/// libre du graphe, sinon la seule entrée libre requise. Au-delà : un refus.
fn message_target(graph: &DataflowGraph) -> Result<(String, String), String> {
    let mut free = Vec::new();
    for node in &graph.nodes {
        for p in node.inputs() {
            let connected = graph.edges.iter().any(|e| e.to_node == node.name() && e.to_port == p.name);
            if !connected {
                free.push((node.name().to_string(), p.name.to_string(), p.required));
            }
        }
    }
    if let Some((n, p, _)) = free.iter().find(|(_, p, _)| p == "message") {
        return Ok((n.clone(), p.clone()));
    }
    let requises: Vec<_> = free.iter().filter(|(_, _, r)| *r).collect();
    match (free.as_slice(), requises.as_slice()) {
        ([(n, p, _)], _) | (_, [(n, p, _)]) => Ok((n.clone(), p.clone())),
        ([], _) => Err("aucune entrée libre où poser le message".into()),
        (many, _) => Err(format!(
            "plusieurs entrées libres ({}) et aucune ne s'appelle « message »",
            many.iter().map(|(n, p, _)| format!("{n}.{p}")).collect::<Vec<_>>().join(", ")
        )),
    }
}

/// Écrit la fin chez l'appelant. Par l'annuaire s'il est là
/// (`Directory::deliver`) : un nom dont le tour est en cours la reçoit dans
/// sa boîte, un nom dont le tour est fini la garde pour son tour suivant (la
/// fin d'un appelant de chat, dont chaque tour est un run). Sans annuaire,
/// l'appelant est un run, et sa boîte la reçoit.
fn deliver(services: &ServiceRegistry, run: &str, from: &str, caller: &str, content: &Value) {
    let bus = services
        .get::<Arc<crate::events::EventBus>>("event_bus")
        .cloned()
        .or_else(|| services.get::<crate::events::EventBus>("agent_bus").cloned().map(Arc::new));
    let Some(bus) = bus else {
        eprintln!("[fond] {from} : pas de bus, la fin n'est écrite nulle part (le registre et la trace la disent)");
        return;
    };
    match services.get::<Arc<crate::directory::Directory>>(DIRECTORY_SERVICE) {
        Some(d) => match d.deliver(&bus, run, from, caller, &content.to_string()) {
            Ok(crate::directory::Delivery::ToRun(_)) => {}
            Ok(crate::directory::Delivery::Held { name }) => {
                eprintln!("[fond] {from} : « {name} » n'a pas de tour en cours, sa fin attend son tour suivant")
            }
            Err(e) => eprintln!("[fond] {from} : la fin n'a pas pu être livrée : {e}"),
        },
        None => bus.send_message(run, from, caller, &content.to_string()),
    }
}

impl DataflowRuntime {
    /// **Lance `graph` en fond** et rend sa référence tout de suite. Les
    /// services de ce runtime sont ceux de l'appelant ; `spawn` n'y ajoute
    /// que `parent_run`, `tool_handle` et `caller`, et n'en remplace aucun :
    /// l'enfant n'a jamais plus que son appelant.
    pub fn spawn(mut self, mut graph: DataflowGraph, spec: Spawn) -> Result<Launched, String> {
        let registry = registry_of(&self.services);
        if let Some(max) = spec.limits.max_alive {
            let n = registry.alive_of(&spec.tool);
            if n >= max {
                return Err(format!(
                    "« {} » est déjà lancé {n} fois, le maximum permis : ce lancement est refusé",
                    spec.tool
                ));
            }
        }
        let message_head = spec.message.as_ref().map(|m| head(&message_text(m), 120)).unwrap_or_default();
        let handle = registry.free_handle(spec.handle.as_deref().unwrap_or(&spec.tool));
        // **Les flux** : un hub à ce run, ses canaux d'entrée et de sortie, et un
        // ouvrier extérieur pour l'appelant. Il est vivant tant que l'entrée est
        // ouverte et n'attend que pendant un `send`/`recv` : un appelant qui
        // pense n'est pas un interblocage. Un message donné avec un flux
        // d'entrée en est le premier élément.
        let mut message = spec.message;
        let mut wired: Option<(Outer, HashMap<(String, String), PortKind>, Live)> = None;
        if spec.streams.input.is_some() || spec.streams.output.is_some() {
            let capacity = self.services.get::<usize>("stream_capacity").copied().unwrap_or(64);
            let hub = StreamHub::<PortValue>::new();
            let external = hub.worker(format!("appelant de #{handle}"));
            let leave = hub.worker(format!("lancement de #{handle}"));
            let mut inputs = HashMap::new();
            let mut free = HashMap::new();
            let mut live = Live::default();
            if let Some((node, port)) = &spec.streams.input {
                let ch = hub.channel(format!("appelant → {node}.{port}"), capacity, 1, 1);
                let first: std::collections::VecDeque<PortValue> = message.take().into_iter().collect();
                inputs.insert((node.clone(), port.clone()), (vec![ch], first));
                free.insert((node.clone(), port.clone()), PortKind::Open);
                live.input = Some(LiveIn { hub: hub.clone(), worker: external, chan: ch, closed: Default::default(), own: false });
            }
            let mut outputs = HashMap::new();
            if let Some((node, port)) = &spec.streams.output {
                let ch = hub.channel(format!("{node}.{port} → appelant"), capacity, 1, 1);
                outputs.insert((node.clone(), port.clone()), vec![ch]);
                live.output = Some(LiveOut { hub: hub.clone(), worker: external, chan: ch });
            }
            let outer = Outer { hub, leave, prefix: format!("#{handle}"), inputs, outputs };
            wired = Some((outer, free, live));
        }
        if let Some(m) = message {
            let (node, port) = message_target(&graph)?;
            graph.set_initial_input(&node, &port, m);
        }
        let live = wired.as_ref().map(|(_, _, l)| l.clone());
        let run = crate::events::new_run_id(&spec.tool);

        let mut layer = ServiceRegistry::layered(self.services.clone());
        if let Some(p) = &spec.parent_run {
            layer.register("parent_run", p.clone());
        }
        layer.register("tool_handle", format!("#{handle}"));
        if let Some(c) = &spec.caller {
            layer.register("caller", c.clone());
        }
        self.services = Arc::new(layer);
        // Un run sans flux prend l'exécuteur que son graphe demande : sous les
        // niveaux aussi, l'annulation le traverse (page 05). Un run à flux passe
        // par le pont vivant, concurrent par nature.

        let cancel = self.cancel_handle();
        let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stop = {
            let cancel = cancel.clone();
            Box::new(move || cancel.cancel()) as Box<dyn Fn() + Send + Sync>
        };
        let is_alive = {
            let done = done.clone();
            Box::new(move || !done.load(std::sync::atomic::Ordering::SeqCst)) as Box<dyn Fn() -> bool + Send + Sync>
        };
        registry.insert(
            &handle,
            Entry::new(Kind::Graph, run.clone(), spec.parent_run.clone(), spec.caller.clone(), spec.tool.clone(), message_head, is_alive, stop, None)
                .with_live(live.clone()),
        );
        // Le début, avant de rendre : un lecteur du bus ne voit jamais une fin sans début.
        self.emit_run_started(&run, &graph);

        if let Tie::WithParent { cancel: parent_cancel, scope } = &spec.tie {
            let tie = |registry: Arc<Registry>, handle: String| move || {
                let _ = registry.cancel_by_parent(&handle);
            };
            if let Some(c) = parent_cancel {
                c.on_cancel(tie(registry.clone(), handle.clone()));
            }
            if let Some(s) = scope {
                s.defer(Box::new(tie(registry.clone(), handle.clone())));
            }
        }
        let (fini_tx, fini_rx) = std::sync::mpsc::channel::<()>();
        if let Some(d) = spec.limits.max_duration {
            let (registry, minuteur) = (registry.clone(), handle.clone());
            let entree = live.as_ref().and_then(|l| l.input.clone());
            let grace = spec.limits.grace.unwrap_or(DEFAULT_GRACE);
            // **Le minuteur est un acteur du hub** : tant qu'il n'a pas agi, un
            // appelant qui attend ce que seule l'échéance débloquera n'est pas
            // un interblocage. Il s'inscrit vivant, et part quand il a agi.
            let inscrit = entree.as_ref().map(|e| (e.hub.clone(), e.hub.worker(format!("minuteur de #{handle}"))));
            std::thread::Builder::new()
                .name(format!("fond-duree-{handle}"))
                .spawn(move || {
                    let part = |inscrit: &Option<(StreamHub<PortValue>, WorkerId)>| {
                        if let Some((hub, w)) = inscrit {
                            hub.worker_done(*w);
                        }
                    };
                    if fini_rx.recv_timeout(d).is_ok() {
                        return part(&inscrit);
                    }
                    // Un run à flux d'entrée : l'entrée fermée d'abord (il finit
                    // proprement), l'annulation après la grâce s'il n'a pas fini.
                    if let Some(entree) = entree {
                        registry.note_cause(&minuteur, cause::TIMEOUT, "host");
                        entree.close();
                        if fini_rx.recv_timeout(grace).is_ok() {
                            return part(&inscrit);
                        }
                    }
                    let _ = registry.cancel(&minuteur, cause::TIMEOUT, None);
                    part(&inscrit);
                })
                .map_err(|e| format!("le minuteur de #{handle} n'a pas pu partir : {e}"))?;
        }

        let launched = Launched { run: run.clone(), handle: format!("#{handle}"), live: live.clone() };
        let parent_of_end = spec.parent_run.clone();
        let (tool, caller, render) = (spec.tool, spec.caller, spec.render);
        std::thread::Builder::new()
            .name(format!("fond-{handle}"))
            .spawn(move || {
                let started = Instant::now();
                let result = match wired {
                    Some((outer, free, _)) => self.execute_spawned(&mut graph, &run, outer, free),
                    None => crate::dataflow::rt::bloquer("spawn", self.execute_inner(&mut graph, &run)).and_then(|r| r),
                };
                // Le run a fini : son entrée aussi (une poignée reprise plus
                // tard voit `NoReader`, et l'ouvrier extérieur quitte le hub).
                if let Some(l) = &live {
                    if let Some(entree) = &l.input {
                        entree.close();
                    }
                    // L'appelant quitte le hub avec la fin du run.
                    let ouvrier = l.input.as_ref().map(|e| (e.hub.clone(), e.worker)).or_else(|| l.output.as_ref().map(|s| (s.hub.clone(), s.worker)));
                    if let Some((hub, w)) = ouvrier {
                        hub.worker_done(w);
                    }
                }
                let arret = registry.cause_of(&handle);
                let (statut, ok) = match &result {
                    Ok(out) if out.stopped().is_some() => ("annulé", false),
                    Ok(_) => ("terminé", true),
                    Err(_) => ("échoué", false),
                };
                let mut content = json!({"handle": format!("#{handle}"), "run": run, "outil": tool, "statut": statut});
                match &result {
                    Ok(out) if ok => {
                        content["résultat"] = match render {
                            Some(r) => r(out),
                            None => default_render(out),
                        }
                    }
                    Err(e) => content["erreur"] = json!(e),
                    _ => {}
                }
                // La cause notée par le registre d'abord (une fin ordinaire peut
                // en avoir une : l'entrée fermée à l'échéance, `timeout`) ; sinon
                // celle du run lui-même (`requested` par sa poignée,
                // `failed:<nœud>`, `deadlock`).
                let stop = self.take_stop(&run);
                let (cause, by) = match (arret, stop) {
                    (Some((c, by)), _) => (Some(c), Some(by)),
                    (None, Some(s)) => (Some(super::concurrent::cause_label(&s)), None),
                    (None, None) => (None, None),
                };
                if let Some(c) = &cause {
                    content["cause"] = json!(c);
                }
                if let Some(b) = &by {
                    content["cancelled_by"] = json!(b);
                }
                // **La trace d'abord, la fin ensuite** : qui lit la fin dans sa
                // boîte trouve `RunFinished` déjà sur le bus (un témoin lisait
                // l'une puis l'autre et passait entre les deux, sous charge).
                self.emit_run_finished_because(&run, started.elapsed().as_millis() as u64, ok, cause, by);
                if let Some(caller) = &caller {
                    deliver(&self.services, &run, &format!("outil #{handle}"), caller, &content);
                }
                done.store(true, std::sync::atomic::Ordering::SeqCst);
                let _ = fini_tx.send(());
                // Kept before it leaves the living: a waiting node sees one or the other, never neither.
                registry.keep_end(&handle, parent_of_end.clone(), content.clone());
                registry.remove(&handle);
            })
            .map_err(|e| format!("le fil de {} n'a pas pu partir : {e}", launched.handle))?;
        Ok(launched)
    }
}

#[cfg(test)]
mod tests;
