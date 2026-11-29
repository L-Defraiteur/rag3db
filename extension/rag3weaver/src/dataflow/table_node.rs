//! **`ReadTableNode`: a declared table, by its name** (the vehicle catalogue, 29 November 2026). A data template — a
//! JSON file of rules, of patterns, of thresholds — is given to the graph by its name under `templates/`; the user's
//! own copy, `<config>/templates/<name>`, takes the shipped one's place, without recompiling. A name, not a path: no
//! `..`, no root, a `.json` only.

use serde_json::Value;

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType};

/// The service that gives the user's configuration folder (a `PathBuf`); without it, the user's own folder.
pub const USER_CONFIG_SERVICE: &str = "user_config_dir";

pub struct ReadTableNode {
    name: String,
    config: Value,
    #[allow(dead_code)]
    table: String,
}

fn outputs() -> Vec<PortDef> {
    vec![PortDef::value("table", PortType::Any, false)]
}

impl Node for ReadTableNode {
    fn node_type(&self) -> &'static str {
        "ReadTableNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn outputs(&self) -> Vec<PortDef> {
        outputs()
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, _ctx: &mut NodeContext) -> Result<(), String> {
        Err("ReadTableNode: not read yet".into())
    }
}

pub struct ReadTableNodeFactory;

impl NodeFactory for ReadTableNodeFactory {
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        let table = match config.get("name") {
            Some(Value::String(s)) if !s.is_empty() => s.clone(),
            _ => return Err("ReadTableNode: `name` (the table's name under templates/, such as catalog/catalog_rules.json) is required".into()),
        };
        Ok(Box::new(ReadTableNode { name: name.to_string(), config: config.clone(), table }))
    }
    fn node_type(&self) -> &str {
        "ReadTableNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "ReadTableNode".into(),
            description: "A declared table (a JSON data template) by its name under templates/: the user's own copy, \
                          <config>/templates/<name>, takes the shipped one's place, without recompiling. A name, not a path."
                .into(),
            inputs: vec![],
            outputs: outputs(),
            config_params: vec![ConfigParam {
                name: "name".into(),
                param_type: ConfigParamType::String,
                required: true,
                default: None,
                description: "the table's name under templates/, such as catalog/catalog_rules.json".into(),
                choices: None,
                json_schema: None,
            }],
        }
    }
}

#[cfg(test)]
mod tests;
