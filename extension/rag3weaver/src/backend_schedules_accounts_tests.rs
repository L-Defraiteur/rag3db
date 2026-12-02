//! **The witnesses of the schedules per account** (3 December 2026, [`crate::schedules`]): a backend in memory whose
//! entity `Account` gives the accounts, the clock given by the witness, the runs in a registry of their own. The
//! graphs return what they were given.
use super::*;
use crate::connection::CypherValue;
use crate::dataflow::background::Registry;
use crate::events::Event;
use jiff::Timestamp;
use std::time::Duration;

/// Returns the account, the occurrence and the month it bills.
const BILL: &str = "%% tool: bill\n%% description: bills an account\n%% param: account any! -- the account\n%% param: scheduled_for any! -- the occurrence\n%% param: period_start any! -- the first day\n%% param: period_end any! -- the last day\n%% result: r.result\ngraph LR\n    r[\"RhaiNode(script='input', inputs='a,s,start,end', a=$account, s=$scheduled_for, start=$period_start, end=$period_end)\"]\n";
/// Returns the account and the occurrence.
const SWEEP: &str = "%% tool: sweep\n%% description: sweeps an account\n%% param: account any! -- the account\n%% param: scheduled_for any! -- the occurrence\n%% result: r.result\ngraph LR\n    r[\"RhaiNode(script='input', inputs='a,s', a=$account, s=$scheduled_for)\"]\n";
/// Fails for its account.
const FAIL: &str = "%% tool: fail\n%% description: fails\n%% param: account any! -- the account\n%% result: r.result\ngraph LR\n    r[\"RhaiNode(script='throw \"boom\"', inputs='a', a=$account)\"]\n";

fn t(s: &str) -> Timestamp {
    s.parse().unwrap_or_else(|e| panic!("{s}: {e}"))
}

fn after(ts: Timestamp, seconds: i64) -> Timestamp {
    Timestamp::from_second(ts.as_second() + seconds).unwrap()
}

/// A backend in memory whose accounts are the entity `Account`, with `schedules`.
fn open(schedules: Value) -> (tempfile::TempDir, Arc<Backend>, Arc<Registry>) {
    let dir = tempfile::tempdir().unwrap();
    let schema = json!({"type": "object", "properties": {
        "key": {"type": "string"}, "state": {"type": "string"}, "timezone": {"type": "string"},
        "billing_day": {"type": "integer"}, "topup": {"type": "string"}}});
    std::fs::write(dir.path().join("account.json"), serde_json::to_vec(&schema).unwrap()).unwrap();
    for (name, sheet) in [("bill", BILL), ("sweep", SWEEP), ("fail", FAIL)] {
        std::fs::write(dir.path().join(format!("{name}.mmd")), sheet).unwrap();
    }
    let m = json!({
        "version": 1, "name": "par-compte", "database": "test.rag3db",
        "embeddings": {"address": "127.0.0.1:1", "model": "toy", "dimensions": 8},
        "vector_extension": vector_extension_of_this_process().unwrap(),
        "entities": {"Account": {"schema": "account.json", "config": {
            "fields": {"key": {"type": "string", "isContent": true}, "state": {"type": "string"}, "timezone": {"type": "string"},
                       "billing_day": {"type": "int64"}, "topup": {"type": "string"}},
            "hashsafe": ["key"], "signals": ["bm25"]}}},
        "tools": {"bill": {"graph": "bill.mmd"}, "sweep": {"graph": "sweep.mmd"}, "fail": {"graph": "fail.mmd"}},
        "schedules": schedules,
    });
    let path = dir.path().join("backend.json");
    std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let b = PreparedBackend::load(&path)
        .unwrap_or_else(|e| panic!("the manifest loads: {e}"))
        .open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None)
        .unwrap_or_else(|e| panic!("the backend opens: {e}"));
    let registry = Arc::new(Registry::new());
    b.set_schedule_registry(registry.clone());
    (dir, Arc::new(b), registry)
}

