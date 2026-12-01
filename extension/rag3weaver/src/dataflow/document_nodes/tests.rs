//! The witnesses of the document nodes: a real graph, declared, run on the catalogue made in the test.

use std::sync::Arc;

use serde_json::{json, Value};

use crate::code_tools::{RootPolicy, FILE_ACCESS_SERVICE};
use crate::dataflow::graph_tool::{execute_definition, GraphTool, NodeTypePolicy};
use crate::dataflow::{NodeRegistry, ServiceRegistry};
use crate::documents::fixture;

fn registry() -> NodeRegistry {
    let mut r = NodeRegistry::new();
    crate::dataflow::node_factories::register_builtins(&mut r);
    r
}

/// Runs `graph` (Mermaid lines after `graph LR`) with `result`, under an access boundary of `root`.
pub(crate) fn run(graph: &str, result: &str, root: Option<&std::path::Path>) -> Result<Value, String> {
    let r = registry();
    let mmd = format!("%% tool: t\n%% description: a witness\n%% result: {result}\ngraph LR\n{graph}");
    let tool = GraphTool::from_mermaid(&mmd).and_then(|t| t.bind(&r)).map_err(|e| e.to_string())?;
    let def = tool.instantiate(&json!({})).map_err(|e| e.to_string())?;
    let mut services = ServiceRegistry::new();
    services.register(FILE_ACCESS_SERVICE, Arc::new(root.map_or_else(RootPolicy::closed, |d| RootPolicy::under([d.to_path_buf()]))));
    let out = execute_definition(&def, &r, Arc::new(services), &NodeTypePolicy::All, tool.result()).map_err(|e| e.to_string())?;
    serde_json::from_str(&out).map_err(|e| e.to_string())
}

/// **A graph reads a spreadsheet**: its sheets, each with its table (header, rows keyed by it, links by column), its
/// typed cells and its merged regions.
#[test]
fn a_graph_reads_a_spreadsheet_as_sheets_with_their_table_cells_links_and_merges() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("catalogue.xlsx");
    fixture::catalogue(&path);
    let node = format!("    doc[\"ReadDocumentNode(path='{}')\"]\n", path.display());
    let out = run(&node, "doc.document", Some(d.path())).expect("the graph runs");
    let sheets = out["sheets"].as_array().expect("sheets");
    assert_eq!(sheets.iter().map(|s| s["name"].clone()).collect::<Vec<_>>(), [json!("Véhicules"), json!("Notes")]);
    let s = &sheets[0];
    assert_eq!(s["header"], json!(["Modèle", "Prix", "Photo", "Quantité"]));
    assert_eq!(s["rows"][0], json!({ "Modèle": "Clio", "Prix": "12 500,50", "Photo": "voir la photo", "Quantité": 3.0 }));
    assert_eq!(s["rows"][1], json!({ "Modèle": "Zoé", "Prix": "9 990", "Quantité": 5.0 }), "an empty cell is absent from its row");
    assert_eq!(s["rows"].as_array().map(Vec::len), Some(3), "every row after the header: {}", s["rows"]);
    assert_eq!(s["links"][0], json!({ "Photo": fixture::PHOTO }), "the photo behind the text, by its column");
    assert_eq!(s["merged"], json!([{ "first_row": 3, "first_col": 0, "last_row": 3, "last_col": 1 }]));
    assert!(s["cells"].as_array().is_some_and(|c| c.iter().any(|c| c["formula"] == "1+2")), "the typed cells as they are");
}

/// **Outside the declared boundary, the document is refused**, by its path.
#[test]
fn a_document_outside_the_access_boundary_is_refused() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("catalogue.xlsx");
    fixture::catalogue(&path);
    let node = format!("    doc[\"ReadDocumentNode(path='{}')\"]\n", path.display());
    let e = run(&node, "doc.document", None).expect_err("no boundary, no reading");
    assert!(e.contains("catalogue.xlsx") && e.contains("hors source"), "{e}");
}

