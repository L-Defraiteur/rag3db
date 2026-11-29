//! **The host gives the user a server's address as soon as a background command prints it** (Lucie, 24 November 2026:
//! the agent started Vite and went on without giving its link; c7: a net that does not count on the model). The lines
//! a background command writes are watched, by the patterns of the delivered table `teammate/served_addresses.json`; an
//! address served is written at once for the user, `{from: host, kind: notice, link}`, once per address. A module of
//! its own.
use super::super::chat::ChatModel;
use super::super::chat_qui_code::{depot_inscrit, hote};
use crate::llm::{CallbackLlm, Llm};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn a_served_address_printed_by_a_background_command_is_given_to_the_user_once() {
    let d = tempfile::tempdir().unwrap();
    let (depot, manifeste) = depot_inscrit(d.path(), true);
    super::en_approbation(&manifeste);
    std::fs::write(depot.join("serve.sh"), "echo 'VITE v5 ready'\necho '  Local:   http://localhost:5173/'\nsleep 1\necho '  Local:   http://localhost:5173/'\nsleep 3\n").unwrap();
    for args in [&["add", "serve.sh"][..], &["commit", "-q", "-m", "serve"]] {
        assert!(std::process::Command::new("git").args(args).current_dir(&depot).status().unwrap().success(), "git {args:?}");
    }
    // The command is asked for until it has run once (the gate may ask the supervisor first), never after: the end of a
    // background command wakes a new step, which must not start it again (a second one outlived the witness,
    // « descendants laissés », 29 Nov 2026).
    let launched = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let model: ChatModel = Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        let launched = launched.clone();
        Ok(Arc::new(CallbackLlm::new("faux-equipier", 8192, move |turns, opts, sink| {
            if super::tool_results(turns).iter().any(|r| r.contains("serve.sh") && !r.contains(crate::dataflow::run_nodes::EN_ATTENTE)) {
                launched.store(true, std::sync::atomic::Ordering::SeqCst);
            }
            if !launched.load(std::sync::atomic::Ordering::SeqCst) && super::tool_results(turns).is_empty() {
                return super::answer(turns, opts, sink, "", super::calls(&[("run_command", json!({ "command": "sh serve.sh", "background": true }))]));
            }
            super::answer(turns, opts, sink, "Le serveur est lancé.", super::calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "lancé", "remaining": "" }))]))
        })))
    });
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("le principal s'ouvre");
    host.post_to_teammate(&h.id, "doc", "lucie", "request", None, "Lance le projet.", &Value::Null).expect("la request");
    let files = host.teammate_files(&h.id, "doc").unwrap();
    let end = Instant::now() + Duration::from_secs(90);
    let mut answered = std::collections::HashSet::new();
    // Until the command has ended (its end in the mailbox), so that nothing of the witness outlives it.
    while !files.mailbox().iter().any(|l| l["from"] == "background") {
        for l in files.mailbox() {
            if l["kind"] == "approval" && answered.insert(l["id"].as_str().unwrap_or_default().to_string()) {
                host.post_to_teammate(&h.id, "doc", "lucie", "answer", None, "oui", &json!({ "reply_to": l["id"], "approved": true, "by": { "kind": "human", "client": "tty" } })).expect("le oui");
            }
        }
        assert!(Instant::now() < end, "in 90 s, the background command did not end: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    let notices: Vec<Value> = files.mailbox().into_iter().filter(|l| l["kind"] == "notice" && l["from"] == "host").collect();
    assert_eq!(notices.len(), 1, "the address is given once, printed twice: {notices:#?}");
    assert_eq!(notices[0]["link"], "http://localhost:5173/", "{}", notices[0]);
    assert!(notices[0]["text"].as_str().is_some_and(|t| t.contains("http://localhost:5173/")), "{}", notices[0]);
}
