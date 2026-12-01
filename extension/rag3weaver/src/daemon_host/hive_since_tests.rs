//! The witness of D5 and D6 on the IDE's side (1 December 2026): « Depuis ta dernière visite » reads the host's journal
//! (`GET /ide/journal`, archi's D5) — its real lines, each linked to its message in the task's thread —, « Marquer
//! comme vu » records the visit (`POST /ide/journal/visite`), and « Générer un rapport » asks the host's report
//! (`POST /ide/rapport`, D6): the page shows what the host writes, never the mock-up's specimen.

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index as wait_for_the_index, petit_depot as small_repository};

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn since_your_last_visit_reads_the_hosts_journal_and_its_report() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("since_your_last_visit_reads_the_hosts_journal_and_its_report") else {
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
    n.evaluer(r#"(async () => {
        const etat = await (await fetch('/ide/etat')).json();
        const b = (etat.backends ?? []).find((x) => x.kind === 'code' && !x.tache);
        const r = await (await fetch('/ide/taches', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ backend: b.id, nom: 'depuis' }) })).json();
        window.__task = r.ok ? b.id : { error: r.error };
        return true;
    })()"#);
    n.attendre("!!window.__task", "the task opened");
    let id = n.evaluer("window.__task").as_str().expect("the task opened").to_string();
    let files = workshop.host.teammate_files(&id, "depuis").expect("the task's files");
    // The request as the host signs it for a page entered in the person's name: the journal keeps a person's requests.
    let request = files.append_with("supervisor", "request", None, "Résume les trois tickets.", &json!({ "by": { "kind": "human", "client": "ide" } })).unwrap();
    files.append("teammate", "report", None, "Les trois tickets sont résumés.").unwrap();
    files.append("host", "ended", None, "fait sans plan").unwrap();
    let line = request["id"].as_str().unwrap_or_default().to_string();

    n.aller(&format!("{base}/ide/depuis?instant=0"), "!!document.querySelector('[data-journal] [data-line]')");
    let seen = n.evaluer(&format!(r#"(() => {{
        const p = document.querySelector('[data-page="depuis"]');
        return {{
            specimen: !!p.closest('[data-component="Specimen"]'),
            request: [...p.querySelectorAll('[data-journal] [data-line]')].some((l) => l.innerText.includes('Résume les trois tickets')),
            link: [...p.querySelectorAll('[data-journal] a[href]')].some((a) => a.getAttribute('href').endsWith('/taches/depuis#msg-{line}')),
        }};
    }})()"#));
    assert_eq!(seen, json!({ "specimen": false, "request": true, "link": true }), "the host's journal, linked to the thread: {seen}");

    // « Générer un rapport »: what the host writes, or its error said plainly — never the mock-up.
    n.cliquer("[data-generate-report]");
    n.attendre("!!document.querySelector('[data-report][data-real], [data-report-error]')", "the host's report or its error");
    assert_eq!(n.evaluer("!!document.querySelector('[data-report]:not([data-real])')"), json!(false), "never the specimen's report");

    // « Marquer comme vu »: the visit recorded, the journal read again from it.
    n.aller(&format!("{base}/ide/depuis"), "!!document.querySelector('[data-mark-seen]')");
    // The request, made before the visit, no longer shows. Not « nothing since »: the lib's witnesses share one ledger
    // per process (`Ledger::of_user` under test), so a neighbour's model call, or the report's own in the visit's
    // second (the ledger's second, counted up to its last millisecond), can show as a spending since the visit.
    n.attendre("[...document.querySelectorAll('[data-journal] [data-line]')].some((l) => l.innerText.includes('Résume les trois tickets'))", "the request before the visit");
    n.cliquer("[data-mark-seen]");
    n.attendre(
        "![...document.querySelectorAll('[data-journal] [data-line]')].some((l) => l.innerText.includes('Résume les trois tickets')) && !!document.querySelector('[data-journal-empty], [data-journal] [data-line]')",
        "the request before the visit no longer shows",
    );
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
