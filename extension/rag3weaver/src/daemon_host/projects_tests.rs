//! The witnesses of the projects (lot 10d3a, 1 December 2026), by a real host.

mod ordinary_sessions { include!("projects_tests/ordinary_sessions.rs"); }

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index as wait_for_the_index, petit_depot as small_repository};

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

/// **A task belongs to its project, and a backend it creates plugs into it** (lot 10d3b, 1 December 2026). A task
/// launched in a project notes it, and `/ide/etat` says it with the task (`project`, `project_name`), for the board to
/// file its card; a backend the task creates plugs into that project. A task launched in none belongs to the implicit
/// project of its repository, which a backend it creates declares, with its repository. An unknown project is refused.
#[test]
fn a_task_belongs_to_its_project_and_a_backend_it_creates_plugs_in() {
    let dir = tempfile::tempdir().unwrap();
    let workshop = atelier(dir.path());
    let repository = small_repository(&dir.path().join("Vo"));
    workshop.appeler("attach_worktree", json!({ "path": repository })).unwrap();
    wait_for_the_index(&workshop, &repository);
    let tree = crate::code_tree::name_of_tree(&repository.canonicalize().unwrap()).unwrap();
    let manifest = workshop.host.racines_de_code().unwrap().manifest(&tree);
    let id = workshop.host.hosted(&manifest).unwrap().id.clone();
    workshop.host.create_project(None, "Catalogue VO").unwrap();
    let project_of = |task: &str| {
        let state = workshop.host.state();
        let t = state["backends"].as_array().unwrap().iter().find(|b| b["tache"]["nom"] == json!(task)).map(|b| b["tache"].clone());
        t.unwrap_or_else(|| panic!("the task {task} in the state: {state}"))
    };

    workshop.host.ouvrir_une_tache(&id, "doc").expect("the task opens");
    let e = workshop.host.set_task_project(&id, "doc", "nothing-such").expect_err("an unknown project");
    assert!(e.contains("nothing-such") && e.contains("catalogue-vo"), "{e}");
    workshop.host.set_task_project(&id, "doc", "Catalogue VO").unwrap_or_else(|e| panic!("the task's project: {e}"));
    let t = project_of("doc");
    assert_eq!((t["project"].clone(), t["project_name"].clone()), (json!("catalogue-vo"), json!("Catalogue VO")), "{t}");
    let files = workshop.host.teammate_files(&id, "doc").unwrap();
    let made = workshop.host.create_backend_for_task(&files, "notebook", "vo-fiches").unwrap();
    let projects = workshop.host.projects().unwrap();
    let vo = projects["projects"].as_array().unwrap().iter().find(|p| p["id"] == json!("catalogue-vo")).unwrap().clone();
    assert_eq!(vo["backends"][0]["manifest"], made["manifest"], "the backend created plugs into the task's project: {vo}");

    workshop.host.ouvrir_une_tache(&id, "doc2").expect("a second task opens");
    let t = project_of("doc2");
    let name = repository.file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!((t["project"].clone(), t["project_name"].clone()), (json!(crate::daemon_host::projects::project_id(&name)), json!(name)), "the implicit project of its repository: {t}");
    let files = workshop.host.teammate_files(&id, "doc2").unwrap();
    let made = workshop.host.create_backend_for_task(&files, "notebook", "vo-brouillon").unwrap();
    let declared: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.path().join("config/projects.json")).unwrap()).unwrap();
    let implicit = declared["projects"].as_array().unwrap().iter().find(|p| p["id"] == t["project"]).cloned().unwrap_or_else(|| panic!("the implicit project declared: {declared}"));
    assert_eq!(implicit["backends"], json!([made["manifest"]]), "{implicit}");
    assert!(implicit["repos"].as_array().is_some_and(|r| r.len() == 1), "with its repository: {implicit}");
}

/// **A task's backend is never a repository of a project** (1 December 2026): a task with no tree of its own shares
/// its repository's root; listed before its repository, it took the repository's place in the implicit project, and
/// the home, which shows no task as a repository, dropped the project.
#[test]
fn a_tasks_backend_never_stands_for_its_repository() {
    use super::projects::resolve_projects;
    use serde_json::json;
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

mod human_choice { include!("projects_tests/human_choice.rs"); }

#[path = "projects_tests/project_choice_graph.rs"]
mod project_choice_graph;

#[cfg(unix)]
#[path="projects_tests/recorded_answer.rs"]
mod recorded_answer;

#[cfg(all(feature="code",feature="rag3db-native",target_os="linux"))]
mod tty_project_choice;

#[path="projects_tests/presence.rs"]
mod presence;
