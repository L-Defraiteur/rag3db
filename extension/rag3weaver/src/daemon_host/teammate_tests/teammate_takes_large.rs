//! **The teammate's model is the role `large` when the configuration names one** (the base measure of 28 Nov 2026:
//! with `roles.large → gemini-3.1-flash-lite` in the configuration, 108 of 112 calls stayed on 3.8 Flash, the
//! manifest's default). The order is written: the task's own choice (`/model`), then the role `large` (the folder's
//! manifest, the user's configuration, the shipped roles), then the manifest's `default`. By the host's own path: the
//! manifest declares one unreachable model, the user's roles say `large → x`, and the step calls x. A module of its own.

#![cfg(all(feature = "code", feature = "rag3db-native", feature = "openai-llm", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[cfg(all(feature = "code", feature = "rag3db-native", feature = "openai-llm", target_os = "linux"))]
#[path = "../../../tests/common/fake_sse.rs"]
mod fake_sse;

/// The fake model x: a text and a step_done.
#[cfg(all(feature = "code", feature = "rag3db-native", feature = "openai-llm", target_os = "linux"))]
fn says_done() -> fake_sse::Reply {
    let args = json!({ "item": "", "succeeded": true, "done": "répondu", "remaining": "" }).to_string();
    fake_sse::Reply::Sse {
        frames: vec![
            json!({ "choices": [{ "index": 0, "delta": { "role": "assistant", "content": "Avec plaisir." }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": { "tool_calls": [{ "index": 0, "id": "c1", "type": "function", "function": { "name": "step_done", "arguments": args } }] }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": {}, "finish_reason": "tool_calls" }] }).to_string(),
            json!({ "choices": [], "usage": { "prompt_tokens": 100, "completion_tokens": 10, "total_tokens": 110 } }).to_string(),
        ],
    }
}

#[cfg(all(feature = "code", feature = "rag3db-native", feature = "openai-llm", target_os = "linux"))]
#[test]
fn the_teammate_calls_the_model_its_configuration_gives_large() {
    let d = tempfile::tempdir().unwrap();
    let x = fake_sse::FakeServer::start_sequence(vec![says_done(), says_done(), says_done()]);
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let mut c: Value = serde_json::from_str(&std::fs::read_to_string(&manifeste).unwrap()).unwrap();
    c["models"] = json!({ "llm": [{ "name": "equipier", "access": "compatible", "provider": "openai", "model": "faux-equipier", "address": "http://127.0.0.1:9/v1", "default": true }] });
    std::fs::write(&manifeste, serde_json::to_string_pretty(&c).unwrap()).unwrap();
    let declarations = manifeste.ancestors().find(|p| p.join(".git").exists()).unwrap().to_path_buf();
    for args in [&["add", "-A"][..], &["commit", "-q", "-m", "le modèle"]] {
        assert!(std::process::Command::new("git").args(args).current_dir(&declarations).status().unwrap().success(), "git {args:?}");
    }
    let modeles = d.path().join("code-roots/config/templates/models");
    std::fs::create_dir_all(&modeles).unwrap();
    std::fs::write(modeles.join("roles.json"), json!({ "roles": { "large": ["x"] } }).to_string()).unwrap();
    std::fs::write(modeles.join("catalog.json"), json!({ "models": [{ "name": "x", "access": "compatible", "provider": "openai", "model": "faux-x", "address": x.url }] }).to_string()).unwrap();
    // The host's chat model is never asked when the role resolves.
    let asked = Arc::new(Mutex::new(0usize));
    let model: ChatModel = {
        let asked = asked.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let asked = asked.clone();
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
                *asked.lock().unwrap() += 1;
                answer(turns, opts, sink, "le modèle par défaut", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "répondu", "remaining": "" }))]))
            })))
        })
    };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Merci, c'est tout !", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    while !ended(&files.mailbox()) && Instant::now() < fin {
        std::thread::sleep(Duration::from_millis(100));
    }
    let bodies: Vec<String> = x.request.try_iter().collect();
    assert!(bodies.iter().any(|b| b.contains("Merci, c'est tout")), "the step's model call goes to x, the model large names: {} calls to x, {} to the default", bodies.len(), asked.lock().unwrap());
    assert_eq!(*asked.lock().unwrap(), 0, "the manifest's default is not asked");
}

/// **A role large that names no model that resolves is said**, at the turn's first step, and the turn goes on with
/// the manifest's default: a slip in `roles.json` never passes in silence.
#[cfg(all(feature = "code", feature = "rag3db-native", feature = "openai-llm", target_os = "linux"))]
#[test]
fn a_large_that_does_not_resolve_is_said_and_the_default_serves() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let modeles = d.path().join("code-roots/config/templates/models");
    std::fs::create_dir_all(&modeles).unwrap();
    std::fs::write(modeles.join("roles.json"), json!({ "roles": { "large": ["gemini-3.1-flash-lyte"] } }).to_string()).unwrap();
    let model: ChatModel = Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
            answer(turns, opts, sink, "Avec plaisir.", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "répondu", "remaining": "" }))]))
        })))
    });
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Merci !", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    while !ended(&files.mailbox()) && Instant::now() < fin {
        std::thread::sleep(Duration::from_millis(100));
    }
    let b = files.mailbox();
    let said = b.iter().find(|l| l["from"] == "host" && l["kind"] == "role").unwrap_or_else(|| panic!("the slip is said: {b:#?}"));
    let text = said["text"].as_str().unwrap_or_default();
    assert!(text.contains("large") && text.contains("gemini-3.1-flash-lyte"), "the role and the name that does not resolve: {said}");
    assert!(b.iter().any(|l| l["from"] == "teammate" && l["kind"] == "step_done"), "the turn goes on with the default: {b:#?}");
}
