use std::sync::Arc;

use serde_json::{json, Value};

use crate::dataflow::background::{Registry, BACKGROUND_SERVICE};
use crate::dataflow::node::NodeContext;
use crate::dataflow::port::PortValue;

fn plan(fingerprint: &str) -> Value {
    json!({"changes": [{"kind": "added", "key": "CNAME nect4r"}], "fingerprint": fingerprint, "nothing_to_do": false})
}

/// A question opened, answered as given (or left to its delay), then the gate run on `asked` and `fresh`.
fn gate(answer: Option<(Value, Value)>, asked: &str, fresh: &str, registry: &Arc<Registry>, handle: &str) -> Result<(), String> {
    if let Some((value, by)) = answer {
        registry.answer_by(handle, value, by)?;
    }
    let mut services = crate::dataflow::ServiceRegistry::new();
    services.register(BACKGROUND_SERVICE, registry.clone());
    let mut ctx = NodeContext::with_services(Arc::new(services));
    ctx.set_input("handle", PortValue::new(json!(handle)));
    ctx.set_input("asked", PortValue::new(plan(asked)));
    ctx.set_input("fresh", PortValue::new(plan(fresh)));
    let mut nodes = crate::dataflow::node_registry::NodeRegistry::new();
    crate::dataflow::node_factories::register_builtins(&mut nodes);
    let mut node = nodes.create("AccordGateNode", "gate", &json!({}))?;
    node.execute(&mut ctx)
}

fn opened() -> (Arc<Registry>, String) {
    let r = Arc::new(Registry::default());
    let h = r.open_question("accord", None, "Apply this plan? fingerprint f1");
    (r, h)
}

const HUMAN: fn() -> Value = || json!({"kind": "human", "client": "ide"});

#[test]
fn a_human_yes_on_this_plan_lets_it_through_once() {
    let (r, h) = opened();
    gate(Some((json!("yes"), HUMAN())), "f1", "f1", &r, &h).expect("a person's yes, the same plan");
    let e = gate(None, "f1", "f1", &r, &h).unwrap_err();
    assert!(e.contains("already let an application through"), "an accord serves once: {e}");
}

#[test]
fn an_agents_yes_applies_nothing() {
    let (r, h) = opened();
    let e = gate(Some((json!("yes"), json!({"kind": "agent", "client": "answer_question"}))), "f1", "f1", &r, &h).unwrap_err();
    assert!(e.contains("not a person's"), "{e}");
    let (r, h) = opened();
    r.answer(&h, json!("yes")).unwrap();
    let e = gate(None, "f1", "f1", &r, &h).unwrap_err();
    assert!(e.contains("not a person's"), "an answer without its author is no person's: {e}");
}

#[test]
fn a_yes_to_another_plan_or_a_state_that_moved_applies_nothing() {
    let (r, h) = opened();
    let e = gate(Some((json!("yes"), HUMAN())), "f1", "f2", &r, &h).unwrap_err();
    assert!(e.contains("not the plan accorded") && e.contains("plan again"), "{e}");
}

#[test]
fn a_passed_delay_or_a_no_applies_nothing() {
    let (r, h) = opened();
    r.close_unanswered(&h, Some(json!("yes")));
    let e = gate(None, "f1", "f1", &r, &h).unwrap_err();
    assert!(e.contains("nothing is applied"), "a default, even yes, grants nothing: {e}");
    let (r, h) = opened();
    let e = gate(Some((json!("no"), HUMAN())), "f1", "f1", &r, &h).unwrap_err();
    assert!(e.contains("the answer was « no »"), "{e}");
}

#[test]
fn an_accord_is_a_question_in_a_dry_run() {
    let mut nodes = crate::dataflow::node_registry::NodeRegistry::new();
    crate::dataflow::node_factories::register_builtins(&mut nodes);
    assert_eq!(nodes.dry_run("AccordGateNode", &json!({})), Some(crate::dataflow::node_registry::DryRun::Effect("question")));
}
