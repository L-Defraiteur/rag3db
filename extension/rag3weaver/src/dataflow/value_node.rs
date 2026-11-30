//! **`ValueNode`** (28 November 2026, the ticket of 26 November): no input, one typed output, one value. It serves when
//! several nodes read the same setting — the number of candidates read by the search and by the decision — changed in
//! one place; the parent graph's `%% param` are its written form. One thing: give its value.
//!
//! Its output carries JSON, so its type is one of the ports that carry JSON (`Map`, `Any`): a port that carries
//! another Rust type (`Results`, `Text`…) would refuse a JSON value at the run, so it is refused at the declaration.

use serde_json::Value;

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType, PortValue};

/// The types a value node's output can declare: the ports that carry JSON.
const TYPES: [(&str, PortType); 2] = [("Map", PortType::Map), ("Any", PortType::Any)];

fn port_type(config: &Value) -> Result<PortType, String> {
    match config.get("type") {
        None | Some(Value::Null) => Ok(PortType::Map),
        Some(Value::String(t)) => TYPES
            .iter()
            .find(|(name, _)| name == t)
            .map(|(_, p)| *p)
            .ok_or_else(|| format!("ValueNode: type « {t} » is not a type a value carries ({})", TYPES.map(|(n, _)| n).join(", "))),
        Some(other) => Err(format!("ValueNode: type is a name ({}), not {other}", TYPES.map(|(n, _)| n).join(", "))),
    }
}

pub struct ValueNode {
    name: String,
    value: Value,
    port_type: PortType,
}

impl Node for ValueNode {
    fn node_type(&self) -> &str {
        "ValueNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn inputs(&self) -> Vec<PortDef> {
        Vec::new()
    }
    fn outputs(&self) -> Vec<PortDef> {
        vec![PortDef::value("value", self.port_type, true)]
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        ctx.emit("value", PortValue::new(self.value.clone())).map_err(|e| -> String { e.into() })
    }
}

pub struct ValueNodeFactory;

impl ValueNodeFactory {
    fn schema_with(port_type: PortType) -> NodeSchema {
        NodeSchema {
            node_type: "ValueNode".into(),
            description: "A value set in one place: no input, one typed output (`value`) that gives it to every node it is wired to.".into(),
            inputs: Vec::new(),
            outputs: vec![PortDef::value("value", port_type, true)],
            config_params: vec![
                ConfigParam {
                    name: "value".into(),
                    param_type: ConfigParamType::Json,
                    required: true,
                    default: None,
                    description: "The value the node gives.".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "type".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(Value::String("Map".into())),
                    description: "The type of its output: a port that carries JSON (Map, Any).".into(),
                    choices: Some(super::node_registry::Choices::Fixed(TYPES.map(|(n, _)| n.to_string()).to_vec())),
                    json_schema: None,
                },
            ],
        }
    }
}

impl NodeFactory for ValueNodeFactory {
    // It gives its value.
    fn dry_run(&self, _config: &serde_json::Value) -> crate::dataflow::node_registry::DryRun {
        crate::dataflow::node_registry::DryRun::Play
    }
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        let value = config.get("value").cloned().ok_or("ValueNode: it needs `value`")?;
        Ok(Box::new(ValueNode { name: name.to_string(), value, port_type: port_type(config)? }))
    }
    fn node_type(&self) -> &str {
        "ValueNode"
    }
    fn schema(&self) -> NodeSchema {
        Self::schema_with(PortType::Map)
    }
    fn schema_for(&self, config: &Value) -> NodeSchema {
        Self::schema_with(port_type(config).unwrap_or(PortType::Map))
    }
}

#[cfg(test)]
#[path = "value_node/tests.rs"]
mod tests;
