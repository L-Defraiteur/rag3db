//! **A backend created by the host from a shipped template** (the catalogue's lot 10d2a, 30 November 2026): the route
//! `POST /backends/create {template, name}` poses the backend under the host's code roots and opens it at once; the
//! same name again is refused, never overwritten. The witnesses in their own file, by a real host.

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::atelier;

#[test]
fn a_backend_is_created_by_the_host_and_served_at_once() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let body = json!({"template": "notebook", "name": "catalogue-vo"}).to_string();
    let (status, r) = a.host.handle("POST", "/backends/create", None, body.as_bytes());
    assert_eq!(status, 200, "the route creates: {r}");
    let manifest = r["result"]["manifest"].as_str().unwrap_or_else(|| panic!("the manifest's path: {r}")).to_string();
    assert!(std::path::Path::new(&manifest).is_file() && manifest.contains("backends/catalogue-vo"), "{r}");
    assert!(r["result"]["backend"].as_str().is_some_and(|b| !b.is_empty()), "the id the host serves it under: {r}");
    let opened = json!({"client": "ide", "claude": {"session_id": "S1", "name": "le témoin"}}).to_string();
    let (_, session) = a.host.handle("POST", "/session", None, opened.as_bytes());
    let session = session["session"].as_str().unwrap_or_else(|| panic!("a session: {session}")).to_string();
    let (status, described) = a.host.handle("POST", "/describe", Some(&session), json!({"manifest": manifest}).to_string().as_bytes());
    assert!(status == 200 && described.to_string().contains("catalogue-vo"), "served at once: {described}");
    let (status, again) = a.host.handle("POST", "/backends/create", None, body.as_bytes());
    assert!(status >= 400 && again["error"].as_str().is_some_and(|e| e.contains("already exists")), "never over another: {again}");
}

/// **A task creates at most its bound of backends, and says each** (lot 10d2b, 30 November 2026): a teammate is
/// offered `create_backend`, and so is an MCP caller, as a host tool; a task creates three, the bound of the table
/// `teammate/created_backends.json`, and the fourth is refused saying the bound; each one created is a line of the
/// task's mailbox, from the host, with its name and its path.
#[test]
fn a_task_creates_at_most_its_bound_of_backends_and_says_each() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let files = crate::daemon_host::teammate::TeammateFiles::new(d.path().join("task"), "parent/task");
    for i in 0..3 {
        let r = a.host.create_backend_for_task(&files, "notebook", &format!("made-{i}")).unwrap_or_else(|e| panic!("backend {i}: {e}"));
        assert!(r["manifest"].as_str().is_some_and(|m| m.contains(&format!("backends/made-{i}"))), "{r}");
    }
    let e = a.host.create_backend_for_task(&files, "notebook", "made-3").expect_err("beyond the bound");
    assert!(e.contains("3") && e.contains("per task"), "the bound is said: {e}");
    let said: Vec<serde_json::Value> = files.mailbox().into_iter().filter(|l| l["from"] == "host" && l["created_backend"].is_string()).collect();
    assert_eq!(said.len(), 3, "one line per backend created: {said:?}");
    assert!(said[0]["text"].as_str().is_some_and(|t| t.contains("made-0") && t.contains("backends/made-0")), "its name and path: {}", said[0]);
    assert_eq!(crate::daemon_host::teammate_tools::create_backend_tool_def().name, "create_backend", "offered to a teammate");
    let mcp: Vec<serde_json::Value> = crate::daemon_client::outils_des_vues().iter().map(|t| t["name"].clone()).collect();
    assert!(mcp.contains(&json!("create_backend")), "served to MCP as a host tool: {mcp:?}");
}

