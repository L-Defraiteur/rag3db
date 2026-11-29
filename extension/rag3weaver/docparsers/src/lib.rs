//! **docparsers**: a document read into a typed representation of what it holds, interpreting nothing.
//!
//! A spreadsheet ([`read_xlsx`]) gives its sheets, in their order; each sheet its non-empty cells (position, raw
//! value with its type of origin, formula and its cached value, bold, number format, hyperlink) and its merged
//! regions. What a column means, what a value is worth, is for the reader of this representation to decide.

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

/// **Reads an `.xlsx` workbook.**
pub fn read_xlsx(path: &Path) -> Result<Workbook, String> {
    Err(format!("{}: not read yet", path.display()))
}
