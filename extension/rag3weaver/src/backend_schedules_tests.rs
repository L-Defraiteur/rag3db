//! **The witnesses of the declared schedules on a backend** (2 December 2026, [`crate::schedules`]): a backend opened
//! as a library, in memory, its clock given by the witness (`schedules_due(now)`), its runs in a registry of its own.
//! The graphs played do one visible thing: they return what they were given, which the execution keeps in its end.
use super::*;
use crate::dataflow::background::Registry;
use crate::events::Event;
use jiff::Timestamp;
use std::time::Duration;

/// Returns the occurrence it was played for.
const TICK: &str = "%% tool: tick\n%% description: says the occurrence it was played for\n%% param: scheduled_for any! -- the occurrence\n%% result: v.value\ngraph LR\n    v[\"ValueNode(type='Any', value=$scheduled_for)\"]\n";
/// Returns the occurrence and the month it bills.
const BILL: &str = "%% tool: bill\n%% description: says the month it bills\n%% param: scheduled_for any! -- the occurrence\n%% param: period_start any! -- the first day\n%% param: period_end any! -- the last day\n%% result: r.result\ngraph LR\n    r[\"RhaiNode(script='input', inputs='s,start,end', s=$scheduled_for, start=$period_start, end=$period_end)\"]\n";
/// Fails.
const FAIL: &str = "%% tool: fail\n%% description: fails\n%% result: boom.result\ngraph LR\n    boom[\"RhaiNode(script='throw \"boom\"', inputs='x', x=1)\"]\n";

fn t(s: &str) -> Timestamp {
    s.parse().unwrap_or_else(|e| panic!("{s}: {e}"))
}

fn manifest(schedules: Value) -> (tempfile::TempDir, Value) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("row.json"), serde_json::to_vec(&json!({"type":"object","properties":{"key":{"type":"string"},"body":{"type":"string"}}})).unwrap()).unwrap();
    for (name, sheet) in [("tick", TICK), ("bill", BILL), ("fail", FAIL)] {
        std::fs::write(dir.path().join(format!("{name}.mmd")), sheet).unwrap();
    }
    let m = json!({
        "version": 1, "name": "rendez-vous", "database": "test.rag3db",
        "embeddings": {"address": "127.0.0.1:1", "model": "toy", "dimensions": 8},
        "vector_extension": vector_extension_of_this_process().unwrap(),
        "entities": {"Row": {"schema": "row.json", "config": {
            "fields": {"key": {"type": "string"}, "body": {"type": "string", "isContent": true}},
            "hashsafe": ["key"], "signals": ["bm25"]}}},
        "tools": {"tick": {"graph": "tick.mmd"}, "bill": {"graph": "bill.mmd"}, "fail": {"graph": "fail.mmd"}},
        "schedules": schedules,
    });
    (dir, m)
}

fn load(dir: &Path, m: &Value) -> Result<PreparedBackend, String> {
    let path = dir.join("backend.json");
    std::fs::write(&path, serde_json::to_vec_pretty(m).unwrap()).unwrap();
    PreparedBackend::load(&path)
}

/// A backend in memory with `schedules`, its runs in `registry`.
fn open_with(m: Value, dir: &Path, registry: &Arc<Registry>) -> Arc<Backend> {
    let b = load(dir, &m).unwrap_or_else(|e| panic!("the manifest loads: {e}"))
        .open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None)
        .unwrap_or_else(|e| panic!("the backend opens: {e}"));
    b.set_schedule_registry(registry.clone());
    Arc::new(b)
}

fn open(schedules: Value) -> (tempfile::TempDir, Arc<Backend>, Arc<Registry>) {
    let (dir, m) = manifest(schedules);
    let registry = Arc::new(Registry::new());
    let b = open_with(m, dir.path(), &registry);
    (dir, b, registry)
}

/// The executions finished, once nothing of this backend runs any more (or after 20 s).
fn settled(b: &Backend, registry: &Registry) -> Vec<Value> {
    let t0 = std::time::Instant::now();
    while !registry.alive().is_empty() && t0.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(20));
    }
    b.schedule_history()
}

fn of(history: &[Value], name: &str) -> Vec<Value> {
    history.iter().filter(|e| e["schedule"] == name).cloned().collect()
}

