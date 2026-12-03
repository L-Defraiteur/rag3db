//! Accepted answers are visible before a slower mailbox refresh, without hiding another question.
use super::*;
use serde_json::Value;
use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
use crate::daemon_host::{teammate::TeammateFiles, DaemonHost};
use std::sync::Arc;

struct Fixture {
    browser: Option<Navigateur>,
    host: Arc<DaemonHost>,
    files: TeammateFiles,
    card: String,
    id: String,
    server: Option<std::thread::JoinHandle<()>>,
    base: String,
    _dir: tempfile::TempDir,
}
impl Fixture {
    fn new(name: &str) -> Option<Self> {
        let binary = navigateur_ou_saut(name)?;
        let dir = tempfile::tempdir().unwrap();
        let workshop = atelier(dir.path());
        let repository = small_repository(&dir.path().join("B"));
        workshop
            .appeler("attach_worktree", json!({"path":repository}))
            .unwrap();
        wait_for_the_index(&workshop, &repository);
        let tree = crate::code_tree::name_of_tree(&repository.canonicalize().unwrap()).unwrap();
        let manifest = workshop.host.racines_de_code().unwrap().manifest(&tree);
        let id = workshop.host.hosted(&manifest).unwrap().id.clone();
        workshop.host.ouvrir_une_tache(&id, "doc").unwrap();
        let files = workshop.host.teammate_files(&id, "doc").unwrap();
        let card = open_card(
            &files,
            "run_command",
            &json!({"command":"echo accepted-ack"}),
            "outbound",
            "once",
        )
        .unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let http = tiny_http::Server::from_listener(listener, None).unwrap();
        let host = workshop.host.clone();
        let server = std::thread::spawn(move || {
            crate::daemon_host::DaemonServer::new(http, 2).serve(host, Some("j".into()))
        });
        let mut browser = Navigateur::lancer(&binary);
        browser.aller(
            &format!("{base}/ide/entrer?jeton=j"),
            "location.pathname.startsWith('/ide/')",
        );
        browser.aller(
            &format!("{base}/ide/code/{id}/taches/doc?verbosite=tout"),
            "!!document.querySelector('#attente-equipier button.accorder')",
        );
        browser.evaluer(r#"(() => {
            const real = window.fetch;
            const p = window.__ackProbe = {holdGets:false,holdAck:false,reject:false,accepted:0,rejected:0,consumed:0,gets:[],acks:[]};
            window.fetch = async (url, options) => {
                const post = String(url) === '/ide/teammate/mailbox' && options?.method === 'POST';
                const get = String(url).startsWith('/ide/teammate?');
                const hold = get && p.holdGets, beforeAck = p.accepted === 0;
                if (post && p.reject) options = {...options,body:JSON.stringify({...JSON.parse(options.body),text:''})};
                const response = await real(url,options);
                if (post) {
                    const body = await response.clone().json();
                    if (body.ok) p.accepted++; else p.rejected++;
                    const read = response.json.bind(response);
                    response.json = async () => { const value = await read(); p.consumed++; return value; };
                    if (p.holdAck) return new Promise(resolve => p.acks.push({body,release:()=>resolve(response)}));
                }
                if (hold) {
                    const body = await response.clone().json();
                    return new Promise(resolve => p.gets.push({beforeAck,waiting:body.result?.waiting?.id??null,release:()=>resolve(response)}));
                }
                return response;
            };
            return true;
        })()"#);
        Some(Self {
            browser: Some(browser),
            host: workshop.host,
            files,
            card,
            id,
            server: Some(server),
            base,
            _dir: dir,
        })
    }
    fn browser(&mut self) -> &mut Navigateur {
        self.browser.as_mut().unwrap()
    }
    fn recent_thread(&mut self) {
        self.files
            .append(
                "teammate",
                "message",
                None,
                "recent thread after accepted answer",
            )
            .unwrap();
        // A real user gesture starts the independent thread GET, without releasing any mailbox reply.
        self.browser()
            .cliquer("[data-verbosity-choice=conversation]");
        self.browser().attendre("document.querySelector('[data-task-thread]').innerText.includes('recent thread after accepted answer')","the recent real thread is visible");
    }
    fn snapshot(&mut self) -> Value {
        self.browser().evaluer(r#"new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve({
            active:!!document.querySelector('#attente-equipier'),
            cards:[...document.querySelectorAll('.approval-card')].map(e=>({id:e.dataset.card,state:e.dataset.state})),
            accepted:window.__ackProbe.accepted,rejected:window.__ackProbe.rejected,consumed:window.__ackProbe.consumed,
            held:window.__ackProbe.gets.map(g=>({beforeAck:g.beforeAck,waiting:g.waiting}))
        }))))"#)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        drop(self.browser.take());
        let _ =
            crate::daemon_host::tests::demander("POST", &format!("{}/arret", self.base), Some("j"));
        if let Some(server) = self.server.take() {
            let _ = server.join();
        }
        let _ = self.host.shutdown();
    }
}

