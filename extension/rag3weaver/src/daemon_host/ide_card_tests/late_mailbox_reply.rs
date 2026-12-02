//! A real mailbox reply that predates the answer must not reopen an answered card.

use super::*;

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : étape séparée")]
fn a_late_mailbox_reply_never_reopens_a_closed_approval() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("a_late_mailbox_reply_never_reopens_a_closed_approval") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let workshop = atelier(dir.path());
    let repository = small_repository(&dir.path().join("B"));
    workshop.appeler("attach_worktree", json!({ "path": repository })).unwrap();
    wait_for_the_index(&workshop, &repository);
    let tree = crate::code_tree::name_of_tree(&repository.canonicalize().unwrap()).unwrap();
    let manifest = workshop.host.racines_de_code().unwrap().manifest(&tree);
    let id = workshop.host.hosted(&manifest).unwrap().id.clone();
    workshop.host.ouvrir_une_tache(&id, "doc").unwrap();
    let files = workshop.host.teammate_files(&id, "doc").unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".into())));
    let mut browser = Navigateur::lancer(&binary);
    browser.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    let card = open_card(&files, "run_command", &json!({ "command": "echo fixture" }), "outbound", "once").unwrap();
    browser.aller(&format!("{base}/ide/code/{id}/taches/doc"), "!!document.querySelector('#attente-equipier')");
    // Hold the actual HTTP replies started before the answer, before any component receives them.
    // All newer requests still reach the host. No fixture clock, polling delay or forged mailbox.
    assert_eq!(browser.evaluer(r#"(() => {
        const real = window.fetch;
        window.__holdMailboxes = true;
        window.__heldMailboxes = [];
        window.__mailboxStarted = 0;
        window.__mailboxReplies = 0;
        window.fetch = async (url, options) => {
            if (!String(url).startsWith('/ide/teammate?')) return real(url, options);
            const held = window.__holdMailboxes;
            if (held) window.__mailboxStarted++;
            const response = await real(url, options);
            const data = await response.clone().json();
            if (held) {
                return new Promise(resolve => {
                    window.__heldMailboxes.push({ waiting: data.result.waiting?.id ?? null, release: () => resolve(response) });
                });
            }
            window.__mailboxReplies++;
            return response;
        };
        return true;
    })()"#), json!(true));
    files.append("host", "message", None, "read the open card before its answer").unwrap();
    browser.attendre("window.__mailboxStarted > 0 && window.__heldMailboxes.length === window.__mailboxStarted", "all old mailbox responses have their bodies held");
    assert_eq!(browser.evaluer(&format!("window.__heldMailboxes.every(r => r.waiting === {})", json!(card))), json!(true), "all held responses really say this card awaits an answer");
    browser.evaluer("window.__holdMailboxes = false; true");
    assert!(close_card(&files, &card, "recall", true, &json!({ "by": { "kind": "host", "client": "fixture" } })).unwrap());
    browser.attendre("window.__mailboxReplies > 0 && !document.querySelector('#attente-equipier')", "the newer response closes the active card");
    assert!(crate::daemon_host::teammate::open_question(&files).is_none(), "the host has no unanswered card");
    browser.evaluer("window.__heldMailboxes.forEach(r => r.release()); true");
    let seen = browser.evaluer(r#"new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve({
        active: !!document.querySelector('#attente-equipier'),
        cards: [...document.querySelectorAll('.approval-card')].map(e => ({ id: e.dataset.card, state: e.dataset.state })),
        newer: window.__mailboxReplies,
    }))))"#);
    // Stop the fixture before judging, so a red assertion does not leave its HTTP server running.
    drop(browser);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
    assert_eq!(seen["active"], json!(false), "an older mailbox response must not reopen the answered card: {seen}");
}
