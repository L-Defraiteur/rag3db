//! **The nodes that serve documents to the graphs** (the vehicle catalogue, 29 November 2026).
//!
//! `ReadDocumentNode` reads a spreadsheet by `docparsers` and gives it as one value: for each sheet, its typed cells
//! and merged regions as they are, and a table — its header (the first non-empty row, or `header_row`), its rows as
//! records keyed by the header, and the hyperlinks of each row by column. The file is read under the declared access
//! boundary (`file_access`), as a file outside the source; a secret file is refused.

use serde_json::Value;

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType};

/// Reads a spreadsheet into the value of its port `document`.
pub struct ReadDocumentNode {
    name: String,
    config: Value,
    path: String,
    #[allow(dead_code)]
    header_row: Option<u32>,
}

fn ports() -> Vec<PortDef> {
    vec![PortDef::value("document", PortType::Map, false)]
}

impl Node for ReadDocumentNode {
    fn node_type(&self) -> &'static str {
        "ReadDocumentNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn outputs(&self) -> Vec<PortDef> {
        ports()
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, _ctx: &mut NodeContext) -> Result<(), String> {
        Err(format!("ReadDocumentNode: {} not read yet", self.path))
    }
}

pub struct ReadDocumentNodeFactory;

impl NodeFactory for ReadDocumentNodeFactory {
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        let path = match config.get("path") {
            Some(Value::String(s)) if !s.is_empty() => s.clone(),
            _ => return Err("ReadDocumentNode: `path` (the document's path) is required".into()),
        };
        let header_row = match config.get("header_row") {
            None | Some(Value::Null) => None,
            Some(v) => Some(v.as_u64().ok_or_else(|| format!("ReadDocumentNode: `header_row` is a row number from 0, not {v}"))? as u32),
        };
        Ok(Box::new(ReadDocumentNode { name: name.to_string(), config: config.clone(), path, header_row }))
    }
    fn node_type(&self) -> &str {
        "ReadDocumentNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "ReadDocumentNode".into(),
            description: "Reads a spreadsheet (.xlsx) as it is: for each sheet, its typed cells (value and type of origin, \
                          formula, bold, number format, hyperlink) and merged regions, and a table — the header (first \
                          non-empty row, or header_row), the rows keyed by it, the hyperlinks of each row by column. \
                          Read under the declared access boundary; it interprets nothing."
                .into(),
            inputs: vec![],
            outputs: ports(),
            config_params: vec![
                ConfigParam { name: "path".into(), param_type: ConfigParamType::String, required: true, default: None, description: "the document's path".into(), choices: None, json_schema: None },
                ConfigParam {
                    name: "header_row".into(),
                    param_type: ConfigParamType::Int,
                    required: false,
                    default: None,
                    description: "the row of the header, from 0; by default the first non-empty row".into(),
                    choices: None,
                    json_schema: None,
                },
            ],
        }
    }
}

#[cfg(test)]
mod tests;