/// **(a) An `at: "03:00"` plays once when the clock passes 03:00, and not a second time that night.**
#[test]
fn an_at_schedule_plays_once_when_the_clock_passes_its_time_and_not_twice_that_night() {
    let (_d, b, registry) = open(json!([{"name": "nightly", "graph": "tick", "at": "03:00", "timezone": "UTC"}]));
    b.schedules_due(t("2026-11-16T02:59:00Z"));
    assert!(settled(&b, &registry).is_empty(), "[check: nothing-before-its-time]");
    b.schedules_due(t("2026-11-16T03:01:00Z"));
    let h = settled(&b, &registry);
    assert_eq!(h.len(), 1, "[check: plays-once-past-its-time] {h:?}");
    assert_eq!((&h[0]["outcome"], &h[0]["result"], &h[0]["scheduled_for"]), (&json!("ok"), &json!("2026-11-16T03:00:00Z"), &json!("2026-11-16T03:00:00Z")), "{}", h[0]);
    for later in ["2026-11-16T03:02:00Z", "2026-11-16T04:30:00Z", "2026-11-16T23:59:00Z"] {
        b.schedules_due(t(later));
    }
    assert_eq!(settled(&b, &registry).len(), 1, "[check: not-twice-that-night]");
    assert_eq!(b.schedule_last("nightly"), Some(t("2026-11-16T03:00:00Z")), "[check: last-kept-in-the-catalog]");
    b.schedules_due(t("2026-11-17T03:00:30Z"));
    assert_eq!(settled(&b, &registry).len(), 2, "[check: the-next-night]");
}

/// **(b) A stop of three days**: `catch_up: "once"` plays one run for all of it, `skip` none; the last occurrence is
/// up to date in both cases, and the journal says how many were missed.
#[test]
fn after_three_days_stopped_once_plays_one_run_and_skip_none_both_up_to_date() {
    let (_d, b, registry) = open(json!([
        {"name": "once", "graph": "tick", "at": "03:00", "timezone": "UTC"},
        {"name": "skip", "graph": "tick", "at": "03:00", "timezone": "UTC", "catch_up": "skip"},
    ]));
    b.schedules_due(t("2026-11-16T02:00:00Z"));
    b.schedules_due(t("2026-11-16T03:01:00Z"));
    let h = settled(&b, &registry);
    assert_eq!((of(&h, "once").len(), of(&h, "skip").len()), (1, 1), "[check: both-play-on-time] {h:?}");
    // Three days without a tick: the 17th, 18th and 19th are missed.
    let back = b.schedules_due(t("2026-11-19T12:00:00Z"));
    let h = settled(&b, &registry);
    let once = of(&h, "once");
    assert_eq!(once.len(), 2, "[check: once-plays-one-run] {h:?}");
    assert_eq!((&once[1]["scheduled_for"], &once[1]["folded"]), (&json!("2026-11-19T03:00:00Z"), &json!(2)), "[check: the-most-recent-with-the-folded] {}", once[1]);
    assert_eq!(of(&h, "skip").len(), 1, "[check: skip-plays-none] {h:?}");
    assert!(back.iter().any(|l| l.contains("« skip »") && l.contains("3 occurrence(s) manquée(s), aucune jouée")), "[check: the-journal-says-the-skip] {back:?}");
    assert!(back.iter().any(|l| l.contains("« once »") && l.contains("3 occurrences manquées jouées en une")), "[check: the-journal-says-the-fold] {back:?}");
    for name in ["once", "skip"] {
        assert_eq!(b.schedule_last(name), Some(t("2026-11-19T03:00:00Z")), "[check: last-up-to-date] {name}");
    }
}

