//! Native control artefacts only: never an agent-delivered dealer backend.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
use serde_json::{json, Value};
use std::path::Path;

/// Inspect before opening any database or constructing any model service.
pub(crate) fn inspect_declared_entry(_manifest: &Path, _graph: Option<&str>) -> Result<Value, String> {
    Err("no independent persisted-normalization executor yet".into())
}

#[test]
fn normalization_replay_reports_absent_without_inventing_a_rule() {
    let source = tempfile::tempdir().unwrap();
    let manifest = source.path().join("backend.json");
    // Historical interface has filter/card only; no normalizer delivery.
    std::fs::write(&manifest, json!({"tools": {"catalogue_vo": {}, "fiche_vo": {}}}).to_string()).unwrap();
    let proof = inspect_declared_entry(&manifest, None).expect("absence is an observation, not an invented graph");
    assert_eq!(proof["status"], "ABSENT");
    assert_eq!(proof["database_opened"], false);
    assert_eq!(proof["model_generations"], 0);
    assert_eq!(proof["manifest_sha256"].as_str().unwrap().len(), 64);
    assert_eq!(std::fs::read_dir(source.path()).unwrap().count(), 1);
}
