//! **docparsers**: a document read into a typed representation of what it holds, interpreting nothing.
//!
//! A spreadsheet ([`read_xlsx`]) gives its sheets, in their order; each sheet its non-empty cells (position, raw
//! value with its type of origin, formula and its cached value, bold, number format, hyperlink) and its merged
//! regions. What a column means, what a value is worth, is for the reader of this representation to decide.

mod archive;
mod xml;
pub mod format_probe;
pub mod document;

use calamine::{open_workbook, Data, Reader, Xlsx, XlsxError};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// A workbook: its sheets, in the order of the file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Workbook {
    pub sheets: Vec<Sheet>,
}

/// A sheet: its name, its non-empty cells in row-major order, its merged regions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sheet {
    pub name: String,
    pub cells: Vec<Cell>,
    pub merged: Vec<Region>,
}

/// A cell, at its zero-based `row` and `col` in the sheet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cell {
    pub row: u32,
    pub col: u32,
    /// The value as stored, with its type of origin; for a formula, its cached value.
    pub value: Value,
    /// The formula, without its `=`, when the cell holds one.
    pub formula: Option<String>,
    pub bold: bool,
    /// The number format's code (`0.00`, `dd/mm/yyyy`…), when it is not the general one.
    pub number_format: Option<String>,
    /// The target of a hyperlink anchored on the cell (an address, or a location in the workbook).
    pub link: Option<String>,
}

/// A value with its type of origin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum Value {
    Text(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    /// A date or a time as the spreadsheet counts it (days since its epoch).
    DateTime(f64),
    /// A date or a time written as ISO 8601.
    DateTimeIso(String),
    DurationIso(String),
    /// An error value (`#DIV/0!`, `#N/A`…).
    Error(String),
}

/// A merged region, its first and last cells included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Region {
    pub first_row: u32,
    pub first_col: u32,
    pub last_row: u32,
    pub last_col: u32,
}

impl Sheet {
    /// The cell at `row`, `col`, if it is not empty.
    pub fn cell(&self, row: u32, col: u32) -> Option<&Cell> {
        self.cells.iter().find(|c| c.row == row && c.col == col)
    }
}

/// **Reads an `.xlsx` workbook**, every sheet in its order: its non-empty cells, with their formula, style and link,
/// and its merged regions. Positions are absolute, zero-based.
pub fn read_xlsx(path: &Path) -> Result<Workbook, String> {
    let at = |e: XlsxError| format!("{}: {e}", path.display());
    let mut book: Xlsx<_> = open_workbook(path).map_err(at)?;
    let mut sheets = Vec::new();
    for name in book.sheet_names() {
        let values = book.worksheet_range(&name).map_err(at)?;
        let formulas = book.worksheet_formula(&name).map_err(at)?;
        let styles = book.worksheet_style(&name).map_err(at)?;
        let links = book.hyperlinks_by_sheet_name(&name).map_err(at)?;
        let (r0, c0) = values.start().unwrap_or((0, 0));
        let mut cells = Vec::new();
        for (r, c, v) in values.used_cells() {
            let (row, col) = (r0 + r as u32, c0 + c as u32);
            let Some(value) = value_of(v) else { continue };
            let style = styles.get((row, col));
            cells.push(Cell {
                row,
                col,
                value,
                formula: formulas.get_value((row, col)).filter(|f| !f.is_empty()).cloned(),
                bold: style.and_then(|s| s.font.as_ref()).is_some_and(|f| f.is_bold()),
                number_format: style
                    .and_then(|s| s.number_format.as_ref())
                    .map(|n| n.format_code.clone())
                    .filter(|code| !code.is_empty() && !code.eq_ignore_ascii_case("general")),
                link: links.iter().find(|h| holds(&h.range, row, col)).and_then(|h| h.target.clone().or_else(|| h.location.clone())),
            });
        }
        let merged = book
            .merge_cells_by_sheet_name(&name)
            .map_err(at)?
            .into_iter()
            .map(|d| Region { first_row: d.start.0, first_col: d.start.1, last_row: d.end.0, last_col: d.end.1 })
            .collect();
        sheets.push(Sheet { name, cells, merged });
    }
    Ok(Workbook { sheets })
}

/// **Reads a spreadsheet by its extension** (1 December 2026): `.xlsx` and `.xlsm` in full ([`read_xlsx`]); `.xls`,
/// `.xlsb` and `.ods` by their values and types ([`read_values`]); `.csv` as text ([`read_csv`]).
pub fn read_workbook(path: &Path) -> Result<Workbook, String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
    match ext.as_str() {
        "xlsx" | "xlsm" => read_xlsx(path),
        "xls" | "xlsb" | "ods" => read_values(path),
        "csv" => read_csv(path),
        _ => Err(format!("{}: a spreadsheet is a .xlsx, .xlsm, .xls, .xlsb, .ods or .csv file", path.display())),
    }
}

/// **Reads a `.xls`, `.xlsb` or `.ods` workbook by its values**: each sheet's non-empty cells with their type of origin;
/// no formula, style, link nor merged region (what these formats give through calamine is the values).
pub fn read_values(path: &Path) -> Result<Workbook, String> {
    let at = |e: calamine::Error| format!("{}: {e}", path.display());
    let mut book = calamine::open_workbook_auto(path).map_err(at)?;
    let mut sheets = Vec::new();
    for name in book.sheet_names() {
        let values = book.worksheet_range(&name).map_err(at)?;
        let (r0, c0) = values.start().unwrap_or((0, 0));
        let cells = values
            .used_cells()
            .filter_map(|(r, c, v)| {
                value_of(v).map(|value| Cell { row: r0 + r as u32, col: c0 + c as u32, value, formula: None, bold: false, number_format: None, link: None })
            })
            .collect();
        sheets.push(Sheet { name, cells, merged: Vec::new() });
    }
    Ok(Workbook { sheets })
}

/// **Reads a `.csv` as text** (comma-separated, UTF-8), interpreting nothing: one sheet named after the file, each
/// non-empty field a text cell.
pub fn read_csv(path: &Path) -> Result<Workbook, String> {
    let at = |e: csv::Error| format!("{}: {e}", path.display());
    let mut reader = csv::ReaderBuilder::new().has_headers(false).flexible(true).from_path(path).map_err(at)?;
    let mut cells = Vec::new();
    for (row, record) in reader.records().enumerate() {
        for (col, field) in record.map_err(at)?.iter().enumerate() {
            if !field.is_empty() {
                cells.push(Cell { row: row as u32, col: col as u32, value: Value::Text(field.to_string()), formula: None, bold: false, number_format: None, link: None });
            }
        }
    }
    let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("csv").to_string();
    Ok(Workbook { sheets: vec![Sheet { name, cells, merged: Vec::new() }] })
}

/// A cell's value with its type of origin; `None` for an empty one.
fn value_of(v: &Data) -> Option<Value> {
    Some(match v {
        Data::Empty => return None,
        Data::String(s) => Value::Text(s.clone()),
        Data::Int(i) => Value::Int(*i),
        Data::Float(f) => Value::Float(*f),
        Data::Bool(b) => Value::Bool(*b),
        Data::DateTime(d) => Value::DateTime(d.as_f64()),
        Data::DateTimeIso(s) => Value::DateTimeIso(s.clone()),
        Data::DurationIso(s) => Value::DurationIso(s.clone()),
        Data::Error(e) => Value::Error(e.to_string()),
    })
}

fn holds(d: &calamine::Dimensions, row: u32, col: u32) -> bool {
    (d.start.0..=d.end.0).contains(&row) && (d.start.1..=d.end.1).contains(&col)
}
