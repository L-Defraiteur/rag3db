//! **The agents this host lends a backend's graphs** (30 November 2026, `AgentTurnNode`, L1): by their name in
//! `dataflow/agents.json`. The first is our own teammate on a role (`small` by default): its loop (`crate::agent`), the
//! role's model as the host resolves it, and the backend's own tools, only those the turn offers. The trace is the
//! host's: one line per call, the tool, its target and its outcome.

use std::sync::{Arc, Mutex, Weak};

use serde_json::{json, Value};

use super::DaemonHost;
use crate::dataflow::agent_turn_node::{AgentAdapter, AgentAdapters, AgentTurnContext, TurnInput, TurnOutput};
use crate::llm::{ToolCall, Turn};
use crate::tools::ToolDef;
use crate::usage_ledger::delegation::{self, Limits, Scope};

impl DaemonHost {
    pub(crate) fn agent_adapters(self: &Arc<Self>, backend_id: &str) -> AgentAdapters {
        let (host, backend_id) = (Arc::downgrade(self), backend_id.to_string());
        let config = self.racines_de_code().ok().map(|r| r.config);
        let parent = delegation::current();
        Arc::new(move |name: &str| -> Option<Arc<dyn AgentAdapter>> {
            let table = crate::dataflow::agent_turn_node::agents_table(config.as_deref());
            let declared = table["agents"].get(name)?.clone();
            // **A role of the team is an agent of the table** (B1, 2 Dec 2026): its adapter (`teammate` by its name or
            // by `adapter`), its role of model, its instruction, its tools, the nodes its graphs may play.
            match declared["adapter"].as_str().unwrap_or(name) {
                "teammate" => Some(Arc::new(TeammateAdapter {
                    host: host.clone(),
                    backend_id: backend_id.clone(),
                    role: declared["role"].as_str().unwrap_or("small").to_string(),
                    declared,
                    name: name.into(),
                    parent: parent.clone(),
                })),
                _ => None,
            }
        })
    }
}

/// Our own teammate, on a role; `declared`: its entry of the table.
struct TeammateAdapter {
    host: Weak<DaemonHost>,
    backend_id: String,
    role: String,
    declared: Value,
    name: String,
    parent: Option<Scope>,
}

/// A list of names of the table.
fn names(v: &Value) -> Option<Vec<String>> {
    v.as_array().map(|a| {
        a.iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect()
    })
}

fn failed(why: impl Into<String>) -> TurnOutput {
    TurnOutput {
        status: json!({ "state": "failed", "why": why.into() }),
        ..Default::default()
    }
}

/// The backend's tools, only those the turn offers; each call written in the trace.
struct Offered<'a> {
    inner: &'a (dyn crate::agent::ToolBox + Sync),
    allowed: Vec<String>,
    /// The node types the role's `run_graph` may play; `None`: those of the backend.
    graph_nodes: Option<Vec<String>>,
    trace: Mutex<Vec<Value>>,
    agents: Option<AgentAdapters>,
    scope: Option<Scope>,
    host: Weak<DaemonHost>,
    created: Option<super::teammate::TeammateFiles>,
}

impl Offered<'_> {
    /// **A graph outside the role's nodes**: the node types it plays that `graph_nodes` does not name, or why it
    /// cannot be read.
    fn outside_the_role(&self, call: &ToolCall) -> Option<String> {
        let allowed = self
            .graph_nodes
            .as_ref()
            .filter(|_| call.name == "run_graph")?;
        let args: Value = serde_json::from_str(&call.arguments).unwrap_or(Value::Null);
        let Some(text) = args["mermaid"].as_str() else {
            return Some(format!("this role plays only graphs given whole (`mermaid`), its nodes checked against its graph_nodes {allowed:?}"));
        };
        let graph = match crate::dataflow::graph_tool::GraphTool::from_mermaid(text) {
            Ok(g) => g,
            Err(e) => return Some(format!("the graph does not read: {e}")),
        };
        let mut outside: Vec<String> = graph
            .template()
            .nodes
            .iter()
            .map(|n| n.node_type.clone())
            .filter(|t| !allowed.contains(t))
            .collect();
        outside.sort();
        outside.dedup();
        (!outside.is_empty()).then(|| {
            format!(
                "the node type(s) {} are not this role's: its graph_nodes are {allowed:?}",
                outside.join(", ")
            )
        })
    }
}