/// Adds accounts: (key, state, timezone, billing_day, topup).
fn accounts(b: &Backend, rows: &[(&str, &str, &str, i64, &str)]) {
    let records = rows
        .iter()
        .map(|(key, state, tz, day, topup)| {
            BTreeMap::from([
                ("key".to_string(), CypherValue::String(key.to_string())),
                ("state".to_string(), CypherValue::String(state.to_string())),
                ("timezone".to_string(), CypherValue::String(tz.to_string())),
                ("billing_day".to_string(), CypherValue::Int(*day)),
                ("topup".to_string(), CypherValue::String(topup.to_string())),
            ])
        })
        .collect();
    let done = b.catalog.lock().unwrap().ingest_entities("Account", records).expect("the accounts are written");
    assert_eq!(done.failed, 0, "{:?}", done.warnings);
}

fn settled(b: &Backend, registry: &Registry) -> Vec<Value> {
    let t0 = std::time::Instant::now();
    while (b.schedules_queued() != 0 || !registry.alive().is_empty()) && t0.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(b.schedules_queued(), 0, "[check: the-schedule-queue-drains]");
    assert!(registry.alive().is_empty(), "[check: the-scheduled-runs-end]");
    b.schedule_history()
}

fn of(history: &[Value], account: &str) -> Vec<Value> {
    history.iter().filter(|e| e["account"] == account).cloned().collect()
}

fn per_account(extra: Value) -> Value {
    let mut a = json!({"entity": "Account", "id_field": "key", "timezone_field": "timezone"});
    for (k, v) in extra.as_object().unwrap() {
        a[k] = v.clone();
    }
    a
}

/// **(1) Each account's invoice leaves at its own midnight of the 1st**: Tokyo's at 00:00 JST, Paris's at 00:00 CET,
/// neither at the other's; each bills November in its own zone.
#[test]
fn each_account_is_billed_at_its_own_midnight_of_the_first() {
    let (_d, b, registry) = open(json!([{"name": "invoice", "graph": "bill", "at": "00:00", "days_of_month": [1], "per": "account", "accounts": per_account(json!({}))}]));
    accounts(&b, &[("paris", "active", "Europe/Paris", 0, "off"), ("tokyo", "active", "Asia/Tokyo", 0, "off")]);
    b.schedules_due(t("2026-11-30T12:00:00Z"));
    b.schedules_due(t("2026-11-30T15:00:30Z")); // 00:00:30 in Tokyo, the 1st; 16:00 in Paris
    let h = settled(&b, &registry);
    assert_eq!((of(&h, "tokyo").len(), of(&h, "paris").len()), (1, 0), "[check: tokyo-at-its-midnight-not-paris] {h:?}");
    assert_eq!(of(&h, "tokyo")[0]["result"], json!({"a": "tokyo", "s": "2026-11-30T15:00:00Z", "start": "2026-11-01", "end": "2026-11-30"}), "{h:?}");
    b.schedules_due(t("2026-11-30T22:59:00Z"));
    assert_eq!(of(&settled(&b, &registry), "paris").len(), 0, "[check: not-before-paris-midnight]");
    b.schedules_due(t("2026-11-30T23:00:30Z")); // 00:00:30 in Paris, the 1st
    let h = settled(&b, &registry);
    assert_eq!((of(&h, "tokyo").len(), of(&h, "paris").len()), (1, 1), "[check: paris-at-its-midnight] {h:?}");
    let paris = &of(&h, "paris")[0];
    assert_eq!(paris["result"], json!({"a": "paris", "s": "2026-11-30T23:00:00Z", "start": "2026-11-01", "end": "2026-11-30"}), "{paris}");
    assert_eq!(paris["timezone"], json!("Europe/Paris"), "[check: the-account-zone-said] {paris}");
}

