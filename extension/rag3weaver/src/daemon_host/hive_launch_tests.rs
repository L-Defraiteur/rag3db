//! The witness of the lot D1 (30 November 2026, the demo's path): « Dis ce que tu veux » and « Lancer » open a real
//! task on the chosen repository — a request to its teammate — and its card appears on the board.

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index as wait_for_the_index, petit_depot as small_repository};

/// **« Lancer » opens a task and its card appears**: a request typed in the home's field and launched opens a task on
/// the repository, whose card — titled by the request — appears in a column of the board, without reloading the page.
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn launching_a_request_opens_a_task_whose_card_appears_on_the_board() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("launching_a_request_opens_a_task_whose_card_appears_on_the_board") else {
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
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    n.attendre("!!document.querySelector('[data-ask]') && !!document.querySelector('#board [data-column]')", "the home and its board");
    assert_eq!(n.evaluer("document.querySelectorAll('#board [data-card-kind=\"task\"]').length"), json!(0), "no task yet");
    n.evaluer("(() => { const i = document.querySelector('[data-ask]'); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, 'Ajoute un filtre par carburant'); i.dispatchEvent(new Event('input', { bubbles: true })); return true; })()");
    n.cliquer("[data-launch]");
    n.attendre("[...document.querySelectorAll('#board [data-card-kind=\"task\"] [data-card-title]')].some(t => t.textContent.includes('Ajoute un filtre par carburant'))", "the task's card on the board");
    assert_eq!(n.evaluer("location.pathname"), json!("/ide/"), "the page stays on the home");
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