impl crate::agent::ToolBox for Offered<'_> {
    fn tool_defs(&self) -> Vec<ToolDef> {
        let mut defs = crate::agent::ToolBox::tool_defs(self.inner);
        if let (Some(host), Some(files)) = (self.host.upgrade(), self.created.as_ref()) {
            host.defs_with_created_backends(files, &mut defs);
        }
        defs.into_iter()
            .filter(|d| self.allowed.contains(&d.name))
            .collect()
    }
    fn call_in(&self, call: &ToolCall, run: &str) -> Turn {
        crate::events::pendant_le_run(run, || self.call(call))
    }

    fn call(&self, call: &ToolCall) -> Turn {
        let target: String = call.arguments.chars().take(200).collect();
        if let Some(Err(why)) = self.scope.as_ref().map(Scope::check) {
            self.trace
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .push(json!({"tool":call.name,"target":target,"outcome":"refused","why":why}));
            return Turn::tool_result(
                &call.id,
                &call.name,
                json!({"ok":false,"error":why}).to_string(),
            );
        }
        if !self.allowed.contains(&call.name) {
            self.trace
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .push(json!({ "tool": call.name, "target": target, "outcome": "refused" }));
            return Turn::tool_result(&call.id, &call.name, json!({ "ok": false, "error": format!("`{}` is not offered to this turn", call.name) }).to_string());
        }
        if let Some(why) = self.outside_the_role(call) {
            self.trace
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .push(json!({ "tool": call.name, "target": target, "outcome": "refused" }));
            return Turn::tool_result(
                &call.id,
                &call.name,
                json!({ "ok": false, "error": why }).to_string(),
            );
        }
        let _scope = self.scope.as_ref().map(Scope::enter);
        let turn = crate::backend::with_agent_adapters(self.agents.clone(), || {
            if let Some(files) = &self.created {
                if let Some(host) = self.host.upgrade() {
                    if let Some(turn) = host.call_on_created_backend(files, call) { return turn; }
                }
            } else if super::created_backend_tools::ON_A_CREATED_BACKEND.contains(&call.name.as_str())
                && serde_json::from_str::<Value>(&call.arguments).ok().is_some_and(|a| a.get("backend").is_some()) {
                return Turn::tool_result(&call.id, &call.name, json!({"ok":false,"error":"this turn has no task-owned backend scope"}).to_string());
            }
            crate::agent::ToolBox::call(self.inner, call)
        });
        let parsed = serde_json::from_str::<Value>(&turn.content).ok();
        let failed = turn.content.trim_start().starts_with("Error") || parsed.as_ref().is_some_and(|v|
            v["ok"] == false || v.get("error").is_some_and(|e| !e.is_null() && e.as_str() != Some("")));
        self.trace.lock().unwrap_or_else(|p| p.into_inner()).push(json!({ "tool": call.name, "target": target, "outcome": if failed { "error" } else { "ok" } }));
        turn
    }
}

impl AgentAdapter for TeammateAdapter {
    fn capabilities(&self) -> Value {
        self.declared.clone()
    }

    fn turn(&self, input: &TurnInput) -> TurnOutput { self.turn_at(input, None) }
    fn turn_in(&self, input: &TurnInput, context: &AgentTurnContext) -> TurnOutput { self.turn_at(input, Some(context)) }
}

