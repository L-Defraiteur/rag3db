//! **A report without its conclusion is refused, saying what it needs** (30 Nov 2026): the agent's `report` with its
//! details alone is not written; the agent reads that a conclusion of two or three plain sentences comes first. By the
//! host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[test]
fn a_report_without_its_conclusion_is_refused_saying_what_it_needs() {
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
                match results.len() {
                    0 => answer(turns, opts, sink, "", calls(&[("report", json!({ "details": "## Détail seulement" }))])),
                    _ => answer(turns, opts, sink, "", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "lu", "remaining": "" }))])),
                }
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
    while !ended(&files.mailbox()) {
        assert!(Instant::now() < fin, "in 60 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    let first = seen.lock().unwrap().first().cloned().unwrap_or_default();
    assert!(first.contains("conclusion"), "refused, saying the conclusion comes first: {first}");
    assert!(!files.mailbox().iter().any(|l| l["from"] == "teammate" && l["kind"] == "report" && l["text"] == "## Détail seulement"), "not written");
}
