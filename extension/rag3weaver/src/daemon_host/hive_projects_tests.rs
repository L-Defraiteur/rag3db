//! The witness of the declared projects on the home (1 December 2026, Lucie: « un projet est un board où se branchent
//! dépôts et backends »; tty's `GET /ide/projects`, `POST /ide/projects`, `POST /ide/projects/repo`): « Nouveau projet »
//! creates it, « Brancher » plugs a repository the host knows into it, the left zone lists it with its repository, and
//! choosing it scopes the board.

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index as wait_for_the_index, petit_depot as small_repository};

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn a_new_project_is_created_and_a_repository_plugged_into_it() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("a_new_project_is_created_and_a_repository_plugged_into_it") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let workshop = atelier(dir.path());
    let repository = small_repository(&dir.path().join("B"));
    workshop.appeler("attach_worktree", json!({ "path": repository })).unwrap();
    wait_for_the_index(&workshop, &repository);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".to_string())));

    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "!!document.querySelector('[data-new-project]')");
    n.cliquer("[data-new-project]");
    n.attendre("!!document.querySelector('[data-new-project-dialog] input')", "the new project's dialog");
    n.evaluer("(() => { const i = document.querySelector('[data-new-project-dialog] input'); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, 'Démo'); i.dispatchEvent(new Event('input', { bubbles: true })); return true; })()");
    n.cliquer("[data-new-project-dialog] [data-create-project]");
    n.attendre("!!document.querySelector('[data-zone=\"left\"] [data-project=\"Démo\"]') && !document.querySelector('[data-new-project-dialog]')", "the project on the left");
    n.cliquer("[data-zone=\"left\"] [data-project=\"Démo\"] [data-add-repo]");
    n.attendre("!!document.querySelector('[data-add-repo-dialog] [data-plug]')", "the repositories the host knows");
    n.cliquer("[data-add-repo-dialog] [data-plug]");
    n.attendre("!!document.querySelector('[data-zone=\"left\"] [data-project=\"Démo\"] [data-repo=\"rag3db-essai\"]')", "the repository under the project");
    let declared = n.evaluer("(async () => (await (await fetch('/ide/projects')).json()).result.projects.find((p) => p.name === 'Démo'))()");
    assert_eq!(declared["implicit"], json!(false), "a declared project: {declared}");
    assert!(declared["repos"][0]["path"].as_str().unwrap_or_default().ends_with("/B/rag3db-essai"), "its repository declared: {declared}");
    n.cliquer("[data-zone=\"left\"] [data-project=\"Démo\"] > button");
    n.attendre("(document.querySelector('[data-board-scope]')?.innerText ?? '').includes('Démo')", "the board scoped on the project");
    // A request launched while the project is chosen: its task's card shows under the project's scope (the task's card
    // carries its repository's backend as `parent`, not the repository's path).
    n.evaluer("(() => { const i = document.querySelector('[data-ask]'); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, 'Relis le petit dépôt'); i.dispatchEvent(new Event('input', { bubbles: true })); return true; })()");
    n.cliquer("[data-launch]");
    n.attendre("[...document.querySelectorAll('#board [data-card-kind=\"task\"] [data-card-title]')].some((t) => t.textContent.includes('Relis le petit dépôt'))", "the task's card under the project's scope");
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
