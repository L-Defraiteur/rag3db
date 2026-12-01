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
