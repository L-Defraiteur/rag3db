//! Witnesses of `WriteSpreadsheetNode`: a declared graph writes an .xlsx and a .csv under the boundary; an error of the
//! table is said at its row and column; outside the boundary is refused; the factory declares a write; the dry detail
//! shows the columns and first rows, and writes nothing.

use serde_json::json;

use super::*;
use crate::dataflow::document_nodes::tests::run;

const TABLE: &str = r#"{"sheets": [{"name": "Véhicules", "columns": [{"key": "brand", "label": "Marque"}, {"key": "price", "label": "Prix", "type": "number"}], "rows": [{"brand": "Renault", "price": 12500}, {"brand": "Kia", "price": 9990}]}]}"#;

fn graph(table: &str, output: &std::path::Path) -> String {
    format!("    v[\"ValueNode(type='Map', value={table})\"]\n    w[\"WriteSpreadsheetNode(output='{}')\"]\n    v -->|value:table| w\n", output.display())
}

#[test]
fn a_graph_writes_an_xlsx_under_the_boundary_read_back_with_its_rows() {
    let d = tempfile::tempdir().unwrap();
    let output = d.path().join("catalogue.xlsx");
    let out = run(&graph(TABLE, &output), "w.file", Some(d.path())).expect("the graph runs");
    assert_eq!((out["rows"].clone(), out["sheets"][0]["columns"].clone()), (json!(2), json!(["Marque", "Prix"])), "{out}");
    let book = crate::documents::read_xlsx(&output).expect("an xlsx");
    assert_eq!(book.sheets[0].name, "Véhicules");
    assert_eq!(serde_json::to_value(&book.sheets[0].cell(2, 1).unwrap().value).unwrap(), json!({"type": "float", "value": 9990.0}));
}

#[test]
fn a_graph_writes_a_csv() {
    let d = tempfile::tempdir().unwrap();
    let output = d.path().join("catalogue.csv");
    run(&graph(TABLE, &output), "w.file", Some(d.path())).expect("the graph runs");
    assert_eq!(std::fs::read_to_string(&output).unwrap(), "Marque,Prix\nRenault,12500\nKia,9990\n");
}

#[test]
fn an_error_of_the_table_is_said_at_its_row_and_column() {
    let d = tempfile::tempdir().unwrap();
    let bad = TABLE.replace("\"price\": 9990", "\"price\": \"beaucoup\"");
    let e = run(&graph(&bad, &d.path().join("c.xlsx")), "w.file", Some(d.path())).expect_err("not a number");
    assert!(e.contains("ligne 2, colonne « price »") && e.contains("un nombre attendu"), "{e}");
    assert!(!d.path().join("c.xlsx").exists(), "nothing written");
}

#[test]
fn an_output_outside_the_boundary_is_refused() {
    let d = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let output = elsewhere.path().join("c.xlsx");
    run(&graph(TABLE, &output), "w.file", Some(d.path())).expect_err("outside");
    assert!(!output.exists());
}

#[test]
fn the_factory_declares_a_write_for_a_dry_run() {
    assert_eq!(WriteSpreadsheetNodeFactory.dry_run(&json!({})), DryRun::Effect("write"));
}

#[test]
fn the_dry_detail_shows_the_columns_and_first_rows_and_writes_nothing() {
    let d = tempfile::tempdir().unwrap();
    let output = d.path().join("c.xlsx");
    let table: Value = serde_json::from_str(TABLE).unwrap();
    let detail = dry_detail(&RootPolicy::under([d.path().to_path_buf()]), &json!({"output": output.display().to_string()}), Some(&table));
    assert_eq!(detail["sheets"][0]["first_rows"], json!([["Renault", "12500"], ["Kia", "9990"]]), "{detail}");
    assert_eq!(detail["sheets"][0]["columns"], json!(["Marque", "Prix"]), "{detail}");
    assert_eq!(detail["sheets"][0]["mixed"], json!([]), "no heterogeneous column here: {detail}");
    let mixed: Value = serde_json::from_str(&TABLE.replace(r#""type": "number""#, r#""type": "mixed""#)).unwrap();
    let detail = dry_detail(&RootPolicy::under([d.path().to_path_buf()]), &json!({"output": output.display().to_string()}), Some(&mixed));
    assert_eq!(detail["sheets"][0]["mixed"], json!(["Prix"]), "a dry run says the heterogeneous columns: {detail}");
    assert!(!output.exists(), "a dry run writes nothing");
}

#[test]
fn a_graph_writes_an_ods() {
    let d = tempfile::tempdir().unwrap();
    let output = d.path().join("catalogue.ods");
    let out = run(&graph(TABLE, &output), "w.file", Some(d.path())).expect("the graph runs");
    assert_eq!(out["rows"], json!(2), "{out}");
    let book = crate::documents::read_workbook(&output).expect("an ods");
    assert_eq!(serde_json::to_value(&book.sheets[0].cell(2, 1).unwrap().value).unwrap(), json!({"type": "float", "value": 9990.0}));
}
