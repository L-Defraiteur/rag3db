//! The read_file refusal as the agent reads it (5 December 2026): a verified XLSX container is refused as text, and the
//! teammate's tool turn carries the refusal itself at its first level, `{ok: false, error, format}` — the thread marks
//! the call failed and folds it on `error`, the composition reads `format`. An unverified format has no `format`.
use super::*;

fn agent_turn(file: &str, bytes: &[u8]) -> Value {
    use crate::agent::ToolBox;
    let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
        m["tools"]["read_file"] = json!({"graph": "read.mmd", "policy": {"read_files": true}});
    });
    drop(p);
    std::fs::write(dir.path().join("sources").join(file), bytes).unwrap();
    let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("the manifest loads");
    let backend = backend_de_code(dir.path(), prepared);
    let tools = crate::backend_tools::BackendTools { backend: &backend };
    let call = crate::llm::ToolCall::new("read", "read_file", &json!({"path": file}).to_string());
    let content = tools.call(&call).content;
    serde_json::from_str(&content).unwrap_or_else(|e| panic!("the refusal is JSON ({e}): {content}"))
}

#[test]
fn a_verified_xlsx_is_refused_with_its_format_at_the_first_level_of_the_tool_turn() {
    let turn = agent_turn("stock.xlsx", include_bytes!("../../../tests/fixtures/read_file_attachment/stock.xlsx"));
    assert_eq!(turn["ok"], false, "{turn}");
    assert_eq!(turn["format"], "xlsx", "{turn}");
    let error = turn["error"].as_str().unwrap_or_else(|| panic!("a short error: {turn}"));
    assert!(error.contains("stock.xlsx") && !error.contains('\n') && error.len() < 160, "one short line: {error}");
    assert_eq!(turn.as_object().unwrap().len(), 3, "the refusal itself, nothing else: {turn}");
}

#[test]
fn an_unverified_format_is_refused_without_a_format_field() {
    let turn = agent_turn("broken.xlsx", b"PK\x03\x04truncated package");
    let error = turn["error"].as_str().unwrap_or_default();
    assert!(error.contains("broken.xlsx") && error.contains("incomplet"), "refused by the probe, not for another reason: {turn}");
    assert!(turn.get("format").is_none(), "no verified format: {turn}");
}
