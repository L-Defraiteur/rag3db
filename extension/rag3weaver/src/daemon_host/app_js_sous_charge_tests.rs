//! **Reproducing « app.js never requested » under load** (30 November 2026, ticket
//! `docs/tickets/2026-11-30-app-js-jamais-demande-au-premier-rendu.md`, Lucie: the absolute priority). Not a witness of
//! the suite (`#[ignore]`): played on purpose, while a full lib runs beside it. A host of witnesses (two workers, as
//! every browser witness has), its request trace on (`RAG3WEAVER_TRACE_REQUETES`), and a browser loading the pages that
//! went blank — the chat, the task list, the tree, the welcome — one after another, up to `RAG3WEAVER_CHARGEMENTS`
//! times (400 by default). The first page whose view stays empty ends the run with the driver's diagnosis (each request
//! of the page and where it stopped) and, on stderr, the host's trace (each worker waiting, each request received,
//! each IDE request served).

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index as wait_for_the_index, petit_depot as small_repository};

#[test]
#[ignore = "reproduction sous charge, jouée exprès : RAG3WEAVER_TRACE_REQUETES=1, --features navigateur, -- --ignored app_js_sous_charge"]
fn app_js_sous_charge() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("app_js_sous_charge") else {
        return;
    };
    let fois: usize = std::env::var("RAG3WEAVER_CHARGEMENTS").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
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
    let id = n.evaluer("(async () => (await (await fetch('/ide/etat')).json()).backends.find((b) => b.kind === 'code' && !b.tache).id)()");
    let id = id.as_str().expect("the repository's backend").to_string();
    let pages = [format!("/ide/code/{id}/chat"), format!("/ide/code/{id}/taches/"), format!("/ide/code/{id}/arbre/"), "/ide/?ouvrir".to_string()];
    let vue = "document.readyState !== 'loading' && (document.getElementById('vue')?.innerText ?? '').trim().length > 0";
    for k in 0..fois {
        let page = &pages[k % pages.len()];
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        eprintln!("[charge] {k} {page} {ms}");
        n.aller(&format!("{base}{page}"), vue);
    }
    eprintln!("[charge] {fois} chargements sans calage");
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
