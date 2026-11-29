//! The witness of the lot `board-page` (29 November 2026, lot A3 of the hive's home): the home is the board of the
//! mock-up — the repositories on the left, the declared columns in the middle with their cards, what waits for a yes
//! and the teams on the right, the pieces still to come saying « bientôt ».

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index as wait_for_the_index, petit_depot as small_repository};

/// **The home is the board**: the four columns of the shipped table in order, a held repository's open ticket as a
/// card in « À faire » (its path shown in the normal density), « Prêt à merger » saying what it waits for; the
/// repositories and « open a folder » on the left, « À intervenir » on the right, not at the head.
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn the_home_is_the_board_of_the_hive() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(browser_binary) = navigateur_ou_saut("the_home_is_the_board_of_the_hive") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let workshop = atelier(dir.path());
    let repository = small_repository(&dir.path().join("B"));
    std::fs::create_dir_all(repository.join("docs/tickets")).unwrap();
    std::fs::write(
        repository.join("docs/tickets/2026-11-29-le-ticket-ouvert.md"),
        "# Le ticket ouvert\n\n- **État** : ouvert\n- **Gravité** : gêne\n- **Atteignable en service** : oui\n- **Touche rag3weaver** : oui\n- **Famille** : produit\n",
    )
    .unwrap();
    workshop.appeler("attach_worktree", json!({ "path": repository })).unwrap();
    wait_for_the_index(&workshop, &repository);

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".to_string())));

    let mut browser = Navigateur::lancer(&browser_binary);
    browser.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    browser.attendre("!!document.querySelector('#board [data-column=\"todo\"] [data-card-kind=\"ticket\"]')", "the ticket's card in « À faire »");
    let columns = browser.evaluer("[...document.querySelectorAll('#board [data-column]')].map(c => c.dataset.column + ':' + c.querySelector('span:nth-child(2)').textContent).join(',')");
    assert_eq!(columns, json!("todo:À faire,doing:En cours,review:À relire,merge:Prêt à merger"), "the shipped table's columns, in order");
    let card = browser.evaluer("document.querySelector('#board [data-card-kind=\"ticket\"] [data-card-title]').textContent");
    assert_eq!(card, json!("Le ticket ouvert"));
    let soon = browser.evaluer("document.querySelector('#board [data-column=\"merge\"] [data-soon]')?.textContent ?? ''");
    assert!(soon.as_str().unwrap_or_default().contains("bientôt"), "« Prêt à merger » says what it waits for: {soon}");

    assert_eq!(browser.evaluer("document.querySelector('#board [data-card-meta]') === null"), json!(true), "compact cards by default");
    browser.cliquer("#board [data-density-choice=\"normal\"]");
    browser.attendre("!!document.querySelector('#board [data-card-meta]')", "the normal density");
    let meta = browser.evaluer("document.querySelector('#board [data-card-kind=\"ticket\"] [data-card-meta]').textContent");
    assert!(meta.as_str().unwrap_or_default().contains("docs/tickets/2026-11-29-le-ticket-ouvert.md"), "the ticket's path in the normal density: {meta}");

    let placed = browser.evaluer(
        "[!!document.querySelector('[data-home-repos] #dossiers-ouverts .depot[data-backend]'), !!document.querySelector('[data-home-repos] #ouvrir'), !!document.querySelector('[data-home-side] #needs-attention'), !!document.querySelector('[data-home-header] #ouvrir'), document.querySelector('#vue h1')?.textContent]",
    );
    assert_eq!(placed, json!([true, true, true, false, "Dépôts"]), "the repositories and « open a folder » on the left, « À intervenir » on the right, nothing of them at the head");
    let soon = browser.evaluer("[...document.querySelectorAll('[data-soon]')].map(e => e.dataset.soon).sort().join(',')");
    assert!(["ask", "cost-today", "night-recap"].iter().all(|s| soon.as_str().unwrap_or_default().contains(s)), "the pieces to come, in place: {soon}");
    drop(browser);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
