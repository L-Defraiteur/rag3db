//! **`WriteSpreadsheetNode`: a spreadsheet written from the intermediate format** (the study of the office formats, 1
//! December 2026).
//!
//! Its port `table` takes a spreadsheet in the intermediate format ([`crate::spreadsheet`], schema shipped as
//! `documents/spreadsheet.schema.json`), that an agent writes from nothing or that a graph makes; `output` names the
//! file, `.xlsx` or `.ods` (every sheet) or `.csv` (one sheet: `sheet`, or the only one), written under the backend's file
//! boundary. Its nature in a dry run is a write: its stand-in checks the table, writes nothing, and shows the columns
//! and the first rows it would have written ([`dry_detail`]).

use std::path::PathBuf;
use std::sync::Arc;

use serde_json::{json, Value};

use crate::code_tools::{RootPolicy, FILE_ACCESS_SERVICE};
use crate::dataflow::node::{Node, NodeContext};
use crate::dataflow::node_registry::{ConfigParam, ConfigParamType, DryRun, NodeFactory, NodeSchema};
use crate::dataflow::port::{PortDef, PortType, PortValue};
use crate::spreadsheet::{self, Sheet};

pub const NODE_TYPE: &str = "WriteSpreadsheetNode";

/// The rows a dry run shows of each sheet.
const PREVIEW_ROWS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    Xlsx,
    Ods,
    Csv,
}

#[derive(Clone, Debug)]
pub struct Settings {
    output: String,
    sheet: Option<String>,
    format: Format,
}

impl Settings {
    fn from(config: &Value) -> Result<Self, String> {
        let output = config.get("output").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty())
            .ok_or("WriteSpreadsheetNode: `output` (the file's path, .xlsx or .csv) is required")?.to_string();
        let format = match output.rsplit('.').next().map(str::to_ascii_lowercase).as_deref() {
            Some("xlsx") => Format::Xlsx,
            Some("ods") => Format::Ods,
            Some("csv") => Format::Csv,
            _ => return Err(format!("WriteSpreadsheetNode: `output` '{output}' ends in .xlsx, .ods or .csv")),
        };
        Ok(Settings { output, sheet: config.get("sheet").and_then(Value::as_str).map(String::from), format })
    }
}

/// The file's bytes, the sheets written and the output's path under the boundary; nothing is written.
pub fn render_with(access: &RootPolicy, settings: &Settings, table: &Value) -> Result<(Vec<u8>, Vec<Sheet>, PathBuf), String> {
    let sheets = spreadsheet::parse(table).map_err(|e| format!("WriteSpreadsheetNode: {e}"))?;
    let output = super::output_path(access, &settings.output, NODE_TYPE)?;
    let (bytes, written) = match settings.format {
        Format::Xlsx => (spreadsheet::to_xlsx(&sheets).map_err(|e| format!("WriteSpreadsheetNode: {e}"))?, sheets),
        Format::Ods => (spreadsheet::to_ods(&sheets).map_err(|e| format!("WriteSpreadsheetNode: {e}"))?, sheets),
        Format::Csv => {
            let one = match &settings.sheet {
                Some(n) => sheets.iter().find(|s| &s.name == n).ok_or_else(|| {
                    format!("WriteSpreadsheetNode: no sheet « {n} » (the sheets: {})", sheets.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(", "))
                })?,
                None if sheets.len() == 1 => &sheets[0],
                None => return Err(format!("WriteSpreadsheetNode: a .csv holds one sheet, and the table has {}: give `sheet`", sheets.len())),
            };
            (spreadsheet::to_csv(one).map_err(|e| format!("WriteSpreadsheetNode: {e}"))?, vec![one.clone()])
        }
    };
    Ok((bytes, written, output))
}

fn sheets_said(sheets: &[Sheet], preview: bool) -> Vec<Value> {
    sheets.iter().map(|s| {
        let mixed: Vec<&str> = s.columns.iter().filter(|c| c.kind == spreadsheet::Kind::Mixed).map(|c| c.label.as_str()).collect();
        let mut v = json!({"name": s.name, "columns": s.columns.iter().map(|c| c.label.clone()).collect::<Vec<_>>(), "rows": s.rows.len(), "mixed": mixed});
        if preview {
            v["first_rows"] = json!(s.rows.iter().take(PREVIEW_ROWS).map(|r| r.iter().map(spreadsheet::Cell::text).collect::<Vec<_>>()).collect::<Vec<_>>());
        }
        v
    }).collect()
}

