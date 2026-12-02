//! **The nodes that serve documents to the graphs** (the vehicle catalogue, 29 November 2026).
//!
//! `ReadDocumentNode` reads a spreadsheet by `docparsers` and gives it as one value: for each sheet, its typed cells
//! and merged regions as they are, and a table — its header (the first non-empty row, or `header_row`), its rows as
//! records keyed by the header, and the hyperlinks of each row by column. The file is read under the declared access
//! boundary (`file_access`), as a file outside the source; a secret file is refused.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::{json, Map, Value};

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType, PortValue};
use crate::code_tools::{RootPolicy, FILE_ACCESS_SERVICE};
use crate::documents::{Sheet, Value as CellValue};

/// Reads a spreadsheet into the value of its port `document`.
pub struct ReadDocumentNode {
    name: String,
    config: Value,
    path: String,
    /// The row of the header, from 0: one for every sheet, or one by sheet's name (2 December 2026).
    header_row: Option<Value>,
    /// Rows whose first cell starts with one of these are left out of the table (a `TOTAL` at the foot).
    skip_rows_starting_with: Vec<String>,
    /// `cells` (the sheets as read: table, typed cells, merges) or `table` (the intermediate format of a spreadsheet).
    table_shape: bool,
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
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        if crate::commande::secret_file(&self.path) {
            return Err(crate::commande::secret_refusal(&self.path));
        }
        let access = ctx.service::<Arc<RootPolicy>>(FILE_ACCESS_SERVICE).cloned().unwrap_or_else(|| Arc::new(RootPolicy::closed()));
        let resolved = access.resolve(&self.path).map_err(|e| format!("ReadDocumentNode: {e}"))?;
        let bytes = std::fs::read(&resolved).map_err(|e| format!("ReadDocumentNode: {}: {e}", self.path))?;
        let book = crate::documents::read_workbook(&resolved).map_err(|e| format!("ReadDocumentNode: {e}"))?;
        let header_of = |name: &str| match &self.header_row {
            Some(Value::Number(n)) => n.as_u64().map(|n| n as u32),
            Some(Value::Object(by)) => by.get(name).and_then(Value::as_u64).map(|n| n as u32),
            _ => None,
        };
        let mut sheets: Vec<Value> = book.sheets.iter().map(|s| sheet_value(s, header_of(&s.name), &self.skip_rows_starting_with)).collect();
        if self.table_shape {
            sheets = sheets.iter().map(crate::spreadsheet::from_read_sheet).collect();
        }
        ctx.info(&format!("ReadDocumentNode: {} sheet(s) in {}", sheets.len(), self.path));
        // Its fingerprint beside its path: a bounded result carries them as its source, and the views read the file again
        // by them, saying when it changed (1 December 2026).
        let sha256 = crate::document_views::sha256_hex(&bytes);
        ctx.set_output("document", PortValue::new(json!({ "path": self.path, "sha256": sha256, "sheets": sheets })));
        Ok(())
    }
}

/// A cell's value in a row: text, number and boolean as they are; a date counted by the spreadsheet and an error
/// keep their kind.
fn cell_json(v: &CellValue) -> Value {
    match v {
        CellValue::Text(s) | CellValue::DateTimeIso(s) | CellValue::DurationIso(s) => json!(s),
        CellValue::Int(i) => json!(i),
        CellValue::Float(f) => json!(f),
        CellValue::Bool(b) => json!(b),
        CellValue::DateTime(d) => json!({ "datetime": d }),
        CellValue::Error(e) => json!({ "error": e }),
    }
}

fn cell_text(v: &CellValue) -> String {
    match cell_json(v) {
        Value::String(s) => s,
        other => other.to_string(),
    }
}

/// Names column `col` by `wanted`, `column N` when empty; a name already taken is numbered.
fn name_column(names: &mut BTreeMap<u32, String>, order: &mut Vec<u32>, col: u32, wanted: String) {
    let base = if wanted.trim().is_empty() { format!("column {}", col + 1) } else { wanted };
    let mut name = base.clone();
    let mut n = 2;
    while names.values().any(|x| x == &name) {
        name = format!("{base} ({n})");
        n += 1;
    }
    names.insert(col, name);
    order.push(col);
}

