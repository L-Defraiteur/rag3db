//! The witness of the lot `judge-tunable-in-rust` (28 November 2026, Lucie): the lot judge has a rule for a tunable
//! behaviour written in Rust where a table or a declared graph would let it be set without a build.
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use crate::dataflow::graph_tool::{execute_definition, GraphTool, NodeTypePolicy};
use crate::dataflow::llm_nodes::LLM_SERVICE;
use crate::dataflow::{NodeRegistry, ServiceRegistry};
use crate::llm::{CallbackLlm, Finish, GenOptions, Llm, TokenSink, Turn, Usage};

const DIFF: &str = "diff --git a/src/decide.rs b/src/decide.rs
--- a/src/decide.rs
+++ b/src/decide.rs
@@ -1,2 +1,3 @@
 fn decide(score: f64) -> bool {
+    if score > 0.5 { return true; }
";

/// **The rule `tunable_behaviour_in_rust` is in the judge's rules and reaches its model**: it names what it looks for
/// (a threshold, a policy, an order of steps, a choice between branches) and what it leaves alone (transport, streams,
/// locks, parser, performance, type checks: Lucie's frontier of 20 November), and asks for `file:line` and what would
/// be declarative.
#[test]
fn the_judge_has_a_rule_for_a_tunable_behaviour_written_in_rust() {
    let rules: Value = serde_json::from_str(include_str!("../templates/pusher/judge_rules.json")).unwrap();
    let rule = rules["rules"].as_array().unwrap().iter().find(|r| r["id"] == "tunable_behaviour_in_rust").expect("the rule tunable_behaviour_in_rust");
    let question = rule["question"].as_str().unwrap();
    for word in ["threshold", "policy", "order", "table", "graph", "without a build"] {
        assert!(question.contains(word), "the question names « {word} »: {question}");
    }
    let leaves = rule["not_violations"].to_string();
    for word in ["transport", "lock", "parser", "performance", "type"] {
        assert!(leaves.contains(word), "it leaves the plumbing alone (« {word} »): {leaves}");
    }

    let mut nodes = NodeRegistry::new();
    crate::dataflow::node_factories::register_builtins(&mut nodes);
    let graph = GraphTool::from_mermaid(include_str!("../templates/pusher/judge.mmd")).and_then(|g| g.bind(&nodes)).expect("the judge's graph binds");
    let seen: Arc<Mutex<String>> = Arc::default();
    let s = seen.clone();
    let llm: Arc<dyn Llm> = Arc::new(CallbackLlm::new("judge-witness", 100_000, move |turns: &[Turn], _: &GenOptions, sink: &mut dyn TokenSink| {
        *s.lock().unwrap() = format!("{turns:?}");
        sink.on_token(&json!({ "findings": [], "summary": "clean" }).to_string());
        sink.on_finish(&Finish::eos());
        Ok((Finish::eos(), Usage::default()))
    }));
    let mut services = ServiceRegistry::new();
    services.register(LLM_SERVICE, llm);
    let def = graph.instantiate(&json!({ "lot": { "diff": DIFF, "agents_md": "", "rules": rules["rules"] } })).unwrap();
    execute_definition(&def, &nodes, Arc::new(services), &NodeTypePolicy::All, graph.result()).expect("the graph runs");
    assert!(seen.lock().unwrap().contains("tunable_behaviour_in_rust"), "the rule reaches the model");
}
