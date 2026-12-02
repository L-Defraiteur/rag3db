//! Independent daily demo budget; no provider and no B2 lineage claimed here.
use super::*;
use crate::usage_ledger::{Caller, Ledger, Prices, Tokens};
use std::path::Path;

fn day() -> String {
    crate::usage_ledger::utc_day(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64,
    )
}

fn prices(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        path,
        json!({"currency":"USD","monthly_cap":100,"daily_cap":10,"free_private_hosts":false,
        "about":"synthetic demo only: 0.5 USD per output token, no actual provider", "prices": {
            "scripted-orchestrator":[{"from":"2026-01-01","input":0,"output":500000}],
            "scripted-analyst":[{"from":"2026-01-01","input":0,"output":500000}],
            "scripted-auxiliary":[{"from":"2026-01-01","input":0,"output":500000}]
        }})
        .to_string(),
    )
    .unwrap();
}

fn empty_model() -> ChatModel {
    Arc::new(|_| Err("this persistence witness never asks for a model".into()))
}

#[test]
fn a_demo_ledger_survives_disposable_host_recreation() {
    let d = tempfile::tempdir().unwrap();
    let first = d.path().join("host-a");
    prices(&first.join("prices.json"));
    let host = crate::daemon_host::chat_qui_code::hote(&first, empty_model());
    let caller = Caller {
        agent: "demo-agent-a".into(),
        session: "attempt-a".into(),
        run: "run-a".into(),
        human: false,
    };
    host.ledger()
        .record(
            "scripted-orchestrator",
            "synthetic-bench",
            true,
            Tokens {
                output: 3,
                ..Default::default()
            },
            &caller,
            false,
        )
        .unwrap();
    let before = host.ledger().report(&day()[..7], &day());
    drop(host);
    // These are only this witness's private files; proof of the first call is exported first.
    let second = d.path().join("host-b");
    prices(&second.join("prices.json"));
    let host = crate::daemon_host::chat_qui_code::hote(&second, empty_model());
    let p = Prices::load(&second.join("prices.json")).unwrap();
    let resumed = host.ledger().spent_on_day(&p, &day());
    write_refusal(
        "daily-host-reset",
        json!({"first_report":before,"resumed_spent":resumed,"expected":1.5,"model_calls":0}),
    );
    assert_eq!(
        resumed, 1.5,
        "a fresh disposable host must keep the demo day's spending"
    );
}
