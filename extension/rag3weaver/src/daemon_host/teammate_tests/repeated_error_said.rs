//! **The step after one closed by a repeated error is told which error closed it** (the measure of DeepSeek V4.1 Flash
//! on 29 Nov 2026: each step ended on twice the same error of one tool, and the next step only read « the step ended
//! without step_done »; the model never learned why). The guard's stop carries its tool and its error; the next
//! step's message says them, by the key `relaunch.repeated_error` of `texts.json`. By the host's own path. A module of
//! its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn the_next_step_is_told_the_error_that_closed_the_last() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let firsts = Arc::new(Mutex::new(Vec::<String>::new()));
    let model: ChatModel = {
        let firsts = firsts.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let firsts = firsts.clone();
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
                let results = tool_results(turns);
                if results.is_empty() {
                    firsts.lock().unwrap().push(last_user(turns));
                }
                // The first step reads a file that does not exist, again and again; the next one ends.
                if step_of(turns) <= 1 {
                    answer(turns, opts, sink, "", calls(&[("read_file", json!({ "path": "src/absent.rs" }))]))
                } else {
                    answer(turns, opts, sink, "Le fichier n'existe pas.", calls(&[("step_done", json!({ "item": "", "succeeded": false, "done": "cherché", "remaining": "" }))]))
                }
            })))
        })
    };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Lis src/absent.rs.", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    while !ended(&files.mailbox()) && Instant::now() < fin {
        std::thread::sleep(Duration::from_millis(100));
    }
    let firsts = firsts.lock().unwrap().clone();
    let second = firsts.get(1).cloned().unwrap_or_default();
    assert!(second.contains("read_file") && second.contains("absent.rs"), "the next step is told the tool and the error that closed the last: {second}");
}
