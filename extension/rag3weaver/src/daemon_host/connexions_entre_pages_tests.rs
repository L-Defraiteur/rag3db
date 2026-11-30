//! **Changing pages does not pile up connections to the host** (1 December 2026, Lucie: « en attente de l'hôte » between
//! two pages; ticket `docs/tickets/2026-11-30-app-js-jamais-demande-au-premier-rendu.md`): Chromium opens at most six
//! HTTP/1.1 connections to a host; if a page left behind kept its stream or its requests open, the next page would wait
//! for a free connection, with no error. Ten moves from page to page; at each arrival, the connections established to
//! the host's port (`/proc/net/tcp`, the host's side) are counted: they do not grow from page to page.

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index as wait_for_the_index, petit_depot as small_repository};

/// The connections established to `port` on 127.0.0.1, from the host's side.
fn established_to(port: u16) -> usize {
    let tcp = std::fs::read_to_string("/proc/net/tcp").unwrap_or_default();
    tcp.lines()
        .skip(1)
        .filter(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            f.len() > 3 && f[3] == "01" && f[1].rsplit(':').next().and_then(|p| u16::from_str_radix(p, 16).ok()) == Some(port)
        })
        .count()
}

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn changing_pages_does_not_pile_up_connections_to_the_host() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("changing_pages_does_not_pile_up_connections_to_the_host") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let workshop = atelier(dir.path());
    let repository = small_repository(&dir.path().join("B"));
    workshop.appeler("attach_worktree", json!({ "path": repository })).unwrap();
    wait_for_the_index(&workshop, &repository);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let base = format!("http://127.0.0.1:{port}");
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".to_string())));

    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    let id = n.evaluer("(async () => (await (await fetch('/ide/etat')).json()).backends.find((b) => b.kind === 'code' && !b.tache).id)()");
    let id = id.as_str().expect("the repository's backend").to_string();
    let pages = [format!("/ide/code/{id}/chat"), format!("/ide/code/{id}/taches/"), format!("/ide/code/{id}/arbre/"), "/ide/".to_string()];
    let vue = "document.readyState === 'complete' && (document.getElementById('vue')?.innerText ?? '').trim().length > 0";
    let mut counts = Vec::new();
    for k in 0..10 {
        n.aller(&format!("{base}{}", pages[k % pages.len()]), vue);
        std::thread::sleep(std::time::Duration::from_millis(500));
        counts.push(established_to(port));
    }
    eprintln!("[connexions] établies vers l'hôte à chaque arrivée : {counts:?}");
    assert!(counts.iter().all(|&c| c <= 6), "never the browser's six connections to the host: {counts:?}");
    assert!(counts[9] <= counts[1] + 1, "the connections do not pile up from page to page: {counts:?}");
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
