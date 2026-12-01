//! **Documents read for the graphs** (the vehicle catalogue, 29 November 2026): `docparsers` reads a spreadsheet into
//! a typed representation; the dataflow nodes serve it to the graphs.

pub use docparsers::{read_workbook, read_xlsx, Cell, Region, Sheet, Value, Workbook};

#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod tests;
