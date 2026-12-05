//! **A member of the team is bounded** (B2 of the team, 5 Dec 2026, c7: a delegated turn now receives the task's whole
//! catalog, so nothing bounded its depth nor its spending). A member that does not delegate (`delegates`, in
//! `dataflow/agents.json`) is refused a turn of its own, readably, and no model is asked for it; a turn past its
//! `max_usd`, summed over the calls signed with its run, stops at its next call and says what it spent and its bound.
//! By the host's own path. A module of its own.

use super::*;

/// One turn by the node `node`, the agents of `agents` in the host's configuration, the role `small` served with
/// `replies` at `usd_per_million` the input token: the call's answer or its error, and the bodies the model received.
fn bounded_turn(replies: Vec<fake_sse::Reply>, node: &str, agents: Value, usd_per_million: f64) -> (Result<Value, String>, Vec<Value>) {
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
    m["tools"]["agent_turn_probe"] = json!({ "graph": "agent_turn_probe.mmd", "policy": { "call_models": true } });
    std::fs::write(&manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let config = d.path().join("code-roots/config/templates");
    std::fs::create_dir_all(config.join("models")).unwrap();
    std::fs::create_dir_all(config.join("dataflow")).unwrap();
    std::fs::write(config.join("models/roles.json"), json!({ "roles": { "small": ["x"] } }).to_string()).unwrap();
    std::fs::write(config.join("models/catalog.json"), json!({ "models": [{ "name": "x", "access": "compatible", "provider": "openai", "model": "faux-borne", "address": x.url }] }).to_string()).unwrap();
    std::fs::write(config.join("dataflow/agents.json"), agents.to_string()).unwrap();
    let host = Arc::new(hote(d.path(), no_model()));
    let tariff = serde_json::from_value(json!({ "from": "2026-01-01", "input": usd_per_million, "output": 0.0 })).unwrap();
    host.ledger().add_tariff("faux-borne", &tariff).unwrap();
    let h = host.hosted(&manifest).expect("hosted");
    let adapters = host.agent_adapters(&h.id);
    let out = crate::backend::with_agent_adapters(Some(adapters), || host.with_backend(&h, |b| b.call("agent_turn_probe", json!({})))).and_then(|r| r);
    let bodies: Vec<Value> = x.request.try_iter().filter_map(|b| serde_json::from_str(&b).ok()).collect();
    (out, bodies)
}

fn calls_probe() -> fake_sse::Reply {
    fake_sse::Reply::Sse {
        frames: vec![
            json!({ "choices": [{ "index": 0, "delta": { "tool_calls": [{ "index": 0, "id": "p1", "type": "function", "function": { "name": "agent_turn_probe", "arguments": "{}" } }] }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": {}, "finish_reason": "tool_calls" }] }).to_string(),
            json!({ "choices": [], "usage": { "prompt_tokens": 100, "completion_tokens": 10, "total_tokens": 110 } }).to_string(),
        ],
    }
}

#[test]
fn a_member_that_does_not_delegate_is_refused_a_turn_of_its_own_readably() {
    let agents = json!({ "agents": {
        "membre": { "adapter": "teammate", "role": "small", "reports_usage": true, "tools": ["agent_turn_probe"] }
    } });
    let replies = vec![calls_probe(), answers("Je ne peux pas déléguer."), answers("en trop"), answers("en trop")];
    let (out, bodies) = bounded_turn(replies, r#"agent='membre', prompt='Délègue à un autre.', tools=["agent_turn_probe"]"#, agents, 0.0);
    assert!(out.is_ok(), "the member's turn runs: {out:?}");
    assert_eq!(bodies.len(), 2, "no model is asked for the refused turn: {} calls", bodies.len());
    let second = bodies[1].to_string();
    assert!(second.contains("ne délègue pas"), "the member reads why its turn was refused: {second}");
}

#[test]
fn a_turn_past_its_max_usd_stops_and_says_what_it_spent() {
    let agents = json!({ "agents": {
        "analyste": { "adapter": "teammate", "role": "small", "reports_usage": true, "tools": ["fact"] }
    } });
    let replies = vec![calls_fact("f1"), calls_fact("f2"), calls_fact("f3"), answers("fini")];
    // 100 tokens in at 100 USD the million: 0.01 USD a call, past a bound of 0.001.
    let (out, _) = bounded_turn(replies, r#"agent='analyste', prompt='Lis le fait.', tools=["fact"], limits={"max_usd": 0.001}"#, agents, 100.0);
    assert!(out.is_ok(), "the analyst's turn runs: {out:?}");
    let t = the_turn(&out.unwrap());
    assert!(t["trace"].as_array().map(|a| a.len()).unwrap_or(0) <= 1, "it stops at its next call: {t}");
    let why = t["status"]["why"].as_str().unwrap_or_default().to_string();
    assert!(t["status"]["state"] == "stopped" && why.contains("max_usd") && why.contains("analyste"), "it says what it spent and its bound: {t}");
}
