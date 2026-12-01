//! **A trial's cap stops the instance cleanly** (Lucie, 30 Nov 2026: « 5 euros d'essai gratuit, uniquement pour cet
//! usage, pas pour contraindre nos démos »). On an instance whose configuration declares a trial
//! (`templates/billing/trial.json`, 5 €), a model of the role `large` at 3 USD a call: the first task spends 3, the
//! second goes past the cap in the middle of its step, finishes that step, and starts no other: it stops with « essai
//! épuisé », saying both currencies. By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", feature = "openai-llm", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[path = "../../../tests/common/fake_sse.rs"]
pub(super) mod fake_sse;

fn reply(tool: &str, args: Value) -> fake_sse::Reply {
    fake_sse::Reply::Sse {
        frames: vec![
            // A sentence for the person, as every answer has: a step with none is asked again.
            json!({ "choices": [{ "index": 0, "delta": { "role": "assistant", "content": "Je regarde." }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": { "tool_calls": [{ "index": 0, "id": "c1", "type": "function", "function": { "name": tool, "arguments": args.to_string() } }] }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": {}, "finish_reason": "tool_calls" }] }).to_string(),
            json!({ "choices": [], "usage": { "prompt_tokens": 1000, "completion_tokens": 0, "total_tokens": 1000 } }).to_string(),
        ],
    }
}

fn done(remaining: &str) -> fake_sse::Reply {
    reply("step_done", json!({ "item": "", "succeeded": true, "done": "fait", "remaining": remaining }))
}

/// Two tasks, one after the other, on an instance with or without a trial; the second task's mailbox and how many
/// calls each task made (its signed ledger lines).
pub(super) fn two_tasks(trial: bool) -> (Vec<Value>, usize, usize) {
    let d = tempfile::tempdir().unwrap();
    let x = fake_sse::FakeServer::start_sequence(vec![
        done(""),
        reply("read_file", json!({ "path": "src/lib.rs" })),
        done("la suite"),
        done(""),
        done(""),
    ]);
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let config = d.path().join("code-roots/config/templates");
    std::fs::create_dir_all(config.join("models")).unwrap();
    std::fs::write(config.join("models/roles.json"), json!({ "roles": { "large": ["x"] } }).to_string()).unwrap();
    // A model of its own per witness, so that the other one's calls, in the same ledger of the process, cost nothing here.
    let slug = if trial { "faux-essai" } else { "faux-sans-essai" };
    std::fs::write(config.join("models/catalog.json"), json!({ "models": [{ "name": "x", "access": "compatible", "provider": "openai", "model": slug, "address": x.url }] }).to_string()).unwrap();
    // 3 USD a call: 1 000 tokens in at 3 000 USD the million.
    let tariff = serde_json::from_value(json!({ "from": "2026-01-01", "input": 3000.0, "output": 0.0 })).unwrap();
    // The witness's host has its own ledger, under `d`.
    crate::usage_ledger::Ledger::new(d.path().join("usage"), d.path().join("prices.json")).add_tariff(slug, &tariff).unwrap();
    if trial {
        std::fs::create_dir_all(config.join("billing")).unwrap();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let t = json!({ "cap": 5, "currency": "EUR", "eur_per_usd": 1.0, "since": now });
        std::fs::write(config.join("billing/trial.json"), t.to_string()).unwrap();
    }
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Err("the role large serves".into()) });
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    let mut boxes = Vec::new();
    for task in ["t1", "t2"] {
        host.post_to_teammate(&h.id, task, "lucie", "request", None, "Travaille.", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
        let files = host.teammate_files(&h.id, task).unwrap();
        let fin = Instant::now() + Duration::from_secs(60);
        while !ended(&files.mailbox()) {
            assert!(Instant::now() < fin, "{task} in 60 s: {:#?}", files.mailbox());
            std::thread::sleep(Duration::from_millis(100));
        }
        boxes.push(files.mailbox());
    }
    let ledger = host.ledger();
    let month = crate::usage_ledger::utc_day(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64)[..7].to_string();
    let calls = |task: &str| ledger.lines(&month).0.iter().filter(|l| l.kind == "settle" && l.caller.session == format!("teammate:{}/{task}", h.id)).count();
    (boxes.pop().unwrap(), calls("t1"), calls("t2"))
}

#[test]
fn a_trials_cap_lets_the_step_finish_and_starts_no_other() {
    let (second, first_calls, second_calls) = two_tasks(true);
    assert_eq!(first_calls, 1, "the first task spends 3 of the 5");
    assert_eq!(second_calls, 2, "the second finishes the step that went past the cap, and starts no other: {second:#?}");
    let end = second.iter().rev().find(|l| l["kind"] == "ended").unwrap();
    assert!(end["text"].as_str().unwrap_or_default().contains("essai épuisé"), "it stops on the trial: {end}");
    let said = second.iter().find(|l| l["from"] == "host" && l["text"].as_str().is_some_and(|t| t.contains("essai épuisé"))).cloned().unwrap_or_default();
    assert!(said["text"].as_str().is_some_and(|t| t.contains("EUR") && t.contains("USD")), "said in both currencies: {said}");
}