#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "témoin navigateur : étape séparée"
)]
fn an_accepted_answer_closes_its_card_before_the_delayed_mailbox_read() {
    let Some(mut f) =
        Fixture::new("an_accepted_answer_closes_its_card_before_the_delayed_mailbox_read")
    else {
        return;
    };
    f.browser().evaluer("window.__ackProbe.holdGets=true; true");
    f.host
        .post_to_teammate(
            &f.id,
            "doc",
            "host",
            "message",
            None,
            "read the open question",
            &json!({}),
        )
        .unwrap();
    f.browser().attendre(
        "window.__ackProbe.gets.some(g=>g.beforeAck && g.waiting!==null)",
        "an actual pre-answer mailbox body is held",
    );
    f.browser()
        .evaluer("document.querySelector('#attente-equipier button.accorder').click(); true");
    f.browser().attendre("window.__ackProbe.accepted===1 && window.__ackProbe.consumed===1 && window.__ackProbe.gets.some(g=>g.waiting===null)","accepted POST consumed and a real post-answer mailbox body held");
    assert!(crate::daemon_host::teammate::open_question(&f.files).is_none());
    f.recent_thread();
    let seen = f.snapshot();
    f.browser()
        .evaluer("window.__ackProbe.gets.filter(g=>g.beforeAck).forEach(g=>g.release()); true");
    let after_old = f.snapshot();
    drop(f);
    assert_eq!(
        seen["active"],
        json!(false),
        "an accepted answer closes its card even while the mailbox GET is held: {seen}"
    );
    assert_eq!(
        after_old["active"],
        json!(false),
        "an old mailbox reply must not reopen an acknowledged card: {after_old}"
    );
    assert!(
        seen["cards"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["state"] == "closed"),
        "the card must visibly say closed, not just lose its waiting id: {seen}"
    );
}

#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "témoin navigateur : étape séparée"
)]
fn a_refused_answer_keeps_the_approval_open() {
    let Some(mut f) = Fixture::new("a_refused_answer_keeps_the_approval_open") else {
        return;
    };
    // The real server rejects an empty answer; no response is forged.
    f.browser().evaluer("window.__ackProbe.reject=true; document.querySelector('#attente-equipier button.accorder').click(); true");
    f.browser().attendre(
        "window.__ackProbe.rejected===1 && window.__ackProbe.consumed===1",
        "the real refused POST was consumed",
    );
    let seen = f.snapshot();
    assert!(crate::daemon_host::card::card_closing(&f.files, &f.card).is_none());
    drop(f);
    assert_eq!(
        seen["active"],
        json!(true),
        "a refused POST must not close the card: {seen}"
    );
    assert_eq!(seen["accepted"], json!(0));
}

#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "témoin navigateur : étape séparée"
)]
fn an_old_answer_ack_does_not_hide_a_newer_approval() {
    let Some(mut f) = Fixture::new("an_old_answer_ack_does_not_hide_a_newer_approval") else {
        return;
    };
    f.browser().evaluer("window.__ackProbe.holdAck=true; document.querySelector('#attente-equipier button.accorder').click(); true");
    f.browser().attendre(
        "window.__ackProbe.acks.length===1 && window.__ackProbe.accepted===1",
        "the old answer really succeeded, its ACK is held",
    );
    let newer = open_card(
        &f.files,
        "run_command",
        &json!({"command":"echo newer-approval"}),
        "outbound",
        "once",
    )
    .unwrap();
    // A host line is a real stream notification, not an answer to the new question.
    f.host
        .post_to_teammate(
            &f.id,
            "doc",
            "host",
            "message",
            None,
            "the new approval is ready",
            &json!({}),
        )
        .unwrap();
    f.browser().evaluer("window.__ackProbe.holdAck=false; true");
    f.browser().attendre(
        "document.querySelector('#attente-equipier')?.textContent.includes('newer-approval')",
        "the new approval is visible before the old ACK",
    );
    f.browser()
        .evaluer("window.__ackProbe.holdGets=true; window.__ackProbe.acks[0].release(); true");
    f.browser().attendre(
        "window.__ackProbe.consumed===1 && window.__ackProbe.gets.length>0",
        "old ACK consumed while its next GET is held",
    );
    let seen = f.snapshot();
    assert_eq!(
        crate::daemon_host::teammate::open_question(&f.files)
            .unwrap()
            .1["id"],
        json!(newer)
    );
    drop(f);
    assert_eq!(
        seen["active"],
        json!(true),
        "the old ACK must keep the new question active: {seen}"
    );
    assert!(
        seen["cards"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == newer && c["state"] == "open"),
        "{seen}"
    );
}