/// **(c) A slow graph whose first execution still runs at the next occurrence is not launched again**, and the note says
/// why; the last occurrence moves anyway. **(d) The execution is in the run registry**, alive while it runs (its
/// schedule, its occurrence, its zone), then its end kept: name, occurrence, outcome, duration.
#[test]
fn a_run_still_alive_at_the_next_occurrence_is_not_launched_again_and_is_in_the_registry() {
    let (_d, b, registry) = open(json!([{"name": "hourly", "graph": "tick", "every": "1h", "timezone": "UTC"}]));
    let gate = Arc::new(crate::schedules::Gate::default());
    *b.schedules.gate.lock().unwrap() = Some((gate.clone(), None));
    b.schedules_due(t("2026-11-16T10:30:00Z"));
    let launched = b.schedules_due(t("2026-11-16T11:00:30Z"));
    let alive = registry.alive();
    assert_eq!(alive.len(), 1, "[check: alive-in-the-registry] {launched:?}");
    let a = &alive[0];
    assert_eq!((a.tool.as_str(), a.caller.as_deref()), ("tick", Some("schedule:hourly")), "{a:?}");
    assert!(a.message.contains("« hourly »") && a.message.contains("2026-11-16T11:00:00Z") && a.message.contains("fuseau UTC"), "[check: the-registry-says-the-occurrence] {}", a.message);
    let skipped = b.schedules_due(t("2026-11-16T12:00:30Z"));
    assert!(skipped.iter().any(|l| l.contains("occurrence 2026-11-16T12:00:00Z sautée : la précédente tourne encore")), "[check: the-note-says-why] {skipped:?}");
    assert_eq!(registry.alive().len(), 1, "[check: not-launched-again]");
    assert_eq!(b.schedule_last("hourly"), Some(t("2026-11-16T12:00:00Z")), "[check: the-last-moves-anyway]");
    gate.open();
    let h = settled(&b, &registry);
    assert_eq!(h.len(), 1, "{h:?}");
    let end = registry.end_of(&a.handle).unwrap_or_else(|| panic!("[check: the-end-is-kept] {}", a.handle));
    assert_eq!((&end["schedule"], &end["scheduled_for"], &end["outcome"], &end["timezone"]), (&json!("hourly"), &json!("2026-11-16T11:00:00Z"), &json!("ok"), &json!("UTC")), "[check: the-end-says-name-occurrence-outcome] {end}");
    assert!(end["ms"].is_u64(), "[check: the-end-says-the-duration] {end}");
    b.schedules_due(t("2026-11-16T13:00:30Z"));
    assert_eq!(settled(&b, &registry).len(), 2, "[check: plays-again-once-free]");
}

/// **(e) The changes of the clock** (`Europe/Paris`): an `at: "02:30"` the day of the spring jump (02:30 does not
/// exist) and the day of the autumn fall back (02:30 twice) plays exactly once each day — by the `compatible` rule,
/// 03:30 CEST in the gap, the first 02:30 (CEST) in the fold.
#[test]
fn an_at_in_a_gap_or_a_fold_of_the_clock_plays_exactly_once_that_day() {
    for (baseline, from, to, expected) in [
        ("2026-03-28T12:00:00Z", "2026-03-28T22:00:00Z", "2026-03-29T08:00:00Z", "2026-03-29T01:30:00Z"),
        ("2026-10-24T12:00:00Z", "2026-10-24T22:00:00Z", "2026-10-25T08:00:00Z", "2026-10-25T00:30:00Z"),
    ] {
        let (_d, b, registry) = open(json!([{"name": "half_past_two", "graph": "tick", "at": "02:30", "timezone": "Europe/Paris"}]));
        b.schedules_due(t(baseline));
        let mut now = t(from);
        while now <= t(to) {
            b.schedules_due(now);
            now = Timestamp::from_second(now.as_second() + 5 * 60).unwrap();
        }
        let h = settled(&b, &registry);
        assert_eq!(h.len(), 1, "[check: exactly-once-that-day] {expected}: {h:?}");
        assert_eq!(h[0]["scheduled_for"], json!(expected), "[check: the-rule-of-the-day] {}", h[0]);
    }
}

