//! **A relaunched step keeps its first pass in the task's thread** (1 December 2026, found by the demo path's witness):
//! the host relaunches a step whose report claims a change no file shows; while the relaunched step runs, the thread
//! the host composes still shows the first pass — its phrase and its call — and, once it ends, the first pass comes
//! before the relaunched one. By the host's own path (the thread is composed as `GET /ide/teammate/thread` does). A
//! module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_relaunched_step_keeps_its_first_pass_in_the_thread() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let gate = d.path().join("gate");
    std::fs::create_dir_all(&gate).unwrap();
    // The relaunched step waits, at its first call, until the witness has read the thread.
    let (entered, read) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    let model: ChatModel = {
        let (entered, read) = (entered.clone(), read.clone());
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let (entered, read) = (entered.clone(), read.clone());
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 8192, move |turns, opts, sink| {
                let told = turns.iter().any(|t| t.role == "user" && t.content.contains("no file changed"));
                let done = |what: &str| calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": what, "remaining": "" }))]);
                match (told, tool_results(turns).len()) {
                    (false, 0) => answer(turns, opts, sink, "Je regarde le dépôt.", calls(&[("read_file", json!({ "path": "src/lib.rs" }))])),
                    (false, _) => answer(turns, opts, sink, "J'ai ajouté un test dédié.", done("ajout d'un test dédié")),
                    (true, _) => {
                        entered.store(true, Ordering::SeqCst);
                        let fin = Instant::now() + Duration::from_secs(60);
                        while !read.load(Ordering::SeqCst) && Instant::now() < fin {
                            std::thread::sleep(Duration::from_millis(20));
                        }
                        answer(turns, opts, sink, "Relu : le dépôt est tel quel.", done("relu le dépôt"))
                    }
                }
            })))
        })
    };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(gate));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Relis le dépôt.", &json!({ "by": { "kind": "human", "client": "tty" }, "gate": "bac" })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let thread = |host: &Arc<crate::daemon_host::DaemonHost>| -> Vec<Value> {
        let turns = host.tache(&h.id, "t").and_then(|t| host.chat_state(&t.id).ok()).and_then(|s| s["turns"].as_array().cloned()).unwrap_or_default();
        let v = crate::daemon_host::thread_view::compose(&crate::daemon_host::thread_progress::table(), &files.mailbox(), &turns, "conversation");
        v["items"].as_array().cloned().unwrap_or_default()
    };
    let first_pass = |items: &[Value]| -> (bool, bool) {
        let phrase = items.iter().any(|i| i["kind"] == "text" && i["text"] == "Je regarde le dépôt.");
        let call = items.iter().any(|i| (i["kind"] == "tool" && i["tool"] == "read_file") || (i["kind"] == "tools" && i["calls"].as_array().into_iter().flatten().any(|c| c["tool"] == "read_file")));
        (phrase, call)
    };

    let fin = Instant::now() + Duration::from_secs(120);
    while !entered.load(Ordering::SeqCst) {
        assert!(Instant::now() < fin, "the step was not relaunched in 120 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(50));
    }
    let during = thread(&host);
    read.store(true, Ordering::SeqCst);
    assert_eq!(first_pass(&during), (true, true), "while the relaunched step runs, the first pass's phrase and call: {during:#?}");

    let fin = Instant::now() + Duration::from_secs(120);
    while !ended(&files.mailbox()) {
        assert!(Instant::now() < fin, "in 120 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    let after = thread(&host);
    assert_eq!(first_pass(&after), (true, true), "once ended, the first pass is still there: {after:#?}");
    let at = |text: &str| after.iter().position(|i| i["kind"] == "text" && i["text"] == text);
    assert!(at("Je regarde le dépôt.") < at("Relu : le dépôt est tel quel.") && at("Relu : le dépôt est tel quel.").is_some(), "the first pass before the relaunched one: {after:#?}");
}
