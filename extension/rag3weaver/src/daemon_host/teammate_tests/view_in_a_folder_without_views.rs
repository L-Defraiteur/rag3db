//! **A step's read refused for a view it should not have passed is played again without it** (the measure of DeepSeek
//! V4.1 Flash on 29 Nov 2026: the model filled `view` by itself, in five forms, on a folder without such views; each
//! read was refused « couche inconnue », and twice the same error closed the step, every step). The backend keeps
//! refusing an unknown view (nothing is read under another view in silence); the teammate's host plays the read again
//! without `view`, and the result says so. By the host's own path. A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_read_refused_for_its_view_is_played_without_it_and_the_step_goes_on() {
    let d = tempfile::tempdir().unwrap();
    let (depot, manifeste) = depot_inscrit(d.path(), true);
    let worktree = depot.canonicalize().unwrap().display().to_string();
    let views = vec![json!({ "layer": "ui" }), json!({ "layer": "master" }), json!({ "layer": "" }), json!({ "worktree": worktree })];
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let model: ChatModel = {
        let (views, seen) = (views.clone(), seen.clone());
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let (views, seen) = (views.clone(), seen.clone());
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
                let results = tool_results(turns);
                if let Some(r) = results.last() {
                    seen.lock().unwrap().push(r.clone());
                }
                match views.get(results.len()) {
                    Some(v) => answer(turns, opts, sink, "", calls(&[("read_file", json!({ "path": "src/lib.rs", "view": v }))])),
                    None => answer(turns, opts, sink, "bonjour est dans src/lib.rs.", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "lu", "remaining": "" }))])),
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
    let seen = seen.lock().unwrap().clone();
    assert_eq!(seen.len(), views.len(), "every read came back to the model: {seen:#?}");
    for (r, v) in seen.iter().zip(&views) {
        assert!(r.contains("bonjour"), "the read of {v} gives the file: {r}");
        assert!(r.contains("`view`") && r.contains("sans"), "and says the view was set aside: {r}");
    }
    let b = files.mailbox();
    assert!(b.iter().any(|l| l["from"] == "teammate" && l["kind"] == "step_done"), "the step ends by its step_done, not by the guard: {b:#?}");
}
