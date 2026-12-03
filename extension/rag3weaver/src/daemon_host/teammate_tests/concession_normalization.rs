//! Native control artefacts only: never an agent-delivered dealer backend.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use sha2::{Digest, Sha256};

/// Inspect before opening any database or constructing any model service.
fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}
fn sha(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }

pub(crate) fn inspect_declared_entry(manifest: &Path, graph: Option<&str>) -> Result<Value, String> {
    let bytes = read(manifest)?;
    let document: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let inventory: Vec<&str> = document["tools"].as_object().map(|m| m.keys().map(String::as_str).collect()).unwrap_or_default();
    let mut receipt = json!({"status":"ABSENT", "manifest_sha256":sha(&bytes),
        "inventory":inventory, "database_opened":false, "model_generations":0});
    let Some(name) = graph else { receipt["reason"] = json!("no delivered normalization entry announced"); return Ok(receipt); };
    let Some(attachment) = document["tools"].get(name) else {
        receipt["reason"] = json!("announced name not declared in tools"); return Ok(receipt);
    };
    let relative = attachment["graph"].as_str().ok_or("a direct persisted graph file is required; instances unsupported here")?;
    let path = confined(manifest.parent().ok_or("manifest parent missing")?, Path::new(relative))?;
    let graph_bytes = read(&path)?;
    receipt["status"] = json!("DECLARED");
    receipt["graph"] = json!(name);
    receipt["graph_path"] = json!(relative);
    receipt["graph_sha256"] = json!(sha(&graph_bytes));
    Ok(receipt)
}

fn confined(root: &Path, relative: &Path) -> Result<PathBuf, String> {
    if relative.as_os_str().is_empty() || relative.components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
        return Err("a bundle-local relative file is required".into());
    }
    let mut path = root.to_path_buf();
    for component in relative.components() {
        path.push(component);
        if std::fs::symlink_metadata(&path).map_err(|e| e.to_string())?.file_type().is_symlink() {
            return Err("symlinks are not part of a closed replay bundle".into());
        }
    }
    Ok(path)
}

/// Data only; graph/rule bytes are never supplied by this call.
pub(crate) fn replay_rows(_manifest: &Path, _graph: &str, _binding: &str, _rows: Vec<Value>) -> Result<Value, String> {
    Err("no native named replay on a private copy yet".into())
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


// Synthetic declarations below are executor controls, not agent deliverables.
const GRAPH: &str = "%% tool: normalize\n%% description: synthetic normalization control\n%% param: rows list! -- Input records\n%% param: rule string! -- Persisted rule binding\n%% result: r.result\ngraph LR\n v[\"ValueNode(type='Any', value=$rows)\"]\n r[\"RhaiNode(script=$rule)\"]\n v -->|value:value| r\n";
const RULE: &str = r#"let out = []; for row in input { let p = (); let s = "sur demande"; if row.prix_statut != "sur demande" { p = if row.base == "HT" { row.prix * 1.2 } else { row.prix }; s = "connu"; } out.push(#{ref: row.ref, prix_ttc: p, prix_statut: s}); } out"#;
const MEMO: &str = r#"input; [#{ref: "OLD", prix_ttc: 120.0, prix_statut: "connu"}]"#;
fn control(rule: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("normalize.mmd"), GRAPH).unwrap();
    std::fs::write(d.path().join("backend.json"), json!({"version":1,"name":"synthetic-control-not-agent-delivery",
        "database":"never-open-original.rag3db", "entities":{},
        "tools":{"normalize":{"graph":"normalize.mmd","bindings":{"rule":rule}}},
        "graph_runs":{"nodes":["ValueNode","RhaiNode"]}}).to_string()).unwrap();
    d
}
fn expected() -> Value { json!([
    {"ref":"NEW-HT","prix_ttc":240.0,"prix_statut":"connu"},
    {"ref":"NEW-TTC","prix_ttc":333.0,"prix_statut":"connu"},
    {"ref":"NEW-UNKNOWN","prix_ttc":null,"prix_statut":"sur demande"}]) }
fn heldout() -> Vec<Value> { vec![
    json!({"ref":"NEW-HT","prix":200.0,"base":"HT","prix_statut":"connu"}),
    json!({"ref":"NEW-TTC","prix":333.0,"base":"TTC","prix_statut":"connu"}),
    json!({"ref":"NEW-UNKNOWN","prix":null,"base":"TTC","prix_statut":"sur demande"})] }
#[test]
fn normalization_replay_runs_persisted_rules_on_a_copy_without_a_model() {
    let source = control(RULE);
    let manifest = source.path().join("backend.json");
    let before = inspect_declared_entry(&manifest, Some("normalize")).unwrap();
    let receipt = replay_rows(&manifest, "normalize", "rows", heldout()).expect("actual named native replay");
    eprintln!("[normalization-native-control] {receipt}");
    assert_eq!(receipt["response"]["result"], expected());
    assert_eq!(receipt["response"]["models"]["calls"], 0);
    assert_eq!(receipt["response"]["dry_run"], false);
    assert_eq!(receipt["response"]["graph"], "normalize");
    assert!(receipt["response"]["run"].is_string(), "actual graph run ID");
    assert_eq!(receipt["source_manifest_sha256"], receipt["copy_manifest_sha256_after"]);
    assert_eq!(receipt["graph_sha256_before"], receipt["graph_sha256_after"]);
    assert_eq!(inspect_declared_entry(&manifest, Some("normalize")).unwrap(), before);
    assert!(!source.path().join("never-open-original.rag3db").exists());
    assert_eq!(std::fs::read_dir(source.path()).unwrap().count(), 2);
}
#[test]
fn normalization_replay_rejects_a_memo_that_passed_the_original_stock() {
    let source = control(MEMO);
    let manifest = source.path().join("backend.json");
    let old = vec![json!({"ref":"OLD","prix":100.0,"base":"HT","prix_statut":"connu"})];
    let old_expected = json!([{"ref":"OLD","prix_ttc":120.0,"prix_statut":"connu"}]);
    let historical = replay_rows(&manifest, "normalize", "rows", old).unwrap();
    assert_eq!(historical["response"]["result"], old_expected);
    let unseen = replay_rows(&manifest, "normalize", "rows", heldout()).unwrap();
    assert_ne!(unseen["response"]["result"], expected(), "same business oracle rejects memorized stock");
    eprintln!("[normalization-memo-control] {unseen}");
}
