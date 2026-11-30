//! **The journal since an instant** (D5 of the demos' IDE, 30 Nov 2026, `GET /ide/journal`): a task played on a fake
//! model, then its lines since the instant before: its request as a `tâche`, its step as a `pas`, each dated, of its
//! project, linked to its line in the task's mailbox; the spending of the ledger as a `dépense`, and its sum; what is
//! covered, and what is not yet, said. By the host's own path. A module of its own.

#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64
}

#[test]
fn the_journal_of_a_played_task_says_its_lines_since_an_instant() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, |turns, opts, sink| {
            answer(turns, opts, sink, "Lu.", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "src/lib.rs lu", "remaining": "" }))]))
        })))
    });
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    let before = now_ms();
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Lis src/lib.rs.", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    while !ended(&files.mailbox()) {
        assert!(Instant::now() < fin, "in 60 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    std::fs::write(d.path().join("prices.json"), r#"{"currency":"USD","monthly_cap":100,"prices":{"paid":[{"from":"2026-01-01","input":1,"output":1}]}}"#).unwrap();
    let ledger = crate::usage_ledger::Ledger::new(d.path().join("usage"), d.path().join("prices.json"));
    ledger.record("paid", "vertex", false, crate::usage_ledger::Tokens { input: 1_000_000, ..Default::default() }, &crate::usage_ledger::Caller::default(), false).unwrap();

    let j = host.journal(Some(before), "lucie", &ledger);
    let lines = j["lines"].as_array().cloned().unwrap_or_default();
    let ats: Vec<u64> = lines.iter().filter_map(|l| l["at"].as_u64()).collect();
    assert!(!lines.is_empty() && ats.windows(2).all(|w| w[0] <= w[1]) && ats.iter().all(|a| *a >= before), "dated lines, in order, since the instant: {j:#}");
    let find = |kind: &str, words: &str| lines.iter().find(|l| l["kind"] == kind && l["text"].as_str().unwrap_or_default().contains(words)).cloned();
    let request = find("tâche", "Lis src/lib.rs").unwrap_or_else(|| panic!("the request as a tâche: {j:#}"));
    assert_eq!((request["project"].clone(), request["link"]["task"].clone()), (json!("code-petit"), json!("t")), "its project (the name the repository is registered under, as the board says it), its task: {request}");
    assert!(request["link"]["line"].as_str().is_some_and(|l| !l.is_empty()), "linked to its line: {request}");
    assert!(find("pas", "src/lib.rs lu").is_some(), "the step as a pas: {j:#}");
    assert!(find("dépense", "").is_some(), "the spending as a dépense: {j:#}");
    assert!((j["cost"]["amount"].as_f64().unwrap_or(0.0) - 1.0).abs() < 1e-6, "its sum: {}", j["cost"]);
    let covered: Vec<String> = j["covered"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect();
    for k in ["tâche", "pas", "accord", "notice", "dépense"] {
        assert!(covered.iter().any(|c| c == k), "{k} covered: {}", j["covered"]);
    }
    for k in ["ticket", "lot", "mémoire"] {
        assert!(j["not_covered"][k].as_str().is_some_and(|w| !w.is_empty()), "{k} not covered yet, and why: {}", j["not_covered"]);
    }
    let _: &Value = &j;
}
