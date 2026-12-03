use super::*;
use crate::usage_ledger::{utc_day, now_secs};
use serde_json::json;
use std::sync::{Arc, Barrier};

const SLUG: &str = "b2-synthetic";
fn limits(cap: f64) -> Limits { Limits { max_depth: 1, max_usd: cap, timeout: Duration::from_secs(60) } }
fn caller(session: &str, run: &str) -> Caller { Caller { agent: "orchestrator".into(), session: session.into(), run: run.into(), human: false } }
fn root(cap: f64) -> Scope { Scope::root(caller("team", "parent"), limits(cap)).unwrap() }
fn fixture() -> (tempfile::TempDir, Arc<Ledger>) {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("prices.json");
    std::fs::write(&p, json!({"currency":"USD","monthly_cap":1000,"free_private_hosts":true,
        "prices":{SLUG:[{"from":"2020-01-01","input":0,"output":1}]}}).to_string()).unwrap();
    let l = Arc::new(Ledger::new(d.path().join("usage"), p));
    (d, l)
}
fn tokens(output: u64) -> Tokens { Tokens { output, ..Default::default() } }
fn near(actual: f64, expected: f64) { assert!((actual-expected).abs()<1e-9, "{actual} != {expected}"); }
fn month() -> String { utc_day(now_secs())[..7].to_string() }

#[test]
fn a_child_keeps_its_identity_and_its_cost_reaches_the_parent_once() {
    let (_d, l) = fixture();
    let parent = root(1.0);
    let child = parent.child("analyst", "child", limits(0.5)).unwrap();
    assert_eq!(child.caller().session, "team");
    assert_eq!(child.caller().run, "child");
    assert_eq!(child.ancestor_runs(), ["parent"]);
    let r = child.reserve(&l, SLUG, "synthetic", false, tokens(60_000), false).unwrap();
    l.settle(&r, Some(tokens(40_000))).unwrap();
    let (lines, bad) = l.lines(&month());
    assert!(bad.is_empty());
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].id, lines[1].id);
    for line in &lines {
        assert_eq!(serde_json::to_value(line).unwrap()["ancestor_runs"], json!(["parent"]), "durable ancestry");
        assert_eq!(line.caller.run, "child");
    }
    near(child.spending(&l).unwrap(), 0.04);
    near(parent.spending(&l).unwrap(), 0.04);
}

#[test]
fn siblings_share_the_parent_cap_before_any_synthetic_action() {
    let (_d, l) = fixture();
    let p = root(0.1);
    let a = p.child("analyst", "a", limits(0.1)).unwrap();
    let b = p.child("reviewer", "b", limits(0.1)).unwrap();
    a.reserve(&l, SLUG, "synthetic", false, tokens(60_000), false).unwrap();
    let mut actions = 0;
    if b.reserve(&l, SLUG, "synthetic", false, tokens(60_000), false).is_ok() { actions += 1; }
    assert_eq!(actions, 0, "the parent cap refuses before the action");
    assert_eq!(l.lines(&month()).0.len(), 1, "no second reservation");
}

#[test]
fn a_childs_own_cap_refuses_under_a_parent_with_room() {
    let (_d, l) = fixture();
    let c = root(1.0).child("analyst", "child", limits(0.02)).unwrap();
    assert!(c.reserve(&l, SLUG, "synthetic", false, tokens(30_000), false).is_err(), "child cap");
    assert!(l.lines(&month()).0.is_empty());
}

#[test]
fn concurrent_children_cannot_both_reserve_the_parents_remaining_budget() {
    let (_d, l) = fixture();
    let p = root(0.1);
    let barrier = Arc::new(Barrier::new(2));
    let threads: Vec<_> = ["a", "b"].into_iter().map(|name| {
        let c = p.child("analyst", name, limits(0.1)).unwrap();
        let (l, b) = (l.clone(), barrier.clone());
        std::thread::spawn(move || { b.wait(); c.reserve(&l, SLUG, "synthetic", false, tokens(60_000), false).is_ok() })
    }).collect();
    let passed = threads.into_iter().map(|t| t.join().unwrap()).filter(|p| *p).count();
    assert_eq!(passed, 1, "admission and append share the lock");
}

