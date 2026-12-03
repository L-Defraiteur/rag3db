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

/// The backend actually executing this graph, issued by the runtime, never by prompt/session/ports.
pub const AGENT_TURN_CONTEXT_SERVICE: &str = "agent_turn_context";
#[derive(Clone)]
pub struct AgentTurnContext {
    pub backend_manifest: std::path::PathBuf,
}


/// What a turn is given.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct TurnInput {
    pub prompt: String,
    pub context: Vec<String>,
    pub session: Option<String>,
    /// None: the authorized catalog; Some([]): explicitly no tool.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<String>>,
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
    /// A host may bind a turn to its actual execution backend while retaining the adapter's authority.
    fn turn_in(&self, input: &TurnInput, _context: &AgentTurnContext) -> TurnOutput { self.turn(input) }

    /// What the agent can do, as its table declares it where the host reads it (2 Dec 2026); `Null`: the table of the
    /// user's configuration says it.
    fn capabilities(&self) -> Value {
        Value::Null
    }
}

/// The agents the host lends a graph, by name.
pub type AgentAdapters = Arc<dyn Fn(&str) -> Option<Arc<dyn AgentAdapter>> + Send + Sync>;

/// The table of the agents (`dataflow/agents.json`, the user's copy in its place).
pub fn agents_table(config: Option<&std::path::Path>) -> Value {
    const SHIPPED: &str = include_str!("../../templates/dataflow/agents.json");
    super::table_node::read_table("dataflow/agents.json", config)
        .map(|(v, _)| v)
        .ok()
        .filter(|v| v["agents"].is_object())
        .unwrap_or_else(|| serde_json::from_str(SHIPPED).unwrap_or(Value::Null))
}

/// A value of the node: its port when wired, its configuration otherwise.
fn given(ctx: &mut NodeContext, config: &Value, name: &str) -> Value {
    ctx.take_input(name).and_then(take_or_clone::<Value>).unwrap_or_else(|| config.get(name).cloned().unwrap_or(Value::Null))
}

/// Parse an optional list without making malformed or empty input inherit capabilities.
pub(crate) fn tool_names(value: Option<&Value>) -> Result<Option<Vec<String>>, String> {
    match value {
        None => Ok(None),
        Some(Value::Array(a)) => a.iter().map(|v| v.as_str().map(str::to_string).ok_or_else(|| "tools must contain only names".to_string())).collect::<Result<Vec<_>, _>>().map(Some),
        Some(_) => Err("tools must be a list of names; omit it to use the authorized catalog".into()),
    }
}

/// The same intersection bounds the advertised catalog and every executable call.
pub(crate) fn selected_tools(catalog: &[String], requested: Option<&[String]>, role: Option<&[String]>) -> Vec<String> {
    catalog.iter().filter(|n| requested.is_none_or(|r| r.contains(n)) && role.is_none_or(|r| r.contains(n))).cloned().collect()
}

/// The statically bounded names, before an actual backend intersects its catalog.
pub(crate) fn bounded_tools(config: &Value, capability: &Value) -> Result<Option<Vec<String>>, String> {
    let requested = tool_names(config.get("tools"))?;
    let role = tool_names(capability.get("tools"))?;
    Ok(requested.as_ref().or(role.as_ref()).map(|candidates| selected_tools(candidates, requested.as_deref(), role.as_deref())))
}

/// A dynamic tools port cannot prove read-only behavior before it is evaluated.
/// The backend supplies its actual adapter's capabilities, not graph-supplied metadata.
pub(crate) fn turn_dry_run(config: &Value, capability: &Value, reading: &Value, wired: bool) -> super::node_registry::DryRun {
    use super::node_registry::DryRun;
    let effect = DryRun::Effect("write");
    let agent = config["agent"].as_str().unwrap_or("teammate");
    if wired || capability["adapter"].as_str().unwrap_or(agent) != "teammate" || capability["delegates_writes"] == true { return effect; }
    let Ok(Some(selected)) = bounded_tools(config, capability) else { return effect };
    let reading: Vec<&str> = reading.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if selected.iter().all(|n| reading.contains(&n.strip_prefix("atelier_").unwrap_or(n))) { DryRun::Model } else { effect }
}