/// **The shipped template `donnees`: a backend a teammate builds itself** (the data demo's lot A, 2 December 2026):
/// created by `create_backend {template: "donnees"}`, it serves `run_graph` and `validate_graph`, lets a graph declare
/// its entities and relations (`DeclareEntityNode`, `DeclareRelationNode`), write its tables and read its documents,
/// and applies its declarations itself (`declarations: auto`) — nothing to approve while the teammate works alone.
#[test]
fn a_backend_created_from_donnees_runs_and_declares_its_own_graphs() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let body = json!({"template": "donnees", "name": "concession"}).to_string();
    let (status, r) = a.host.handle("POST", "/backends/create", None, body.as_bytes());
    assert_eq!(status, 200, "the template exists: {r}");
    let manifest = r["result"]["manifest"].as_str().unwrap_or_else(|| panic!("the manifest's path: {r}")).to_string();
    let m: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&manifest).unwrap()).unwrap();
    assert_eq!(m["declarations"], json!("auto"), "it applies its own declarations: {m}");
    let nodes: Vec<&str> = m["graph_runs"]["nodes"].as_array().map(|a| a.iter().filter_map(|n| n.as_str()).collect()).unwrap_or_default();
    for n in ["DeclareEntityNode", "DeclareRelationNode", "WriteTableNode", "ReadDocumentNode", "IngestEntitiesNode", "SelectRecordsNode", "FetchRelatedNode", "AgentTurnNode"] {
        assert!(nodes.contains(&n), "{n} is allowed to its graphs: {nodes:?}");
    }
    let opened = json!({"client": "ide", "claude": {"session_id": "S1", "name": "le témoin"}}).to_string();
    let (_, session) = a.host.handle("POST", "/session", None, opened.as_bytes());
    let session = session["session"].as_str().unwrap_or_else(|| panic!("a session: {session}")).to_string();
    let (_, described) = a.host.handle("POST", "/describe", Some(&session), json!({"manifest": manifest}).to_string().as_bytes());
    let tools = described.to_string();
    assert!(tools.contains("\"run_graph\"") && tools.contains("\"validate_graph\""), "it serves its free graphs: {described}");
    let graph = "%% tool: declare_car\n%% description: declares an entity\n%% result: e.report\ngraph LR\n    e[\"DeclareEntityNode(name='Voiture', schema={\\\"type\\\": \\\"object\\\", \\\"properties\\\": {\\\"marque\\\": {\\\"type\\\": \\\"string\\\"}}})\"]\n";
    let (_, checked) = a.host.handle("POST", "/call", Some(&session), json!({"manifest": manifest, "name": "validate_graph", "arguments": {"mermaid": graph}}).to_string().as_bytes());
    assert!(checked["ok"] == json!(true) && !checked.to_string().contains("not allowed"), "a graph that declares an entity is valid there: {checked}");
}

/// **The client's export goes with the backend a task creates** (the data demo, 2 December 2026): `create_backend` takes
/// `files`, paths in the task's tree; each is copied under the created backend's `files/` (the table
/// `teammate/created_backends.json` bounds their size and number). A path outside the tree, a link, a missing file, or two
/// files of one name are refused before anything is created, saying which.
#[test]
fn a_task_creates_a_backend_with_the_files_it_names_from_its_tree() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let files = crate::daemon_host::teammate::TeammateFiles::new(d.path().join("task"), "parent/task");
    let tree = d.path().join("arbre");
    std::fs::create_dir_all(tree.join("donnees")).unwrap();
    std::fs::write(tree.join("donnees/export.csv"), "client;montant\nA;12\n").unwrap();
    std::os::unix::fs::symlink(d.path().join("ailleurs.txt"), tree.join("donnees/lien.csv")).unwrap();
    for (pieces, why) in [
        (vec!["../ailleurs.txt"], "outside"),
        (vec!["donnees/absent.csv"], "absent.csv"),
        (vec!["donnees/lien.csv"], "lien.csv"),
        (vec!["donnees/export.csv", "donnees/export.csv"], "export.csv"),
    ] {
        let pieces: Vec<String> = pieces.into_iter().map(str::to_string).collect();
        let e = a.host.create_backend_for_task_with(&files, "notebook", "refuse", Some(&tree), &pieces).expect_err(why);
        assert!(e.contains(why), "the refusal names it ({why}): {e}");
    }
    // Nothing was created on a refusal: the same name is still free.
    a.host.create_backend_for_task_with(&files, "notebook", "refuse", Some(&tree), &[]).unwrap_or_else(|e| panic!("the name stayed free: {e}"));
    let r = a.host.create_backend_for_task_with(&files, "notebook", "donnees-client", Some(&tree), &["donnees/export.csv".to_string()]).unwrap();
    let manifest = std::path::PathBuf::from(r["manifest"].as_str().unwrap());
    let copied = manifest.parent().unwrap().join("files/export.csv");
    assert_eq!(std::fs::read_to_string(&copied).unwrap_or_default(), "client;montant\nA;12\n", "the export under the backend's files/");
    assert_eq!(r["files"], json!(["files/export.csv"]), "the result lists the files copied: {r}");
    let def = crate::daemon_host::teammate_tools::create_backend_tool_def();
    assert!(def.parameters["properties"]["files"].is_object(), "offered to a teammate with its files: {:?}", def.parameters);
}

