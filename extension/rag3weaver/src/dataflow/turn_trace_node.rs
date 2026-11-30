//! **`TurnTraceNode`: the first layer of an agent's report, written by the host** (30 November 2026, L2 of the vision
//! « un gros modèle qui décide, un petit qui écrit »): what the agent did, one line per call — the tool, its target, its
//! outcome — until a tool is called `group_from` times or more in the same folder (`dataflow/turn_trace.json`); then one
//! line: « 14 × read_file in src/teammate/ (1 failed) ». Exact, free, and never the model's own account of itself.

use serde_json::{json, Value};

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{take_or_clone, PortDef, PortType, PortValue};

/// The table's threshold (`dataflow/turn_trace.json`, the user's copy in its place).
pub fn group_from(config: Option<&std::path::Path>) -> usize {
    let _ = config;
    usize::MAX
}

/// The lines of a trace: `{tool, target, outcome}` each; grouped by tool and folder from `from` calls.
pub fn trace_lines(trace: &[Value], from: usize) -> Vec<String> {
    let _ = (trace, from);
    Vec::new()
}

pub struct TurnTraceNode {
    name: String,
    config: Value,
}

impl Node for TurnTraceNode {
    fn node_type(&self) -> &'static str {
        "TurnTraceNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn inputs(&self) -> Vec<PortDef> {
        vec![PortDef::value("trace", PortType::Any, true)]
    }
    fn outputs(&self) -> Vec<PortDef> {
        vec![PortDef::value("lines", PortType::Any, false), PortDef::value("text", PortType::Text, false)]
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let trace = ctx.take_input("trace").and_then(take_or_clone::<Value>).unwrap_or(Value::Null);
        let calls = trace.as_array().cloned().unwrap_or_default();
        let from = match self.config.get("group_from").and_then(Value::as_u64) {
            Some(n) => n as usize,
            None => group_from(crate::code_tree::Roots::of_user().ok().map(|r| r.config).as_deref()),
        };
        let lines = trace_lines(&calls, from);
        ctx.set_output("text", PortValue::new(lines.join("\n")));
        ctx.set_output("lines", PortValue::new(json!(lines)));
        Ok(())
    }
}

pub struct TurnTraceNodeFactory;

impl NodeFactory for TurnTraceNodeFactory {
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        Ok(Box::new(TurnTraceNode { name: name.to_string(), config: config.clone() }))
    }
    fn node_type(&self) -> &str {
        "TurnTraceNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "TurnTraceNode".into(),
            description: "Writes an agent turn's trace for the large model: one line per call (tool, target, outcome), \
                          grouped by tool and folder from group_from calls (dataflow/turn_trace.json)."
                .into(),
            inputs: vec![PortDef::value("trace", PortType::Any, true)],
            outputs: vec![PortDef::value("lines", PortType::Any, false), PortDef::value("text", PortType::Text, false)],
            config_params: vec![ConfigParam {
                name: "group_from".into(),
                param_type: ConfigParamType::Int,
                required: false,
                default: None,
                description: "calls of one tool in one folder from which they are said in one line; the table's by default".into(),
                choices: None,
                json_schema: None,
            }],
        }
    }
}

#[cfg(test)]
#[path = "turn_trace_node/lines_tests.rs"]
mod lines_tests;
