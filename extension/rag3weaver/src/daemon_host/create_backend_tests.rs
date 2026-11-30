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
