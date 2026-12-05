//! **The agents this host lends a backend's graphs** (30 November 2026, `AgentTurnNode`, L1): by their name in
//! `dataflow/agents.json`. The first is our own teammate on a role (`small` by default): its loop (`crate::agent`), the
//! role's model as the host resolves it, and the backend's own tools, only those the turn offers. The trace is the
//! host's: one line per call, the tool, its target and its outcome.

use std::sync::{Arc, Mutex, Weak};

use serde_json::{json, Value};

use super::DaemonHost;
use crate::dataflow::agent_turn_node::{AgentAdapter, AgentAdapters, TurnInput, TurnOutput};
use crate::llm::{ToolCall, Turn};
use crate::tools::ToolDef;

impl DaemonHost {
    pub(crate) fn agent_adapters(self: &Arc<Self>, backend_id: &str) -> AgentAdapters {
        self.agent_adapters_at(backend_id, 0, None)
    }

    /// **The agents of a turn at `depth`** (B2, 5 Dec 2026), `by`: the agent whose turn asks, and whether it delegates.
    /// Under a turn, an agent that does not delegate (`delegates: true` in its entry) is refused a turn of its own, as
    /// is any turn past the table's `max_depth` (1 by default): readably, and no model is asked for it.
    pub(crate) fn agent_adapters_at(self: &Arc<Self>, backend_id: &str, depth: usize, by: Option<(String, bool)>) -> AgentAdapters {
        let (host, backend_id) = (Arc::downgrade(self), backend_id.to_string());
        let config = self.racines_de_code().ok().map(|r| r.config);
        Arc::new(move |name: &str| -> Option<Arc<dyn AgentAdapter>> {
            let table = crate::dataflow::agent_turn_node::agents_table(config.as_deref());
            let declared = table["agents"].get(name)?.clone();
            let max_depth = table["max_depth"].as_u64().unwrap_or(1) as usize;
            if let Some((parent, delegates)) = by.as_ref() {
                let why = if !delegates {
                    Some(format!("le rôle « {parent} » ne délègue pas : son entrée de dataflow/agents.json ne dit pas `delegates: true` ; fais le travail toi-même avec tes outils"))
                } else if depth > max_depth {
                    Some(format!("le tour de « {name} » serait à la profondeur {depth}, au-delà de max_depth ({max_depth}) dans dataflow/agents.json"))
                } else {
                    None
                };
                if let Some(why) = why {
                    return Some(Arc::new(RefusedAdapter { why, declared }));
                }
            }
            // **A role of the team is an agent of the table** (B1, 2 Dec 2026): its adapter (`teammate` by its name or
            // by `adapter`), its role of model, its instruction, its tools, the nodes its graphs may play.
            match declared["adapter"].as_str().unwrap_or(name) {
                "teammate" => Some(Arc::new(TeammateAdapter {
                    host: host.clone(),
                    backend_id: backend_id.clone(),
                    role: declared["role"].as_str().unwrap_or("small").to_string(),
                    name: name.to_string(),
                    depth,
                    declared,
                })),
                _ => None,
            }
        })
    }
}

/// Our own teammate, on a role; `declared`: its entry of the table; `depth`: 0 for a graph's turn, 1 under a turn.
struct TeammateAdapter {
    host: Weak<DaemonHost>,
    backend_id: String,
    role: String,
    name: String,
    depth: usize,
    declared: Value,
}

/// A turn refused before any model is asked (B2): its reason is its report and its status.
struct RefusedAdapter {
    why: String,
    declared: Value,
}

impl AgentAdapter for RefusedAdapter {
    fn capabilities(&self) -> Value {
        self.declared.clone()
    }
    fn turn(&self, _input: &TurnInput) -> TurnOutput {
        TurnOutput { report: self.why.clone(), status: json!({ "state": "refused", "why": self.why }), ..Default::default() }
    }
}