/// **An ODS is read like an xlsx** (the study of the office formats, 1 December 2026): its sheets, typed cells and table.
#[test]
fn a_graph_reads_an_ods() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("catalogue.ods");
    fixture::ods(&path);
    let node = format!("    doc[\"ReadDocumentNode(path='{}')\"]\n", path.display());
    let out = run(&node, "doc.document", Some(d.path())).expect("the graph runs");
    let s = &out["sheets"][0];
    assert_eq!((s["name"].clone(), s["header"].clone()), (json!("Véhicules"), json!(["Modèle", "Prix"])), "{out}");
    assert_eq!(s["rows"], json!([{"Modèle": "Clio", "Prix": 12500.0}, {"Modèle": "Zoé", "Prix": 9990.5}]), "{out}");
}

/// **A CSV is read as text**, interpreting nothing: its one sheet is named after the file.
#[test]
fn a_graph_reads_a_csv_as_text() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("prix.csv");
    std::fs::write(&path, "Modèle,Prix\nClio,12 500 €\nZoé,9990\n").unwrap();
    let node = format!("    doc[\"ReadDocumentNode(path='{}')\"]\n", path.display());
    let out = run(&node, "doc.document", Some(d.path())).expect("the graph runs");
    let s = &out["sheets"][0];
    assert_eq!(s["name"], json!("prix"), "{out}");
    assert_eq!(s["rows"], json!([{"Modèle": "Clio", "Prix": "12 500 €"}, {"Modèle": "Zoé", "Prix": "9990"}]), "as written: {out}");
}

/// **A file that is no spreadsheet is refused** by its extension, saying the ones read.
#[test]
fn a_document_of_an_unknown_kind_is_refused_with_the_kinds_read() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("notes.txt");
    std::fs::write(&path, "x").unwrap();
    let node = format!("    doc[\"ReadDocumentNode(path='{}')\"]\n", path.display());
    let e = run(&node, "doc.document", Some(d.path())).expect_err("not a spreadsheet");
    assert!(e.contains(".xlsx") && e.contains(".ods") && e.contains(".csv"), "{e}");
}

/// **`shape: table` gives the intermediate format of a spreadsheet**, that `WriteSpreadsheetNode` takes back: a column
/// key by header, its type deduced (number, integer, boolean, text, a date by its ISO text, `mixed` when its values
/// are of several kinds), the rows as values; written then read, a table comes back.
#[test]
fn the_shape_table_gives_the_intermediate_format_back() {
    let d = tempfile::tempdir().unwrap();
    let table = json!({"sheets": [{"name": "Véhicules", "columns": [
        {"key": "Marque", "label": "Marque", "type": "text"}, {"key": "Prix", "label": "Prix", "type": "number"},
        {"key": "Places", "label": "Places", "type": "integer"}, {"key": "Neuf", "label": "Neuf", "type": "boolean"}],
        "rows": [{"Marque": "Renault", "Prix": 12500.5, "Places": 5, "Neuf": true}, {"Marque": "Kia", "Prix": 9990, "Places": 4, "Neuf": false}]}]});
    let path = d.path().join("v.xlsx");
    std::fs::write(&path, crate::spreadsheet::to_xlsx(&crate::spreadsheet::parse(&table).unwrap()).unwrap()).unwrap();
    let node = format!("    doc[\"ReadDocumentNode(path='{}', shape='table')\"]\n", path.display());
    let out = run(&node, "doc.document", Some(d.path())).expect("the graph runs");
    let s = &out["sheets"][0];
    assert_eq!(s["columns"], table["sheets"][0]["columns"], "{out}");
    assert_eq!(s["rows"], json!([{"Marque": "Renault", "Prix": 12500.5, "Places": 5, "Neuf": true}, {"Marque": "Kia", "Prix": 9990.0, "Places": 4, "Neuf": false}]), "{out}");
    crate::spreadsheet::parse(&out).expect("the intermediate format, taken back as it is");
}

