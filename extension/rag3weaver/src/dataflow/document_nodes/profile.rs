//! **`ProfileColumnsNode`**: what each column of a table holds, over all its rows (the vehicle catalogue, 29 November
//! 2026). It describes, and decides nothing: how full the column is, its distinct values with their counts, the share
//! of unique values, a few examples, the kinds of origin, the links, and the shape of its numbers — the native ones,
//! and the texts that read as a number, by their shape (`12 500,50` → `99 999,99`) and the symbols around them.

use serde_json::Value;

use crate::dataflow::node::{Node, NodeContext};
use crate::dataflow::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use crate::dataflow::port::{PortDef, PortType};

/// Profiles the columns of one sheet of a document (`ReadDocumentNode`), or of a table `{header, rows, links}`.
pub struct ProfileColumnsNode {
    name: String,
    config: Value,
    #[allow(dead_code)]
    sheet: Option<String>,
    #[allow(dead_code)]
    examples: usize,
    #[allow(dead_code)]
    top: usize,
}

fn inputs() -> Vec<PortDef> {
    vec![PortDef::value("document", PortType::Map, true)]
}

fn outputs() -> Vec<PortDef> {
    vec![PortDef::value("profile", PortType::Map, false)]
}

impl Node for ProfileColumnsNode {
    fn node_type(&self) -> &'static str {
        "ProfileColumnsNode"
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
    fn execute(&mut self, _ctx: &mut NodeContext) -> Result<(), String> {
        Err("ProfileColumnsNode: not profiled yet".into())
    }
}

pub struct ProfileColumnsNodeFactory;

fn count(config: &Value, key: &str, default: usize) -> Result<usize, String> {
    match config.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v.as_u64().map(|n| n as usize).ok_or_else(|| format!("ProfileColumnsNode: `{key}` is a count, not {v}")),
    }
}

fn param(name: &'static str, param_type: ConfigParamType, default: Option<Value>, description: &'static str) -> ConfigParam {
    ConfigParam { name: name.into(), param_type, required: false, default, description: description.into(), choices: None, json_schema: None }
}

impl NodeFactory for ProfileColumnsNodeFactory {
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        let sheet = match config.get("sheet") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) => Some(s.clone()).filter(|s| !s.is_empty()),
            Some(v) => return Err(format!("ProfileColumnsNode: `sheet` is a sheet's name, not {v}")),
        };
        Ok(Box::new(ProfileColumnsNode {
            name: name.to_string(),
            config: config.clone(),
            sheet,
            examples: count(config, "examples", 5)?,
            top: count(config, "top", 20)?,
        }))
    }
    fn node_type(&self) -> &str {
        "ProfileColumnsNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "ProfileColumnsNode".into(),
            description: "What each column of a table holds, over all its rows: filled and empty, distinct values with \
                          their counts, the share of unique values, examples, kinds of origin, links, and the shape of \
                          its numbers (native, and texts that read as a number by their shape and the symbols around \
                          them). It describes; it decides nothing."
                .into(),
            inputs: inputs(),
            outputs: outputs(),
            config_params: vec![
                param("sheet", ConfigParamType::String, None, "the sheet to profile, by its name; by default the first"),
                param("examples", ConfigParamType::Int, Some(serde_json::json!(5)), "how many distinct examples per column"),
                param("top", ConfigParamType::Int, Some(serde_json::json!(20)), "how many distinct values, the most frequent first"),
            ],
        }
    }
}

/// The profile of a table `{header, rows, links}` named `sheet`.
pub fn profile_table(_table: &Value, sheet: &str, _examples: usize, _top: usize) -> Value {
    serde_json::json!({ "sheet": sheet })
}