/// **The bounds of a turn, applied** (B2, 5 Dec 2026): its `max_usd`, summed over the calls signed with its run — the
/// mechanism of the trial's cap and of the public entry's thresholds —, and its `timeout_s`; once one is passed, the
/// reason is kept and the turn stops at its next call.
struct Bounds {
    name: String,
    ledger: Arc<crate::usage_ledger::Ledger>,
    run: String,
    since: u64,
    max_usd: Option<f64>,
    timeout_s: Option<u64>,
    started: std::time::Instant,
    over: Arc<Mutex<Option<String>>>,
}

impl Bounds {
    fn check(&self) {
        if self.over.lock().unwrap_or_else(|p| p.into_inner()).is_some() {
            return;
        }
        let why = if let Some(t) = self.timeout_s.filter(|t| self.started.elapsed().as_secs() >= *t) {
            Some(format!("l'agent « {} » s'est arrêté après {} s : sa borne timeout_s est {t} s", self.name, self.started.elapsed().as_secs()))
        } else if let Some(max) = self.max_usd {
            let spent = crate::usage_ledger::Prices::in_force(&self.ledger.prices_path)
                .map(|p| super::journal::spent_where(&self.ledger, &p, self.since, true, |l| l.caller.run == self.run))
                .unwrap_or(0.0);
            (spent >= max).then(|| format!("l'agent « {} » s'est arrêté à {spent:.4} USD : sa borne max_usd est {max:.4} USD", self.name))
        } else {
            None
        };
        if why.is_some() {
            *self.over.lock().unwrap_or_else(|p| p.into_inner()) = why;
        }
    }
}

/// **The turn's model, bounded** (B2): before each call the bounds are checked, and once one is passed no call
/// leaves — a reply made of tool calls alone pushes no text a sink could stop.
struct BoundedLlm<'a> {
    inner: &'a dyn crate::llm::Llm,
    bounds: &'a Bounds,
}

impl crate::llm::Llm for BoundedLlm<'_> {
    fn generate(&self, turns: &[Turn], opts: &crate::llm::GenOptions, sink: &mut dyn crate::llm::TokenSink) -> Result<(crate::llm::Finish, crate::llm::Usage), crate::llm::LlmError> {
        self.bounds.check();
        if let Some(why) = self.bounds.over.lock().unwrap_or_else(|p| p.into_inner()).clone() {
            return Err(crate::llm::LlmError::Model(why));
        }
        self.inner.generate(turns, opts, sink)
    }
    fn context_len(&self) -> usize {
        self.inner.context_len()
    }
    fn name(&self) -> &str {
        self.inner.name()
    }
}

/// The turn's sink: it stops the next call once a bound is passed.
struct BoundedSink {
    inner: crate::llm::StringSink,
    over: Arc<Mutex<Option<String>>>,
}

impl crate::llm::TokenSink for BoundedSink {
    fn on_token(&mut self, delta: &str) -> crate::llm::Flow {
        if self.over.lock().unwrap_or_else(|p| p.into_inner()).is_some() {
            return crate::llm::Flow::Stop;
        }
        self.inner.on_token(delta)
    }
    fn on_reasoning(&mut self, delta: &str) -> crate::llm::Flow {
        if self.over.lock().unwrap_or_else(|p| p.into_inner()).is_some() {
            return crate::llm::Flow::Stop;
        }
        self.inner.on_reasoning(delta)
    }
    fn on_finish(&mut self, reason: &crate::llm::Finish) {
        self.inner.on_finish(reason)
    }
    fn on_retry(&mut self, event: &crate::llm::RetryEvent<'_>) -> crate::llm::Flow {
        if self.over.lock().unwrap_or_else(|p| p.into_inner()).is_some() {
            return crate::llm::Flow::Stop;
        }
        self.inner.on_retry(event)
    }
}

/// A bound of the turn: the graph's and the role's, the smaller.
fn bound_of(input: &Value, declared: &Value, key: &str) -> Option<f64> {
    match (input[key].as_f64(), declared["limits"][key].as_f64()) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// A list of names of the table.
fn names(v: &Value) -> Option<Vec<String>> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
}