/// **(2) An account's own day, 31, falls on the last day of February**: the 28th in 2026, the 29th in 2028.
#[test]
fn an_account_billed_on_the_31st_is_billed_on_the_last_day_of_february() {
    for (baseline, before, on, expected, start, end) in [
        ("2026-02-15T12:00:00Z", "2026-02-27T00:00:30Z", "2026-02-28T00:00:30Z", "2026-02-28T00:00:00Z", "2026-01-01", "2026-01-31"),
        ("2028-02-15T12:00:00Z", "2028-02-28T00:00:30Z", "2028-02-29T00:00:30Z", "2028-02-29T00:00:00Z", "2028-01-01", "2028-01-31"),
    ] {
        let (_d, b, registry) = open(json!([{"name": "invoice", "graph": "bill", "at": "00:00", "per": "account",
            "accounts": per_account(json!({"day_of_month_field": "billing_day"}))}]));
        accounts(&b, &[("late", "active", "UTC", 31, "off")]);
        b.schedules_due(t(baseline));
        b.schedules_due(t(before));
        assert!(settled(&b, &registry).is_empty(), "[check: not-before-the-last-day] {expected}");
        b.schedules_due(t(on));
        let h = settled(&b, &registry);
        assert_eq!(h.len(), 1, "[check: on-the-last-day] {expected}: {h:?}");
        assert_eq!(h[0]["result"], json!({"a": "late", "s": expected, "start": start, "end": end}), "{}", h[0]);
    }
}

/// **(3) The filter**: a `closed` account never plays; an account added between two ticks is taken at the next one
/// (seen first, its reference set), and plays at its next occurrence.
#[test]
fn a_closed_account_does_not_play_and_an_account_added_is_taken_at_the_next_tick() {
    let filter = json!({"must_not": [{"field": {"key": "state", "value": "closed"}}]});
    let (_d, b, registry) = open(json!([{"name": "sweep", "graph": "sweep", "every": "1h", "per": "account", "accounts": per_account(json!({"filter": filter}))}]));
    accounts(&b, &[("open", "active", "UTC", 0, "off"), ("shut", "closed", "UTC", 0, "off")]);
    b.schedules_due(t("2026-11-16T10:30:00Z"));
    accounts(&b, &[("newcomer", "active", "UTC", 0, "off")]);
    let said = b.schedules_due(t("2026-11-16T11:00:30Z"));
    assert!(said.iter().any(|l| l.contains("1 compte(s) vu(s) pour la première fois")), "[check: the-newcomer-is-taken] {said:?}");
    // The next occurrence follows completion; overlapping runs are covered separately.
    settled(&b, &registry);
    b.schedules_due(t("2026-11-16T12:00:30Z"));
    let h = settled(&b, &registry);
    assert_eq!(of(&h, "open").len(), 2, "[check: the-open-account-plays] {h:?}");
    assert_eq!(of(&h, "newcomer").len(), 1, "[check: the-newcomer-plays-at-its-next-occurrence] {h:?}");
    assert!(of(&h, "shut").is_empty(), "[check: a-closed-account-never-plays] {h:?}");
}

/// **(4) An account whose execution still runs is not relaunched, while another account plays.**
#[test]
fn an_account_still_running_is_not_relaunched_while_another_plays() {
    let (_d, b, registry) = open(json!([{"name": "sweep", "graph": "sweep", "every": "1h", "per": "account", "accounts": per_account(json!({}))}]));
    accounts(&b, &[("slow", "active", "UTC", 0, "off"), ("quick", "active", "UTC", 0, "off")]);
    let gate = Arc::new(crate::schedules::Gate::default());
    *b.schedules.gate.lock().unwrap() = Some((gate.clone(), Some("slow".to_string())));
    b.schedules_due(t("2026-11-16T10:30:00Z"));
    b.schedules_due(t("2026-11-16T11:00:30Z"));
    let t0 = std::time::Instant::now();
    while of(&b.schedule_history(), "quick").is_empty() && t0.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(20));
    }
    let said = b.schedules_due(t("2026-11-16T12:00:30Z"));
    assert!(said.iter().any(|l| l.contains("compte slow : occurrence 2026-11-16T12:00:00Z sautée : la précédente tourne encore")), "[check: the-slow-one-is-not-relaunched] {said:?}");
    let t0 = std::time::Instant::now();
    while of(&b.schedule_history(), "quick").len() < 2 && t0.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(of(&b.schedule_history(), "quick").len(), 2, "[check: the-other-plays-meanwhile]");
    assert_eq!(b.schedule_last_of("sweep", "slow"), Some(t("2026-11-16T12:00:00Z")), "[check: its-last-moves-anyway]");
    gate.open();
    let h = settled(&b, &registry);
    assert_eq!(of(&h, "slow").len(), 1, "{h:?}");
}

