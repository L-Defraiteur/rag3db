//! **What the start of a turn asks a graph** (24 November 2026: the recall of the long-term memory, the presentation's
//! « Shared Long-Term Memory », declared rather than wired; the same day, the scout of the index). At the first step of
//! a turn opened by a request, the host runs `templates/teammate/graphs/at_turn_start.mmd` on the turn's facts (`%%
//! param: turn`). Each graph of that folder — this one and the ones it cites — may be replaced by the user's own file of
//! the same name under `<config>/templates/teammate/graphs/`, read again at each turn; so may its table,
//! `at_turn_start.json` (the scout's mode, threshold, bound and models).
//!
//! The host lends the graph what it may call, for the task's agent: the memory the code backend declares
//! (`bilans.memoire`), as the default [`ToolCaller`], and the folder's code index, as the caller `code`, with the model
//! of the scout's two calls (the first of the table's `models` that the manifest declares, else the teammate's own).
//! The facts say which parts can run (`recall`, `scout`); with neither, nothing is asked. The graph gives the blocks for
//! the step's message, the scout's score and decision (written in the turn's trace, a host line `scout` of the
//! mailbox), and the errors of a part that failed (said on stderr, never blocking). In the mode `blocking`, the first
//! step waits for the graph at most `max_ms`, then leaves without it.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};

use serde::Deserialize;
use serde_json::{json, Value};

use crate::dataflow::call_tool_node::{tool_caller_key, ToolCaller, TOOL_CALLER_SERVICE};
use crate::dataflow::graph_tool::{execute_definition_as, GraphTool, NodeTypePolicy};
mod observation;
mod project_effect;
use crate::dataflow::ServiceRegistry;

use super::step_graphs::node_registry;
use super::teammate::TeammateFiles;
use super::DaemonHost;

const USER_GRAPHS: &str = "templates/teammate/graphs";
const SHIPPED_AT_TURN_START: &str = include_str!("../../templates/teammate/graphs/at_turn_start.mmd");
const SHIPPED_AT_TURN_START_TABLE: &str = include_str!("../../templates/teammate/graphs/at_turn_start.json");
/// Where the shipped graph lives, for the graphs it cites (`@graphs/x.mmd`, next to it).
const SHIPPED_AT_TURN_START_PATH: &str = "builtin:teammate/graphs/at_turn_start.mmd";
/// The name of the caller of the folder's code index (`CallTool(…, on='code')`).
pub(crate) const CODE_CALLER: &str = "code";

/// The memory a graph may call, for one agent: its tools, through the host, under the agent's key.
struct MemoryCaller {
    host: Weak<DaemonHost>,
    memory: PathBuf,
    agent: Option<String>,
}

impl ToolCaller for MemoryCaller {
    fn call(&self, tool: &str, args: &Value) -> Result<Value, String> {
        let h = self.host.upgrade().ok_or("the host is gone")?;
        let memory = h.hosted(&self.memory)?;
        // The memory's own tool, called as the host's other memory writes are (file_closed_plan): under the agent's key.
        let v = crate::backend::as_agent(self.agent.as_deref(), || h.with_backend(&memory, |b| b.call(tool, args.clone()))).and_then(|r| r)?;
        Ok(v.get("result").cloned().unwrap_or(v))
    }
}

/// The folder's code index a graph may call, for one agent: the tools of the task's own backend, under the agent's key.
struct CodeCaller {
    host: Weak<DaemonHost>,
    backend: String,
    agent: Option<String>,
}

impl ToolCaller for CodeCaller {
    fn call(&self, tool: &str, args: &Value) -> Result<Value, String> {
        let h = self.host.upgrade().ok_or("the host is gone")?;
        let v = crate::backend::as_agent(self.agent.as_deref(), || h.with_backend_id(&self.backend, |b| b.call(tool, args.clone()))).and_then(|r| r)?;
        Ok(v.get("result").cloned().unwrap_or(v))
    }
}

/// **The scout's settings** (`at_turn_start.json`, key `scout`): its mode, `blocking` (the first step waits for its
/// block, at most `max_ms`) or `off`; the knowledge score under which it searches; the models of its two calls, the
/// first one the manifest declares (`models.llm`, by name), else the teammate's own.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ScoutSettings {
    pub mode: String,
    pub knows_threshold: f64,
    pub max_ms: u64,
    #[serde(default)]
    pub models: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TurnStartTable {
    scout: ScoutSettings,
}

