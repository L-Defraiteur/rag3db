//! **A spending in the very second of the journal's instant is since it** (30 Nov 2026: a ledger line is dated to the
//! second, the instant to the millisecond; a task played in under a second lost its spending from the journal). With
//! hours set by hand, never by the machine's speed: the instant is `s + 500 ms`; a call dated `s` (at 200 ms, before
//! the instant to the millisecond) counts; a call dated `s − 1` does not. By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::hote;
use super::*;

#[test]
fn a_spending_in_the_very_second_of_the_instant_is_since_it() {
    let d = tempfile::tempdir().unwrap();
    let host = Arc::new(hote(d.path(), Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Err("no model".into()) })));
    std::fs::write(d.path().join("prices.json"), r#"{"currency":"USD","monthly_cap":100,"prices":{"paid":[{"from":"2026-01-01","input":1,"output":1}]}}"#).unwrap();
    let usage = d.path().join("usage");
    let ledger = crate::usage_ledger::Ledger::new(usage.clone(), d.path().join("prices.json"));
    ledger.record("paid", "vertex", false, crate::usage_ledger::Tokens { input: 1_000_000, ..Default::default() }, &crate::usage_ledger::Caller::default(), false).unwrap();
    // The call just recorded, as a model: its lines rewritten at hours set by hand, in their month's file alone.
    let s: i64 = 1_796_040_000;
    let day = crate::usage_ledger::utc_day(s);
    let month = &day[..7];
    let recorded: Vec<Value> = std::fs::read_dir(&usage)
        .unwrap()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "jsonl"))
        .flat_map(|e| std::fs::read_to_string(e.path()).unwrap().lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).collect::<Vec<_>>())
        .collect();
    for e in std::fs::read_dir(&usage).unwrap().flatten() {
        if e.path().extension().is_some_and(|x| x == "jsonl") {
            std::fs::remove_file(e.path()).unwrap();
        }
    }
    let mut lines = String::new();
    for (secs, millis, tag) in [(s, 200, "same"), (s - 1, 900, "before")] {
        for l in &recorded {
            let mut l = l.clone();
            l["t"] = json!(crate::host_log::format_iso(secs, millis, 0));
            l["day"] = json!(crate::usage_ledger::utc_day(secs));
            l["id"] = json!(format!("{}-{tag}", l["id"].as_str().unwrap_or_default()));
            lines.push_str(&format!("{l}\n"));
        }
    }
    std::fs::write(usage.join(format!("{month}.jsonl")), lines).unwrap();

    let instant = s as u64 * 1000 + 500;
    let j = host.journal(Some(instant), "lucie", &ledger);
    assert!((j["cost"]["amount"].as_f64().unwrap_or(0.0) - 1.0).abs() < 1e-6, "the call of the very second counts, the one before does not: {}", j["cost"]);
    let spent = j["lines"].as_array().into_iter().flatten().filter(|l| l["kind"] == "dépense").count();
    assert_eq!(spent, 1, "one spending line: {j:#}");
}