/// **A schedule without `timezone`, on a backend declared in `Asia/Tokyo`, plays at Tokyo's time**, and its journal
/// says that zone.
#[test]
fn a_schedule_without_a_zone_plays_at_the_time_of_its_backend_zone() {
    let (dir, mut m) = manifest(json!([{"name": "morning", "graph": "tick", "at": "09:00"}]));
    m["timezone"] = json!("Asia/Tokyo");
    let registry = Arc::new(Registry::new());
    let b = open_with(m, dir.path(), &registry);
    b.schedules_due(t("2026-11-16T23:00:00Z")); // 08:00 in Tokyo, the 17th
    b.schedules_due(t("2026-11-16T23:59:00Z"));
    assert!(settled(&b, &registry).is_empty(), "[check: not-before-nine-in-tokyo]");
    b.schedules_due(t("2026-11-17T00:01:00Z")); // 09:01 in Tokyo
    let h = settled(&b, &registry);
    assert_eq!(h.len(), 1, "[check: plays-at-nine-in-tokyo] {h:?}");
    assert_eq!((&h[0]["scheduled_for"], &h[0]["timezone"]), (&json!("2026-11-17T00:00:00Z"), &json!("Asia/Tokyo")), "[check: utc-instant-and-the-zone-said] {}", h[0]);
}

/// **A monthly occurrence caught up on the 3rd bills the month it was planned for**: `scheduled_for` is the 1st, the
/// period the month before it, in the schedule's zone.
#[test]
fn a_monthly_occurrence_caught_up_later_bills_the_month_it_was_planned_for() {
    let (_d, b, registry) = open(json!([{"name": "bill", "graph": "bill", "at": "03:00", "days_of_month": [1], "timezone": "Europe/Paris"}]));
    b.schedules_due(t("2026-11-30T12:00:00Z"));
    b.schedules_due(t("2026-12-03T10:00:00Z"));
    let h = settled(&b, &registry);
    assert_eq!(h.len(), 1, "{h:?}");
    assert_eq!(
        h[0]["result"],
        json!({"s": "2026-12-01T02:00:00Z", "start": "2026-11-01", "end": "2026-11-30"}),
        "[check: the-planned-month-not-the-month-before-the-3rd] {}",
        h[0]
    );
}

/// **A failure publishes `ScheduleFailed` on the backend's bus** (topic `schedules`), with the name, the occurrence and
/// the error.
#[test]
fn a_failed_execution_publishes_schedule_failed_on_the_bus() {
    let (_d, b, registry) = open(json!([{"name": "doomed", "graph": "fail", "every": "1h", "timezone": "UTC"}]));
    let mut rx = b.catalog.lock().unwrap().event_bus().subscribe(crate::events::topic::SCHEDULES);
    b.schedules_due(t("2026-11-16T10:30:00Z"));
    b.schedules_due(t("2026-11-16T11:00:30Z"));
    let h = settled(&b, &registry);
    assert_eq!(h.len(), 1, "{h:?}");
    assert_eq!(h[0]["outcome"], json!("error"), "[check: the-end-says-the-failure] {}", h[0]);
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
    assert_eq!((&event["name"], &event["scheduled_for"]), (&json!("doomed"), &json!("2026-11-16T11:00:00Z")), "{event}");
    assert!(event["error"].as_str().is_some_and(|e| e.contains("boom")), "[check: the-error-said] {event}");
}

/// **A backend opened as a library plays its schedules by `mount_schedules`**, with no host: the thread ticks, a due
/// occurrence plays.
#[test]
fn mount_schedules_plays_a_due_schedule_on_a_backend_opened_outside_a_host() {
    let (_d, b, registry) = open(json!([{"name": "often", "graph": "tick", "every": "1s", "timezone": "UTC"}]));
    assert!(b.mount_schedules_every(Duration::from_millis(100)), "[check: mounted]");
    let t0 = std::time::Instant::now();
    while b.schedule_history().is_empty() && t0.elapsed() < Duration::from_secs(15) {
        std::thread::sleep(Duration::from_millis(50));
    }
    b.stop_schedules();
    let h = settled(&b, &registry);
    assert!(!h.is_empty(), "[check: the-mounted-thread-plays]");
    assert_eq!(h[0]["outcome"], json!("ok"), "{}", h[0]);
}

