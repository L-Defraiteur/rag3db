//! The witness of the lot D2b (30 November 2026, the demo's path): the board is live — a task opened elsewhere than by
//! this page (another tab, the terminal, an agent) shows its card on the board without the page being reloaded or
//! clicked, through the host's stream.

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index as wait_for_the_index, petit_depot as small_repository};

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn a_task_opened_elsewhere_shows_its_card_on_the_board_without_reloading() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("a_task_opened_elsewhere_shows_its_card_on_the_board_without_reloading") else {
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
    n.attendre("!!document.querySelector('#board [data-column]') && window.__ide?.flux?.readyState === 1", "the board and the stream");
    assert_eq!(n.evaluer("document.querySelectorAll('#board [data-card-kind=\"task\"]').length"), json!(0), "no task yet");
    // The page is marked: a reload would lose the mark.
    n.evaluer("window.__notReloaded = true");
    // The request goes by a request of its own, not by the page's « Lancer »: the board learns it from the stream.
    n.evaluer(r#"(async () => {
        const etat = await (await fetch('/ide/etat')).json();
        const b = (etat.backends ?? []).find((x) => x.kind === 'code');
        const r = await (await fetch('/ide/teammate/mailbox', { method: 'POST', headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ backend: b.id, task: 'ailleurs', kind: 'request', text: 'Une demande venue d ailleurs' }) })).json();
        window.__elsewhere = r.ok;
        return true;
    })()"#);
    n.attendre("window.__elsewhere === true", "the request sent elsewhere");
    n.attendre("[...document.querySelectorAll('#board [data-card-kind=\"task\"] [data-card-title]')].some(t => t.textContent.includes('Une demande venue d ailleurs'))", "the task's card, by the stream");
    assert_eq!(n.evaluer("window.__notReloaded === true"), json!(true), "the page was not reloaded");
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
