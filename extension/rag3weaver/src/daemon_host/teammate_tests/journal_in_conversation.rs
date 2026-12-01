//! **The journal reads as a conversation by default** (Lucie, 1 Dec 2026, through the orchestrator: « le bruit » of the
//! host's lines made it unreadable). The journal follows the thread's table, `teammate/thread.json`, and its parameter
//! `verbosity`: in `conversation` (the default) only what counts for a person — the request, the step's conclusion, the
//! end, the spending — and never the host's technical lines (« tâche ouverte : … », « aucun fichier modifié dans ce
//! tour »); in `verbose`, every line. By the host's own path. A module of its own.

#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[test]
fn the_journal_in_conversation_keeps_the_request_the_conclusion_and_the_spending_only() {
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
    let before = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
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

    let texts = |j: &Value| -> Vec<String> { j["lines"].as_array().into_iter().flatten().map(|l| format!("{} | {}", l["kind"].as_str().unwrap_or_default(), l["text"].as_str().unwrap_or_default())).collect() };
    let verbose = texts(&host.journal_as(Some(before), "lucie", &ledger, Some("verbose")));
    let technical = |t: &String| t.contains("tâche ouverte") || t.contains("aucun fichier modifié");
    assert!(verbose.iter().any(technical), "the verbose journal has every line, the host's technical ones too: {verbose:#?}");

    let j = host.journal_as(Some(before), "lucie", &ledger, None);
    assert_eq!(j["verbosity"], json!("conversation"), "the thread's default: {j:#}");
    let said = texts(&j);
    assert!(!said.iter().any(technical), "in conversation, none of the host's technical lines: {said:#?}");
    for (kind, words) in [("tâche", "Lis src/lib.rs"), ("pas", "src/lib.rs lu"), ("dépense", "")] {
        assert!(said.iter().any(|t| t.starts_with(&format!("{kind} |")) && t.contains(words)), "in conversation, the {kind} « {words} »: {said:#?}");
    }
}
