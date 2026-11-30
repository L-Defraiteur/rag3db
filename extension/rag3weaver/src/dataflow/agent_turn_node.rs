//! **`AgentTurnNode`: one turn of an agent, the same node whatever the agent** (the ticket « un protocole d'agent et
//! ses adaptateurs », its section « Le nœud un tour d'agent », 29 November 2026; L1 of the vision « un gros modèle qui
//! décide, un petit qui écrit »). The graph composes the turn (`prompt`, `context`, `tools`, `limits`), an adapter runs
//! it — its inner loop the only black box — and everything after is graph again. The adapters are lent by the host
//! ([`AGENT_ADAPTERS_SERVICE`]); what an agent can do is said by its table (`dataflow/agents.json`), and an output it
//! cannot give is empty, with its reason.
//!
//! Inputs: `prompt` (the turn's request; a port, or the configuration), `context`, `session`, `tools`, `workspace`,
//! `limits`; configuration: `agent` (`teammate` by default), `on_permission`, `on_write`. Outputs: `report`, `trace`,
//! `diffs`, `session`, `usage`, `status`, `events`, and `turn`, all of them in one map (a tool's result).

use std::sync::Arc;

use serde_json::{json, Value};

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{take_or_clone, PortDef, PortType, PortValue};

/// The service that lends a graph the agents it can run.
pub const AGENT_ADAPTERS_SERVICE: &str = "agent_adapters";

/// What a turn is given.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct TurnInput {
    pub prompt: String,
    pub context: Vec<String>,
    pub session: Option<String>,
    /// The tools offered to this turn, by name; empty: none.
    pub tools: Vec<String>,
    pub workspace: Option<String>,
    /// `max_steps`, `timeout_s`, `max_usd`, as declared.
    pub limits: Value,
}

/// What a turn gives back. `missing` names the outputs the agent could not give, and why.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct TurnOutput {
    pub report: String,
    /// One line per call, written by the host: the tool, its target, its outcome.
    pub trace: Vec<Value>,
    pub diffs: Vec<Value>,
    pub session: Option<String>,
    pub usage: Option<Value>,
    /// `finished`, `stopped`, `failed` or `waiting`, and why.
    pub status: Value,
    pub events: Vec<Value>,
    pub missing: serde_json::Map<String, Value>,
}

/// An agent a turn can be run with: its name, and one turn.
pub trait AgentAdapter: Send + Sync {
    fn turn(&self, input: &TurnInput) -> TurnOutput;
}

/// The agents the host lends a graph, by name.
pub type AgentAdapters = Arc<dyn Fn(&str) -> Option<Arc<dyn AgentAdapter>> + Send + Sync>;

/// The table of the agents (`dataflow/agents.json`, the user's copy in its place).
pub fn agents_table(config: Option<&std::path::Path>) -> Value {
    let _ = config;
    Value::Null
}

pub struct AgentTurnNode {
    name: String,
    config: Value,
}

fn outputs() -> Vec<PortDef> {
    ["report", "trace", "diffs", "session", "usage", "status", "events", "turn"].iter().map(|p| PortDef::value(*p, PortType::Any, false)).collect()
}

fn inputs() -> Vec<PortDef> {
    ["prompt", "context", "session", "tools", "workspace", "limits"].iter().map(|p| PortDef::value(*p, PortType::Any, false)).collect()
}

impl Node for AgentTurnNode {
    fn node_type(&self) -> &'static str {
        "AgentTurnNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn inputs(&self) -> Vec<PortDef> {
        inputs()
    }
    fn outputs(&self) -> Vec<PortDef> {
        outputs()
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let _ = take_or_clone::<Value>;
        ctx.set_output("turn", PortValue::new(json!({ "status": { "state": "not written" } })));
        Ok(())
    }
}

pub struct AgentTurnNodeFactory;

impl NodeFactory for AgentTurnNodeFactory {
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        Ok(Box::new(AgentTurnNode { name: name.to_string(), config: config.clone() }))
    }
    fn node_type(&self) -> &str {
        "AgentTurnNode"
    }
    fn schema(&self) -> NodeSchema {
        let param = |name: &'static str, param_type, description: &'static str| ConfigParam {
            name: name.into(),
            param_type,
            required: false,
            default: None,
            description: description.into(),
            choices: None,
            json_schema: None,
        };
        NodeSchema {
            node_type: "AgentTurnNode".into(),
            description: "One turn of an agent (our teammate on a role, or an external agent by its adapter): the turn's \
                          request, context, tools and limits in; its report, trace, changes, session, usage and status out."
                .into(),
            inputs: inputs(),
            outputs: outputs(),
            config_params: vec![
                param("agent", ConfigParamType::String, "the agent, by its name in dataflow/agents.json; teammate by default"),
                param("prompt", ConfigParamType::String, "the turn's request, when no port gives it"),
                param("context", ConfigParamType::Json, "blocks added to the request, a list of texts"),
                param("tools", ConfigParamType::Json, "the tools offered to the turn, a list of names"),
                param("limits", ConfigParamType::Json, "max_steps, timeout_s, max_usd"),
                param("session", ConfigParamType::String, "a session to resume, when the agent can"),
                param("on_permission", ConfigParamType::String, "the graph that answers the agent's requests for an agreement"),
                param("on_write", ConfigParamType::String, "the graph that judges the agent's writes"),
            ],
        }
    }
}