/// **A request's attached file goes into the task's folder, and on to the backend it creates** (the data demo,
/// 2 December 2026): the IDE's « Lancer » joins the client's export to the request; the host writes it in the task's
/// folder under `pieces/` (never in the agent's tree, which lands in the person's folder), says it in the request, and
/// `create_backend files: ["pieces/<name>"]` copies it, saying it came from the task.
#[test]
fn a_requests_attached_file_lands_in_the_tasks_folder_and_goes_to_the_backend() {
    use base64::Engine;
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let data = base64::engine::general_purpose::STANDARD.encode("client;montant\nA;12\n");
    let extra = json!({ "by": { "kind": "human", "client": "ide" }, "pieces": [{ "name": "export.csv", "data": data }] });
    a.host.post_to_teammate(&a.h.id, "t", "lucie", "request", None, "Bâtis un backend de ces données.", &extra).unwrap();
    let files = a.host.teammate_files(&a.h.id, "t").unwrap();
    let saved = files.dir.join("pieces/export.csv");
    assert_eq!(std::fs::read_to_string(&saved).unwrap_or_default(), "client;montant\nA;12\n", "the attached file in the task's folder");
    let request = files.mailbox().into_iter().find(|l| l["kind"] == "request").expect("the request");
    assert!(request["text"].as_str().is_some_and(|t| t.contains("[pièce jointe : pieces/export.csv]")), "the request says it: {request}");
    assert_eq!(request["attachments"], json!([{ "name": "export.csv", "path": "pieces/export.csv", "bytes": 20 }]), "its name, path and size in the line: {request}");
    assert!(request.get("pieces").is_none() && !request.to_string().contains(&data), "never its bytes: {request}");
    let r = a.host.create_backend_for_task_with(&files, "notebook", "donnees-jointes", None, &["pieces/export.csv".to_string()]).unwrap();
    let manifest = std::path::PathBuf::from(r["manifest"].as_str().unwrap());
    assert_eq!(std::fs::read_to_string(manifest.parent().unwrap().join("files/export.csv")).unwrap_or_default(), "client;montant\nA;12\n");
    assert_eq!(r["sources"], json!([{ "file": "files/export.csv", "from": "task" }]), "where it came from: {r}");
    // The same path both attached and laid in the tree: refused naming the ambiguity, never a silent choice.
    let tree = d.path().join("arbre-ambigu");
    std::fs::create_dir_all(tree.join("pieces")).unwrap();
    std::fs::write(tree.join("pieces/export.csv"), "autre").unwrap();
    let e = a.host.create_backend_for_task_with(&files, "notebook", "ambigu", Some(&tree), &["pieces/export.csv".to_string()]).expect_err("both an attached file and a tree's file");
    assert!(e.contains("both") && e.contains("pieces/export.csv"), "the ambiguity named: {e}");
}