impl TeammateAdapter {
    fn turn_at(&self, input: &TurnInput, context: Option<&AgentTurnContext>) -> TurnOutput {
        let Some(host) = self.host.upgrade() else {
            return failed("the host is gone");
        };
        let origin = match host.hote_par_id(&self.backend_id) { Ok(origin) => origin, Err(why) => return failed(why) };
        let owner = host.taches.lock().unwrap_or_else(|p| p.into_inner()).values().find(|t| t.id == self.backend_id).cloned();
        let created = match owner {
            Some(task) => match host.teammate_files(&task.parent, &task.nom) { Ok(f) => Some(f), Err(why) => return failed(why) },
            None => None,
        };
        let target = match context {
            Some(c) if c.backend_manifest != origin.manifest => {
                let Some(files) = &created else { return failed("the graph's backend is outside this turn's backend scope") };
                match host.resolve_created_backend(files, super::created_backend_tools::CreatedBackendAddress::Manifest(&c.backend_manifest)) {
                    Ok(target) => target,
                    Err(why) => return failed(why),
                }
            }
            _ => origin.clone(),
        };
        let scope = match &self.parent {
            Some(parent) => {
                let limits = Limits::from_value(&self.declared["limits"], Some(parent.limits()))
                    .and_then(|own| Limits::from_value(&input.limits, Some(&own)));
                match limits.and_then(|limits| {
                    parent.child(&self.name, &crate::events::new_run_id(&self.name), limits)
                }) {
                    Ok(scope) => Some(scope),
                    Err(why) => return failed(why),
                }
            }
            None if ["max_depth", "max_usd", "timeout_s"].iter().any(|k| {
                input.limits.get(*k).is_some() || self.declared["limits"].get(*k).is_some()
            }) =>
            {
                return failed("bounded delegation has no controller scope; graph session/limits cannot create a root");
            }
            None => None,
        };
        let _scope = scope.as_ref().map(Scope::enter);
        let outcome = host.with_backend(&target, |b| {
            let p = b.prepared();
            let resolved = host.resolve_model(&p.manifest.models, &p.manifest.roles, &[self.role.clone()]);
            let Some(source) = resolved.source else {
                return failed(format!("the role « {} » resolves to no model{}", self.role, resolved.said.map(|s| format!(": {s}")).unwrap_or_default()));
            };
            let llm = match (host.modele_nomme)(&source) {
                Ok(l) => l,
                Err(e) => return failed(format!("the model of the role « {} » does not connect: {e}", self.role)),
            };
            // Use the host's existing catalog and guards, never the raw manifest as a second policy.
            let backend = crate::backend_tools::BackendTools { backend: b };
            let declared = crate::declare::DeclarationTools { backend: b, inner: &backend };
            // The target may be a created backend; task authority belongs to the captured origin.
            let in_task = created.is_some();
            let guarded = super::chat::OutilsDuChat::de(b, &declared, in_task)
                .avec_empreinte(Arc::new(Mutex::new(super::empreintes::Empreintes::default())), 1, p.workspace_root())
                .avec_les_vues(host.vues_de(&self.backend_id))
                .with_imports(host.imported_tools(b, &self.backend_id));
            let role = match crate::dataflow::agent_turn_node::tool_names(self.declared.get("tools")) {
                Ok(names) => names,
                Err(why) => return failed(why),
            };
            let mut catalog_defs = crate::agent::ToolBox::tool_defs(&guarded);
            if let Some(files) = &created { host.defs_with_created_backends(files, &mut catalog_defs); }
            let catalog: Vec<String> = catalog_defs.into_iter().map(|d| d.name).collect();
            let allowed = crate::dataflow::agent_turn_node::selected_tools(&catalog, input.tools.as_deref(), role.as_deref());
            let tools = Offered { inner: &guarded, allowed, graph_nodes: names(&self.declared["graph_nodes"]), trace: Mutex::new(Vec::new()), agents: Some(host.agent_adapters(&self.backend_id)), scope: scope.clone(), host: Arc::downgrade(&host), created: created.clone() };
            let max_steps = input.limits["max_steps"].as_u64().unwrap_or(8).clamp(1, 100) as usize;
            let limits = crate::agent::AgentLimits { max_iterations: max_steps, ..Default::default() };
            let mut request = input.prompt.clone();
            for c in &input.context {
                request.push_str("\n\n");
                request.push_str(c);
            }
            let mut turns = Vec::new();
            if let Some(instruction) = self.declared["instruction"].as_str().filter(|i| !i.trim().is_empty()) {
                turns.push(Turn::system(instruction));
            }
            turns.push(Turn::user(request));
            let mut sink = crate::llm::StringSink::default();
            let run_id = scope.as_ref().map(|s| s.caller().run.clone()).unwrap_or_else(|| crate::events::new_run_id(&self.name));
            // Live publication and the returned trace are the same native events. An explicitly absent
            // capability stays absent; neither the node's ports nor the model choose an execution parent.
            // The agent belongs to its originating task; only its tools borrow the target backend.
            // Its native events keep notifying that task's live thread, without a second event stream.
            let bus = match host.with_backend(&origin, |owner| owner.bus_de_publication()) {
                Ok(bus) => bus,
                Err(why) => return failed(why),
            };
            let mut receiver = (self.declared["streams_events"] == true).then(|| bus.subscribe(crate::events::topic::AGENT));
            let mut agent = crate::agent::Agent::new(llm.as_ref(), &tools)
                .with_limits(limits).with_name(&self.name).with_run_id(&run_id)
                .with_parent_run(crate::events::run_du_fil());
            if receiver.is_some() { agent = agent.with_events(bus); }
            let run = agent.run(&mut turns, &mut sink);
            let mut events = Vec::new();
            let mut event_overflow = false;
            if let Some(rx) = receiver.as_mut() {
                loop {
                    match rx.try_recv() {
                        Ok(e) if e.run() == Some(run_id.as_str()) => events.push(e.to_json()),
                        Ok(_) => {},
                        Err(async_broadcast::TryRecvError::Overflowed(_)) => event_overflow = true,
                        Err(_) => break,
                    }
                }
            }
            let mut missing = serde_json::Map::new();
            if event_overflow { missing.insert("events".into(), json!("the bounded live event buffer overflowed; returned events are incomplete")); }

            let trace = tools.trace.into_inner().unwrap_or_else(|p| p.into_inner());
            match run {
                Ok(r) => {
                    use crate::agent::StopReason;
                    let mut status = match &r.stop {
                        StopReason::Finished(_) => json!({ "state": "finished" }),
                        StopReason::MaxIterations => json!({ "state": "stopped", "why": format!("the turn reached its max_steps ({max_steps})") }),
                        StopReason::TokenBudget => json!({ "state": "stopped", "why": "the turn reached its token budget" }),
                        StopReason::Cancelled => json!({ "state": "stopped", "why": "cancelled" }),
                        other => json!({ "state": "stopped", "why": format!("{other:?}") }),
                    };
                    let errors = trace.iter().filter(|t| t["outcome"] != "ok").count();
                    status["tools"] = json!({"state":if errors == 0 {"ok"} else {"error"},"errors":errors});
                    TurnOutput {
                        report: r.text,
                        trace,
                        events,
                        missing,
                        usage: Some(json!({
                            "prompt_tokens": r.usage.prompt_tokens,
                            "cached_prompt_tokens": r.usage.cached_prompt_tokens,
                            "completion_tokens": r.usage.completion_tokens,
                            "model": crate::model_source::Modeles::nom(&source),
                            "run": scope.as_ref().map(|s| &s.caller().run),
                            "session": scope.as_ref().map(|s| &s.caller().session),
                            "ancestor_runs": scope.as_ref().map(Scope::ancestor_runs),
                        })),
                        status,
                        ..Default::default()
                    }
                }
                Err(e) => TurnOutput { trace, events, missing, ..failed(format!("the turn failed: {e}")) },
            }
        });
        outcome.unwrap_or_else(failed)
    }
}
