//! **The teammate is told to write for a person** (Lucie, 30 Nov 2026: « plus humain en général »): a short sentence
//! before a group of tools, saying what it looks for and why; each turn ending with a summary of what it did, then,
//! to a question, the short answer that follows from it; no internal words for the person. The instructions are sent with the step; their effect is seen on a real task. By the
//! host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[test]
fn the_teammate_is_told_to_write_for_a_person() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let system = Arc::new(Mutex::new(String::new()));
    let model: ChatModel = {
        let system = system.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let system = system.clone();
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
                if let Some(s) = turns.iter().find(|t| t.role == "system") {
                    *system.lock().unwrap() = s.content.clone();
                }
                answer(turns, opts, sink, "Fait.", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "fait", "remaining": "" }))]))
            })))
        })
    };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Fais-le.", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    while !ended(&files.mailbox()) {
        assert!(Instant::now() < fin, "in 60 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    let system = system.lock().unwrap().clone();
    for words in ["one short sentence before a group of tool calls", "End each turn with a short summary of what you did", "the short answer that follows from that summary", "never for a simple question", "unless the person explicitly asks for a full analysis or a report", "for a code change, a report only when the change is not trivial", "no internal words"] {
        assert!(system.contains(words), "the instructions say « {words} »: {system}");
    }
}
