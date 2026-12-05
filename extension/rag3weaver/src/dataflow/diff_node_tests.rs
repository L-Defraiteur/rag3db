use serde_json::{json, Value};

use super::plan;

fn identity() -> Vec<String> {
    vec!["type".into(), "name".into()]
}

fn desired() -> Vec<Value> {
    vec![
        json!({"type": "A", "name": "luciformresearch.com", "content": "198.51.100.7"}),
        json!({"type": "CNAME", "name": "nect4r", "content": "nect4r-landing.pages.dev"}),
    ]
}

fn current() -> Vec<Value> {
    vec![
        json!({"id": "r1", "type": "A", "name": "luciformresearch.com", "content": "76.76.21.21", "ttl": 1}),
        json!({"id": "r2", "type": "TXT", "name": "old", "content": "v=spf1 -all"}),
    ]
}

#[test]
fn a_plan_shows_added_changed_removed_with_their_before() {
    let p = plan(&desired(), &current(), &identity(), &["id".into()], true).unwrap();
    let changes = p["changes"].as_array().unwrap();
    let kinds: Vec<(&str, &str)> = changes.iter().map(|c| (c["kind"].as_str().unwrap(), c["key"].as_str().unwrap())).collect();
    assert_eq!(kinds, [("changed", "A luciformresearch.com"), ("added", "CNAME nect4r"), ("removed", "TXT old")]);
    assert_eq!(changes[0]["fields"], json!(["content"]));
    assert_eq!(changes[0]["before"], json!({"content": "76.76.21.21"}));
    assert_eq!(changes[0]["after"], json!({"content": "198.51.100.7"}));
    assert_eq!(changes[0]["current"]["id"], "r1", "the read item stays at hand for the application");
    assert_eq!(changes[2]["before"]["content"], "v=spf1 -all", "a removal keeps what it removes, for the way back");
    assert_eq!(p["nothing_to_do"], false);
}

#[test]
fn without_prune_what_nobody_declared_is_left_alone() {
    let p = plan(&desired(), &current(), &identity(), &["id".into()], false).unwrap();
    assert!(p["changes"].as_array().unwrap().iter().all(|c| c["kind"] != "removed"), "{p}");
    // A field the host has and the declaration does not say (ttl) is not managed: only content differs.
    assert_eq!(p["changes"][0]["fields"], json!(["content"]));
}

#[test]
fn the_fingerprint_follows_the_plan_and_not_the_order_of_the_items() {
    let a = plan(&desired(), &current(), &identity(), &["id".into()], true).unwrap();
    let mut d = desired();
    d.reverse();
    let mut c = current();
    c.reverse();
    let b = plan(&d, &c, &identity(), &["id".into()], true).unwrap();
    assert_eq!(a["fingerprint"], b["fingerprint"]);
    assert_eq!(a["fingerprint"].as_str().unwrap().len(), 64);
    d[0]["content"] = json!("nect4r-other.pages.dev");
    let other = plan(&d, &c, &identity(), &["id".into()], true).unwrap();
    assert_ne!(a["fingerprint"], other["fingerprint"], "another plan, another fingerprint");
}

#[test]
fn nothing_to_do_is_said_and_a_duplicate_or_missing_identity_is_refused() {
    let read: Vec<Value> = desired().into_iter().map(|mut v| {
        v["id"] = json!("x");
        v
    }).collect();
    let p = plan(&desired(), &read, &identity(), &["id".into()], true).unwrap();
    assert_eq!(p["nothing_to_do"], true);
    assert_eq!(p["changes"], json!([]));
    let mut twice = desired();
    twice.push(desired()[0].clone());
    let e = plan(&twice, &current(), &identity(), &[], false).unwrap_err();
    assert!(e.contains("two declared items are « A luciformresearch.com »"), "{e}");
    let e = plan(&[json!({"type": "A"})], &current(), &identity(), &[], false).unwrap_err();
    assert!(e.contains("declared item 0 has no name"), "{e}");
}

#[test]
fn a_diff_runs_in_a_graph_and_is_played_dry() {
    let mut nodes = crate::dataflow::node_registry::NodeRegistry::new();
    crate::dataflow::node_factories::register_builtins(&mut nodes);
    assert_eq!(nodes.dry_run("DiffNode", &json!({"identity": ["name"]})), Some(crate::dataflow::node_registry::DryRun::Play));
    let mut node = nodes.create("DiffNode", "diff", &json!({"identity": ["type", "name"], "ignore": ["id"]})).unwrap();
    let mut ctx = crate::dataflow::node::NodeContext::new();
    ctx.set_input("desired", crate::dataflow::port::PortValue::new(Value::Array(desired())));
    ctx.set_input("current", crate::dataflow::port::PortValue::new(Value::Array(current())));
    node.execute(&mut ctx).unwrap();
    let out = ctx.drain_outputs();
    let p = out["plan"].downcast::<Value>().unwrap();
    assert_eq!(p["changes"].as_array().unwrap().len(), 2);
}

/// **An identity may reach inside an item** (`/recurring/interval`), and **a declared object is compared as a subset**
/// of the read one: a Stripe price declared by its product, amount, currency and interval is « unchanged » against the
/// price Stripe returns with many more fields; a new amount is a new price, the old one planned away.
#[test]
fn an_identity_may_reach_inside_an_item_and_a_declared_object_is_a_subset() {
    let identity: Vec<String> = ["product", "unit_amount", "currency", "/recurring/interval"].iter().map(|s| s.to_string()).collect();
    let want = |amount: i64| json!({"product": "prod_V", "unit_amount": amount, "currency": "eur", "recurring": {"interval": "month"}, "active": true});
    let read = vec![json!({"id": "price_1", "object": "price", "product": "prod_V", "unit_amount": 2000, "currency": "eur",
                           "recurring": {"interval": "month", "interval_count": 1, "usage_type": "licensed"}, "active": true, "livemode": false})];
    let same = plan(&[want(2000)], &read, &identity, &["id".into()], true).unwrap();
    assert_eq!(same["nothing_to_do"], true, "{same}");
    let more = plan(&[want(2500)], &read, &identity, &["id".into()], true).unwrap();
    let kinds: Vec<&str> = more["changes"].as_array().unwrap().iter().map(|c| c["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds.iter().filter(|k| **k == "added").count(), 1, "{more}");
    assert_eq!(kinds.iter().filter(|k| **k == "removed").count(), 1, "{more}");
}