/// **(g) A declaration at fault is refused at load, with its reason.**
#[test]
fn a_schedule_at_fault_is_refused_at_load_with_its_reason() {
    for (schedule, backend_zone, reason) in [
        (json!({"name": "none", "graph": "tick"}), None, "ni `at` ni `every`"),
        (json!({"name": "both", "graph": "tick", "at": "03:00", "every": "1h"}), None, "`at` et `every` à la fois"),
        (json!({"name": "mars", "graph": "tick", "at": "03:00", "timezone": "Mars/Olympus"}), None, "fuseau « Mars/Olympus » inconnu"),
        (json!({"name": "eon", "graph": "tick", "every": "1y"}), None, "every « 1y »"),
        (json!({"name": "late", "graph": "tick", "at": "25:00"}), None, "at « 25:00 »"),
        (json!({"name": "ghost", "graph": "nope", "at": "03:00"}), None, "graph « nope » ne nomme aucun outil déclaré"),
        (json!({"name": "mondays", "graph": "tick", "every": "1h", "days_of_week": ["mon"]}), None, "vont avec `at`"),
        (json!({"name": "per", "graph": "tick", "at": "03:00", "per": "account"}), None, "per: \"account\" demande `accounts`"),
        (json!({"name": "who", "graph": "tick", "at": "03:00", "per": "account", "accounts": {"entity": "Nobody"}}), None, "accounts.entity « Nobody » n'est pas une entité déclarée"),
        (json!({"name": "loose", "graph": "tick", "at": "03:00", "accounts": {"entity": "Row"}}), None, "`accounts` va avec per: \"account\""),
        (json!({"name": "dayly", "graph": "tick", "every": "1h", "per": "account", "accounts": {"entity": "Row", "day_of_month_field": "key"}}), None, "day_of_month_field va avec `at`"),
        (json!({"name": "team", "graph": "tick", "at": "03:00", "per": "team"}), None, "per « team » inconnu"),
        (json!({"name": "cron", "graph": "tick", "cron": "0 3 * * *"}), None, "cron"),
        (json!({"name": "fine", "graph": "tick", "at": "03:00"}), Some("Nowhere/Land"), "timezone : fuseau « Nowhere/Land » inconnu"),
    ] {
        let (dir, mut m) = manifest(json!([schedule]));
        if let Some(z) = backend_zone {
            m["timezone"] = json!(z);
        }
        let error = load(dir.path(), &m).err().unwrap_or_else(|| panic!("[check: refused-at-load] {schedule}"));
        assert!(error.contains(reason), "[check: the-reason-said] {reason}: {error}");
    }
}

/// **A scheduled execution is not a human** (2 December 2026): it runs with no one, so it carries a caller of its own,
/// `by: {kind: "schedule", …}`, and the guards treat it as an agent. On a backend whose agent does not write the main
/// tree (`workspace.task_writes`), the human may call a writing tool there; the same tool played by a schedule is
/// refused, by the guard and not by who declared it.
#[cfg(feature = "code")]
#[test]
fn a_scheduled_run_is_not_a_human_and_task_writes_refuses_it_as_an_agent() {
    let (dir, mut m) = manifest(json!([{"name": "nightly", "graph": "tick", "every": "1h", "timezone": "UTC"}]));
    let tree = dir.path().join("tree");
    std::fs::create_dir_all(&tree).unwrap();
    m["workspace"] = json!({"source": "working_tree", "root": tree.to_string_lossy(), "read_only": true, "task_writes": true});
    m["tools"]["tick"]["policy"] = json!({"write_files": true});
    let registry = Arc::new(Registry::new());
    let b = open_with(m, dir.path(), &registry);
    let human = b.call_humain("tick", json!({"scheduled_for": "now"}));
    assert!(human.is_ok(), "[check: the-human-may-call-it] {human:?}");
    b.schedules_due(t("2026-11-16T10:30:00Z"));
    b.schedules_due(t("2026-11-16T11:00:30Z"));
    let h = settled(&b, &registry);
    assert_eq!(h.len(), 1, "{h:?}");
    assert_eq!(h[0]["by"], json!({"kind": "schedule", "client": "schedule:nightly", "name": "nightly"}), "[check: its-by-is-not-human] {}", h[0]);
    assert_eq!(h[0]["outcome"], json!("error"), "[check: refused-as-an-agent] {}", h[0]);
    assert!(h[0]["error"].as_str().is_some_and(|e| e.contains("task_writes")), "[check: the-guard-says-why] {}", h[0]);
}
