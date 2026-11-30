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
        let (host, backend_id) = (Arc::downgrade(self), backend_id.to_string());
        let config = self.racines_de_code().ok().map(|r| r.config);
        Arc::new(move |name: &str| -> Option<Arc<dyn AgentAdapter>> {
            let table = crate::dataflow::agent_turn_node::agents_table(config.as_deref());
            let declared = table["agents"].get(name)?;
            match name {
                "teammate" => Some(Arc::new(TeammateAdapter {
                    host: host.clone(),
                    backend_id: backend_id.clone(),
                    role: declared["role"].as_str().unwrap_or("small").to_string(),
                })),
                _ => None,
            }
        })
    }
}

/// Our own teammate, on a role.
struct TeammateAdapter {
    host: Weak<DaemonHost>,
    backend_id: String,
    role: String,
}

fn failed(why: impl Into<String>) -> TurnOutput {
    TurnOutput { status: json!({ "state": "failed", "why": why.into() }), ..Default::default() }
}

/// The backend's tools, only those the turn offers; each call written in the trace.
struct Offered<'a> {
    inner: crate::backend_tools::BackendTools<'a>,
    allowed: Vec<String>,
    trace: Mutex<Vec<Value>>,
}

impl crate::agent::ToolBox for Offered<'_> {
    fn tool_defs(&self) -> Vec<ToolDef> {
        crate::agent::ToolBox::tool_defs(&self.inner).into_iter().filter(|d| self.allowed.contains(&d.name)).collect()
    }
    fn call(&self, call: &ToolCall) -> Turn {
        let target: String = call.arguments.chars().take(200).collect();
        if !self.allowed.contains(&call.name) {
            self.trace.lock().unwrap_or_else(|p| p.into_inner()).push(json!({ "tool": call.name, "target": target, "outcome": "refused" }));
            return Turn::tool_result(&call.id, &call.name, json!({ "ok": false, "error": format!("`{}` is not offered to this turn", call.name) }).to_string());
        }
        let turn = crate::agent::ToolBox::call(&self.inner, call);
        let failed = turn.content.starts_with("Error") || turn.content.contains("\"ok\":false");
        self.trace.lock().unwrap_or_else(|p| p.into_inner()).push(json!({ "tool": call.name, "target": target, "outcome": if failed { "error" } else { "ok" } }));
        turn
    }
}

impl AgentAdapter for TeammateAdapter {
    fn turn(&self, input: &TurnInput) -> TurnOutput {
        let Some(host) = self.host.upgrade() else { return failed("the host is gone") };
        let outcome = host.with_backend_id(&self.backend_id, |b| {
            let p = b.prepared();
            let resolved = host.resolve_model(&p.manifest.models, &p.manifest.roles, &[self.role.clone()]);
            let Some(source) = resolved.source else {
                return failed(format!("the role « {} » resolves to no model{}", self.role, resolved.said.map(|s| format!(": {s}")).unwrap_or_default()));
            };
            let llm = match (host.modele_nomme)(&source) {
                Ok(l) => l,
                Err(e) => return failed(format!("the model of the role « {} » does not connect: {e}", self.role)),
            };
            let tools = Offered { inner: crate::backend_tools::BackendTools { backend: b }, allowed: input.tools.clone(), trace: Mutex::new(Vec::new()) };
            let max_steps = input.limits["max_steps"].as_u64().unwrap_or(8).clamp(1, 100) as usize;
            let limits = crate::agent::AgentLimits { max_iterations: max_steps, ..Default::default() };
            let mut request = input.prompt.clone();
            for c in &input.context {
                request.push_str("\n\n");
                request.push_str(c);
            }
            let mut turns = vec![Turn::user(request)];
            let mut sink = crate::llm::StringSink::default();
            let run = crate::agent::Agent::new(llm.as_ref(), &tools).with_limits(limits).run(&mut turns, &mut sink);
            let trace = tools.trace.into_inner().unwrap_or_else(|p| p.into_inner());
            match run {
                Ok(r) => {
                    use crate::agent::StopReason;
                    let status = match &r.stop {
                        StopReason::Finished(_) => json!({ "state": "finished" }),
                        StopReason::MaxIterations => json!({ "state": "stopped", "why": format!("the turn reached its max_steps ({max_steps})") }),
                        StopReason::TokenBudget => json!({ "state": "stopped", "why": "the turn reached its token budget" }),
                        StopReason::Cancelled => json!({ "state": "stopped", "why": "cancelled" }),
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
                Err(e) => TurnOutput { trace, ..failed(format!("the turn failed: {e}")) },
            }
        });
        outcome.unwrap_or_else(failed)
    }
}
