//! **A task's model calls are signed with it, and its end says its spending** (ED's finding on the demo host, 30 Nov
//! 2026: the ledger could not say what a task cost). A task played on a model of the role `large` served by the witness
//! (`fake_sse`), so counted by the host's own `MeteredLlm`: its ledger lines carry the task's session
//! (`teammate:<backend>/<task>`) and agent; the task's end (`ended`) says its calls; and the journal puts the spending
//! under the task, its project and its link. By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", feature = "openai-llm", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[path = "../../../tests/common/fake_sse.rs"]
mod fake_sse;

fn says_done() -> fake_sse::Reply {
    let args = json!({ "item": "", "succeeded": true, "done": "répondu", "remaining": "" }).to_string();
    fake_sse::Reply::Sse {
        frames: vec![
            json!({ "choices": [{ "index": 0, "delta": { "role": "assistant", "content": "Avec plaisir." }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": { "tool_calls": [{ "index": 0, "id": "c1", "type": "function", "function": { "name": "step_done", "arguments": args } }] }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": {}, "finish_reason": "tool_calls" }] }).to_string(),
            json!({ "choices": [], "usage": { "prompt_tokens": 1000, "completion_tokens": 10, "total_tokens": 1010 } }).to_string(),
        ],
    }
}

#[test]
fn a_tasks_model_calls_are_signed_with_it_and_its_end_says_its_spending() {
    let d = tempfile::tempdir().unwrap();
    let x = fake_sse::FakeServer::start_sequence(vec![says_done(), says_done(), says_done()]);
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let models = d.path().join("code-roots/config/templates/models");
    std::fs::create_dir_all(&models).unwrap();
    std::fs::write(models.join("roles.json"), json!({ "roles": { "large": ["x"] } }).to_string()).unwrap();
    std::fs::write(models.join("catalog.json"), json!({ "models": [{ "name": "x", "access": "compatible", "provider": "openai", "model": "faux-x", "address": x.url }] }).to_string()).unwrap();
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Err("the role large serves".into()) });
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    let before = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Dis bonjour.", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    while !ended(&files.mailbox()) {
        assert!(Instant::now() < fin, "in 60 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }

    // The ledger's lines of this task carry its session.
    let ledger = crate::usage_ledger::user_ledger();
    let session = format!("teammate:{}/t", h.id);
    let month = crate::usage_ledger::utc_day((before / 1000) as i64)[..7].to_string();
    let signed = ledger.lines(&month).0.into_iter().filter(|l| l.kind == "settle" && l.caller.session == session).count();
    assert!(signed >= 1, "the task's calls carry its session {session}");
    // Its end says its spending.
    let end = files.mailbox().into_iter().rev().find(|l| l["kind"] == "ended").unwrap();
    assert!(end["spent"]["calls"].as_u64().is_some_and(|n| n as usize == signed), "its end says its calls: {end}");
    // The journal puts the spending under the task.
    std::fs::write(d.path().join("prices.json"), r#"{"currency":"USD","monthly_cap":100,"prices":{"faux-x":[{"from":"2026-01-01","input":1,"output":1}]}}"#).unwrap();
    let priced = crate::usage_ledger::Ledger::new(ledger.dir.clone(), d.path().join("prices.json"));
    let j = host.journal(Some(before), "lucie", &priced);
    let spent = j["lines"].as_array().into_iter().flatten().find(|l| l["kind"] == "dépense" && l["link"]["task"] == "t").cloned();
    assert!(spent.as_ref().is_some_and(|l| l["project"] == "code-petit" && l["link"]["backend"] == json!(h.id)), "the spending under its task: {j:#}");
}
