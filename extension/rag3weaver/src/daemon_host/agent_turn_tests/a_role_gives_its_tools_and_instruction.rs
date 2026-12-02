//! **A role of the team gives its tools, its instruction and the nodes its graphs may play** (B1 of the team, 2 Dec 2026,
//! Lucie: a team of our agents receives the dirty export and builds the backend). `dataflow/agents.json` (the person's
//! copy in its place) declares an agent per role: our teammate (`adapter`), its role of model, its `instruction`, its
//! `tools`, its `graph_nodes`. A turn of the analyst is offered its tools alone, whatever the graph asks, and reads its
//! instruction; a modeller's `run_graph` that plays a node outside its `graph_nodes` is refused, the node named. By the
//! host's own path, the agents read from the host's configuration. A module of its own.

use super::*;

const ANALYST: &str = "Tu es l'analyste de l'équipe : tu lis le document, tu ne modifies rien.";

/// One turn by the node `node`, the agents of `agents` in the host's configuration, the role `small` served with
/// `replies`: the call's answer or its error, and the bodies the model received.
fn turn_with(replies: Vec<fake_sse::Reply>, node: &str, agents: Value) -> (Result<Value, String>, Vec<Value>) {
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
    // Free graphs of two node types: the backend allows both, a role may allow fewer.
    m["graph_runs"] = json!({ "nodes": ["ValueNode", "RhaiNode"] });
    std::fs::write(&manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let config = d.path().join("code-roots/config/templates");
    std::fs::create_dir_all(config.join("models")).unwrap();
    std::fs::create_dir_all(config.join("dataflow")).unwrap();
    std::fs::write(config.join("models/roles.json"), json!({ "roles": { "small": ["x"] } }).to_string()).unwrap();
    std::fs::write(config.join("models/catalog.json"), json!({ "models": [{ "name": "x", "access": "compatible", "provider": "openai", "model": "faux-x", "address": x.url }] }).to_string()).unwrap();
    std::fs::write(config.join("dataflow/agents.json"), agents.to_string()).unwrap();
    let host = Arc::new(hote(d.path(), no_model()));
    let h = host.hosted(&manifest).expect("hosted");
    let adapters = host.agent_adapters(&h.id);
    let out = crate::backend::with_agent_adapters(Some(adapters), || host.with_backend(&h, |b| b.call("agent_turn_probe", json!({})))).and_then(|r| r);
    let bodies: Vec<Value> = x.request.try_iter().filter_map(|b| serde_json::from_str(&b).ok()).collect();
    (out, bodies)
}

fn agents() -> Value {
    json!({ "agents": {
        "teammate": { "role": "small", "resume_session": false, "reports_usage": true, "delegates_writes": false, "streams_events": false },
        "analyste": { "adapter": "teammate", "role": "small", "reports_usage": true, "instruction": ANALYST, "tools": ["fact"] },
        "modeleur": { "adapter": "teammate", "role": "small", "reports_usage": true, "instruction": "Tu déclares le modèle.", "tools": ["run_graph"], "graph_nodes": ["ValueNode"] }
    } })
}

fn tool_names(body: &Value) -> Vec<String> {
    body["tools"].as_array().into_iter().flatten().filter_map(|t| t["function"]["name"].as_str().or_else(|| t["name"].as_str()).map(str::to_string)).collect()
}

#[test]
fn the_analyst_is_offered_its_tools_alone_and_reads_its_instruction() {
    let (out, bodies) = turn_with(vec![answers("Le document a trois onglets.")], r#"agent='analyste', prompt='Décris le document.', tools=["fact", "agent_turn_probe"]"#, agents());
    assert!(out.is_ok(), "a turn of the analyst runs: {out:?}");
    let first = bodies.first().cloned().unwrap_or(Value::Null);
    assert_eq!(tool_names(&first), vec!["fact".to_string()], "its tools alone, whatever the graph asks: {first}");
    assert!(first.to_string().contains("Tu es l'analyste"), "it reads its instruction: {first}");
}

#[test]
fn a_modellers_graph_outside_its_nodes_is_refused_and_named() {
    let call = json!({ "mermaid": "%% tool: g\n%% description: d\n%% result: r.result\ngraph LR\n    r[\"RhaiNode(script='1', value=0)\"]\n", "arguments": {} }).to_string();
    let calls_run_graph = fake_sse::Reply::Sse {
        frames: vec![
            json!({ "choices": [{ "index": 0, "delta": { "tool_calls": [{ "index": 0, "id": "g1", "type": "function", "function": { "name": "run_graph", "arguments": call } }] }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": {}, "finish_reason": "tool_calls" }] }).to_string(),
        ],
    };
    let (out, bodies) = turn_with(vec![calls_run_graph, answers("Refusé, je m'arrête.")], r#"agent='modeleur', prompt='Déclare le modèle.'"#, agents());
    assert!(out.is_ok(), "a turn of the modeller runs: {out:?}");
    let t = the_turn(&out.unwrap());
    let trace = t["trace"].as_array().cloned().unwrap_or_default();
    assert!(trace.iter().any(|l| l["tool"] == "run_graph" && l["outcome"] == "refused"), "the graph outside its nodes is refused: {t}");
    let second = bodies.get(1).cloned().unwrap_or(Value::Null).to_string();
    assert!(second.contains("RhaiNode") && second.contains("graph_nodes"), "the refusal names the node and the role's nodes: {second}");
}