#[test]
fn missing_usage_keeps_the_bound_and_a_settle_is_not_counted_twice() {
    let (_d, l) = fixture();
    let p = root(1.0);
    let c = p.child("analyst", "child", limits(1.0)).unwrap();
    let r = c.reserve(&l, SLUG, "synthetic", false, tokens(60_000), false).unwrap();
    l.settle(&r, None).unwrap();
    near(p.spending(&l).unwrap(), 0.06);
    let r = c.reserve(&l, SLUG, "synthetic", false, tokens(50_000), false).unwrap();
    l.settle(&r, Some(tokens(20_000))).unwrap();
    near(p.spending(&l).unwrap(), 0.08);
}

#[test]
fn other_sessions_and_runs_do_not_pollute_the_parent_budget() {
    let (_d, l) = fixture();
    let p = root(1.0);
    l.record(SLUG, "synthetic", false, tokens(700_000), &caller("other", "parent"), false).unwrap();
    l.record(SLUG, "synthetic", false, tokens(500_000), &caller("team", "unrelated"), false).unwrap();
    p.reserve(&l, SLUG, "synthetic", false, tokens(20_000), false).unwrap();
    near(p.spending(&l).unwrap(), 0.02);
}

#[test]
fn depth_widening_cycles_empty_ids_and_human_exemption_are_refused() {
    let p = root(1.0);
    let c = p.child("analyst", "child", limits(0.1)).unwrap();
    assert!(c.child("other", "grandchild", limits(0.1)).is_err(), "max_depth=1");
    assert!(p.child("analyst", "wide", limits(2.0)).is_err(), "max_usd cannot widen");
    let mut wide = limits(0.1); wide.max_depth = 2;
    assert!(p.child("analyst", "wide", wide).is_err(), "max_depth cannot widen");
    assert!(p.child("analyst", "parent", limits(0.1)).is_err(), "cycle");
    assert!(p.child("", "child", limits(0.1)).is_err(), "empty agent");
    assert!(Scope::root(caller("", "parent"), limits(0.1)).is_err(), "empty session");
    let mut human = caller("team", "parent"); human.human = true;
    assert!(Scope::root(human, limits(0.1)).is_err(), "no human exemption for delegated calls");
}

#[test]
fn a_child_inherits_the_deadline_and_expiration_refuses_without_sleep() {
    let now = Instant::now();
    let p = Scope::root_at(caller("team", "parent"), limits(1.0), now).unwrap();
    let c = p.child_at("analyst", "child", limits(0.5), now+Duration::from_secs(30)).unwrap();
    assert!(c.deadline() <= p.deadline(), "no reset of the parents deadline");
    assert!(c.check_at(now+Duration::from_secs(60)).is_err(), "expired");
    assert!(p.child_at("analyst", "late", limits(0.5), now+Duration::from_secs(61)).is_err());
}

#[test]
fn invalid_limits_are_refused_before_any_reservation() {
    for n in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(Scope::root(caller("team", "parent"), limits(n)).is_err(), "invalid max_usd {n}");
    }
    let mut z = limits(1.0); z.timeout = Duration::ZERO;
    assert!(Scope::root(caller("team", "parent"), z).is_err(), "zero timeout");
}

#[test]
fn private_addresses_still_cost_their_tariff_for_the_resource_cap() {
    let (_d, l) = fixture();
    let p = root(0.02);
    assert!(p.reserve(&l, SLUG, "http://127.0.0.1:1", true, tokens(30_000), false).is_err(), "private is not zero resource cost");
}

#[test]
fn corrupt_lines_and_unknown_prices_refuse_instead_of_costing_zero() {
    let (_d, l) = fixture();
    let p = root(1.0);
    assert!(p.reserve(&l, "unpriced-b2", "synthetic", false, tokens(1), false).is_err());
    std::fs::create_dir_all(&l.dir).unwrap();
    std::fs::write(l.month_path(&month()), "not a ledger line\n").unwrap();
    assert!(p.reserve(&l, SLUG, "synthetic", false, tokens(1), false).is_err(), "corrupt ledger is not zero");
}

