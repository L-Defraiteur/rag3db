//! Witnesses of `NormalizeTableNode` on a dirty shop export made in the test: the header found under a title by a
//! declared `header_row` per sheet, the `TOTAL` row left out, then the declared rules — what reads rewritten, what does
//! not kept as written and counted by column, a date that reads two ways counted `ambiguous` and never turned, the
//! EAN-8 kept at 8 digits, the duplicate marked and not removed, and every declared kind counted once per row.

use serde_json::{json, Value};

use super::*;
use crate::dataflow::document_nodes::tests::run;
use crate::documents::fixture;

const RULES: &str = r#"{"columns": {"EAN": {"read_as": "ean", "kinds": [{"key": "ean_number", "form": "number"}]}, "Prix TTC": {"read_as": "number", "kinds": [{"key": "price_text", "form": "space_then_currency"}, {"key": "currency_glued", "form": "digit_then_currency"}]}, "Dernier relevé": {"read_as": "date", "formats": ["YYYY-MM-DD", "DD/MM/YYYY", "DD/MM/YY", "D Mon YYYY", "MM/DD/YYYY"], "kinds": [{"key": "date_dmy", "format": "DD/MM/YYYY"}, {"key": "date_dmy_short", "format": "DD/MM/YY"}, {"key": "date_month_en", "format": "D Mon YYYY"}, {"key": "date_us", "format": "MM/DD/YYYY"}]}}, "empty": {"key": "empty", "columns": ["Désignation"]}, "duplicate": {"key": "duplicate"}}"#;

fn read_node(path: &std::path::Path) -> String {
    format!("    doc[\"ReadDocumentNode(path='{}', header_row={{\"Rayons\": 2, \"salissures\": 0}}, skip_rows_starting_with=[\"TOTAL\"])\"]\n", path.display())
}

fn normalized(result: &str) -> Value {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("magasin.xlsx");
    fixture::dirty_shop(&path);
    let graph = format!("{}    n[\"NormalizeTableNode(sheet='Rayons', rules={RULES})\"]\n    doc -->|document:document| n\n", read_node(&path));
    run(&graph, result, Some(d.path())).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_header_row_by_sheet_finds_the_header_under_a_title_and_a_footer_row_is_left_out() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("magasin.xlsx");
    fixture::dirty_shop(&path);
    let out = run(&read_node(&path), "doc.document", Some(d.path())).expect("the graph runs");
    let s = &out["sheets"][0];
    assert_eq!(s["header"], json!(["EAN", "Désignation", "Prix TTC", "Dernier relevé"]), "the header on row 3: {out}");
    assert_eq!(s["rows"].as_array().map(Vec::len), Some(8), "eight rows, TOTAL left out: {}", s["rows"]);
    assert_eq!(out["sheets"][1]["header"], json!(["clé", "lignes"]), "the other sheet's header on its row 1: {out}");
}

#[test]
fn the_declared_kinds_are_counted_once_per_row() {
    let report = normalized("n.report");
    assert_eq!(report["counts"], json!({"price_text": 3, "currency_glued": 2, "ean_number": 3, "date_dmy": 1, "date_dmy_short": 1, "date_month_en": 1, "date_us": 0, "ambiguous": 2, "empty": 1, "duplicate": 1}), "{report}");
    assert_eq!(report["rows"], json!(8), "{report}");
}

#[test]
fn what_reads_is_rewritten_and_what_does_not_is_kept_and_said_by_column() {
    let table = normalized("n.table");
    let rows = &table["sheets"][0]["rows"];
    assert_eq!(rows[0], json!({"EAN": "3017620422003", "Désignation": "Pâte à tartiner", "Prix TTC": 2.2, "Dernier relevé": "2026-11-05"}), "{table}");
    assert_eq!((rows[1]["EAN"].clone(), rows[1]["Prix TTC"].clone(), rows[1]["Dernier relevé"].clone()), (json!("80861263"), json!(2.62), json!("2026-11-15")), "the EAN-8 kept at 8 digits: {table}");
    assert_eq!((rows[2]["Dernier relevé"].clone(), rows[3]["Dernier relevé"].clone()), (json!("2026-11-15"), json!("2026-11-15")), "{table}");
    assert_eq!((rows[7]["Prix TTC"].clone(), rows[7]["Dernier relevé"].clone()), (json!("sur demande"), json!("bientôt")), "kept as written: {table}");
    crate::spreadsheet::parse(&table).expect("the intermediate format of a spreadsheet");
    let report = normalized("n.report");
    assert_eq!(report["unreadable"], json!([
        {"column": "Prix TTC", "read_as": "number", "count": 1, "examples": ["sur demande"]},
        {"column": "Dernier relevé", "read_as": "date", "count": 1, "examples": ["bientôt"]}
    ]), "{report}");
}

#[test]
fn a_date_that_reads_two_ways_is_ambiguous_and_never_turned() {
    let table = normalized("n.table");
    let rows = &table["sheets"][0]["rows"];
    assert_eq!((rows[4]["Dernier relevé"].clone(), rows[5]["Dernier relevé"].clone()), (json!("11/05/2026"), json!("05/11/2026")), "kept as written: {table}");
    let report = normalized("n.report");
    assert_eq!(report["ambiguous"], json!([{"column": "Dernier relevé", "count": 2, "examples": ["11/05/2026", "05/11/2026"]}]), "{report}");
}

#[test]
fn the_duplicate_is_marked_and_not_removed() {
    let table = normalized("n.table");
    let rows = table["sheets"][0]["rows"].as_array().unwrap().clone();
    assert_eq!(rows.len(), 8, "nothing removed");
    assert_eq!(rows[6]["duplicate_of"], json!(1), "row 7 repeats row 1: {table}");
    assert!(rows[0].get("duplicate_of").is_none(), "the first is not a duplicate");
}

#[test]
fn wrong_rules_are_refused_before_anything_runs() {
    for (rules, said) in [
        (r#"{"columns": {"Prix TTC": {"read_as": "money"}}}"#, "money"),
        (r#"{"columns": {"Dernier relevé": {"read_as": "date", "formats": ["JJ/MM/AAAA"]}}}"#, "JJ/MM/AAAA"),
        (r#"{"columns": {"Prix TTC": {"read_as": "number", "kinds": [{"key": "x", "form": "smells_like_money"}]}}}"#, "smells_like_money"),
    ] {
        let e = NormalizeTableNodeFactory.create("n", &json!({"rules": serde_json::from_str::<Value>(rules).unwrap()})).err().expect("refused at creation");
        assert!(e.contains(said), "{e}");
    }
}

#[test]
fn the_factory_declares_a_pure_node_for_a_dry_run() {
    assert_eq!(NormalizeTableNodeFactory.dry_run(&json!({})), DryRun::Play);
}
