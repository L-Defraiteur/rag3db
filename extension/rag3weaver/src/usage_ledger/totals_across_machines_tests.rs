//! **The ledgers of every machine, summed by day and by model** (29 Nov 2026: Google's invoice counted 10 to 20 % more
//! input and cache than the tablet's ledger; the calls of the test hosts, of the sessions without a host and of
//! luciepc were in ledgers of their own). Each ledger is read as it is (its settles, its open reservations, its stale
//! ones set aside), priced by one table, and summed by day and by model, each machine's share said. A module of its own.

use super::*;

fn ledger_at(dir: &std::path::Path, prices: &std::path::Path) -> Ledger {
    Ledger::new(dir.to_path_buf(), prices.to_path_buf())
}

#[test]
fn the_ledgers_of_every_machine_sum_by_day_and_model_each_machines_share_said() {
    let d = tempfile::tempdir().unwrap();
    let prices = d.path().join("prices.json");
    std::fs::write(&prices, r#"{"currency":"USD","monthly_cap":100,"prices":{"paid":[{"from":"2026-01-01","input":1,"output":1}]}}"#).unwrap();
    let tablette = ledger_at(&d.path().join("tablette"), &prices);
    let luciepc = ledger_at(&d.path().join("luciepc"), &prices);
    let k = |input: u64| Tokens { input, output: 0, ..Default::default() };
    tablette.record("paid", "vertex", false, k(1_000_000), &Caller::default(), false).unwrap();
    luciepc.record("paid", "vertex", false, k(500_000), &Caller::default(), false).unwrap();
    luciepc.record("paid", "vertex", false, k(500_000), &Caller::default(), false).unwrap();
    let month = utc_day(now_secs())[..7].to_string();
    let day = utc_day(now_secs());
    let t = totals_across(&[("tablette".into(), d.path().join("tablette")), ("luciepc".into(), d.path().join("luciepc"))], &prices, &month).unwrap();
    let row = t["days"][&day]["paid"].clone();
    assert_eq!(row["input"], serde_json::json!(2_000_000), "the day's input of the model, every machine summed: {t}");
    assert_eq!(row["calls"], serde_json::json!(3), "{row}");
    assert_eq!(row["cost"], serde_json::json!(2.0), "{row}");
    assert_eq!(row["machines"]["luciepc"]["input"], serde_json::json!(1_000_000), "each machine's share: {row}");
    assert_eq!(row["machines"]["tablette"]["calls"], serde_json::json!(1), "{row}");
}
