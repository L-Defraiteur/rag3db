//! **A teammate builds a data backend from a dirty export, by tools only** (2 December 2026; the agent team demo, its
//! witness 1). The shop's dirty export (`tests/fixtures/demo-magasin`) and the products are pieces of the task; the
//! request is the customer's question. On a scripted fake model, the teammate first finds out what it was given — it
//! lists the pieces, reads the start of the products, then, the backend created from the shipped template `donnees`
//! with the pieces copied into its `files/`, describes the export and reads its first lines — and only then declares the entities and the
//! relation by graphs, ingests the products and the cleaned lines, asks the question, and says the answer. Every graph is
//! played on the created backend, named by `backend`. The oracle is the data demo's: sixteen lines linked to their
//! products, the five true answers and none of the traps (`attendu.json`). By the host's own path. A module of its own.
//!
//! **The path's grid** (2 December 2026, Lucie: the least a teammate that discovers the task needs, to set a real
//! model's pass against): each model call, what it was given and what it said, in characters and in estimated tokens
//! (4 characters a token), each call with the size of its result; printed, and written as JSON to `RAG3WEAVER_GRILLE`
//! when it names a file.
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
        // Finding out: what was given, the shape of the products, then the export itself once it can be read.
        ("list_files", json!({ "path": "pieces" })),
        ("read_file", json!({ "path": "pieces/produits.json", "limit": 40 })),
        ("create_backend", json!({ "template": "donnees", "name": BACKEND, "files": [format!("pieces/{EXPORT}"), "pieces/produits.json"] })),
        ("describe_document", json!({ "backend": BACKEND, "path": EXPORT })),
        ("document_range", json!({ "backend": BACKEND, "path": EXPORT, "sheet": SHEET, "start": 0, "limit": 20 })),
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
fn scripted(seen: Arc<Mutex<Vec<String>>>, grid: Arc<Mutex<Vec<Value>>>) -> ChatModel {
    Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        let (seen, grid) = (seen.clone(), grid.clone());
        Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
            let results = tool_results(turns);
            // The grid: what the model is given (the turns, the tools offered) and the result it just read.
            let given: usize = turns.iter().map(|t| t.content.chars().count() + t.tool_calls.iter().map(|c| c.arguments.chars().count() + c.name.len()).sum::<usize>()).sum();
            let tools: usize = opts.tools.iter().map(|d| d.name.len() + d.description.chars().count() + d.parameters.to_string().chars().count()).sum();
            let path = the_path();
            let called = if results.len() < path.len() { path[results.len()].0 } else { "step_done" };
            let output = if results.len() < path.len() { path[results.len()].1.to_string().chars().count() } else { results.last().map_or(0, |r| r.chars().count()) * 2 };
            let mut g = grid.lock().unwrap();
            let n = g.len() + 1;
            g.push(json!({
                "call": n, "tool": called, "turns": turns.len(),
                "given_chars": given + tools, "tools_chars": tools, "said_chars": output,
                "last_result_chars": results.last().map_or(0, |r| r.chars().count()),
            }));
            drop(g);
            let mut kept = seen.lock().unwrap();
            if results.len() > kept.len() {
                *kept = results.clone();
            }
            drop(kept);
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
    let grid = Arc::new(Mutex::new(Vec::new()));
    let host = hote(d.path(), scripted(seen.clone(), grid.clone())).with_runs_root(d.path().join("runs"));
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
    let at = |tool: &str, nth: usize| -> &String {
        let i = the_path().iter().enumerate().filter(|(_, c)| c.0 == tool).nth(nth).map(|(i, _)| i).unwrap_or_else(|| panic!("{tool} #{nth} in the path"));
        &results[i]
    };
    assert!(at("list_files", 0).contains(EXPORT) && at("list_files", 0).contains("produits.json"), "the pieces listed: {}", at("list_files", 0));
    assert!(at("read_file", 0).contains("categories"), "the products' shape read: {}", at("read_file", 0));
    let created: Value = serde_json::from_str(at("create_backend", 0)).unwrap_or_default();
    assert_eq!(created["ok"], json!(true), "the backend created from `donnees`: {}", at("create_backend", 0));
    assert!(at("describe_document", 0).contains(SHEET) && at("describe_document", 0).contains("salissures"), "the export described, its two sheets: {}", at("describe_document", 0));
    assert!(at("document_range", 0).contains("TOTAL") || at("document_range", 0).contains("Rayon"), "the export's first lines read: {}", at("document_range", 0));
    for (n, name) in [(0, "Produit"), (1, "Releve"), (2, "releve_de")] {
        assert!(at("run_graph", n).contains(name), "{name} declared: {}", at("run_graph", n));
    }
    let r: Value = serde_json::from_str(at("run_graph", 3)).unwrap_or_default();
    assert_eq!(r["result"]["processed"], json!(16), "the sixteen products: {}", at("run_graph", 3));
    let r: Value = serde_json::from_str(at("run_graph", 4)).unwrap_or_default();
    assert_eq!(r["result"]["processed"], json!(16), "sixteen lines, the duplicate left out: {}", at("run_graph", 4));
    let link = &r["result"]["links"]["releve_de"];
    assert_eq!((link["created"].clone(), link["unmatched"].clone()), (json!(16), json!(0)), "every line linked to its product: {}", at("run_graph", 4));

    // The grid of the least path: the model calls, the tool calls by tool, the characters and the estimated tokens.
    let grid = grid.lock().unwrap().clone();
    let mut by_tool = std::collections::BTreeMap::new();
    for c in &grid {
        *by_tool.entry(c["tool"].as_str().unwrap_or_default().to_string()).or_insert(0u64) += 1;
    }
    let sum = |k: &str| grid.iter().map(|c| c[k].as_u64().unwrap_or(0)).sum::<u64>();
    let summary = json!({
        "model_calls": grid.len(), "tool_calls": grid.len(), "by_tool": by_tool,
        "given_chars": sum("given_chars"), "said_chars": sum("said_chars"),
        "input_tokens_estimated": sum("given_chars") / 4, "output_tokens_estimated": sum("said_chars") / 4,
        "calls": grid,
    });
    eprintln!("[grille] {}", serde_json::to_string_pretty(&summary).unwrap());
    if let Some(out) = std::env::var_os("RAG3WEAVER_GRILLE").filter(|v| !v.is_empty()) {
        std::fs::write(&out, serde_json::to_vec_pretty(&summary).unwrap()).unwrap();
    }
    assert_eq!(grid.len(), the_path().len() + 1, "one model call a tool call, then step_done: {summary}");

    // The answer, as the teammate read it: the five true answers, and none of the traps.
    let answer = results.last().unwrap();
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
