//! **A teammate plays its graphs on a backend it created, by name** (the data demo's lot A, 2 December 2026): once its
//! task has created a backend, `run_graph` (and the document views, `read_result`, `declare`) take a `backend` naming it;
//! the call is played there. A name the task did not create is refused, citing those it did. The witnesses by a real host.

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::atelier;
use crate::daemon_host::teammate::TeammateFiles;
use crate::llm::ToolCall;

pub(super) const VALUE: &str = "%% tool: answer\n%% description: gives a value\n%% result: v.value\ngraph LR\n    v[\"ValueNode(value=4242)\"]\n";

fn copy_dir(src: &std::path::Path, dst: &std::path::Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let target = dst.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() { copy_dir(&entry.path(), &target) } else { std::fs::copy(entry.path(), &target).map(|_| ()).unwrap() }
    }
}

/// A backend of the task, as `create_backend` leaves it: its folder, a manifest that allows `ValueNode` to its graphs,
/// and the host's line in the task's mailbox.
pub(super) fn a_created_backend(d: &std::path::Path, files: &TeammateFiles, name: &str) -> std::path::PathBuf {
    // Beside the shipped tools its manifest names (`../../tools/…`), as `create_backend` lays it.
    let templates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    let dir = d.join("created/backends").join(name);
    copy_dir(&templates.join("backends/notebook"), &dir);
    copy_dir(&templates.join("tools"), &d.join("created/tools"));
    let path = dir.join("backend.json");
    let mut m: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    m["name"] = json!(name);
    m["graph_runs"] = json!({"nodes": ["ValueNode"]});
    std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    files.append_with("host", "report", None, &format!("backend créé : {name}"), &json!({"created_backend": name, "manifest": path.display().to_string(), "template": "notebook"})).unwrap();
    path
}

#[test]
fn a_teammate_plays_its_graph_on_a_backend_it_created_by_name() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let files = TeammateFiles::new(d.path().join("task"), "parent/task");
    a_created_backend(d.path(), &files, "magasin");

    let mut defs = Vec::new();
    a.host.defs_with_created_backends(&files, &mut defs);
    let run_graph = defs.iter().find(|t| t.name == "run_graph").unwrap_or_else(|| panic!("run_graph is offered once the task created a backend: {:?}", defs.iter().map(|t| &t.name).collect::<Vec<_>>()));
    assert!(run_graph.parameters["properties"]["backend"].is_object() && run_graph.parameters["required"].as_array().is_some_and(|r| r.contains(&json!("backend"))), "it takes the backend's name: {}", run_graph.parameters);

    let call = |args: serde_json::Value| ToolCall::new("c1", "run_graph", args.to_string());
    let played = a.host.call_on_created_backend(&files, &call(json!({"backend": "magasin", "mermaid": VALUE, "arguments": {}, "dry_run": false}))).expect("played on the created backend");
    assert!(played.content.contains("4242"), "the graph's result: {}", played.content);
    let refused = a.host.call_on_created_backend(&files, &call(json!({"backend": "voisin", "mermaid": VALUE}))).expect("a name is answered");
    assert!(refused.content.contains("voisin") && refused.content.contains("magasin"), "refused, citing those it created: {}", refused.content);
    assert!(a.host.call_on_created_backend(&files, &call(json!({"mermaid": VALUE}))).is_none(), "without a name, the task's own backend");
}
