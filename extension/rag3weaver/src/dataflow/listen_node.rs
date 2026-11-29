//! **`ListenNode`: waiting on asynchronous nodes** (the ticket of 24 November 2026, « La forme du nœud d'attente »).
//! Its input `channels` takes the handles of asynchronous nodes (a `SpawnNode`'s `run`), or names of channels in its
//! configuration; its outputs are deduced from the wiring at validation — one per source, named after it, of the type
//! of its result — plus `errors`. `mode: all` joins them all; `timeout_s`, bounded, expires as a typed error.

use serde_json::Value;

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType};

pub struct ListenNode {
    name: String,
    config: Value,
}

impl Node for ListenNode {
    fn node_type(&self) -> &'static str {
        "ListenNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn inputs(&self) -> Vec<PortDef> {
        vec![PortDef::value("channels", PortType::Any, false)]
    }
    fn outputs(&self) -> Vec<PortDef> {
        vec![PortDef::value("errors", PortType::Map, false)]
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, _ctx: &mut NodeContext) -> Result<(), String> {
        Err("ListenNode: not listening yet".into())
    }
}

pub struct ListenNodeFactory;

impl NodeFactory for ListenNodeFactory {
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        Ok(Box::new(ListenNode { name: name.to_string(), config: config.clone() }))
    }
    fn node_type(&self) -> &str {
        "ListenNode"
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
            node_type: "ListenNode".into(),
            description: "Waits on asynchronous nodes: one output per source wired to `channels`, named after it and of the \
                          type of its result, deduced at validation, plus `errors`."
                .into(),
            inputs: vec![PortDef::value("channels", PortType::Any, false)],
            outputs: vec![PortDef::value("errors", PortType::Map, false)],
            config_params: vec![
                param("mode", ConfigParamType::String, "all: every source, one port each"),
                param("timeout_s", ConfigParamType::Float, "how long to wait, bounded; past it, a typed error"),
                param("channels", ConfigParamType::Json, "handles or names of channels given in text"),
            ],
        }
    }
}

#[cfg(test)]
mod tests;