/// What the node would have written, for its stand-in in a dry run: the output, the sheets with their columns and
/// first rows, or the error.
pub fn dry_detail(access: &RootPolicy, config: &Value, table: Option<&Value>) -> Value {
    match Settings::from(config).and_then(|s| render_with(access, &s, table.unwrap_or(&Value::Null))) {
        Ok((bytes, sheets, output)) => json!({"would_write": output.display().to_string(), "bytes": bytes.len(), "sheets": sheets_said(&sheets, true), "refusals": []}),
        Err(e) => json!({"would_write": config.get("output").cloned().unwrap_or(Value::Null), "refusals": [e]}),
    }
}

pub struct WriteSpreadsheetNode {
    name: String,
    config: Value,
    settings: Settings,
}

fn inputs() -> Vec<PortDef> {
    vec![PortDef::value("table", PortType::Any, true)]
}

fn outputs() -> Vec<PortDef> {
    vec![PortDef::value("file", PortType::Map, false)]
}

impl Node for WriteSpreadsheetNode {
    fn node_type(&self) -> &'static str {
        NODE_TYPE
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
        let table = ctx.input("table").and_then(|v| v.downcast::<Value>().cloned()).unwrap_or(Value::Null);
        let access = ctx.service::<Arc<RootPolicy>>(FILE_ACCESS_SERVICE).cloned().unwrap_or_else(|| Arc::new(RootPolicy::closed()));
        let (bytes, sheets, output) = render_with(&access, &self.settings, &table)?;
        std::fs::write(&output, &bytes).map_err(|e| format!("WriteSpreadsheetNode: {}: {e}", output.display()))?;
        let rows: usize = sheets.iter().map(|s| s.rows.len()).sum();
        ctx.info(&format!("WriteSpreadsheetNode: {} sheet(s), {rows} row(s), {} bytes in {}", sheets.len(), bytes.len(), output.display()));
        ctx.set_output("file", PortValue::new(json!({"path": output.display().to_string(), "bytes": bytes.len(), "sheets": sheets_said(&sheets, false), "rows": rows})));
        Ok(())
    }
}

pub struct WriteSpreadsheetNodeFactory;

impl NodeFactory for WriteSpreadsheetNodeFactory {
    // It writes a file; its stand-in checks the table and shows what it would have written.
    fn dry_run(&self, _config: &Value) -> DryRun {
        DryRun::Effect("write")
    }
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        Ok(Box::new(WriteSpreadsheetNode { name: name.to_string(), config: config.clone(), settings: Settings::from(config)? }))
    }
    fn node_type(&self) -> &str {
        NODE_TYPE
    }
    fn schema(&self) -> NodeSchema {
        fn p(name: &'static str, required: bool, description: &'static str) -> ConfigParam {
            ConfigParam { name: name.into(), param_type: ConfigParamType::String, required, default: None, description: description.into(), choices: None, json_schema: None }
        }
        NodeSchema {
            node_type: NODE_TYPE.into(),
            description: "Writes a spreadsheet from the intermediate format on its port `table` ({sheets: [{name, columns: \
                          [{key, label, type, format}], rows}]}, schema documents/spreadsheet.schema.json), as an .xlsx \
                          or an .ods (every sheet), or a .csv (one sheet), under the backend's file boundary; an error says its sheet, \
                          row and column. Gives {path, bytes, sheets, rows}."
                .into(),
            inputs: inputs(),
            outputs: outputs(),
            config_params: vec![
                p("output", true, "the file's path, .xlsx, .ods or .csv, under the boundary (relative: under files/)"),
                p("sheet", false, "for a .csv, the sheet to write (default: the only one)"),
            ],
        }
    }
}

#[cfg(test)]
#[path = "write_spreadsheet_tests.rs"]
mod tests;
