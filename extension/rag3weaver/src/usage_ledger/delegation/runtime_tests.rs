use super::*;
use crate::llm::{CallbackLlm, Finish, GenOptions, Llm, StringSink, Turn, Usage};
use serde_json::json;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

fn fixture() -> (
    tempfile::TempDir,
    Arc<Ledger>,
    Arc<AtomicUsize>,
    super::super::MeteredLlm,
) {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("prices.json");
    std::fs::write(&p, json!({"currency":"USD","monthly_cap":1000,"prices":{"paid":[{"from":"2020-01-01","input":0,"output":1}]}}).to_string()).unwrap();
    let ledger = Arc::new(Ledger::new(d.path().join("usage"), p));
    let count = Arc::new(AtomicUsize::new(0));
    let seen = count.clone();
    let raw = Arc::new(CallbackLlm::new(
        "paid",
        8192,
        move |_: &[Turn], _: &GenOptions, _: &mut dyn crate::llm::TokenSink| {
            seen.fetch_add(1, Ordering::SeqCst);
            Ok((
                Finish::eos(),
                Usage {
                    completion_tokens: 10,
                    ..Default::default()
                },
            ))
        },
    ));
    let model = super::super::MeteredLlm::new(raw, ledger.clone(), "paid", "fixture", false);
    (d, ledger, count, model)
}
fn root(cap: f64) -> Scope {
    Scope::root(
        Caller {
            agent: "parent-agent".into(),
            session: "host-task".into(),
            run: "parent-run".into(),
            human: false,
        },
        Limits {
            max_depth: 1,
            max_usd: cap,
            timeout: Duration::from_secs(60),
        },
    )
    .unwrap()
}
fn call(model: &dyn Llm, n: usize) -> Result<(Finish, Usage), crate::llm::LlmError> {
    model.generate(
        &[Turn::user("hello")],
        &GenOptions {
            max_tokens: n,
            ..Default::default()
        },
        &mut StringSink::default(),
    )
}
#[test]
fn a_metered_child_call_reaches_its_parent_once_with_its_real_identity() {
    let (_d, l, count, m) = fixture();
    let parent = root(1.0);
    let child = parent
        .child("analyst", "child-run", parent.limits().clone())
        .unwrap();
    {
        let _scope = child.enter();
        call(&m, 20).unwrap();
    }
    let (lines, bad) = l.lines(&super::super::utc_day(super::super::now_secs())[..7]);
    assert!(bad.is_empty());
    assert_eq!(lines.len(), 2);
    assert_eq!(count.load(Ordering::SeqCst), 1);
    assert_eq!(lines[0].ancestor_runs, ["parent-run"]);
    assert_eq!(lines[0].caller, lines[1].caller);
    assert_eq!(lines[0].caller.agent, "analyst");
    assert!((parent.spending(&l).unwrap() - 0.00001).abs() < 1e-12);
}
#[test]
fn a_metered_call_refuses_the_scope_cap_before_the_callback() {
    let (_d, l, count, m) = fixture();
    let parent = root(0.0);
    let _scope = parent.enter();
    assert!(call(&m, 20).is_err(), "B2 cap must refuse");
    assert_eq!(count.load(Ordering::SeqCst), 0);
    assert!(l
        .lines(&super::super::utc_day(super::super::now_secs())[..7])
        .0
        .is_empty());
}
#[test]
fn a_bounded_call_reserves_max_tokens_even_after_a_small_observation() {
    let (_d, _l, count, m) = fixture();
    call(&m, 10).unwrap();
    let parent = root(0.00002);
    let _scope = parent.enter();
    assert!(
        call(&m, 100).is_err(),
        "history must not weaken the B2 upper bound"
    );
    assert_eq!(count.load(Ordering::SeqCst), 1);
}
#[test]
fn an_expired_scope_admits_no_model_callback() {
    let (_d, _l, count, m) = fixture();
    let mut parent = root(1.0);
    parent.deadline = Instant::now() - Duration::from_secs(1);
    let _scope = parent.enter();
    assert!(call(&m, 20).is_err());
    assert_eq!(count.load(Ordering::SeqCst), 0);
}

#[test]
fn a_bound_auxiliary_keeps_its_controller_across_a_graph_thread() {
    let (_d, l, count, m) = fixture();
    let parent = root(1.0);
    let bound = parent.bind_model(Arc::new(m));
    std::thread::spawn(move || call(bound.as_ref(), 20).unwrap())
        .join()
        .unwrap();
    let (lines, bad) = l.lines(&super::super::utc_day(super::super::now_secs())[..7]);
    assert!(bad.is_empty());
    assert_eq!(count.load(Ordering::SeqCst), 1);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].caller, *parent.caller());
    assert_eq!(lines[1].caller, *parent.caller());
    assert!((parent.spending(&l).unwrap() - 0.00001).abs() < 1e-12);
}

#[test]
fn a_bound_auxiliary_cannot_escape_its_controller_cap_on_another_thread() {
    let (_d, l, count, m) = fixture();
    let parent = root(0.0);
    let bound = parent.bind_model(Arc::new(m));
    assert!(std::thread::spawn(move || call(bound.as_ref(), 20))
        .join()
        .unwrap()
        .is_err());
    assert_eq!(count.load(Ordering::SeqCst), 0);
    assert!(l
        .lines(&super::super::utc_day(super::super::now_secs())[..7])
        .0
        .is_empty());
}
