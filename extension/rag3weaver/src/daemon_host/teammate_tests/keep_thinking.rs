//! **The model's thinking is kept beside the turn, out of its context** (Lucie's request, again on 29 Nov 2026: the
//! thinking that the stream already shows, kept for the summaries of earlier turns and for the archivist). Each piece
//! of a step's thinking is written to `thinking/turn-<n>.md` in the task's folder, bounded per turn by
//! `templates/teammate/graphs/keep_thinking.json`; nothing of it goes back to the model. By the host's own path.
//! A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_steps_thinking_is_kept_in_its_turns_file_and_never_sent_back() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let model: ChatModel = {
        let seen = seen.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let seen = seen.clone();
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
                seen.lock().unwrap().push(turns.iter().map(|t| t.content.clone()).collect::<Vec<_>>().join("\n"));
                let results = tool_results(turns);
                if results.is_empty() {
                    sink.on_reasoning("PENSÉE-UNE : bonjour doit être dans src/lib.rs, je le lis.");
                    answer(turns, opts, sink, "", calls(&[("read_file", json!({ "path": "src/lib.rs" }))]))
                } else {
                    sink.on_reasoning("PENSÉE-DEUX : c'est bien là.");
                    answer(turns, opts, sink, "bonjour est dans src/lib.rs.", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "trouvé", "remaining": "" }))]))
                }
            })))
        })
    };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Où est bonjour ?", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    while !ended(&files.mailbox()) && Instant::now() < fin {
        std::thread::sleep(Duration::from_millis(100));
    }
    let kept = std::fs::read_to_string(files.dir.join("thinking").join("turn-1.md")).unwrap_or_default();
    assert!(kept.contains("PENSÉE-UNE") && kept.contains("PENSÉE-DEUX"), "the turn's thinking is kept in its file: {kept:?}");
    let seen = seen.lock().unwrap().clone();
    assert!(seen.len() >= 2 && !seen[1].contains("PENSÉE-UNE"), "nothing of it goes back to the model: {:?}", seen.get(1));
}
