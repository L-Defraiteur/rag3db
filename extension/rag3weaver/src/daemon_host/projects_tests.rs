//! The witnesses of the projects (lot 10d3a, 1 December 2026), by a real host.

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::atelier;

/// **Projects are declared, and resolved with the open repositories** (Lucie's model: a project is a board where
/// repositories and backends plug in, one repository in several projects if need be). Without a declaration, each
/// open repository is an implicit project, as before; a project created is declared in `<config>/projects.json`, its
/// id derived from its name, a name taken refused; a repository plugged in is listed under it, and under each project
/// that names it, its backend's id when it is open, and leaves the implicit ones.
#[test]
fn projects_are_declared_and_resolved_with_the_open_repositories() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let roots: Vec<String> = a.host.state()["backends"].as_array().unwrap().iter().filter_map(|b| b["root"].as_str().map(str::to_string)).collect();
    let first = a.host.projects().unwrap_or_else(|e| panic!("the projects: {e}"));
    let implicit: Vec<&serde_json::Value> = first["projects"].as_array().unwrap().iter().filter(|p| p["implicit"] == json!(true)).collect();
    assert_eq!(implicit.len(), roots.iter().collect::<std::collections::BTreeSet<_>>().len(), "one implicit project per open repository: {first}");
    assert!(implicit.iter().all(|p| p["repos"][0]["backend"].is_string()), "with its backend's id: {first}");

    let made = a.host.create_project(None, "Catalogue VO").unwrap_or_else(|e| panic!("a project is created: {e}"));
    assert_eq!(made["id"], json!("catalogue-vo"));
    let e = a.host.create_project(None, "Catalogue VO").expect_err("a name taken");
    assert!(e.contains("Catalogue VO"), "{e}");
    let repo = d.path().join("vo");
    std::fs::create_dir_all(&repo).unwrap();
    a.host.attach_repo("catalogue-vo", &repo).unwrap_or_else(|e| panic!("a repository is plugged in: {e}"));
    a.host.create_project(Some("autre"), "Autre").unwrap();
    a.host.attach_repo("Autre", &repo).unwrap_or_else(|e| panic!("by its name too: {e}"));

    let all = a.host.projects().unwrap();
    let projects = all["projects"].as_array().unwrap();
    assert_eq!((projects[0]["id"].clone(), projects[0]["implicit"].clone(), projects[1]["id"].clone()), (json!("catalogue-vo"), json!(false), json!("autre")), "declared first, in their order: {all}");
    for p in &projects[..2] {
        assert_eq!(p["repos"], json!([{"path": repo.display().to_string(), "backend": null}]), "the same repository under each: {all}");
    }
    let declared: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(d.path().join("config/projects.json")).unwrap()).unwrap();
    assert_eq!(declared["projects"][0], json!({"id": "catalogue-vo", "name": "Catalogue VO", "repos": [repo.display().to_string()], "backends": []}), "the declaration: {declared}");
}