/// The table read and checked: a mode the host knows, a threshold from 0 to 1, a bound above 0.
pub(crate) fn parse_table(text: &str) -> Result<ScoutSettings, String> {
    let t: TurnStartTable = serde_json::from_str(text).map_err(|e| format!("the table: {e}"))?;
    let s = t.scout;
    if !matches!(s.mode.as_str(), "blocking" | "off") {
        return Err(format!("the table: scout.mode is blocking or off, not `{}`", s.mode));
    }
    if !(0.0..=1.0).contains(&s.knows_threshold) {
        return Err(format!("the table: scout.knows_threshold is from 0 to 1, not {}", s.knows_threshold));
    }
    if s.max_ms == 0 {
        return Err("the table: scout.max_ms is above 0".into());
    }
    Ok(s)
}

/// **A graph of `templates/teammate/graphs/`, by its file name**: the user's own file when she has one, the shipped one
/// otherwise. A citation (`builtin:teammate/graphs/x.mmd`, or a path under her folder) is read by its last name.
fn read_teammate_graph(path: &str, user_dir: Option<&Path>) -> Result<String, String> {
    let name = path.rsplit('/').next().unwrap_or(path);
    if let Some(t) = user_dir.and_then(|d| std::fs::read_to_string(d.join(name)).ok()).filter(|t| !t.trim().is_empty()) {
        return Ok(t);
    }
    crate::builtin_templates::get(&format!("teammate/graphs/{name}"))
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .ok_or_else(|| format!("no graph teammate/graphs/{name}, neither the user's nor a shipped one"))
}

/// A graph bound to the node types, its citations read.
fn load_graph(text: &str, path: &str, user_dir: Option<&Path>) -> Result<GraphTool, String> {
    let nodes = node_registry();
    let mut g = GraphTool::from_mermaid(text).and_then(|g| g.bind(nodes)).map_err(|e| e.to_string())?;
    crate::dataflow::foreach_node::resolve_cited_graphs_from(&mut g, path, &|p| read_teammate_graph(p, user_dir), nodes)?;
    Ok(g)
}

/// A block's text: a text as it is, a list of lines joined.
fn text_of(v: &Value) -> String {
    match v {
        Value::String(s) => s.trim().to_string(),
        Value::Array(a) => a.iter().filter_map(Value::as_str).filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().join("\n"),
        _ => String::new(),
    }
}

impl DaemonHost {
    /// The user's folder of the teammate's graphs.
    fn user_graphs_dir(&self) -> Option<PathBuf> {
        self.racines_de_code().ok().map(|r| r.config.join(USER_GRAPHS))
    }

    /// A valid explicit declaration, independently of optional recall/scout services.
    fn declared_turn_start_graph(&self) -> Option<GraphTool> {
        let dir = self.user_graphs_dir();
        let user = dir.as_ref().and_then(|d| std::fs::read_to_string(d.join("at_turn_start.mmd")).ok()).filter(|t| !t.trim().is_empty());
        if let (Some(m), Some(d)) = (&user, &dir) {
            match load_graph(m, &d.join("at_turn_start.mmd").to_string_lossy(), Some(d)) {
                Ok(g) => return Some(g),
                Err(e) => eprintln!("[équipier] at_turn_start de l'utilisatrice illisible ({e}) : le graphe livré s'applique"),
            }
        }
        None
    }

    fn shipped_turn_start_graph(&self) -> Option<GraphTool> {
        let dir = self.user_graphs_dir();
        load_graph(SHIPPED_AT_TURN_START, SHIPPED_AT_TURN_START_PATH, dir.as_deref()).map_err(|e| eprintln!("[équipier] at_turn_start livré illisible : {e}")).ok()
    }

    #[cfg(test)]
    fn at_turn_start_graph(&self) -> Option<GraphTool> {
        self.declared_turn_start_graph().or_else(|| self.shipped_turn_start_graph())
    }

    /// **The scout's settings, read now**: the user's table when she has one that reads, the shipped one otherwise.
    pub(crate) fn scout_settings(&self) -> ScoutSettings {
        if let Some(t) = self.user_graphs_dir().and_then(|d| std::fs::read_to_string(d.join("at_turn_start.json")).ok()).filter(|t| !t.trim().is_empty()) {
            match parse_table(&t) {
                Ok(s) => return s,
                Err(e) => eprintln!("[équipier] at_turn_start.json de l'utilisatrice illisible ({e}) : la table livrée s'applique"),
            }
        }
        parse_table(SHIPPED_AT_TURN_START_TABLE).expect("templates/teammate/graphs/at_turn_start.json reads")
    }