#[test]
fn a_run_keeps_its_budget_across_months_and_a_recreated_scope() {
    let (_d, l) = fixture();
    let p = root(0.1);
    p.reserve_on(&l, "2026-11-30".into(), SLUG, "synthetic", false, tokens(60_000), false).unwrap();
    let again = root(0.1);
    near(again.spending(&l).unwrap(), 0.06);
    assert!(again.reserve_on(&l, "2026-12-01".into(), SLUG, "synthetic", false, tokens(60_000), false).is_err(), "no month reset");
}

#[test]
fn an_abandoned_reservation_keeps_its_resource_budget() {
    let (_d, l) = fixture();
    let p = root(1.0);
    p.reserve(&l, SLUG, "synthetic", false, tokens(60_000), false).unwrap();
    let (lines, _) = l.lines(&month());
    let mut line = serde_json::to_value(&lines[0]).unwrap();
    line["pid"] = json!(u32::MAX);
    std::fs::write(l.month_path(&month()), format!("{}\n", line)).unwrap();
    near(p.spending(&l).unwrap(), 0.06);
}

#[test]
fn ordinary_calls_and_old_lines_keep_their_ledger_contract() {
    let (_d, l) = fixture();
    let r = l.reserve(SLUG, "synthetic", false, tokens(50_000), &caller("ordinary", "run"), false).unwrap();
    l.settle(&r, Some(tokens(20_000))).unwrap();
    let (lines, _) = l.lines(&month());
    assert!(serde_json::to_value(&lines[0]).unwrap().get("ancestor_runs").is_none());
    let prices = Prices::in_force(&l.prices_path).unwrap();
    near(l.spent(&prices, &month()).total, 0.02);
}

#[test]
fn a_usd_budget_refuses_a_different_currency_without_conversion() {
    let (_d, l) = fixture();
    let mut prices: serde_json::Value = serde_json::from_slice(&std::fs::read(&l.prices_path).unwrap()).unwrap();
    prices["currency"] = json!("EUR");
    std::fs::write(&l.prices_path, prices.to_string()).unwrap();
    assert_eq!(Prices::in_force(&l.prices_path).unwrap().currency, "EUR");
    let error = root(1.0).reserve(&l, SLUG, "synthetic", false, tokens(1), false).unwrap_err();
    assert!(error.contains("USD"), "{error}");
}

#[test]
fn a_delegated_line_refuses_instead_of_truncating_its_identity() {
    let (_d, l) = fixture();
    let c = Caller { agent: "a".repeat(1300), session: "s".repeat(1300), run: "r".repeat(1300), human: false };
    let p = Scope::root(c, limits(1.0)).unwrap();
    assert!(p.reserve(&l, SLUG, "synthetic", false, tokens(1), false).is_err(), "no identity truncation");
    assert!(l.lines(&month()).0.is_empty());
}

#[test]
fn a_settle_cannot_detach_a_childs_cost_from_its_parent() {
    let (_d, l) = fixture();
    let p = root(1.0);
    let c = p.child("analyst", "child", limits(0.5)).unwrap();
    let r = c.reserve(&l, SLUG, "synthetic", false, tokens(60_000), false).unwrap();
    l.settle(&r, Some(tokens(40_000))).unwrap();
    let (lines, _) = l.lines(&month());
    let first = serde_json::to_string(&lines[0]).unwrap();
    let mut settle = serde_json::to_value(&lines[1]).unwrap();
    settle["ancestor_runs"] = json!([]);
    std::fs::write(l.month_path(&month()), format!("{first}\n{settle}\n")).unwrap();
    assert!(p.spending(&l).is_err(), "a mismatched settle must not make the parents cost vanish");
}

#[test]
fn an_ambiguous_reservation_pair_is_refused_not_counted_as_available_budget() {
    for duplicate in [true, false] {
        let (_d, l) = fixture();
        let p = root(1.0);
        p.reserve(&l, SLUG, "synthetic", false, tokens(60_000), false).unwrap();
        let (lines, _) = l.lines(&month());
        let row = serde_json::to_string(&lines[0]).unwrap();
        let text = if duplicate { format!("{row}\n{row}\n") } else {
            let mut settle = serde_json::to_value(&lines[0]).unwrap();
            settle["kind"] = json!("settle");
            format!("{settle}\n")
        };
        std::fs::write(l.month_path(&month()), text).unwrap();
        assert!(p.spending(&l).is_err(), "duplicate reserve={duplicate}: ambiguity is not usable budget");
    }
}
