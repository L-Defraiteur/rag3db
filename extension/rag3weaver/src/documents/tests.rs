//! The spreadsheet read as it is: sheets, typed cells, formula, bold, links, merged regions.

use super::fixture;
use docparsers::{Region, Value};

#[test]
fn a_spreadsheet_is_read_as_typed_sheets_cells_merges_bold_and_links() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("catalogue.xlsx");
    fixture::catalogue(&path);
    let book = docparsers::read_xlsx(&path).unwrap();
    let names: Vec<&str> = book.sheets.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Véhicules", "Notes"], "the sheets, in their order");
    let s = &book.sheets[0];
    let at = |r: u32, c: u32| s.cell(r, c).unwrap_or_else(|| panic!("no cell at {r},{c}: {:?}", s.cells));
    assert_eq!(at(0, 0).value, Value::Text("Modèle".into()));
    assert!(at(0, 0).bold && !at(1, 0).bold, "the header is bold, a row is not");
    assert_eq!(at(1, 1).value, Value::Text("12 500,50".into()), "a price written as text stays the text it is");
    assert_eq!(at(1, 2).value, Value::Text("voir la photo".into()));
    assert_eq!(at(1, 2).link.as_deref(), Some(fixture::PHOTO), "the photo's address behind the text");
    assert_eq!(at(1, 3).formula.as_deref(), Some("1+2"));
    assert_eq!(at(1, 3).value, Value::Float(3.0), "a formula's cached value");
    assert_eq!(at(2, 3).formula, None);
    assert!(s.cell(2, 2).is_none(), "an empty cell is not listed");
    assert_eq!(s.merged, [Region { first_row: 3, first_col: 0, last_row: 3, last_col: 1 }]);
    let notes = &book.sheets[1];
    assert_eq!(notes.cell(0, 1).map(|c| &c.value), Some(&Value::Float(42.0)));
    assert!(notes.merged.is_empty());
}
