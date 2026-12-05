//! **A graph's question to a person is in « Depuis ta dernière visite » until it is answered** (Qc, 5 December 2026): a
//! tool's graph that asks (`AskNode`, through the task's box) leaves a line `from: graph`, `kind: question` in the task's
//! mailbox; the journal says it as an `accord` of sort `question`, linked to its line, and keeps it among what waits for
//! an answer (`asks`) until an answer replies to it. By the host's own path. A module of its own.

#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[test]
fn a_graphs_question_to_a_person_is_in_since_your_last_visit_until_answered() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, |turns, opts, sink| {
            answer(turns, opts, sink, "Lu.", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "lu", "remaining": "" }))]))
        })))
    });
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Lis src/lib.rs.", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    while !ended(&files.mailbox()) {
        assert!(Instant::now() < fin, "in 60 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    // The line a graph's question leaves in the task's box, as the host writes it (teammate.rs, `QUESTION_FROM`).
    let asked = files
        .append_with("graph", "question", None, "question du graphe « ask_price » : Le prix est-il TTC ou HT ?", &json!({ "handle": "#q@1", "choices": ["TTC", "HT"], "default": "TTC" }))
        .unwrap();
    let ledger = crate::usage_ledger::Ledger::new(d.path().join("usage"), d.path().join("prices.json"));

    let j = host.journal(Some(0), "lucie", &ledger);
    let is_it = |l: &Value| l["link"]["line"] == asked["id"];
    let line = j["lines"].as_array().into_iter().flatten().find(|l| is_it(l)).cloned();
    let line = line.unwrap_or_else(|| panic!("the graph's question is a line of the journal: {:#}", j["lines"]));
    assert_eq!((line["kind"].clone(), line["sort"].clone()), (json!("accord"), json!("question")), "said as a question to answer: {line}");
    assert!(line["text"].as_str().is_some_and(|t| t.contains("TTC ou HT")), "with its question: {line}");
    assert!(j["asks"].as_array().into_iter().flatten().any(|l| is_it(l)), "it waits for an answer: {:#}", j["asks"]);

    files.append_with("lucie", "answer", None, "HT", &json!({ "reply_to": asked["id"], "value": "HT" })).unwrap();
    let after = host.journal(Some(0), "lucie", &ledger);
    assert!(!after["asks"].as_array().into_iter().flatten().any(|l| is_it(l)), "answered, it no longer waits: {:#}", after["asks"]);
}
