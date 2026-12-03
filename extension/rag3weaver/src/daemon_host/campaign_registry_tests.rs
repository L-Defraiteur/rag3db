use super::*;
use crate::llm::{GenOptions, StringSink, Turn};
use crate::usage_ledger::delegation::{Limits, Scope};
use crate::usage_ledger::{Caller, Prices};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

fn day() -> String {
    crate::usage_ledger::utc_day(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64,
    )
}
fn opening() -> Opening {
    Opening {
        day: day(),
        upper_spent: 2.0,
        upper_held: 1.0,
        exclusive: true,
    }
}
fn source() -> ModelSource {
    serde_json::from_value(json!({"access":"compatible","provider":"vertex","name":"demo-deepseek-analyste","model":MODEL,"params":{"project":"lr-hub-472010","location":"global"},"reasoning":"medium","reasoning_param":"reasoning_effort","request_extras":[],"context_tokens":32768})).unwrap()
}
fn prices(cap: f64) -> Value {
    json!({"currency":"USD","monthly_cap":10,"daily_cap":cap,"free_private_hosts":false,"prices":{MODEL:[{"from":"2026-01-01","input":0.3,"cache_write":0.3,"cache_read":0.03,"output":1.2}]}})
}
fn fixture(cap: f64, opening: Option<Opening>) -> (tempfile::TempDir, Campaign) {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("prices.json"), prices(cap).to_string()).unwrap();
    let c = Campaign::new(d.path(), opening);
    (d, c)
}
fn server() -> super::super::fake_sse::FakeServer {
    use super::super::fake_sse::{FakeServer, Reply};
    FakeServer::start_sequence(vec![Reply::Sse {frames:vec![
        json!({"choices":[{"index":0,"delta":{"content":"A17"},"finish_reason":null}]}).to_string(),
        json!({"choices":[{"index":0,"delta":{},"finish_reason":"stop"}]}).to_string(),
        json!({"choices":[],"usage":{"prompt_tokens":100,"completion_tokens":10,"prompt_tokens_details":{"cached_tokens":20}}}).to_string()
    ]}])
}
fn connector(url: String, count: Arc<AtomicUsize>) -> Vertex {
    Arc::new(move |project, location, model| {
        assert_eq!(
            (project, location, model),
            ("lr-hub-472010", "global", MODEL)
        );
        count.fetch_add(1, Ordering::SeqCst);
        Ok(OpenAiLlm::new(url.clone(), model))
    })
}
fn root() -> Scope {
    Scope::root(
        Caller {
            agent: "demo-parent".into(),
            session: "demo-campaign-test".into(),
            run: "campaign-parent".into(),
            human: false,
        },
        Limits {
            max_depth: 1,
            max_usd: 0.1,
            timeout: Duration::from_secs(30),
        },
    )
    .unwrap()
}
fn call(m: &dyn Llm) -> Result<(), String> {
    m.generate(
        &[Turn::user("Which order is ready?")],
        &GenOptions {
            max_tokens: 512,
            ..Default::default()
        },
        &mut StringSink::default(),
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}
#[test]
fn unknown_inventory_refuses_before_constructing_the_vertex_client() {
    let (_d, c) = fixture(7.0, None);
    let s = server();
    let n = Arc::new(AtomicUsize::new(0));
    let m = c
        .model(&source(), connector(s.url.clone(), n.clone()))
        .unwrap();
    let scope = root();
    let _entered = scope.enter();
    let result = call(m.as_ref());
    super::super::write_refusal(
        "campaign-unknown",
        json!({"error":result.as_ref().err(),"constructors":n.load(Ordering::SeqCst),"http_connections":s.connections.load(Ordering::SeqCst)}),
    );
    assert!(result.is_err(), "UNKNOWN is not an empty opening balance");
    assert_eq!(n.load(Ordering::SeqCst), 0);
    assert_eq!(s.connections.load(Ordering::SeqCst), 0);
}
#[test]
fn a_full_ten_dollar_prospective_cap_cannot_erase_the_known_opening() {
    let (_d, c) = fixture(10.0, Some(opening()));
    let s = server();
    let n = Arc::new(AtomicUsize::new(0));
    let m = c
        .model(&source(), connector(s.url.clone(), n.clone()))
        .unwrap();
    let scope = root();
    let _entered = scope.enter();
    let result = call(m.as_ref());
    super::super::write_refusal(
        "campaign-opening-cap",
        json!({"error":result.as_ref().err(),"constructors":n.load(Ordering::SeqCst),"http_connections":s.connections.load(Ordering::SeqCst),"opening_upper_spent":2,"opening_upper_held":1}),
    );
    assert!(
        result.is_err(),
        "prospective allowance must be 7, not a new 10"
    );
    assert_eq!(n.load(Ordering::SeqCst), 0);
    assert_eq!(s.connections.load(Ordering::SeqCst), 0);
}
#[test]
fn explicit_campaign_meter_prices_the_local_vertex_double_and_ancestry_once() {
    let (_d, c) = fixture(7.0, Some(opening()));
    let s = server();
    let n = Arc::new(AtomicUsize::new(0));
    let m = c
        .model(&source(), connector(s.url.clone(), n.clone()))
        .unwrap();
    let parent = root();
    let child = parent
        .child("analyste", "campaign-child", parent.limits().clone())
        .unwrap();
    {
        let _entered = child.enter();
        call(m.as_ref()).unwrap();
    }
    let ledger = c.ledger();
    let p = Prices::load(&ledger.prices_path).unwrap();
    let (lines, bad) = ledger.lines(&day()[..7]);
    assert!(bad.is_empty());
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].id, lines[1].id);
    assert_eq!(lines[0].caller.agent, "analyste");
    assert_eq!(lines[0].ancestor_runs, vec!["campaign-parent"]);
    let cost = ledger.spent_on_day(&p, &day());
    assert!(
        (cost - 0.0000366).abs() < 1e-12,
        "actual cached/input/output tariff: {cost}"
    );
    assert!((parent.spending(&ledger).unwrap() - cost).abs() < 1e-12);
    assert_eq!(n.load(Ordering::SeqCst), 1);
    assert_eq!(s.connections.load(Ordering::SeqCst), 1);
    super::super::write_refusal(
        "campaign-tariff",
        json!({"local_only":true,"constructors":1,"http_connections":1,"cost":cost,"lines":lines,"prospective_cap":7}),
    );
}
#[test]
fn prospective_real_path_is_explicit_and_never_initialized_by_lookup() {
    let c = Campaign::real_pending();
    let l = c.ledger();
    assert_eq!(l.dir, std::path::Path::new(REAL_BASE).join("usage"));
    assert_eq!(
        l.prices_path,
        std::path::Path::new(REAL_BASE).join("prices.json")
    );
}
