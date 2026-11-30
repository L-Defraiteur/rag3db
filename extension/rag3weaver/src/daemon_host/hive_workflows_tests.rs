//! The witness of the lot W (30 November 2026, Lucie: « quand verrai-je nos vrais workflows ? »): the Workflows page
//! shows the real graphs the host holds — each tool of each repository or backend — and opens one in the editor.

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index as wait_for_the_index, petit_depot as small_repository};

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn the_workflows_page_shows_the_real_graphs_and_opens_one_in_the_editor() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("the_workflows_page_shows_the_real_graphs_and_opens_one_in_the_editor") else {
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
    n.aller(&format!("{base}/ide/workflows"), "!!document.querySelector('[data-workflow-real=\"search_code\"]')");
    let card = n.evaluer("document.querySelector('[data-workflow-real=\"search_code\"]').innerText");
    assert!(card.as_str().unwrap_or_default().contains("search_code"), "the real tool's card: {card}");
    let href = n.evaluer("document.querySelector('[data-workflow-real=\"search_code\"] a[data-open-graph]').getAttribute('href')").as_str().unwrap_or_default().to_string();
    assert!(href.ends_with("/workflow/tool/search_code"), "« Ouvrir le graphe » leads to the editor on that graph: {href}");
    assert_eq!(n.evaluer("!!document.querySelector('[data-workflow-real] [data-component=\"Specimen\"], [data-component=\"Specimen\"] [data-workflow-real]')"), json!(false), "a real card is not a specimen");
    // A long description is cut at three lines, and the card's « more » shows it whole, by a click (touch and
    // keyboard, not hover only) — so a row of cards no longer stretches around one long description (30 Nov 2026).
    let cut = "(() => { const d = document.querySelector('[data-workflow-real=\"search_code\"] [data-description]'); return !!d && d.scrollHeight > d.clientHeight + 1; })()";
    assert_eq!(n.evaluer(cut), json!(true), "search_code's long description is cut at three lines");
    n.cliquer("[data-workflow-real=\"search_code\"] button[data-expand]");
    n.attendre("(() => { const d = document.querySelector('[data-workflow-real=\"search_code\"] [data-description]'); return !!d && d.scrollHeight <= d.clientHeight + 1; })()", "the unfolded card shows the whole description");
    assert_eq!(n.evaluer("document.querySelector('[data-workflow-real=\"search_code\"] button[data-expand]').getAttribute('aria-expanded')"), json!("true"));
    n.cliquer("[data-workflow-real=\"search_code\"] a[data-open-graph]");
    n.attendre("location.pathname.endsWith('/workflow/tool/search_code') && !!document.querySelector('#workflow [data-node]')", "the real graph in the editor");
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
