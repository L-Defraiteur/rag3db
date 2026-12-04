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
pub(crate) fn replay_rows(manifest: &Path, graph: &str, binding: &str, rows: Vec<Value>) -> Result<Value, String> {
    // Deliberately narrow admission: no models, imports, hooks, file services or
    // original database dependencies. Unsupported delivered bundles are refused.
    let source = manifest.canonicalize().map_err(|e| e.to_string())?;
    if std::fs::symlink_metadata(manifest).map_err(|e| e.to_string())?.file_type().is_symlink() {
        return Err("a regular manifest is required".into());
    }
    let manifest_bytes = read(&source)?;
    let raw: Value = serde_json::from_slice(&manifest_bytes).map_err(|e| e.to_string())?;
    let allowed = ["version", "name", "database", "entities", "tools", "graph_runs", "embeddings"];
    if raw.as_object().ok_or("manifest object required")?.keys().any(|k| !allowed.contains(&k.as_str())) {
        return Err("unsupported bundle: models/services/imports/hooks are not admitted by this pure executor".into());
    }
    // Backend preparation requires embedding identity even for a graph which
    // never embeds. Admit metadata only; open(..., None) keeps it explicitly absent.
    let embedding = raw["embeddings"].as_object().ok_or("inert embedding metadata required by backend preparation")?;
    if embedding.keys().any(|k| !["model", "dimensions"].contains(&k.as_str())) ||
        !embedding.get("model").is_some_and(Value::is_string) ||
        !embedding.get("dimensions").is_some_and(|d| d.as_u64().is_some_and(|v| v > 0)) {
        return Err("only inert embedding identity/dimensions are admitted, never a service".into());
    }
    if raw["entities"].as_object().is_some_and(|e| !e.is_empty()) || raw["tools"].as_object().map(|t| t.len()) != Some(1) {
        return Err("this increment requires one pure tool and no stored entity dependency".into());
    }
    let attachment = raw["tools"].get(graph).ok_or("announced graph not declared")?;
    if attachment.as_object().ok_or("tool attachment required")?.keys().any(|k| !["graph", "bindings", "description"].contains(&k.as_str())) {
        return Err("tool attachment requires capabilities unsupported by this executor".into());
    }
    let graph_relative = Path::new(attachment["graph"].as_str().ok_or("direct graph required")?);
    let graph_path = confined(source.parent().ok_or("manifest parent missing")?, graph_relative)?;
    let graph_bytes = read(&graph_path)?;
    let graph_text = std::str::from_utf8(&graph_bytes).map_err(|e| e.to_string())?;
    let tool = crate::dataflow::graph_tool::GraphTool::from_mermaid(graph_text).map_err(|e| e.to_string())?;
    if !tool.params().iter().any(|p| p.name == binding) || ["transform", "script", "rule", "brands", "aliases", "tax_rate", "vat_rate"].contains(&binding) {
        return Err("only an existing data binding may receive held-out rows".into());
    }
    let pure = |name: &str| ["ValueNode", "RhaiNode"].contains(&name);
    if tool.template().nodes.iter().any(|n| !pure(&n.node_type)) || raw["graph_runs"]["nodes"].as_array().is_none_or(|ns| ns.iter().any(|n| !n.as_str().is_some_and(pure))) {
        return Err("unsupported node: this executor admits only pure ValueNode/RhaiNode".into());
    }
    // Capture exact bytes first, then write only those into a private directory.
    // No DB snapshot is needed or claimed for this pure, stateless graph.
    let copy = tempfile::tempdir().map_err(|e| e.to_string())?;
    let copy_manifest = copy.path().join("backend.json");
    std::fs::write(&copy_manifest, &manifest_bytes).map_err(|e| e.to_string())?;
    let copy_graph = copy.path().join(graph_relative);
    std::fs::create_dir_all(copy_graph.parent().ok_or("graph parent missing")?).map_err(|e| e.to_string())?;
    std::fs::write(&copy_graph, &graph_bytes).map_err(|e| e.to_string())?;
    let input_bytes = serde_json::to_vec(&rows).map_err(|e| e.to_string())?;
    let input_path = copy.path().join("heldout-input.json");
    if copy_graph == input_path || copy_graph == copy_manifest { return Err("control copy path collision".into()); }
    std::fs::write(&input_path, &input_bytes).map_err(|e| e.to_string())?;
    let readback: Value = serde_json::from_slice(&read(&input_path)?).map_err(|e| e.to_string())?;
    let mut bindings = serde_json::Map::new(); bindings.insert(binding.into(), readback);
    let arguments = json!({"graph":graph, "arguments":bindings, "dry_run":false});
    let prepared = crate::backend::PreparedBackend::load(&copy_manifest)?.avec_surcharges(crate::backend::Surcharges {
        database: Some(copy.path().join("private-replay.rag3db")),
        files_root: Some(copy.path().join("files")), dossier_de_tache: Some(copy.path().join("task")),
        sans_reactions:true, ..Default::default()
    });
    let backend = prepared.open(Box::new(crate::Rag3dbConnection::in_memory().map_err(|e| e.to_string())?), None)?;
    let response = backend.call("run_graph", arguments.clone())?;
    if response["models"]["calls"] != json!(0) || response["dry_run"] != json!(false) || !response["run"].is_string() {
        return Err(format!("named native execution did not produce its no-model run receipt: {response}"));
    }
    let source_after = read(&source)?;
    let source_graph_after = read(&graph_path)?;
    let copy_after = read(&copy_manifest)?;
    let graph_after = read(&copy_graph)?;
    if source_after != manifest_bytes || source_graph_after != graph_bytes || copy_after != manifest_bytes || graph_after != graph_bytes {
        return Err("source/copy declaration changed during native replay".into());
    }
    Ok(json!({"origin":"native_executor_control", "status":"EXECUTED",
        "source_backend_id":source, "copy_backend_id":copy_manifest, "copy_isolated":true,
        "source_manifest_sha256":sha(&manifest_bytes), "copy_manifest_sha256_after":sha(&copy_after),
        "graph_path":graph_relative, "graph_sha256_before":sha(&graph_bytes), "graph_sha256_after":sha(&graph_after),
        "manifest_read":{"content":String::from_utf8(manifest_bytes).map_err(|e| e.to_string())?},
        "declaration_read":{"content":graph_text}, "heldout_sha256":sha(&input_bytes),
        "new_model_generations":0, "rule_inputs_supplied_by_judge":[],
        "tool":"run_graph", "arguments":arguments, "response":response,
        "scope":"synthetic pure control only; no agent authorship receipts or delivered-backend qualification"}))
}

