//! **A teammate builds a data backend from a dirty export, by tools only** (2 December 2026; the agent team demo, its
//! witness 1). The shop's dirty export (`tests/fixtures/demo-magasin`) and the products are pieces of the task; the
//! request is the customer's question. On a scripted fake model, the teammate creates a backend from the shipped
//! template `donnees` with the pieces copied into its `files/`, describes the export, declares the entities and the
//! relation by graphs, ingests the products and the cleaned lines, asks the question, and says the answer. Every graph is
//! played on the created backend, named by `backend`. The oracle is the data demo's: sixteen lines linked to their
//! products, the five true answers and none of the traps (`attendu.json`). By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use super::*;
use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use std::path::{Path, PathBuf};

const BACKEND: &str = "magasin";
const EXPORT: &str = "magasin-export-sale.xlsx";
const SHEET: &str = "Rayons Magasin Centre";

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo-magasin")
}

fn read(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(fixture().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))).unwrap()
}

fn text(name: &str) -> String {
    std::fs::read_to_string(fixture().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// An entity of the fixture as a declaration: its schema inline.
fn entity(name: &str) -> Value {
    let mut e = read(&format!("backend/entities/{name}.json"));
    e["schema"] = read(&format!("backend/schemas/{name}.json"));
    e
}

fn graph(backend: &str, mermaid: String, arguments: Value) -> Value {
    json!({ "backend": backend, "mermaid": mermaid, "arguments": arguments, "dry_run": false })
}

fn declaring(node: &str, name: &str, declaration: Value) -> Value {
    graph(
        BACKEND,
        format!("%% tool: probe\n%% description: declares\n%% param: d any! -- The declaration\n%% result: n.result\ngraph LR\n    v[\"ValueNode(type='Any', value=$d)\"]\n    n[\"{node}(name='{name}')\"]\n    v -->|value:declaration| n\n"),
        json!({ "d": declaration }),
    )
}

/// The calls of the scripted teammate, one a turn, in order; the last says the answer it read.
fn the_path() -> Vec<(&'static str, Value)> {
    let reading = format!("    doc[\"ReadDocumentNode(path='{EXPORT}', header_row=$headers, skip_rows_starting_with=$skip)\"]\n");
    let reading_params = "%% param: headers json! -- The header row of each sheet\n%% param: skip list! -- The first cells of the footer lines\n";
    let lines = format!(
        "%% tool: probe\n%% description: the lines ingested\n{reading_params}%% param: rules json! -- The rules\n%% param: script string! -- The script\n%% param: rayons json! -- The aisles\n%% result: i.report\ngraph LR\n{reading}    n[\"NormalizeTableNode(sheet='{SHEET}', rules=$rules)\"]\n    s[\"RhaiNode(script=$script, inputs='rayons', rayons=$rayons)\"]\n    i[\"IngestEntitiesNode(entity='Releve')\"]\n    doc -->|document:document| n\n    n -->|table:value| s\n    s -->|result:records| i\n"
    );
    // The request through the link, a selection never joining: the products that are gluten-free cereals, their lines
    // by `releve_de`, kept where they are also among the lines under 3 €.
    let products = json!({"must": [
        {"field": {"key": "categories", "value": [{"op": "has_any", "value": ["en:breakfast-cereals"]}]}},
        {"field": {"key": "labels", "value": [{"op": "has_any", "value": ["en:no-gluten"]}]}}
    ]});
    let lines_filter = json!({"field": {"key": "prix_ttc", "value": [{"op": "lt", "value": 3}]}});
    vec![
        ("create_backend", json!({ "template": "donnees", "name": BACKEND, "files": [format!("pieces/{EXPORT}"), "pieces/produits.json"] })),
        ("describe_document", json!({ "backend": BACKEND, "path": EXPORT })),
        ("run_graph", declaring("DeclareEntityNode", "Produit", entity("Produit"))),
        ("run_graph", declaring("DeclareEntityNode", "Releve", entity("Releve"))),
        ("run_graph", declaring("DeclareRelationNode", "releve_de", read("backend/relations/releve_de.json"))),
        (
            "run_graph",
            graph(
                BACKEND,
                "%% tool: probe\n%% description: the products ingested\n%% param: rows list! -- The products\n%% result: i.report\ngraph LR\n    v[\"ValueNode(type='Any', value=$rows)\"]\n    i[\"IngestEntitiesNode(entity='Produit')\"]\n    v -->|value:records| i\n".into(),
                json!({ "rows": read("produits.json") }),
            ),
        ),
        (
            "run_graph",
            graph(
                BACKEND,
                lines,
                json!({
                    "headers": {SHEET: 2, "salissures": 0}, "skip": ["TOTAL"],
                    "rules": read("backend/regles-normalisation.json"),
                    "script": text("backend/scripts/releves.rhai"),
                    "rayons": read("backend/tables/rayons.json"),
                }),
            ),
        ),
        (
            "run_graph",
            graph(
                BACKEND,
                "%% tool: probe\n%% description: the request\n%% param: products json! -- The products' filter\n%% param: lines json! -- The lines' filter\n%% result: i.results\ngraph LR\n    p[\"SelectRecordsNode(entity='Produit', filter=$products, limit=0)\"]\n    f[\"FetchRelatedNode(relation='releve_de', direction='Incoming', limit=0, source_entity='Produit')\"]\n    r[\"RelatedResultsNode(signal='releve_de')\"]\n    l[\"SelectRecordsNode(entity='Releve', filter=$lines, limit=0)\"]\n    i[\"IntersectResultsNode\"]\n    p -->|results:results| f\n    p -->|results:parents| r\n    f -->|children:children| r\n    r -->|results:results| i\n    l -->|results:allowed| i\n".into(),
                json!({ "products": products, "lines": lines_filter }),
            ),
        ),
    ]
}

/// The scripted teammate: the path, one call a turn, each result kept; then `step_done` with the last result as its
/// answer. It stops at the first refusal, which it keeps, and closes its step all the same: the witness judges what it
/// saw, and a step closed as failed would be relaunched by the host until its bound of stalled steps. Its answer is
/// said in text, as the request asks.
fn scripted(seen: Arc<Mutex<Vec<String>>>) -> ChatModel {
    Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        let seen = seen.clone();
        Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
            let results = tool_results(turns);
            let mut kept = seen.lock().unwrap();
            if results.len() > kept.len() {
                *kept = results.clone();
            }
            drop(kept);
            let path = the_path();
            let refused = results.iter().any(|r| r.contains("\"ok\":false") || r.starts_with("Error") || r.contains("unknown tool"));
            match results.len() {
                n if n < path.len() && !refused => answer(turns, opts, sink, "", calls(&[path[n].clone()])),
                // The answer said in text too: a step closed without the requested deliverable waits for the supervisor.
                _ => answer(turns, opts, sink, &format!("Ce que la requête rend : {}", results.last().cloned().unwrap_or_default()), calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": results.last().cloned().unwrap_or_default(), "remaining": "" }))])),
            }
        })))
    })
}

