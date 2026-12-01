//! The witness of the thread's shortcut on a card (30 November 2026, Lucie: « pourquoi je ne vois plus "Ouvrir le fil"
//! sur les tickets ? »): a card to which a thread is tied shows its shortcut, always, in both densities, and it leads to
//! the thread; a card with no thread shows none.

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index as wait_for_the_index, petit_depot as small_repository};

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn a_card_tied_to_a_thread_shows_its_shortcut_and_it_leads_there() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("a_card_tied_to_a_thread_shows_its_shortcut_and_it_leads_there") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let workshop = atelier(dir.path());
    let repository = small_repository(&dir.path().join("B"));
    std::fs::create_dir_all(repository.join("docs/tickets")).unwrap();
    std::fs::write(repository.join("docs/tickets/2026-11-30-sans-fil.md"), "# Un ticket sans fil\n\n- **État** : ouvert\n- **Gravité** : basse\n- **Atteignable en service** : oui\n- **Touche rag3weaver** : oui\n- **Famille** : produit\n").unwrap();
    workshop.appeler("attach_worktree", json!({ "path": repository })).unwrap();
    wait_for_the_index(&workshop, &repository);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".to_string())));

    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    n.attendre("!!document.querySelector('[data-ask]') && !!document.querySelector('#board [data-card-kind=\"ticket\"]')", "the home, its board, the ticket");
    n.evaluer("(() => { const i = document.querySelector('[data-ask]'); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, 'Relis le module'); i.dispatchEvent(new Event('input', { bubbles: true })); return true; })()");
    n.cliquer("[data-launch]");
    n.attendre("!!document.querySelector('#board [data-card-kind=\"task\"] [data-thread-link]')", "the task's card and its thread's shortcut");
    for density in ["compact", "normal"] {
        n.cliquer(&format!("#board [data-density-choice=\"{density}\"]"));
        n.attendre(&format!("document.querySelector('#board').dataset.density === '{density}'"), "the density");
        // The real cards; then the specimens a column shows when it has no real card — each with its shortcut if and
        // only if it has a thread (#42 has none), at least one shortcut among them.
        let shown = n.evaluer("[!!document.querySelector('#board [data-card-kind=\"task\"] [data-thread-link]'), !!document.querySelector('#board [data-card-kind=\"ticket\"] [data-thread-link]')]");
        assert_eq!(shown, json!([true, false]), "{density}: the task's card shows its shortcut, the ticket without a thread none");
        let specimens = n.evaluer("[...document.querySelectorAll('#board [data-card-specimen]')].map((c) => [c.dataset.cardSpecimen, !!c.querySelector('[data-thread-link]')])");
        let specimens = specimens.as_array().cloned().unwrap_or_default();
        assert!(specimens.iter().all(|s| (s[0] != json!("42")) == (s[1] == json!(true))), "{density}: a specimen with a thread shows its shortcut, #42 none: {specimens:?}");
        assert!(specimens.iter().any(|s| s[1] == json!(true)), "{density}: at least one specimen's shortcut: {specimens:?}");
    }
    let href = n.evaluer("document.querySelector('#board [data-card-kind=\"task\"] [data-thread-link]').getAttribute('href')");
    assert!(href.as_str().unwrap_or_default().contains("/taches/"), "the task's shortcut leads to its thread: {href}");
    n.cliquer("#board [data-card-kind=\"task\"] [data-thread-link]");
    n.attendre("location.pathname.includes('/taches/')", "the task's thread");
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