/// In `shape: table`, a column of several kinds is `mixed` and keeps its values as written; a date is its ISO text.
#[test]
fn the_shape_table_says_a_mixed_column_and_a_date() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("prix.ods");
    fixture::ods_mixed(&path);
    let node = format!("    doc[\"ReadDocumentNode(path='{}', shape='table')\"]\n", path.display());
    let out = run(&node, "doc.document", Some(d.path())).expect("the graph runs");
    let c = &out["sheets"][0]["columns"];
    assert_eq!((c[0]["type"].clone(), c[1]["type"].clone(), c[1]["format"].clone()), (json!("mixed"), json!("date"), json!("day")), "{out}");
    assert_eq!(out["sheets"][0]["rows"], json!([{"Prix": "12 500 €", "Livraison": "2024-03-12"}, {"Prix": "sur demande", "Livraison": "2024-04-01"}, {"Prix": "9900", "Livraison": "2024-05-20"}]), "{out}");
    crate::spreadsheet::parse(&out).expect("taken back");
}

fn fixtures() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/documents")
}

/// **An .xls is read by its values** (a fixture made by LibreOffice): its integer, its number and its heterogeneous
/// column come back with their kinds. Its booleans and dates do not (calamine reads them as integers): the ticket
/// « un xls de LibreOffice perd ses booléens et ses dates ».
#[test]
fn an_xls_is_read_by_its_values() {
    let path = fixtures().join("types.xls");
    let cells = run(&format!("    doc[\"ReadDocumentNode(path='{}')\"]\n", path.display()), "doc.document", Some(&fixtures())).expect("the graph runs");
    let s = &cells["sheets"][0];
    assert_eq!((s["name"].clone(), s["header"].clone()), (json!("Types"), json!(["Places", "Prix", "Neuf", "Livraison", "Mixte"])), "{cells}");
    assert_eq!((s["rows"][0]["Prix"].clone(), s["rows"][0]["Mixte"].clone(), s["rows"][1]["Mixte"].clone()), (json!(12500.5), json!("12 500 €"), json!(9900)), "{cells}");
    let table = run(&format!("    doc[\"ReadDocumentNode(path='{}', shape='table')\"]\n", path.display()), "doc.document", Some(&fixtures())).expect("the graph runs");
    let c = &table["sheets"][0]["columns"];
    assert_eq!((c[0]["type"].clone(), c[1]["type"].clone(), c[4]["type"].clone()), (json!("integer"), json!("number"), json!("mixed")), "{table}");
}

/// **An .xlsb is read with its kinds** (calamine's fixtures, MIT): a number, a text, a boolean and a date; its dates
/// are dates, given by their ISO text in a table.
#[test]
fn an_xlsb_is_read_with_its_kinds() {
    let kinds_of = |file: &str, sheet: &str| -> Vec<Value> {
        let path = fixtures().join(file);
        let out = run(&format!("    doc[\"ReadDocumentNode(path='{}')\"]\n", path.display()), "doc.document", Some(&fixtures())).expect("the graph runs");
        let s = out["sheets"].as_array().unwrap().iter().find(|s| s["name"] == sheet).expect("the sheet").clone();
        s["cells"].as_array().unwrap().iter().filter(|c| c["col"] == 0).map(|c| c["value"]["type"].clone()).collect()
    };
    assert_eq!(kinds_of("issues.xlsb", "datatypes"), [json!("float"), json!("float"), json!("text"), json!("bool"), json!("text"), json!("date_time")]);
    assert_eq!(kinds_of("date.xlsb", "Sheet1"), [json!("date_time"), json!("date_time"), json!("date_time")]);
    // The day counts of date.xlsb (44197, 44198) as ISO dates, in a table.
    let read = json!({"name": "Sheet1", "header": ["Date"], "rows": [{"Date": {"datetime": 44197.0}}, {"Date": {"datetime": 44198.0}}]});
    let table = crate::spreadsheet::from_read_sheet(&read);
    assert_eq!((table["columns"][0]["type"].clone(), table["rows"].clone()), (json!("date"), json!([{"Date": "2021-01-01"}, {"Date": "2021-01-02"}])), "{table}");
}