#[test]
fn a_teammate_builds_a_data_backend_from_a_dirty_export_and_answers_by_tools_only() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let host = hote(d.path(), scripted(seen.clone())).with_runs_root(d.path().join("runs"));
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    let t = host.ouvrir_une_tache(&h.id, "donnees").expect("the task opens");
    // The task's tree, as its file tools see it: its workspace's root.
    let pieces = t.workspace.as_ref().map(|w| w.racine.join("pieces")).unwrap_or_else(|| panic!("the task has a workspace: {t:?}"));
    std::fs::create_dir_all(&pieces).unwrap();
    std::fs::copy(fixture().join(EXPORT), pieces.join(EXPORT)).unwrap();
    std::fs::copy(fixture().join("produits.json"), pieces.join("produits.json")).unwrap();
    let files = host.teammate_files(&h.id, "donnees").unwrap();
    files.append("supervisor", "request", None, "Voici l'export de mon magasin et nos produits : quelles céréales sans gluten à moins de 3 € ?").unwrap();
    host.run_teammate(&h.id, "donnees").expect("the teammate runs");

    let results = seen.lock().unwrap().clone();
    assert_eq!(results.len(), the_path().len(), "every call of the path answered, none refused: {results:#?}");
    let created: Value = serde_json::from_str(&results[0]).unwrap_or_default();
    assert_eq!(created["ok"], json!(true), "the backend created from `donnees`: {}", results[0]);
    assert!(results[1].contains(SHEET) && results[1].contains("salissures"), "the export described, its two sheets: {}", results[1]);
    for (i, name) in [(2, "Produit"), (3, "Releve"), (4, "releve_de")] {
        assert!(results[i].contains(name), "{name} declared: {}", results[i]);
    }
    let r: Value = serde_json::from_str(&results[5]).unwrap_or_default();
    assert_eq!(r["result"]["processed"], json!(16), "the sixteen products: {}", results[5]);
    let r: Value = serde_json::from_str(&results[6]).unwrap_or_default();
    assert_eq!(r["result"]["processed"], json!(16), "sixteen lines, the duplicate left out: {}", results[6]);
    let link = &r["result"]["links"]["releve_de"];
    assert_eq!((link["created"].clone(), link["unmatched"].clone()), (json!(16), json!(0)), "every line linked to its product: {}", results[6]);

    // The answer, as the teammate read it: the five true answers, and none of the traps.
    let answer = &results[7];
    let expected = read("attendu.json");
    for a in expected["answers"].as_array().unwrap() {
        let code = a["code"].as_str().unwrap();
        assert!(answer.contains(code), "the true answer {code}: {answer}");
    }
    for (trap, kind) in expected["traps"].as_object().unwrap() {
        assert!(!answer.contains(trap.as_str()), "the {kind} {trap} foiled: {answer}");
    }
    let said = files.mailbox().iter().filter(|l| l["kind"] == "step_done").map(|l| l.to_string()).collect::<String>();
    assert!(expected["answers"][0]["code"].as_str().is_some_and(|c| said.contains(c)), "the answer said in the mailbox: {said}");
}
