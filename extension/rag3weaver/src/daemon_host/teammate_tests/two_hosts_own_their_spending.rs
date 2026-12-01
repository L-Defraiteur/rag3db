//! **Each host owns its spending** (ED, 1 Dec 2026: under `cfg(test)` the usage ledger was one per process, and a
//! neighbour witness's model call appeared as spending in another host's journal). Two hosts of one process, each a
//! task on a priced fake model: each journal shows its own task's spending, and none of the other's. By the hosts' own
//! path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", feature = "openai-llm", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use crate::daemon_host::DaemonHost;
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[path = "../../../tests/common/fake_sse.rs"]
mod fake_sse;

fn says_done() -> fake_sse::Reply {
    let args = json!({ "item": "", "succeeded": true, "done": "répondu", "remaining": "" }).to_string();
    fake_sse::Reply::Sse {
        frames: vec![
            json!({ "choices": [{ "index": 0, "delta": { "role": "assistant", "content": "Bonjour." }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": { "tool_calls": [{ "index": 0, "id": "c1", "type": "function", "function": { "name": "step_done", "arguments": args } }] }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": {}, "finish_reason": "tool_calls" }] }).to_string(),
            json!({ "choices": [], "usage": { "prompt_tokens": 1000, "completion_tokens": 10, "total_tokens": 1010 } }).to_string(),
        ],
    }
}

/// A host under `d` that plays one task « t » on a priced fake model; the host, its backend's id, and the instant before.
fn played(d: &std::path::Path) -> (Arc<DaemonHost>, String, u64, fake_sse::FakeServer) {
    let x = fake_sse::FakeServer::start_sequence(vec![says_done(), says_done(), says_done()]);
    let (_depot, manifeste) = depot_inscrit(d, true);
    let models = d.join("code-roots/config/templates/models");
    std::fs::create_dir_all(&models).unwrap();
    std::fs::write(models.join("roles.json"), json!({ "roles": { "large": ["x"] } }).to_string()).unwrap();
    std::fs::write(models.join("catalog.json"), json!({ "models": [{ "name": "x", "access": "compatible", "provider": "openai", "model": "faux-par-hote", "address": x.url }] }).to_string()).unwrap();
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Err("the role large serves".into()) });
    let host = Arc::new(hote(d, model).with_runs_root(d.join("runs")).with_gate_dir(d.join("gate")));
    let tariff = serde_json::from_value(json!({ "from": "2026-01-01", "input": 1.0, "output": 1.0 })).unwrap();
    host.ledger().add_tariff("faux-par-hote", &tariff).unwrap();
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
    (host, h.id.clone(), before, x)
}

#[test]
fn two_hosts_of_one_process_never_see_each_others_spending() {
    let (da, db) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (a, ida, since, _xa) = played(da.path());
    let (b, idb, _, _xb) = played(db.path());
    for (host, id, other) in [(&a, &ida, &idb), (&b, &idb, &ida)] {
        let j = host.journal(Some(since), "lucie", &host.ledger());
        let spent: Vec<Value> = j["lines"].as_array().into_iter().flatten().filter(|l| l["kind"] == "dépense").cloned().collect();
        assert!(!spent.is_empty(), "its own spending is there: {j:#}");
        assert!(spent.iter().all(|l| l["link"]["backend"] == json!(id) && l["link"]["task"] == "t"), "only its own task's spending, none of {other}: {spent:#?}");
    }
}
