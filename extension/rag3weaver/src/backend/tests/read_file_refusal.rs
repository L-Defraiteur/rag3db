//! read_file on a verified document, as the agent reads it (5 December 2026): a verified XLSX container is not read
//! as text; the teammate's tool turn is an answer that orients, at its first level, `{ok: true, summary, format, ref}`
//! — no `error` (the thread would keep it red), no `hint` (the step's facade composes it from the agent's real
//! catalogue). `ref` is opaque, the same for this file while its bytes are the same, another once they change. An
//! unverified format stays an ordinary error, without `format` nor `ref`.
use super::*;

fn backend_with(file: &str, bytes: &[u8]) -> (tempfile::TempDir, Backend) {
    backend_of(file, bytes, false)
}

fn backend_of(file: &str, bytes: &[u8], read_only: bool) -> (tempfile::TempDir, Backend) {
    let (dir, p) = fixture_code_avec("working_tree", read_only, json!({}), &|m| {
        m["tools"]["read_file"] = json!({"graph": "read.mmd", "policy": {"read_files": true}});
    });
    drop(p);
    std::fs::write(dir.path().join("sources").join(file), bytes).unwrap();
    let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("the manifest loads");
    let backend = backend_de_code(dir.path(), prepared);
    (dir, backend)
}

fn agent_turn(backend: &Backend, file: &str) -> Value {
    use crate::agent::ToolBox;
    let tools = crate::backend_tools::BackendTools { backend };
    let call = crate::llm::ToolCall::new("read", "read_file", &json!({"path": file}).to_string());
    let content = tools.call(&call).content;
    serde_json::from_str(&content).unwrap_or_else(|e| panic!("the answer is JSON ({e}): {content}"))
}

const STOCK: &[u8] = include_bytes!("../../../tests/fixtures/read_file_attachment/stock.xlsx");

#[test]
fn a_verified_xlsx_answers_with_its_format_and_a_reference_at_the_first_level_of_the_tool_turn() {
    let (_d, backend) = backend_with("stock.xlsx", STOCK);
    let turn = agent_turn(&backend, "stock.xlsx");
    assert_eq!(turn["ok"], true, "an answer that orients, not a refusal: {turn}");
    assert!(turn.get("error").is_none(), "no error key, the thread would keep the call red: {turn}");
    assert!(turn.get("hint").is_none() && turn.get("next").is_none(), "the facade composes the hint, not the node: {turn}");
    assert_eq!(turn["format"], "xlsx", "{turn}");
    let summary = turn["summary"].as_str().unwrap_or_else(|| panic!("a summary for the folded head: {turn}"));
    assert!(summary.starts_with("stock.xlsx") && !summary.contains('\n') && summary.chars().count() < 160, "one short line, the path first: {summary}");
    let reference = turn["ref"].as_str().unwrap_or_else(|| panic!("a reference: {turn}"));
    assert!(!reference.is_empty() && !reference.contains(char::is_whitespace), "{reference}");
    assert_eq!(turn.as_object().unwrap().len(), 4, "ok, summary, format, ref, nothing else: {turn}");
    assert_eq!(agent_turn(&backend, "stock.xlsx")["ref"], reference, "the same reference while the bytes are the same");
}

/// A read-only workspace answers the same (5 December 2026): its source wraps the working tree, and must hand over the
/// authorized bytes, or a verified XLSX would be read as lossy text again.
#[test]
fn a_read_only_workspace_answers_a_verified_xlsx_the_same() {
    let (_d, backend) = backend_of("stock.xlsx", STOCK, true);
    let turn = agent_turn(&backend, "stock.xlsx");
    assert_eq!((turn["ok"].clone(), turn["format"].clone()), (json!(true), json!("xlsx")), "{turn}");
    assert!(turn["ref"].as_str().is_some_and(|r| r.starts_with("file:")), "{turn}");
}

#[test]
fn a_changed_document_gets_another_reference() {
    let (dir, backend) = backend_with("stock.xlsx", STOCK);
    let before = agent_turn(&backend, "stock.xlsx")["ref"].clone();
    // The same workbook with a ZIP comment (its length in the end record, the comment after it): still a verified
    // container, another revision.
    let mut changed = STOCK.to_vec();
    let end = changed.len() - 22;
    assert_eq!(&changed[end..end + 4], b"PK\x05\x06", "the fixture ends with its end record, without a comment");
    changed[end + 20..end + 22].copy_from_slice(&4u16.to_le_bytes());
    changed.extend_from_slice(b"rev2");
    std::fs::write(dir.path().join("sources/stock.xlsx"), &changed).unwrap();
    let after = agent_turn(&backend, "stock.xlsx");
    assert_eq!(after["format"], "xlsx", "{after}");
    assert!(after["ref"].is_string() && after["ref"] != before, "another revision, another reference: {before} then {after}");
}

#[test]
fn an_unverified_format_is_an_error_without_format_nor_reference() {
    let (_d, backend) = backend_with("broken.xlsx", b"PK\x03\x04truncated package");
    let turn = agent_turn(&backend, "broken.xlsx");
    let error = turn["error"].as_str().unwrap_or_default();
    assert!(error.contains("broken.xlsx") && error.contains("incomplet"), "refused by the probe, not for another reason: {turn}");
    assert!(turn.get("format").is_none() && turn.get("ref").is_none(), "no verified format: {turn}");
}
