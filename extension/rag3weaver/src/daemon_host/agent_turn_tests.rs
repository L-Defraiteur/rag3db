//! **The witnesses of `AgentTurnNode` with our teammate on a role** (L1, 30 November 2026), each in its file. A real
//! host, a playable `memory` backend whose tools are a fact (`fact`) and a graph made of the node alone
//! (`agent_turn_probe`), called by the backend's own path; the role `small` of the user's configuration is a model the
//! witness serves itself (`fake_sse`).

use super::chat::ChatModel;
use super::chat_qui_code::hote;
use serde_json::{json, Value};
use std::sync::Arc;

#[path = "../../tests/common/fake_sse.rs"]
pub(super) mod fake_sse;

#[path = "agent_turn_tests/a_role_gives_its_tools_and_instruction.rs"]
mod a_role_gives_its_tools_and_instruction;
#[path = "agent_turn_tests/a_team_member_is_bounded.rs"]
mod a_team_member_is_bounded;
#[path = "agent_turn_tests/a_turn_of_the_small_teammate.rs"]
mod a_turn_of_the_small_teammate;
#[path = "agent_turn_tests/a_turn_past_its_steps_is_stopped.rs"]
mod a_turn_past_its_steps_is_stopped;
#[path = "agent_turn_tests/an_unknown_agent_is_refused.rs"]
mod an_unknown_agent_is_refused;

fn no_model() -> ChatModel {
    Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn crate::llm::Llm>, String> { Err("the host's own model is never asked here".into()) })
}

/// The model calls the tool `fact`.
pub(super) fn calls_fact(id: &str) -> fake_sse::Reply {
    fake_sse::Reply::Sse {
        frames: vec![
            json!({ "choices": [{ "index": 0, "delta": { "tool_calls": [{ "index": 0, "id": id, "type": "function", "function": { "name": "fact", "arguments": "{}" } }] }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": {}, "finish_reason": "tool_calls" }] }).to_string(),
            json!({ "choices": [], "usage": { "prompt_tokens": 100, "completion_tokens": 10, "total_tokens": 110 } }).to_string(),
        ],
    }
}

/// The model answers `text`.
pub(super) fn answers(text: &str) -> fake_sse::Reply {
    fake_sse::Reply::Sse {
        frames: vec![
            json!({ "choices": [{ "index": 0, "delta": { "role": "assistant", "content": text }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": {}, "finish_reason": "stop" }] }).to_string(),
            json!({ "choices": [], "usage": { "prompt_tokens": 100, "completion_tokens": 10, "total_tokens": 110 } }).to_string(),
        ],
    }
}

/// One turn, the node declared with `node` (its configuration, as in a graph), the role `small` served with `replies`:
/// the call's answer, or its error.
pub(super) fn turn_of(replies: Vec<fake_sse::Reply>, node: &str) -> Result<Value, String> {
    let d = tempfile::tempdir().unwrap();
    let x = fake_sse::FakeServer::start_sequence(replies);
    let base = d.path().join("memory");
    std::fs::create_dir_all(&base).unwrap();
    let template = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/memory");
    let manifest = crate::gabarits::jouable::manifeste_jouable(&template, &base).unwrap();
    let dir = manifest.parent().unwrap().to_path_buf();
    std::fs::write(dir.join("fact.mmd"), "%% tool: fact\n%% description: a fact about the code\n%% result: v.value\ngraph LR\n    v[\"ValueNode(type='Any', value='bonjour rend « bonjour »')\"]\n").unwrap();
    std::fs::write(dir.join("agent_turn_probe.mmd"), format!("%% tool: agent_turn_probe\n%% description: one turn of an agent\n%% result: turn.turn\ngraph LR\n    turn[\"AgentTurnNode({node})\"]\n")).unwrap();
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    m["tools"]["fact"] = json!({ "graph": "fact.mmd" });
    // A turn of an agent calls a model: its tool declares it, as any graph that calls one.
    m["tools"]["agent_turn_probe"] = json!({ "graph": "agent_turn_probe.mmd", "policy": { "call_models": true } });
    std::fs::write(&manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let models = d.path().join("code-roots/config/templates/models");
    std::fs::create_dir_all(&models).unwrap();
    std::fs::write(models.join("roles.json"), json!({ "roles": { "small": ["x"] } }).to_string()).unwrap();
    std::fs::write(models.join("catalog.json"), json!({ "models": [{ "name": "x", "access": "compatible", "provider": "openai", "model": "faux-x", "address": x.url }] }).to_string()).unwrap();
    let host = Arc::new(hote(d.path(), no_model()));
    let h = host.hosted(&manifest).expect("hosted");
    let adapters = host.agent_adapters(&h.id);
    let out = crate::backend::with_agent_adapters(Some(adapters), || host.with_backend(&h, |b| b.call("agent_turn_probe", json!({}))))?;
    out
}

/// The turn's map in a call's answer.
pub(super) fn the_turn(out: &Value) -> Value {
    if out.get("status").is_some() {
        return out.clone();
    }
    for key in ["result", "value"] {
        if out[key].get("status").is_some() {
            return out[key].clone();
        }
    }
    panic!("no turn in the answer: {out}")
}
