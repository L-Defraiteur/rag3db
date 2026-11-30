//! The witness of the lot D3 (30 November 2026, the demo's path): a task's page shows its thread — its real mailbox, a
//! message per line anchored `#msg-<id>` (where the journal's links lead) — and the editor sends the teammate an
//! instruction, which appears in the thread without reloading.

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index as wait_for_the_index, petit_depot as small_repository};

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn a_tasks_page_shows_its_mailbox_as_a_thread_and_the_editor_sends_an_instruction() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("a_tasks_page_shows_its_mailbox_as_a_thread_and_the_editor_sends_an_instruction") else {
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
        const b = (etat.backends ?? []).find((x) => x.kind === 'code');
        const r = await (await fetch('/ide/teammate/mailbox', { method: 'POST', headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ backend: b.id, task: 'le-fil', kind: 'request', text: 'Ajoute un filtre par carburant' }) })).json();
        window.__task = r.ok ? { backend: b.id, line: r.result.line.id } : { error: r.error };
        return true;
    })()"#);
    n.attendre("!!window.__task", "the task opened");
    let task = n.evaluer("window.__task");
    let (backend, line) = (task["backend"].as_str().expect("the task opened").to_string(), task["line"].as_str().unwrap().to_string());
    n.aller(&format!("{base}/ide/code/{backend}/taches/le-fil#msg-{line}"), &format!("!!document.querySelector('[data-task-thread] #msg-{line}')"));
    let first = n.evaluer(&format!("document.querySelector('[data-task-thread] #msg-{line}').innerText"));
    assert!(first.as_str().unwrap_or_default().contains("Ajoute un filtre par carburant"), "the request is the thread's message, anchored: {first}");
    n.attendre(&format!("document.querySelector('#msg-{line}').dataset.lit === 'true'"), "the anchored message lit");
    n.evaluer("window.__notReloaded = true");
    n.evaluer("(() => { const e = document.querySelector('[data-task-thread] [data-editor]'); e.focus(); document.execCommand('insertText', false, 'Garde le filtre dans l URL'); return true; })()");
    n.attendre("!document.querySelector('[data-task-thread] [data-thread-send]').disabled", "the instruction typed");
    n.cliquer("[data-task-thread] [data-thread-send]");
    n.attendre("[...document.querySelectorAll('[data-task-thread] [id^=\"msg-\"]')].some(m => m.innerText.includes('Garde le filtre dans l URL'))", "the instruction in the thread");
    assert_eq!(n.evaluer("window.__notReloaded === true"), json!(true), "the page was not reloaded");
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