/// **(5) A thousand accounts: a tick makes one read of the accounts**, and each account has its own key.
#[test]
fn a_tick_over_a_thousand_accounts_reads_them_once() {
    let (_d, b, registry) = open(json!([{"name": "sweep", "graph": "sweep", "every": "1h", "per": "account", "accounts": per_account(json!({}))}]));
    let keys: Vec<String> = (0..1000).map(|i| format!("acct-{i:04}")).collect();
    let rows: Vec<(&str, &str, &str, i64, &str)> = keys.iter().map(|k| (k.as_str(), "active", "UTC", 0, "off")).collect();
    accounts(&b, &rows);
    let reads = || b.schedules.account_reads.load(std::sync::atomic::Ordering::SeqCst);
    let said = b.schedules_due(t("2026-11-16T10:30:00Z"));
    assert_eq!(reads(), 1, "[check: one-read-per-tick] {said:?}");
    assert!(said.iter().any(|l| l.contains("1000 compte(s) vu(s) pour la première fois")), "{said:?}");
    b.schedules_due(t("2026-11-16T10:45:00Z"));
    assert_eq!(reads(), 2, "[check: one-read-the-next-tick-too]");
    assert!(settled(&b, &registry).is_empty(), "nothing due yet");
    assert_eq!(b.schedule_last_of("sweep", "acct-0999"), Some(t("2026-11-16T10:00:00Z")), "[check: a-key-per-account]");
}

/// **(6) The catch-up per account**: after three hours stopped, `once` plays one run per account late, its missed
/// occurrences folded into it.
#[test]
fn after_a_stop_once_plays_one_run_per_account() {
    let (_d, b, registry) = open(json!([{"name": "sweep", "graph": "sweep", "every": "1h", "per": "account", "accounts": per_account(json!({}))}]));
    accounts(&b, &[("a", "active", "UTC", 0, "off"), ("b", "active", "Asia/Tokyo", 0, "off")]);
    b.schedules_due(t("2026-11-16T10:30:00Z"));
    b.schedules_due(t("2026-11-16T13:00:30Z"));
    let h = settled(&b, &registry);
    for account in ["a", "b"] {
        let runs = of(&h, account);
        assert_eq!(runs.len(), 1, "[check: one-run-per-account-late] {account}: {h:?}");
        assert_eq!((&runs[0]["scheduled_for"], &runs[0]["folded"]), (&json!("2026-11-16T13:00:00Z"), &json!(2)), "{}", runs[0]);
    }
}

/// **(7) `per: "account"` with `every`**: three accounts, one passing the filter (`topup = "on"`); at the tick past the
/// hour, only it plays, once — `account` and `scheduled_for`, no period; the journal says its zone.
#[test]
fn an_hourly_sweep_per_account_plays_only_the_accounts_of_its_filter_once() {
    let filter = json!({"field": {"key": "topup", "value": "on"}});
    let (_d, b, registry) = open(json!([{"name": "topup", "graph": "sweep", "every": "1h", "per": "account", "accounts": per_account(json!({"filter": filter}))}]));
    accounts(&b, &[("x", "active", "Asia/Tokyo", 0, "on"), ("y", "active", "UTC", 0, "off"), ("z", "active", "UTC", 0, "off")]);
    b.schedules_due(t("2026-11-16T10:30:00Z"));
    b.schedules_due(t("2026-11-16T11:00:30Z"));
    b.schedules_due(t("2026-11-16T11:20:00Z"));
    let h = settled(&b, &registry);
    assert_eq!(h.len(), 1, "[check: only-the-filtered-account-once] {h:?}");
    assert_eq!(h[0]["result"], json!({"a": "x", "s": "2026-11-16T11:00:00Z"}), "{}", h[0]);
    assert_eq!(h[0]["timezone"], json!("Asia/Tokyo"), "[check: the-journal-says-its-zone] {}", h[0]);
}