    /// **Whether the task's folder has its code index ready**: the text index of its search target (`search_code`'s
    /// binding) is ready. An index that holds the catalog, or a backend that does not open, is not ready.
    fn code_index_ready(&self, backend: &str) -> bool {
        self.with_backend_id(backend, |b| {
            let p = b.prepared();
            let Some(target) = p.manifest.tools.get("search_code").and_then(|t| t.bindings.get("target")).and_then(Value::as_str).map(str::to_string) else { return false };
            crate::dataflow::catalog_read::lock_for_read(&b.catalog)
                .and_then(|c| c.index_state_for(&target).ok())
                .is_some_and(|s| s.text == crate::catalog::Level::Ready)
        })
        .unwrap_or(false)
    }

    /// **The model of the scout's two calls**: the table's `models`, roles or model names, resolved by
    /// [`DaemonHost::resolve_model`]; the teammate's own model when they resolve to none. A fallback is said in the
    /// task's mailbox (a host line `role`).
    fn scout_llm(&self, t: &super::taches::Tache, files: &TeammateFiles, settings: &ScoutSettings) -> Result<Arc<dyn crate::llm::Llm>, String> {
        self.with_backend_id(&t.id, |b| {
            let p = b.prepared();
            let resolved = self.resolve_model(&p.manifest.models, &p.manifest.roles, &settings.models);
            if let Some(said) = &resolved.said {
                let _ = files.append_with("host", "role", None, said, &json!({ "for": "scout", "wanted": settings.models }));
            }
            match &resolved.source {
                Some(source) => (self.modele_nomme)(source),
                None => self.llm_du_chat(&t.manifest, &p),
            }
        })?
    }

