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
