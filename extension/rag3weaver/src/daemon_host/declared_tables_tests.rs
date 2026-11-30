//! **A graph declares a table in its backend** (the vehicle catalogue, brick 6, 29 November 2026): `WriteTableNode`
//! prepares the writing of `tables/<name>`, and the host declares it when the call has returned — committed with its
//! reason, all or nothing with the result: a call that fails declares nothing. The tool needs the capacity
//! `declare_tables`; a table past the declared size is refused by name. A real host, a playable `memory` backend.

use super::chat::ChatModel;
use super::chat_qui_code::hote;
use serde_json::{json, Value};
use std::sync::Arc;

const LEARN: &str = "%% tool: learn\n%% description: learns the synonyms\n%% result: w.pending\ngraph LR\n    v[\"ValueNode(type='Map', value={\"EV\": \"électrique\"})\"]\n    w[\"WriteTableNode(name='catalog/synonyms.json', reason='synonymes acceptés')\"]\n    v -->|value:table| w\n";
const LEARN_THEN_FAIL: &str = "%% tool: learn_then_fail\n%% description: learns, then fails\n%% result: boom.result\ngraph LR\n    v[\"ValueNode(type='Map', value={\"EV\": \"électrique\"})\"]\n    w[\"WriteTableNode(name='catalog/synonyms.json', reason='synonymes acceptés')\"]\n    boom[\"RhaiNode(script='throw \"boom\"')\"]\n    v -->|value:table| w\n    w -->|pending:value| boom\n";
const READ_BACK: &str = "%% tool: read_back\n%% description: reads the synonyms\n%% result: t.table\ngraph LR\n    t[\"ReadTableNode(name='catalog/synonyms.json')\"]\n";

fn no_model() -> ChatModel {
    Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn crate::llm::Llm>, String> { Err("no model in this witness".into()) })
}

/// A playable `memory` backend with `tools` (name → (sheet, policy)) and its folder.
fn backend_with(d: &std::path::Path, tools: &[(&str, &str, Value)]) -> (std::path::PathBuf, std::path::PathBuf) {
    let base = d.join("memory");
    std::fs::create_dir_all(&base).unwrap();
    let template = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/memory");
    let manifest = crate::gabarits::jouable::manifeste_jouable(&template, &base).unwrap();
    let dir = manifest.parent().unwrap().to_path_buf();
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    for (name, sheet, policy) in tools {
        std::fs::write(dir.join(format!("{name}.mmd")), sheet).unwrap();
        m["tools"][*name] = json!({ "graph": format!("{name}.mmd"), "policy": policy });
    }
    std::fs::write(&manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    (manifest, dir)
}

fn commits(dir: &std::path::Path) -> usize {
    let out = std::process::Command::new("git").args(["rev-list", "--count", "HEAD"]).current_dir(dir).output().unwrap();
    String::from_utf8_lossy(&out.stdout).trim().parse().unwrap_or(0)
}

/// **A graph declares a table at the end of its call**: the result says what is declared and its commit; the file is
/// committed with its reason; the next call reads it as the backend's own.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn a_graph_declares_a_table_in_its_backend_at_the_end_of_its_call() {
    let d = tempfile::tempdir().unwrap();
    let allowed = json!({ "declare_tables": true });
    let (manifest, dir) = backend_with(d.path(), &[("learn", LEARN, allowed.clone()), ("read_back", READ_BACK, json!({}))]);
    let host = Arc::new(hote(d.path(), no_model()));
    let h = host.hosted(&manifest).expect("hosted");
    let out = host.with_backend(&h, |b| b.call("learn", json!({}))).expect("the backend opens").expect("the call");
    let pending = &out["pending"];
    assert_eq!((pending[0]["path"].clone(), pending[0]["reason"].clone()), (json!("tables/catalog/synonyms.json"), json!("synonymes acceptés")), "{out}");
    let commit = out["declared"]["commit"].as_str().unwrap_or_else(|| panic!("committed: {out}")).to_string();
    let shown = std::process::Command::new("git").args(["show", "--name-only", "--format=%s", &commit]).current_dir(&dir).output().unwrap();
    let shown = String::from_utf8_lossy(&shown.stdout);
    assert!(shown.contains("synonymes acceptés") && shown.contains("tables/catalog/synonyms.json"), "{shown}");
    let read = host.with_backend(&h, |b| b.call("read_back", json!({}))).expect("opens").expect("the read");
    assert!(read.to_string().contains("électrique"), "the next call reads the backend's table: {read}");
}

/// **A call that fails declares nothing**: the writing it prepared is dropped with it.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn a_call_that_fails_after_preparing_a_table_declares_nothing() {
    let d = tempfile::tempdir().unwrap();
    let (manifest, dir) = backend_with(d.path(), &[("learn_then_fail", LEARN_THEN_FAIL, json!({ "declare_tables": true }))]);
    let host = Arc::new(hote(d.path(), no_model()));
    let h = host.hosted(&manifest).expect("hosted");
    let before = commits(&dir);
    let e = host.with_backend(&h, |b| b.call("learn_then_fail", json!({}))).expect("opens").expect_err("the call fails");
    assert!(e.contains("boom"), "{e}");
    assert!(!dir.join("tables/catalog/synonyms.json").exists(), "nothing written");
    assert_eq!(commits(&dir), before, "nothing committed");
}

/// **Without `declare_tables`, the tool is refused at load**, naming the capacity; **a table past the declared size is
/// refused by name** (its bound read as a table, here the backend's own).
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn a_tool_without_declare_tables_is_refused_and_a_table_too_large_is_refused_by_name() {
    let d = tempfile::tempdir().unwrap();
    let (manifest, _) = backend_with(d.path(), &[("learn", LEARN, json!({}))]);
    let host = Arc::new(hote(d.path(), no_model()));
    let h = host.hosted(&manifest).expect("hosted");
    let e = host.with_backend(&h, |_| ()).expect_err("refused at load");
    assert!(e.contains("declare_tables"), "{e}");
    let d2 = tempfile::tempdir().unwrap();
    let (manifest, dir) = backend_with(d2.path(), &[("learn", LEARN, json!({ "declare_tables": true }))]);
    std::fs::create_dir_all(dir.join("tables/dataflow")).unwrap();
    std::fs::write(dir.join("tables/dataflow/declared_tables.json"), r#"{ "max_bytes": 8 }"#).unwrap();
    let host = Arc::new(hote(d2.path(), no_model()));
    let h = host.hosted(&manifest).expect("hosted");
    let e = host.with_backend(&h, |b| b.call("learn", json!({}))).expect("opens").expect_err("too large");
    assert!(e.contains("catalog/synonyms.json") && e.contains("8"), "{e}");
}