    /// **The blocks the start of a turn adds to its first step**, `None` when there is nothing to add: neither a
    /// declared memory nor a ready index, a graph that fails or does not answer in time (said on stderr), or blocks it
    /// gives empty. The scout's score and decision go to the turn's trace.
    pub(crate) fn at_turn_start(&self, t: &super::taches::Tache, files: &TeammateFiles, interaction: &Value, recent: &str) -> Option<String> {
        let declared = self.declared_turn_start_graph();
        let graph_identity = match declared.as_ref() {
            Some(graph) => json!({ "name":graph.name(), "source":"declared", "result":[graph.result().0,graph.result().1], "definition_hash":serde_json::to_vec(graph.template()).ok().map(|bytes|blake3::hash(&bytes).to_hex().to_string()) }),
            None => json!({ "name":"at_turn_start", "source":"shipped", "reference":SHIPPED_AT_TURN_START_PATH, "source_hash":blake3::hash(SHIPPED_AT_TURN_START.as_bytes()).to_hex().to_string() }),
        };
        let observation = observation::Observation::new(self.journal_des_runs().clone(), t, interaction, graph_identity);
        let answering = interaction["kind"] == "answer";
        // The shipped recall/scout hook keeps its request-only behavior.
        if answering && declared.is_none() {
            observation.note("skipped",None,Some("answer_requires_explicit_declaration"));observation.announce(files);
            return None;
        }
        let request = interaction["text"].as_str().unwrap_or_default();
        let target = match self.hote_par_id(&t.id) { Ok(target)=>target, Err(_)=>{observation.note("failed_to_start",None,Some("backend_unavailable"));observation.announce(files);return None;} };
        let memory = self.memoire_declaree(&target).ok().flatten();
        let settings = self.scout_settings();
        let host = self.soi.get().cloned()?;
        let mut services = ServiceRegistry::new();
        if let Some(memory) = &memory {
            services.register::<Arc<dyn ToolCaller>>(TOOL_CALLER_SERVICE, Arc::new(MemoryCaller { host: host.clone(), memory: memory.clone(), agent: t.agent_key.clone() }));
        }
        let mut scout = !answering && settings.mode != "off" && self.code_index_ready(&t.id);
        if scout {
            match self.scout_llm(t, files, &settings) {
                Ok(llm) => {
                    services.register::<Arc<dyn crate::llm::Llm>>(crate::dataflow::llm_nodes::LLM_SERVICE, llm);
                    services.register::<Arc<dyn ToolCaller>>(&tool_caller_key(Some(CODE_CALLER)), Arc::new(CodeCaller { host, backend: t.id.clone(), agent: t.agent_key.clone() }));
                }
                Err(e) => {
                    eprintln!("[équipier] at_turn_start : l'éclaireur n'a pas de modèle ({e}) ; le tour part sans lui");
                    scout = false;
                }
            }
        }
        let explicitly_declared = declared.is_some();
        if memory.is_none() && !scout && !explicitly_declared {
            observation.note("skipped",None,Some("no_declared_graph_or_optional_services"));observation.announce(files);
            return None;
        }
        let graph = match declared.or_else(|| self.shipped_turn_start_graph()) {Some(graph)=>graph,None=>{observation.note("failed_to_start",None,Some("graph_unavailable"));observation.announce(files);return None;}};
        // Reuse the calling task's question inbox and answer registry, as StepTools does.
        // The graph receives the narrow question capability, not a publication bus.
        if let Some(background) = self.task_background(&t.parent, &t.nom) {
            services.register::<crate::dataflow::ask_node::SharedQuestionBox>(
                crate::dataflow::ask_node::QUESTION_SERVICE,
                Arc::new(crate::dataflow::ask_node::BusQuestionBox {
                    bus: background.bus.clone(),
                    inbox: background.inbox.clone(),
                    tool: graph.name().to_string(),
                }),
            );
            services.register(crate::dataflow::background::BACKGROUND_SERVICE, self.background.clone());
        }
        if explicitly_declared {
            services.register::<Arc<dyn ToolCaller>>(&tool_caller_key(Some("task")), Arc::new(project_effect::TaskCaller {
                host: self.soi.get().cloned()?, parent: t.parent.clone(), task: t.nom.clone(),
                target: json!({ "parent":t.parent,"task":t.nom,"backend":t.id,"key":files.key,"agent_key":t.agent_key }),
                execution: observation.id().to_string(), until: std::time::Instant::now()+std::time::Duration::from_millis(settings.max_ms),
                applied: std::sync::Mutex::new(None),
            }));
        }
        // Keep the host-written envelope, not a reconstruction from prompt text.
        let mut facts = json!({ "request": request, "recent": recent, "recall": memory.is_some(), "scout": scout, "threshold": settings.knows_threshold,
            "task": { "parent": t.parent, "task": t.nom, "backend": t.id, "key": files.key, "agent_key": t.agent_key },
            "interaction": interaction });
        if let Some(question) = interaction["reply_to"].as_str().and_then(|id| files.mailbox().into_iter().find(|line| {
            line["id"].as_str() == Some(id) && line["kind"] == "question" && matches!(line["from"].as_str(), Some("teammate" | "graph"))
        })) {
            facts["question"] = question;
        }
        let runner_observation = observation.clone();
        let run = move || -> Result<String, String> {
            let def = match graph.instantiate(&json!({ "turn": facts })) {
                Ok(def)=>def,
                Err(error)=>{runner_observation.note("failed_to_start",None,Some("graph_binding_failed"));return Err(error.to_string());}
            };
            runner_observation.note("started",None,None);
            let result = execute_definition_as(&def, node_registry(), Arc::new(services), &NodeTypePolicy::All, graph.result(), Some(runner_observation.id()));
            let outcome = match &result {Ok(text) if observation::has_block(text)=>"output",Ok(_)=>"no_output",Err(_)=>"error"};
            runner_observation.note("finished",Some(outcome),None);
            result.map_err(|error| error.to_string())
        };
        // **Blocking, bounded** (`scout.max_ms`): beyond, the step leaves without the graph's blocks, and the graph
        // ends on its own.
        let run = if scout || explicitly_declared {
            let (tx, rx) = std::sync::mpsc::channel();
            if let Err(e) = std::thread::Builder::new().name("at_turn_start".into()).spawn(move || {
                let _ = tx.send(run());
            }) {
                eprintln!("[équipier] at_turn_start : le fil ne part pas ({e}) ; le tour part sans lui");
                observation.note("failed_to_start",None,Some("thread_spawn_failed"));observation.announce(files);
                return None;
            }
            let end = std::time::Instant::now() + std::time::Duration::from_millis(settings.max_ms);
            loop {
                // An explicit stop remains a mailbox fact; the loop's frontier consumes it.
                if files.mailbox().iter().skip(files.read_cursor()).any(|l| l["kind"] == "stop" && l["from"] != "teammate" && l["from"] != "host") {
                    observation.note("stop_requested",None,Some("mailbox_stop_received"));observation.announce(files);
                    return None;
                }
                let left = end.saturating_duration_since(std::time::Instant::now());
                if left.is_zero() {
                    eprintln!("[équipier] at_turn_start : pas de réponse en {} ms ; le tour part sans elle", settings.max_ms);
                    observation.note("wait_expired",None,Some("deadline"));observation.announce(files);
                    let label = if scout { "scout" } else { "turn_start" };
                    let _ = files.append_with("host", label, None, &format!("{label}: no answer in {} ms, the turn left without it", settings.max_ms), &json!({ "decision": "timeout", "threshold": settings.knows_threshold }));
                    return None;
                }
                match rx.recv_timeout(left.min(std::time::Duration::from_millis(100))) {
                    Ok(result) => break result,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {observation.note("wait_expired",None,Some("worker_disconnected"));observation.announce(files);return None;},
                }
            }
        } else {
            run()
        };
        observation.announce(files);
        let text = match run {
            Ok(t) => t,
            Err(e) => {
                eprintln!("[équipier] at_turn_start : {e} ; le tour part sans rappel");
                return None;
            }
        };
        let v = serde_json::from_str::<Value>(&text).unwrap_or(Value::String(text));
        // A graph that gives a text gives the recall block (the form before the scout).
        let (recall, found) = match &v {
            Value::Object(o) => (text_of(&o.get("recall").cloned().unwrap_or_default()), text_of(&o.get("scout").cloned().unwrap_or_default())),
            other => (text_of(other), String::new()),
        };
        for e in v["errors"].as_array().into_iter().flatten() {
            eprintln!("[équipier] at_turn_start : {} ; le tour part sans cette part", e.as_str().map(str::to_string).unwrap_or_else(|| e.to_string()));
        }
        if let Some(trace) = v.get("trace").filter(|t| t.is_object()) {
            if let Some(e) = trace["error"].as_str() {
                eprintln!("[équipier] at_turn_start : l'éclaireur a échoué ({e}) ; le tour part sans son bloc");
            }
            let line = format!(
                "scout: knows {} (threshold {}) — {}",
                trace["knows"],
                trace["threshold"],
                trace["decision"].as_str().unwrap_or("?")
            );
            if let Err(e) = files.append_with("host", "scout", None, &line, trace) {
                eprintln!("[équipier] at_turn_start : la trace de l'éclaireur ne s'écrit pas ({e})");
            }
        }
        let texts = self.prompt_texts();
        let mut out = String::new();
        if !recall.is_empty() {
            out.push_str(&format!("\n{}\n{recall}\n", texts.get("recall.head", &[])));
        }
        if !found.is_empty() {
            out.push_str(&format!("\n{}\n{found}\n", texts.get("scout.head", &[])));
        }
        (!out.is_empty()).then_some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    mod interaction_witness { include!("turn_start/interaction_witness.rs"); }
    mod diagnostic_witness { include!("turn_start/diagnostic_witness.rs"); }

    /// The shipped table reads; a mode the host does not know, or a threshold out of 0..1, is refused by its name.
    #[test]
    fn the_shipped_table_reads_and_a_wrong_one_is_refused() {
        let s = parse_table(SHIPPED_AT_TURN_START_TABLE).unwrap();
        assert_eq!(s.mode, "blocking");
        let e = parse_table(r#"{"scout": {"mode": "parallel", "knows_threshold": 0.5, "max_ms": 1000}}"#).unwrap_err();
        assert!(e.contains("parallel"), "{e}");
        let e = parse_table(r#"{"scout": {"mode": "off", "knows_threshold": 2, "max_ms": 1000}}"#).unwrap_err();
        assert!(e.contains("knows_threshold"), "{e}");
    }

    /// The shipped graph and the graphs it cites read, bind and resolve.
    #[test]
    fn the_shipped_graphs_load() {
        load_graph(SHIPPED_AT_TURN_START, SHIPPED_AT_TURN_START_PATH, None).unwrap();
    }
}