fn failed(why: impl Into<String>) -> TurnOutput {
    TurnOutput { status: json!({ "state": "failed", "why": why.into() }), ..Default::default() }
}

/// The backend's tools, only those the turn offers; each call written in the trace.
struct Offered<'a> {
    inner: &'a (dyn crate::agent::ToolBox + Sync),
    allowed: Vec<String>,
    /// The node types the role's `run_graph` may play; `None`: those of the backend.
    graph_nodes: Option<Vec<String>>,
    trace: Mutex<Vec<Value>>,
    /// The turn's bounds, checked after each call.
    bounds: Option<&'a Bounds>,
}

impl Offered<'_> {
    /// **A graph outside the role's nodes**: the node types it plays that `graph_nodes` does not name, or why it
    /// cannot be read.
    fn outside_the_role(&self, call: &ToolCall) -> Option<String> {
        let allowed = self.graph_nodes.as_ref().filter(|_| call.name == "run_graph")?;
        let args: Value = serde_json::from_str(&call.arguments).unwrap_or(Value::Null);
        let Some(text) = args["mermaid"].as_str() else {
            return Some(format!("this role plays only graphs given whole (`mermaid`), its nodes checked against its graph_nodes {allowed:?}"));
        };
        let graph = match crate::dataflow::graph_tool::GraphTool::from_mermaid(text) {
            Ok(g) => g,
            Err(e) => return Some(format!("the graph does not read: {e}")),
        };
        let mut outside: Vec<String> = graph.template().nodes.iter().map(|n| n.node_type.clone()).filter(|t| !allowed.contains(t)).collect();
        outside.sort();
        outside.dedup();
        (!outside.is_empty()).then(|| format!("the node type(s) {} are not this role's: its graph_nodes are {allowed:?}", outside.join(", ")))
    }
}

impl crate::agent::ToolBox for Offered<'_> {
    fn tool_defs(&self) -> Vec<ToolDef> {
        crate::agent::ToolBox::tool_defs(self.inner).into_iter().filter(|d| self.allowed.contains(&d.name)).collect()
    }
    fn call(&self, call: &ToolCall) -> Turn {
        let target: String = call.arguments.chars().take(200).collect();
        if !self.allowed.contains(&call.name) {
            self.trace.lock().unwrap_or_else(|p| p.into_inner()).push(json!({ "tool": call.name, "target": target, "outcome": "refused" }));
            return Turn::tool_result(&call.id, &call.name, json!({ "ok": false, "error": format!("`{}` is not offered to this turn", call.name) }).to_string());
        }
        if let Some(why) = self.outside_the_role(call) {
            self.trace.lock().unwrap_or_else(|p| p.into_inner()).push(json!({ "tool": call.name, "target": target, "outcome": "refused" }));
            return Turn::tool_result(&call.id, &call.name, json!({ "ok": false, "error": why }).to_string());
        }
        let turn = crate::agent::ToolBox::call(self.inner, call);
        if let Some(b) = self.bounds {
            b.check();
        }
        let failed = turn.content.starts_with("Error") || turn.content.contains("\"ok\":false");
        self.trace.lock().unwrap_or_else(|p| p.into_inner()).push(json!({ "tool": call.name, "target": target, "outcome": if failed { "error" } else { "ok" } }));
        turn
    }
}

impl AgentAdapter for TeammateAdapter {
    fn capabilities(&self) -> Value {
        self.declared.clone()
    }