/// A list of texts from a value: a list, or one text.
fn texts(v: &Value) -> Vec<String> {
    match v {
        Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect(),
        Value::String(s) if !s.is_empty() => vec![s.clone()],
        _ => Vec::new(),
    }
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
        let agent = self.config.get("agent").and_then(Value::as_str).unwrap_or("teammate").to_string();
        let adapters = ctx
            .service::<AgentAdapters>(AGENT_ADAPTERS_SERVICE)
            .cloned()
            .ok_or_else(|| format!("AgentTurnNode « {} »: no host lends agents to this graph", self.name))?;
        // **The agent as the host declares it** (2 Dec 2026, the team's roles): the host reads its table where its
        // configuration is, and its adapter says what the agent can do.
        let Some(adapter) = adapters(&agent) else {
            let config_dir = crate::code_tree::Roots::of_user().ok().map(|r| r.config);
            let table = agents_table(config_dir.as_deref());
            let known: Vec<&String> = table["agents"].as_object().map(|o| o.keys().collect()).unwrap_or_default();
            return Err(format!("AgentTurnNode « {} »: unknown agent « {agent} », or no adapter for it (dataflow/agents.json declares: {known:?})", self.name));
        };
        let capabilities = match adapter.capabilities() {
            Value::Null => {
                let config_dir = crate::code_tree::Roots::of_user().ok().map(|r| r.config);
                agents_table(config_dir.as_deref())["agents"].get(&agent).cloned().unwrap_or(Value::Null)
            }
            c => c,
        };
        let tools_value = match ctx.take_input("tools") {
            Some(v) => Some(take_or_clone::<Value>(v).ok_or("AgentTurnNode tools port must carry JSON")?),
            None => self.config.get("tools").cloned(),
        };
        let requested_tools = tool_names(tools_value.as_ref())?;
        let prompt = given(ctx, &self.config, "prompt");
        let input = TurnInput {
            prompt: prompt.as_str().map(str::to_string).unwrap_or_else(|| if prompt.is_null() { String::new() } else { prompt.to_string() }),
            context: texts(&given(ctx, &self.config, "context")),
            session: given(ctx, &self.config, "session").as_str().map(str::to_string),
            tools: requested_tools,
            workspace: given(ctx, &self.config, "workspace").as_str().map(str::to_string),
            limits: given(ctx, &self.config, "limits"),
        };
        if input.prompt.trim().is_empty() {
            return Err(format!("AgentTurnNode « {} »: the turn has no prompt", self.name));
        }
        let mut out = match ctx.service::<AgentTurnContext>(AGENT_TURN_CONTEXT_SERVICE) {
            Some(context) => adapter.turn_in(&input, context),
            None => adapter.turn(&input),
        };
        // **What the agent cannot give is empty, with its reason** (its table).
        let cannot = |what: &str| format!("the agent « {agent} » does not {what} (dataflow/agents.json)");
        if capabilities["resume_session"] != true {
            out.session = None;
            out.missing.insert("session".into(), json!(cannot("keep a session")));
        }
        if capabilities["streams_events"] != true {
            out.events.clear();
            out.missing.insert("events".into(), json!(cannot("stream its events")));
        }
        if capabilities["reports_usage"] != true {
            out.usage = None;
            out.missing.insert("usage".into(), json!(cannot("report its usage")));
        }
        if capabilities["delegates_writes"] != true {
            out.missing.insert("diffs".into(), json!(cannot("delegate its writes: what it changed is seen by the net of the task's files")));
        }
        let turn = serde_json::to_value(&out).map_err(|e| e.to_string())?;
        for port in ["report", "trace", "diffs", "session", "usage", "status", "events"] {
            ctx.set_output(port, PortValue::new(turn[port].clone()));
        }
        ctx.set_output("turn", PortValue::new(turn));
        Ok(())
    }
}

pub struct AgentTurnNodeFactory;

impl NodeFactory for AgentTurnNodeFactory {
    /// **Its dry-run nature, by its agent and the tools it is offered** (30 November 2026): our own agent
    /// (the teammate adapter, including declared roles) with a static reading-only bound or explicit [] is a model
    /// call. The backend also checks the actual tool graphs and guards. An unbounded omission, external adapter or
    /// connected tools port is conservatively an effect: it stands in.
    fn dry_run(&self, config: &Value) -> super::node_registry::DryRun {
        let table = agents_table(None);
        let agent = config.get("agent").and_then(Value::as_str).unwrap_or("teammate");
        turn_dry_run(config, &table["agents"][agent], &table["reading_tools"], false)
    }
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
                param("tools", ConfigParamType::Json, "tools: omitted uses the authorized catalog, [] offers none, a list intersects it and the role"),
                param("limits", ConfigParamType::Json, "max_steps, timeout_s, max_usd"),
                param("session", ConfigParamType::String, "a session to resume, when the agent can"),
                param("on_permission", ConfigParamType::String, "the graph that answers the agent's requests for an agreement"),
                param("on_write", ConfigParamType::String, "the graph that judges the agent's writes"),
            ],
        }
    }
}

#[cfg(test)]
mod dry_run_tests {
    use super::*;
    use crate::dataflow::node_registry::DryRun;

    /// **A turn says its dry-run nature by the tools it is offered** (30 November 2026): a turn offered reading tools
    /// only, or none, is a model call, played under the task's budget; a turn offered a tool that edits or runs, or
    /// a tool it does not know, or its tools by a port only, is an effect, and stands in.
    #[test]
    fn a_turn_says_its_dry_run_nature_by_its_tools() {
        let f = AgentTurnNodeFactory;
        assert_eq!(f.dry_run(&json!({"tools": ["read_file", "search_code", "atelier_grep_files"]})), DryRun::Model);
        assert_eq!(f.dry_run(&json!({"tools": []})), DryRun::Model, "no tool: a model call");
        assert_eq!(f.dry_run(&json!({"tools": ["read_file", "edit"]})), DryRun::Effect("write"));
        assert_eq!(f.dry_run(&json!({"tools": ["run_command"]})), DryRun::Effect("write"));
        assert_eq!(f.dry_run(&json!({"tools": ["read_file", "something_new"]})), DryRun::Effect("write"), "a tool it does not know");
        assert_eq!(f.dry_run(&json!({})), DryRun::Effect("write"), "tools by a port only: not known before the turn");
        // An agent other than ours writes by its own means, whatever it is offered.
        assert_eq!(f.dry_run(&json!({"agent": "claude-code", "tools": []})), DryRun::Effect("write"), "an external agent");
        assert_eq!(f.dry_run(&json!({"agent": "teammate", "tools": ["read_file"]})), DryRun::Model);
        // The reading tools are a declared table, the user's copy in its place.
        assert!(agents_table(None)["reading_tools"].as_array().is_some_and(|t| t.iter().any(|n| n == "read_file")), "the table declares them");
    }
}
