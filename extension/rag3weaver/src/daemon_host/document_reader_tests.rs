//! **The document reader is served, never offered at the start** (lot b1, 5 December 2026, Lucie's rule of the starting
//! catalogue): on a repository served by the host, `read_document` is not among the tools a backend describes, yet a call
//! that names it reads the workbook of the working tree through the call's source (the worker `docparse`, beside the
//! test's executable), with its anchors; and a path outside the source is refused. By a real host.

use serde_json::{json, Value};
use std::sync::Arc;

use super::chat_qui_code::{depot_inscrit, hote};

#[cfg(all(feature = "rag3db-native", feature = "documents", target_os = "linux"))]
#[test]
fn the_document_reader_is_served_by_name_but_not_offered_at_the_start() {
    let d = tempfile::tempdir().unwrap();
    let (depot, manifeste) = depot_inscrit(d.path(), true);
    std::fs::write(depot.join("stock.xlsx"), include_bytes!("../../docparsers/tests/fixtures/stock.xlsx")).unwrap();
    let model: super::chat::ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| Err("no model in this witness".to_string()));
    let host = hote(d.path(), model);
    let h = host.hosted(&manifeste).unwrap();
    let (offered, read, outside) = host
        .with_backend(&h, |b| {
            let offered: Vec<String> = b.prepared().describe()["tools"].as_array().into_iter().flatten().filter_map(|t| t["name"].as_str().map(str::to_string)).collect();
            let read = b.call("read_document", json!({ "path": "stock.xlsx", "limit": 8 }));
            let outside = b.call("read_document", json!({ "path": "../outside.xlsx" }));
            (offered, read, outside)
        })
        .expect("the repository opens");
    assert!(!offered.iter().any(|t| t == "read_document"), "not in the starting catalogue: {offered:?}");
    let read: Value = read.unwrap_or_else(|e| panic!("a call that names it is served: {e}"));
    let data = &read["result"];
    assert_eq!(data["source"]["path"], json!("stock.xlsx"), "{read}");
    assert!(data["segments"].as_array().is_some_and(|s| !s.is_empty()) && data["total_segments"].as_u64().is_some_and(|n| n > 0), "its anchored segments: {read}");
    let refused = outside.expect_err("a path outside the source is refused");
    assert!(refused.contains("relative") || refused.contains("outside") || refused.contains(".."), "said as a scope refusal: {refused}");
}