/// A sheet as a value: its name, its table (header, rows keyed by it, links of each row by column), its typed cells
/// and merged regions. A column without a header is named `column N` (from 1); two equal headers are numbered.
pub(crate) fn sheet_value(s: &Sheet, header_row: Option<u32>, skip_rows_starting_with: &[String]) -> Value {
    let header_at = header_row.or_else(|| s.cells.first().map(|c| c.row));
    let mut names: BTreeMap<u32, String> = BTreeMap::new();
    let mut order: Vec<u32> = Vec::new();
    for c in s.cells.iter().filter(|c| Some(c.row) == header_at) {
        name_column(&mut names, &mut order, c.col, cell_text(&c.value));
    }
    let mut rows: BTreeMap<u32, (Map<String, Value>, Map<String, Value>)> = BTreeMap::new();
    for c in s.cells.iter().filter(|c| header_at.is_none_or(|h| c.row > h)) {
        if !names.contains_key(&c.col) {
            name_column(&mut names, &mut order, c.col, String::new());
        }
        let name = names[&c.col].clone();
        let (values, links) = rows.entry(c.row).or_default();
        values.insert(name.clone(), cell_json(&c.value));
        if let Some(l) = &c.link {
            links.insert(name, json!(l));
        }
    }
    let header: Vec<&String> = order.iter().map(|c| &names[c]).collect();
    // A row whose first cell starts with a declared prefix (a `TOTAL` at the foot) is not a row of the table.
    if !skip_rows_starting_with.is_empty() {
        let mut first: BTreeMap<u32, (u32, String)> = BTreeMap::new();
        for c in &s.cells {
            let e = first.entry(c.row).or_insert((c.col, cell_text(&c.value)));
            if c.col < e.0 {
                *e = (c.col, cell_text(&c.value));
            }
        }
        rows.retain(|r, _| first.get(r).is_none_or(|(_, t)| !skip_rows_starting_with.iter().any(|p| t.trim_start().starts_with(p.as_str()))));
    }
    let (values, links): (Vec<Value>, Vec<Value>) = rows.into_values().map(|(v, l)| (Value::Object(v), Value::Object(l))).unzip();
    json!({
        "name": s.name,
        "header": header,
        "rows": values,
        "links": links,
        "cells": serde_json::to_value(&s.cells).unwrap_or_default(),
        "merged": serde_json::to_value(&s.merged).unwrap_or_default(),
    })
}

pub struct ReadDocumentNodeFactory;

impl NodeFactory for ReadDocumentNodeFactory {
    // It reads a document.
    fn dry_run(&self, _config: &serde_json::Value) -> crate::dataflow::node_registry::DryRun {
        crate::dataflow::node_registry::DryRun::Play
    }
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        let path = match config.get("path") {
            Some(Value::String(s)) if !s.is_empty() => s.clone(),
            _ => return Err("ReadDocumentNode: `path` (the document's path) is required".into()),
        };
        let header_row = match config.get("header_row") {
            None | Some(Value::Null) => None,
            Some(v @ Value::Number(n)) if n.as_u64().is_some() => Some(v.clone()),
            Some(v @ Value::Object(by)) if by.values().all(|n| n.as_u64().is_some()) => Some(v.clone()),
            Some(v) => return Err(format!("ReadDocumentNode: `header_row` is a row number from 0, or one by sheet ({{\"Rayons\": 2}}), not {v}")),
        };
        let skip_rows_starting_with: Vec<String> = config.get("skip_rows_starting_with").and_then(Value::as_array).map(|a| a.iter().filter_map(|p| p.as_str().map(String::from)).collect()).unwrap_or_default();
        let table_shape = match config.get("shape").and_then(Value::as_str) {
            None | Some("cells") => false,
            Some("table") => true,
            Some(other) => return Err(format!("ReadDocumentNode: `shape` is cells or table, not {other}")),
        };
        Ok(Box::new(ReadDocumentNode { name: name.to_string(), config: config.clone(), path, header_row, skip_rows_starting_with, table_shape }))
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
                    param_type: ConfigParamType::Json,
                    required: false,
                    default: None,
                    description: "the row of the header, from 0, for every sheet, or by sheet ({\"Rayons\": 2, \"salissures\": 0}); by default the first non-empty row".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "skip_rows_starting_with".into(),
                    param_type: ConfigParamType::Json,
                    required: false,
                    default: None,
                    description: "rows whose first cell starts with one of these texts are left out of the table ([\"TOTAL\"])".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "shape".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(json!("cells")),
                    description: "cells: the sheets as read (table, typed cells, merges); table: the intermediate format of a spreadsheet ({sheets: [{name, columns: [{key, label, type}], rows}]}), that WriteSpreadsheetNode takes back".into(),
                    choices: Some(crate::dataflow::node_registry::Choices::fixed(["cells", "table"])),
                    json_schema: None,
                },
            ],
        }
    }
}

pub mod profile;
pub use profile::{ProfileColumnsNode, ProfileColumnsNodeFactory};
#[cfg(feature = "pdf")]
pub mod render_pdf;
pub mod write_spreadsheet;
pub mod normalize;
pub use normalize::{NormalizeTableNode, NormalizeTableNodeFactory};
pub use write_spreadsheet::{WriteSpreadsheetNode, WriteSpreadsheetNodeFactory};

/// **The path a document node writes at** (1 December 2026): its folder resolved under the boundary (the backend's
/// default files/ created by this first write), the file named in it; `node` names the refusals.
pub(crate) fn output_path(access: &RootPolicy, output: &str, node: &str) -> Result<std::path::PathBuf, String> {
    let path = std::path::Path::new(output);
    let name = path.file_name().ok_or_else(|| format!("{node}: `output` '{output}' names no file"))?;
    let folder = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => std::path::Path::new("."),
    };
    access.create_root_if_missing(folder);
    let folder = access.resolve(&folder.display().to_string()).map_err(|e| format!("{node}: {e}"))?;
    Ok(folder.join(name))
}
#[cfg(feature = "pdf")]
pub use render_pdf::{RenderPdfNode, RenderPdfNodeFactory};

#[cfg(test)]
mod profile_tests;
#[cfg(test)]
mod tests;
