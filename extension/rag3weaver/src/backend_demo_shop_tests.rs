//! **A data demo, end to end** (2 December 2026): the dirty export of a shop becomes a catalogue that answers a
//! customer's question and foils its traps. A spreadsheet with a title above its headers and a TOTAL line below its data,
//! prices as text, EANs as numbers, dates under five forms, abbreviated aisles, a quantity copied into a name, an empty
//! cell and a duplicated line (`tests/fixtures/demo-magasin`, its sheet `salissures` the truth of what was put in). Every
//! step is a declared graph played by `run_graph`, with no model: the export read, sheet by sheet; cleaned by declared
//! rules (`NormalizeTableNode`), its report judged against the sheet `salissures`; turned into records by a declared
//! script and table; the products and the shop's lines ingested, linked by their EAN (`relations/releve_de.json`); and
//! the request « céréales sans gluten à moins de 3 € » answered by a structured filter through that link — the five true
//! answers, and none of the traps: a breakfast that is no cereal, a cereal too dear, a cereal without the label.
#![cfg(all(feature = "rag3db-native", feature = "code"))]

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::*;

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo-magasin")
}

pub(super) fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let target = dst.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}

/// The demo's backend: the shipped notebook, with the fixture's declarations (entities, relation, script, table) laid
/// over it and the nodes of its graphs allowed.
fn the_shop(dir: &Path) -> Backend {
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook"), dir);
    let shared = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools/search_structured.mmd");
    std::fs::copy(&shared, dir.join("search_structured.mmd")).unwrap();
    copy_dir(&fixture().join("backend"), dir);
    let path = dir.join("backend.json");
    let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    m["tools"]["search_notes"]["graph"] = json!("search_structured.mmd");
    m["graph_runs"] = json!({"nodes": ["ValueNode", "ReadDocumentNode", "NormalizeTableNode", "RhaiNode", "IngestEntitiesNode", "SelectRecordsNode", "FetchRelatedNode", "RelatedResultsNode", "IntersectResultsNode"]});
    m["scripts"] = json!({"releves": "scripts/releves.rhai", "salissures": "scripts/salissures.rhai"});
    std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap()
}

fn read(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(fixture().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))).unwrap()
}

/// The reading of the export: the headers under the title (row 3) on the data's sheet, on row 1 on `salissures`; the
/// TOTAL line left out.
fn reading(path: &Path) -> String {
    format!("    doc[\"ReadDocumentNode(path='{}', header_row=$headers, skip_rows_starting_with=$skip)\"]\n", path.display())
}

/// The parameters of the reading, declared by every graph that reads the export.
const READING_PARAMS: &str = "%% param: headers json! -- The header row of each sheet\n%% param: skip list! -- The first cells of the footer lines\n";

/// Their values: the headers on row 3 of the data's sheet, on row 1 of `salissures`; the line TOTAL left out.
fn reading_args(mut args: Value) -> Value {
    args["headers"] = json!({"Rayons Magasin Centre": 2, "salissures": 0});
    args["skip"] = json!(["TOTAL"]);
    args
}

pub(super) fn play(backend: &Backend, mermaid: &str, arguments: Value) -> Value {
    let r = backend
        .call("run_graph", json!({"mermaid": mermaid, "arguments": arguments, "dry_run": false}))
        .unwrap_or_else(|e| panic!("the graph plays: {e}\n{mermaid}"));
    match r.get("result") {
        Some(v) if !v.is_null() => v.clone(),
        _ => panic!("the graph gives no result: {}", r.to_string().chars().take(3000).collect::<String>()),
    }
}

/// The records a selection gives, and how many there are: a list of records, or a bounded result (`count`, its `head`
/// of hits, each record under `data`, and the `handle` read whole by `read_result`, a slice at a time).
pub(super) fn records(backend: &Backend, selected: &Value) -> (usize, Vec<Value>) {
    let record = |r: &Value| r.get("data").cloned().unwrap_or_else(|| r.clone());
    match selected {
        Value::Array(rows) => (rows.len(), rows.iter().map(record).collect()),
        Value::Object(o) if o.contains_key("head") => {
            let count = o["count"].as_u64().unwrap_or(0) as usize;
            let handle = o["handle"].as_str().unwrap_or_else(|| panic!("a bounded selection has a handle: {selected}"));
            let mut all = Vec::new();
            while all.len() < count {
                let slice = backend
                    .call("read_result", json!({"handle": handle, "offset": all.len(), "limit": 20}))
                    .unwrap_or_else(|e| panic!("read_result {handle}: {e}"));
                let slice = slice.get("items").cloned().unwrap_or_else(|| slice["result"]["items"].clone());
                let items = slice.as_array().cloned().unwrap_or_default();
                assert!(!items.is_empty(), "read_result gives the rest of {handle}: {slice}");
                all.extend(items.iter().map(record));
            }
            (count, all)
        }
        other => panic!("a selection's records: {other}"),
    }
}

