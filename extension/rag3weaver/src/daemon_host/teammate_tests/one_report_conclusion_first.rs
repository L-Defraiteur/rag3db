//! **A step that ends writes one report, its first paragraph a conclusion for a human** (Lucie, 30 Nov 2026, a real
//! task on DeepSeek: a long technical report, then step_done, then a second report « la synthèse est déjà écrite
//! ci-dessus »). The agent reports with `report` (its conclusion, then its details) and ends its step with a closing
//! sentence beside step_done: the mailbox holds one report from the teammate, which begins with the conclusion; the
//! closing sentence is not copied as a second one. By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

pub(super) const CONCLUSION: &str = "J'ai lu src/lib.rs : la fonction bonjour rend « bonjour ». Rien n'est à faire de ton côté.";

#[test]
fn a_step_that_ends_writes_one_report_beginning_with_its_conclusion() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, |turns, opts, sink| match tool_results(turns).len() {
            0 => answer(turns, opts, sink, "", calls(&[("report", json!({ "conclusion": CONCLUSION, "details": "## Détail\n\n- `src/lib.rs:1` : `pub fn bonjour()`" }))])),
            _ => answer(turns, opts, sink, "La synthèse est déjà écrite ci-dessus.", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "lu", "remaining": "" }))])),
        })))
    });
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
    let reports: Vec<String> = files.mailbox().iter().filter(|l| l["from"] == "teammate" && l["kind"] == "report").filter_map(|l| l["text"].as_str().map(str::to_string)).collect();
    assert_eq!(reports.len(), 1, "one report, never a second that points to the first: {reports:#?}");
    let first_paragraph = reports[0].split("\n\n").next().unwrap_or_default();
    assert_eq!(first_paragraph, CONCLUSION, "its first paragraph is the conclusion: {}", reports[0]);
}
