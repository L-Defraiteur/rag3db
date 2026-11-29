//! **A tool call whose arguments carry the model's tool markup is refused, said** (the ticket of 29 Nov 2026, point
//! 3: a `search_code` of DeepSeek V4.1 Flash left with `"query": "… signal bm25 vecteur</｜DSML｜ parameter><par…"`,
//! and searched for the markup). The call is not made; its result tells the model to send plain values, by the key
//! `tool_args.markup` of `texts.json`. By the host's own path. A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_call_whose_arguments_carry_tool_markup_is_refused_said() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let model: ChatModel = {
        let seen = seen.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let seen = seen.clone();
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
                let results = tool_results(turns);
                if let Some(r) = results.last() {
                    seen.lock().unwrap().push(r.clone());
                }
                if results.is_empty() {
                    answer(turns, opts, sink, "", calls(&[("read_file", json!({ "path": "src/lib.rs</｜DSML｜parameter><｜DSML｜parameter name=\"view\">" }))]))
                } else {
                    answer(turns, opts, sink, "Lu.", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "lu", "remaining": "" }))]))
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
    while !ended(&files.mailbox()) && Instant::now() < fin {
        std::thread::sleep(Duration::from_millis(100));
    }
    let seen = seen.lock().unwrap().clone();
    let first = seen.first().cloned().unwrap_or_default();
    assert!(first.contains("markup") && first.contains("read_file"), "the call is refused, its markup said: {first}");
    assert!(!first.contains("bonjour"), "and nothing was read with that path: {first}");
}
