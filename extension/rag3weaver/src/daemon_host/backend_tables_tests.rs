//! **A tool reads its backend's own table** (the vehicle catalogue, 29 November 2026): `ReadTableNode` in a backend
//! tool reads `tables/<name>` of its backend, through a real call — the services of a call kept the backend's folder;
//! a name that leads to the secrets is refused at load, saying the rule. A real host, a playable `memory` backend.

use super::chat::ChatModel;
use super::chat_qui_code::hote;
use serde_json::{json, Value};
use std::sync::Arc;

fn no_model() -> ChatModel {
    Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn crate::llm::Llm>, String> { Err("no model in this witness".into()) })
}

/// A playable `memory` backend with one tool `read_it` reading the table `name`; its manifest and folder.
fn backend_reading(d: &std::path::Path, name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let base = d.join("memory");
    std::fs::create_dir_all(&base).unwrap();
    let template = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/memory");
    let manifest = crate::gabarits::jouable::manifeste_jouable(&template, &base).unwrap();
    let dir = manifest.parent().unwrap().to_path_buf();
    let sheet = format!("%% tool: read_it\n%% description: reads a table\n%% result: t.table\ngraph LR\n    t[\"ReadTableNode(name='{name}')\"]\n");
    std::fs::write(dir.join("read_it.mmd"), sheet).unwrap();
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    m["tools"]["read_it"] = json!({ "graph": "read_it.mmd" });
    std::fs::write(&manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    (manifest, dir)
}

/// **A tool reads its backend's own table**, by a real call of the backend.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn a_backend_tool_reads_its_backends_own_table() {
    let d = tempfile::tempdir().unwrap();
    let (manifest, dir) = backend_reading(d.path(), "catalog/synonyms.json");
    std::fs::create_dir_all(dir.join("tables/catalog")).unwrap();
    std::fs::write(dir.join("tables/catalog/synonyms.json"), r#"{ "EV": "électrique" }"#).unwrap();
    let host = Arc::new(hote(d.path(), no_model()));
    let h = host.hosted(&manifest).expect("hosted");
    let out = host.with_backend(&h, |b| b.call("read_it", json!({}))).expect("the backend opens").expect("the call");
    assert!(out.to_string().contains("électrique"), "the backend's own table: {out}");
}

/// **A name that leads to the secrets is refused at load**, saying the rule: a flat name, or under a declared prefix.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn a_table_name_that_leads_to_the_secrets_is_refused_at_load() {
    let d = tempfile::tempdir().unwrap();
    let (manifest, _) = backend_reading(d.path(), "secrets/keys.json");
    let host = Arc::new(hote(d.path(), no_model()));
    let h = host.hosted(&manifest).expect("hosted");
    let e = host.with_backend(&h, |_| ()).expect_err("refused at load");
    assert!(e.contains("secrets/keys.json") && e.contains("readable_tables"), "{e}");
}
