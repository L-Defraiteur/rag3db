//! **A step that worked with tools and ends in text keeps its relaunch** (30 Nov 2026, the bound of the choice (b)):
//! the agent reads a file, then answers in text without step_done; the step is relaunched to go on or declare its end,
//! as before. By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[test]
fn a_step_that_worked_with_tools_and_ends_in_text_keeps_its_relaunch() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let called = Arc::new(Mutex::new(0usize));
    let model: ChatModel = {
        let called = called.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let called = called.clone();
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
                let n = { let mut c = called.lock().unwrap(); *c += 1; *c };
                match n {
                    1 => answer(turns, opts, sink, "", calls(&[("read_file", json!({ "path": "src/lib.rs" }))])),
                    2 => answer(turns, opts, sink, "J'ai lu le fichier.", vec![]),
                    _ => answer(turns, opts, sink, "", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "lu", "remaining": "" }))])),
                }
            })))
        })
    };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Lis src/lib.rs.", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    while !ended(&files.mailbox()) {
        assert!(Instant::now() < fin, "in 60 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(*called.lock().unwrap() >= 3, "relaunched after the text, then declared: {:#?}", files.mailbox());
    assert!(!files.mailbox().iter().any(|l| l["kind"] == "notice" && l["text"].as_str().is_some_and(|t| t.contains("sans relance"))), "not closed by the net");
}
