//! The projects resolved from the declared ones and the open backends.

use super::resolve_projects;
use serde_json::json;

/// **A task's backend is never a repository of a project** (1 December 2026): a task with no tree of its own shares
/// its repository's root; listed before its repository, it took the repository's place in the implicit project, and
/// the home, which shows no task as a repository, dropped the project.
#[test]
fn a_tasks_backend_never_stands_for_its_repository() {
    let backends = [
        json!({ "id": "task1", "root": "/w/a/code", "tache": { "parent": "repo1" } }),
        json!({ "id": "repo1", "root": "/w/a/code" }),
        json!({ "id": "repo2", "root": "/w/b/code" }),
    ];
    let declared = [json!({ "id": "demo", "name": "Démo", "repos": ["/w/a/code"], "backends": [] })];
    let r = resolve_projects(&declared, &backends);
    let projects = r["projects"].as_array().unwrap();
    assert_eq!(projects[0]["repos"][0]["backend"], "repo1", "a declared project's repository: {r}");
    assert_eq!(projects.len(), 2, "the declared project and one implicit: {r}");
    assert_eq!(projects[1]["repos"][0]["backend"], "repo2", "{r}");

    let r = resolve_projects(&[], &backends);
    let ids: Vec<&str> = r["projects"].as_array().unwrap().iter().map(|p| p["repos"][0]["backend"].as_str().unwrap_or_default()).collect();
    assert_eq!(ids, ["repo1", "repo2"], "one implicit project per repository, never the task: {r}");
}