#[test]
fn a_dirty_shop_export_answers_a_customer_and_foils_its_traps() {
    let dir = tempfile::tempdir().unwrap();
    let backend = the_shop(dir.path());
    // The export where a backend reads its files: under its folder files/ (its file boundary, without `file_access`).
    let xlsx = dir.path().join("files/magasin-export-sale.xlsx");
    std::fs::create_dir_all(xlsx.parent().unwrap()).unwrap();
    std::fs::copy(fixture().join("magasin-export-sale.xlsx"), &xlsx).unwrap();
    let rules = read("backend/regles-normalisation.json");
    let expected = read("attendu.json");

    // 1. Read and cleaned by the declared rules; the report judged against the sheet `salissures` of the same file.
    let cleaning = format!(
        "%% tool: probe\n%% description: the export cleaned\n{READING_PARAMS}%% param: rules json! -- The rules\n%% result: n.report\ngraph LR\n{}    n[\"NormalizeTableNode(sheet='Rayons Magasin Centre', rules=$rules)\"]\n    doc -->|document:document| n\n",
        reading(&xlsx)
    );
    let report = play(&backend, &cleaning, reading_args(json!({"rules": rules})));
    // The sheet `salissures`, read by a declared script: a whole document comes back bounded, as a handle.
    let sheet = format!(
        "%% tool: probe\n%% description: the truth read\n{READING_PARAMS}%% result: t.result\ngraph LR\n{}    t[\"RhaiNode(script_id='salissures')\"]\n    doc -->|document:value| t\n",
        reading(&xlsx)
    );
    let truth_read = play(&backend, &sheet, reading_args(json!({})));
    // A spreadsheet keeps its counts as floats (6.0): whole numbers, read as such.
    let truth: std::collections::BTreeMap<String, u64> = truth_read
        .as_object()
        .unwrap_or_else(|| panic!("the sheet salissures as a map: {truth_read}"))
        .iter()
        .map(|(k, v)| (k.clone(), v.as_f64().filter(|f| f.fract() == 0.0).unwrap_or_else(|| panic!("{k}: a whole count, not {v}")) as u64))
        .collect();
    assert_eq!(report["rows"], json!(17), "17 lines of data, the title, the empty lines and TOTAL left out: {report}");
    for key in ["price_text", "currency_glued", "ean_number", "date_dmy", "date_dmy_short", "date_month_en", "empty", "duplicate"] {
        assert_eq!(report["counts"][key].as_u64(), truth.get(key).copied(), "{key}: the cleaning's count is the sheet's: {report}");
    }
    // The American dates of a column that declares both orders read two ways: ambiguous, kept as written, never turned.
    assert_eq!((report["counts"]["date_us"].clone(), report["counts"]["ambiguous"].clone()), (json!(0), json!(truth["date_us"])), "{report}");

    // 2. The products, then the shop's lines, ingested; each line linked to its product by its EAN as written.
    let products = "%% tool: probe\n%% description: the products ingested\n%% param: rows list! -- The products\n%% result: i.report\ngraph LR\n    v[\"ValueNode(type='Any', value=$rows)\"]\n    i[\"IngestEntitiesNode(entity='Produit')\"]\n    v -->|value:records| i\n";
    let r = play(&backend, products, json!({"rows": read("produits.json")}));
    assert_eq!(r["processed"], json!(16), "the sixteen products: {r}");
    let lines = format!(
        "%% tool: probe\n%% description: the shop's lines ingested\n{READING_PARAMS}%% param: rules json! -- The rules\n%% param: rayons json! -- The aisles\n%% result: i.report\ngraph LR\n{}    n[\"NormalizeTableNode(sheet='Rayons Magasin Centre', rules=$rules)\"]\n    s[\"RhaiNode(script_id='releves', inputs='rayons', rayons=$rayons)\"]\n    i[\"IngestEntitiesNode(entity='Releve')\"]\n    doc -->|document:document| n\n    n -->|table:value| s\n    s -->|result:records| i\n",
        reading(&xlsx)
    );
    let rayons = read("backend/tables/rayons.json");
    let r = play(&backend, &lines, reading_args(json!({"rules": rules, "rayons": rayons})));
    assert_eq!(r["processed"], json!(16), "sixteen lines, the duplicate left out: {r}");
    let link = &r["links"]["releve_de"];
    assert_eq!((link["created"].clone(), link["unmatched"].clone()), (json!(16), json!(0)), "every line linked to its product, the EAN-8 too: {r}");

    // The lines as the catalogue keeps them: no quantity left in a name, every aisle named, what was written kept beside.
    let all = play(
        &backend,
        "%% tool: probe\n%% description: the lines\n%% result: select.results\ngraph LR\n    select[\"SelectRecordsNode(entity='Releve', filter={}, limit=0)\"]\n",
        json!({}),
    );
    let (count, rows) = records(&backend, &all);
    assert_eq!(count, 16, "{all}");
    assert!(!rows.is_empty(), "{all}");
    for row in &rows {
        let name = row["designation"].as_str().unwrap_or_default();
        assert!(!regex::Regex::new(r"\d+\s*(G|KG|ML|CL|L)\b").unwrap().is_match(name), "no quantity left in « {name} »: {row}");
        let aisle = row["rayon"].as_str().unwrap_or_default();
        assert!(["Petit-déjeuner", "Épicerie", "Hygiène", "Boissons", "Crèmerie"].contains(&aisle), "the aisle named: {row}");
        assert!(row["prix_ttc"].is_number(), "the price a number: {row}");
    }

    // 3. The customer's request. A selection names one entity, and relations are traversed in the graph (the rule of
    // SelectRecordsNode): the products that pass the categories and the labels; their shop's lines, by the relation
    // releve_de the ingestion linked; kept where they are also among the lines under 3 €. Every record that passes is
    // given, none ranked away, and no join is written by hand.
    let products_filter = json!({"must": [
        {"field": {"key": "categories", "value": [{"op": "has_any", "value": ["en:breakfast-cereals"]}]}},
        {"field": {"key": "labels", "value": [{"op": "has_any", "value": ["en:no-gluten"]}]}}
    ]});
    let lines_filter = json!({"field": {"key": "prix_ttc", "value": [{"op": "lt", "value": 3}]}});
    let request = "%% tool: probe\n%% description: the request\n%% param: products json! -- The products' filter\n%% param: lines json! -- The lines' filter\n%% result: i.results\ngraph LR\n    p[\"SelectRecordsNode(entity='Produit', filter=$products, limit=0)\"]\n    f[\"FetchRelatedNode(relation='releve_de', direction='Incoming', limit=0, source_entity='Produit')\"]\n    l[\"RelatedResultsNode(signal='releve_de')\"]\n    r[\"SelectRecordsNode(entity='Releve', filter=$lines, limit=0)\"]\n    i[\"IntersectResultsNode\"]\n    p -->|results:results| f\n    p -->|results:parents| l\n    f -->|children:children| l\n    l -->|results:results| i\n    r -->|results:allowed| i\n";
    let found = play(&backend, request, json!({"products": products_filter, "lines": lines_filter}));
    let (count, hits) = records(&backend, &found);
    assert_eq!(count, hits.len(), "the request's answers all given: {found}");
    let mut eans: Vec<String> = hits.iter().map(|r| r["ean"].as_str().unwrap_or_default().to_string()).collect();
    eans.sort();
    let mut answers: Vec<String> = expected["answers"].as_array().unwrap().iter().map(|a| a["code"].as_str().unwrap().to_string()).collect();
    answers.sort();
    assert_eq!(eans, answers, "the five true answers, and only them: {found}");
    for (trap, kind) in expected["traps"].as_object().unwrap() {
        assert!(!eans.contains(trap), "the {kind} {trap} foiled: {found}");
    }

    // 4. The same request in one selection (5 December 2026): a dotted filter crosses the relation, by the related
    // entity's name (`Produit.labels`) or by the relation's (`releve_de.labels`), through the catalogue's relations; a
    // path whose relation does not exist is refused, naming it.
    let one = "%% tool: probe\n%% description: one selection\n%% param: filter json! -- The filter\n%% result: s.results\ngraph LR\n    s[\"SelectRecordsNode(entity='Releve', filter=$filter, limit=0)\"]\n";
    for related in ["Produit", "releve_de"] {
        let filter = json!({"must": [
            {"field": {"key": "prix_ttc", "value": [{"op": "lt", "value": 3}]}},
            {"field": {"key": format!("{related}.categories"), "value": [{"op": "has_any", "value": ["en:breakfast-cereals"]}]}},
            {"field": {"key": format!("{related}.labels"), "value": [{"op": "has_any", "value": ["en:no-gluten"]}]}}
        ]});
        let found = play(&backend, one, json!({"filter": filter}));
        let (_, hits) = records(&backend, &found);
        let mut got: Vec<String> = hits.iter().map(|r| r["ean"].as_str().unwrap_or_default().to_string()).collect();
        got.sort();
        assert_eq!(got, answers, "{related}.…: the same five answers in one selection: {found}");
    }
    let nowhere = json!({"field": {"key": "Fournisseur.nom", "value": "x"}});
    let refused = backend.call("run_graph", json!({"mermaid": one, "arguments": {"filter": nowhere}, "dry_run": false})).map(|r| r.to_string()).unwrap_or_else(|e| e);
    assert!(refused.contains("Fournisseur"), "a path to no relation is refused, naming it: {refused}");
}
