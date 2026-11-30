//! **An answer to a person, with no tool and nothing planned, closes the step without a relaunch** (Lucie, 30 Nov
//! 2026, the choice (b): a synthesis written without step_done paid one more model call, relaunched to declare it). To a
//! human request, the agent answers in text, calls no tool, and has no open plan item: the model is called once, its
//! answer is the one report, and the mailbox says the step closed on it. By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[test]
fn an_answer_to_a_person_with_no_tool_closes_the_step_without_a_relaunch() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let called = Arc::new(Mutex::new(0usize));
    let model: ChatModel = {
        let called = called.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let called = called.clone();
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
                *called.lock().unwrap() += 1;
                answer(turns, opts, sink, "La fonction bonjour rend « bonjour ». Rien n'est à faire de ton côté.", vec![])
            })))
        })
    };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Que rend bonjour ?", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    let closed = |m: &[Value]| ended(m) || m.iter().any(|l| l["from"] == "host" && l["kind"] == "notice" && l["text"].as_str().is_some_and(|t| t.contains("sans relance")));
    while !closed(&files.mailbox()) {
        assert!(Instant::now() < fin, "in 60 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(*called.lock().unwrap(), 1, "the model is called once, never relaunched: {:#?}", files.mailbox());
    let reports = files.mailbox().iter().filter(|l| l["from"] == "teammate" && l["kind"] == "report").count();
    assert_eq!(reports, 1, "its answer is the one report: {:#?}", files.mailbox());
}