    fn turn(&self, input: &TurnInput) -> TurnOutput {
        let Some(host) = self.host.upgrade() else { return failed("the host is gone") };
        let outcome = host.with_backend_id(&self.backend_id, |b| {
            // The host's own ledger, and the turn's calls signed with a run of its own (B2): its bounds sum them.
            let _ledger = host.ledger_in_use();
            let run_id = format!("agent:{}:{}", self.name, crate::events::maintenant_ms());
            let _signed = crate::usage_ledger::attribute(crate::usage_ledger::Caller { run: run_id.clone(), ..crate::usage_ledger::current_caller() });
            let bounds = Bounds {
                name: self.name.clone(),
                ledger: host.ledger(),
                run: run_id,
                since: crate::events::maintenant_ms(),
                max_usd: bound_of(&input.limits, &self.declared, "max_usd"),
                timeout_s: bound_of(&input.limits, &self.declared, "timeout_s").map(|t| t.max(0.0) as u64),
                started: std::time::Instant::now(),
                over: Arc::new(Mutex::new(None)),
            };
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
            let in_task = host.taches.lock().unwrap_or_else(|p| p.into_inner()).contains_key(p.manifest_path());
            let guarded = super::chat::OutilsDuChat::de(b, &declared, in_task)
                .avec_empreinte(Arc::new(Mutex::new(super::empreintes::Empreintes::default())), 1, p.workspace_root())
                .avec_les_vues(host.vues_de(&self.backend_id))
                .with_imports(host.imported_tools(b, &self.backend_id));
            let role = match crate::dataflow::agent_turn_node::tool_names(self.declared.get("tools")) {
                Ok(names) => names,
                Err(why) => return failed(why),
            };
            let catalog: Vec<String> = crate::agent::ToolBox::tool_defs(&guarded).into_iter().map(|d| d.name).collect();
            let allowed = crate::dataflow::agent_turn_node::selected_tools(&catalog, input.tools.as_deref(), role.as_deref());
            let tools = Offered { inner: &guarded, allowed, graph_nodes: names(&self.declared["graph_nodes"]), trace: Mutex::new(Vec::new()), bounds: Some(&bounds) };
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
            let mut sink = BoundedSink { inner: crate::llm::StringSink::default(), over: bounds.over.clone() };
            // Under this turn, the agents are those of the next depth, asked by this one (B2).
            let under = host.agent_adapters_at(&self.backend_id, self.depth + 1, Some((self.name.clone(), self.declared["delegates"] == true)));
            let bounded = BoundedLlm { inner: llm.as_ref(), bounds: &bounds };
            let run = crate::backend::with_agent_adapters(Some(under), || crate::agent::Agent::new(&bounded, &tools).with_limits(limits).run(&mut turns, &mut sink));
            let passed = bounds.over.lock().unwrap_or_else(|p| p.into_inner()).clone();
            let trace = tools.trace.into_inner().unwrap_or_else(|p| p.into_inner());
            match run {
                Ok(r) => {
                    use crate::agent::StopReason;
                    let status = match &r.stop {
                        StopReason::Finished(_) => json!({ "state": "finished" }),
                        StopReason::MaxIterations => json!({ "state": "stopped", "why": format!("the turn reached its max_steps ({max_steps})") }),
                        StopReason::TokenBudget => json!({ "state": "stopped", "why": "the turn reached its token budget" }),
                        StopReason::Cancelled => json!({ "state": "stopped", "why": passed.clone().unwrap_or_else(|| "cancelled".into()) }),
                        other => json!({ "state": "stopped", "why": format!("{other:?}") }),
                    };
                    TurnOutput {
                        report: r.text,
                        trace,
                        usage: Some(json!({
                            "prompt_tokens": r.usage.prompt_tokens,
                            "cached_prompt_tokens": r.usage.cached_prompt_tokens,
                            "completion_tokens": r.usage.completion_tokens,
                            "model": crate::model_source::Modeles::nom(&source),
                        })),
                        status,
                        ..Default::default()
                    }
                }
                // A bound passed is a stop, said to the agent that asked, never a failure.
                Err(_) if passed.is_some() => TurnOutput { trace, status: json!({ "state": "stopped", "why": passed }), ..Default::default() },
                Err(e) => TurnOutput { trace, ..failed(format!("the turn failed: {e}")) },
            }
        });
        outcome.unwrap_or_else(failed)
    }
}
