//! **The progress line says it waits for the model** (2 December 2026: on the demo host, a first call to DeepSeek took
//! 3 min 30 s and the progress line stayed empty all along). While a step's call to its model has not answered, the
//! task's progress is `waiting`, names the model and says since when (the page counts the seconds), and declares the
//! threshold past which it reads « réponse lente du fournisseur ». By the host's own path. A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn the_progress_says_it_waits_for_the_model_while_a_call_has_not_answered() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let read = Arc::new(AtomicBool::new(false));
    let model: ChatModel = {
        let read = read.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let read = read.clone();
            Ok(Arc::new(CallbackLlm::new("faux-lent", 8192, move |turns, opts, sink| {
                // The first call waits until the witness has read the progress: a slow provider.
                if tool_results(turns).is_empty() {
                    let fin = Instant::now() + Duration::from_secs(60);
                    while !read.load(Ordering::SeqCst) && Instant::now() < fin {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                }
                answer(turns, opts, sink, "Lu.", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "rien à faire", "remaining": "" }))]))
            })))
        })
    };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    let before = crate::events::maintenant_ms();
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Dis bonjour.", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();

    let fin = Instant::now() + Duration::from_secs(60);
    let waiting = loop {
        let p = files.progress().unwrap_or(Value::Null);
        if p["phase"] == "waiting" {
            break p;
        }
        assert!(Instant::now() < fin, "in 60 s, the progress never said it waits for the model: {p}");
        std::thread::sleep(Duration::from_millis(50));
    };
    read.store(true, Ordering::SeqCst);
    assert!(waiting["line"].as_str().is_some_and(|l| l.contains("faux-lent")), "the model named: {waiting}");
    assert!(waiting["since_ms"].as_u64().is_some_and(|s| s >= before), "since when: {waiting}");
    assert!(waiting["slow_after_s"].as_u64().is_some_and(|s| s > 0), "the declared threshold: {waiting}");
    assert!(waiting["slow"].as_str().is_some_and(|s| !s.is_empty()), "the slow provider's words: {waiting}");

    let fin = Instant::now() + Duration::from_secs(60);
    while !ended(&files.mailbox()) {
        assert!(Instant::now() < fin, "in 60 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_ne!(files.progress().unwrap_or(Value::Null)["phase"], "waiting", "once the model answered, it no longer waits");
}