/// **`ScheduleFailed` carries the account.**
#[test]
fn a_failed_declination_publishes_schedule_failed_with_its_account() {
    let (_d, b, registry) = open(json!([{"name": "doomed", "graph": "fail", "every": "1h", "per": "account", "accounts": per_account(json!({}))}]));
    accounts(&b, &[("a", "active", "UTC", 0, "off")]);
    let mut rx = b.catalog.lock().unwrap().event_bus().subscribe(crate::events::topic::SCHEDULES);
    b.schedules_due(t("2026-11-16T10:30:00Z"));
    b.schedules_due(after(t("2026-11-16T11:00:00Z"), 30));
    settled(&b, &registry);
    let t0 = std::time::Instant::now();
    let event = loop {
        match rx.try_recv() {
            Ok(e @ Event::ScheduleFailed { .. }) => break Some(e.to_json()),
            Ok(_) => {}
            Err(_) if t0.elapsed() > Duration::from_secs(10) => break None,
            Err(_) => std::thread::sleep(Duration::from_millis(10)),
        }
    };
    let event = event.expect("[check: schedule-failed-published]");
    assert_eq!((&event["name"], &event["account"]), (&json!("doomed"), &json!("a")), "[check: it-carries-the-account] {event}");
}

/// **A thousand accounts due at the same tick play through a bounded pool**: at most `schedule_concurrency` executions
/// play at once (here 3), and the thousand have played, once each, at the end.
#[test]
fn a_thousand_accounts_due_at_once_play_through_the_bounded_pool_once_each() {
    let (dir, b, registry) = open(json!([{"name": "sweep", "graph": "sweep", "every": "1h", "per": "account", "accounts": per_account(json!({}))}]));
    drop(b);
    let path = dir.path().join("backend.json");
    let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    m["schedule_concurrency"] = json!(3);
    std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let b = PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap();
    b.set_schedule_registry(registry.clone());
    let b = Arc::new(b);
    let keys: Vec<String> = (0..1000).map(|i| format!("acct-{i:04}")).collect();
    let rows: Vec<(&str, &str, &str, i64, &str)> = keys.iter().map(|k| (k.as_str(), "active", "UTC", 0, "off")).collect();
    accounts(&b, &rows);
    b.schedules.probe.hold_ms.store(3, std::sync::atomic::Ordering::SeqCst);
    b.schedules_due(t("2026-11-16T10:30:00Z"));
    b.schedules_due(t("2026-11-16T11:00:30Z"));
    // A second tick while the queue drains: nothing is queued twice, nothing is lost.
    b.schedules_due(t("2026-11-16T11:01:00Z"));
    let t0 = std::time::Instant::now();
    while !registry.alive().is_empty() && t0.elapsed() < Duration::from_secs(180) {
        std::thread::sleep(Duration::from_millis(50));
    }
    let most = b.schedules.probe.most.load(std::sync::atomic::Ordering::SeqCst);
    assert!(most <= 3, "[check: at-most-the-bound-at-once] {most} at once");
    let played = b.schedules.probe.played.lock().unwrap().clone();
    assert_eq!(played.len(), 1000, "[check: the-thousand-played] {}", played.len());
    assert!(played.values().all(|n| *n == 1), "[check: once-each] {:?}", played.iter().filter(|(_, n)| **n != 1).take(5).collect::<Vec<_>>());
}
