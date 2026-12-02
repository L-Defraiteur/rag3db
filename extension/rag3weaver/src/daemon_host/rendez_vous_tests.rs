//! **The declared schedules, by a real host** (2 December 2026): a backend on disk, its runs in the host's registry,
//! the clock given by the witness (`scheduled_rendezvous_due(now)`).
use super::*;
use crate::dataflow::background::Registry;
use jiff::Timestamp;
use std::time::Duration;

const TICK: &str = "%% tool: tick\n%% description: says the occurrence it was played for\n%% param: scheduled_for string! -- the occurrence\n%% result: v.value\ngraph LR\n    v[\"ValueNode(type='Any', value=$scheduled_for)\"]\n";

fn t(s: &str) -> Timestamp {
    s.parse().unwrap()
}

/// A backend on disk with one schedule, `at: "03:00"` UTC, and its manifest.
fn on_disk(dir: &Path) -> PathBuf {
    std::fs::write(dir.join("row.json"), serde_json::to_vec(&json!({"type":"object","properties":{"key":{"type":"string"},"body":{"type":"string"}}})).unwrap()).unwrap();
    std::fs::write(dir.join("tick.mmd"), TICK).unwrap();
    let m = json!({
        "version": 1, "name": "rendez-vous-hote", "database": "data/test.rag3db",
        "embeddings": {"address": "127.0.0.1:1", "model": "toy", "dimensions": 8},
        "vector_extension": crate::backend::vector_extension_of_this_process().unwrap(),
        "entities": {"Row": {"schema": "row.json", "config": {
            "fields": {"key": {"type": "string"}, "body": {"type": "string", "isContent": true}},
            "hashsafe": ["key"], "signals": ["bm25"]}}},
        "tools": {"tick": {"graph": "tick.mmd"}},
        "schedules": [{"name": "nightly", "graph": "tick", "at": "03:00", "timezone": "UTC"}],
    });
    let path = dir.join("backend.json");
    std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    path
}

fn is_open(host: &DaemonHost, manifest: &Path) -> bool {
    host.hosted(manifest).unwrap().backend.read().unwrap().is_some()
}

/// **(f) A closed backend: its schedule due opens it, and plays**; **(d) the execution is in the host's run registry**,
/// its end kept there with the schedule's name, the occurrence and the outcome. A tick with nothing due leaves a closed
/// backend closed.
#[test]
fn a_schedule_due_opens_a_closed_backend_and_plays_in_the_host_registry() {
    let d = tempfile::tempdir().unwrap();
    let manifest = on_disk(d.path());
    let registry = Arc::new(Registry::new());
    let host = DaemonHost::new().with_background(registry.clone());
    let s = host.open_session("témoin", None, vec![], None);
    assert_eq!(host.open(Some(&s), &manifest)["ok"], json!(true), "the backend opens");
    host.scheduled_rendezvous_due(t("2026-11-16T02:00:00Z"));
    assert_eq!(host.close(Some(&s), &manifest)["ok"], json!(true));
    assert!(!is_open(&host, &manifest), "closed");
    // Nothing due: it stays closed.
    let said = host.scheduled_rendezvous_due(t("2026-11-16T02:30:00Z"));
    assert!(!is_open(&host, &manifest), "[check: nothing-due-stays-closed] {said:?}");
    // Due: opened, played.
    let said = host.scheduled_rendezvous_due(t("2026-11-16T03:01:00Z"));
    assert!(said.iter().any(|l| l.contains("ouvert pour un rendez-vous dû")), "[check: opened-for-the-schedule] {said:?}");
    let launched = said.iter().find_map(|l| l.split("— #").nth(1)).unwrap_or_else(|| panic!("[check: launched] {said:?}")).to_string();
    let t0 = std::time::Instant::now();
    while registry.end_of(&launched).is_none() && t0.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(20));
    }
    let end = registry.end_of(&launched).unwrap_or_else(|| panic!("[check: the-end-in-the-host-registry] #{launched}"));
    assert_eq!(
        (&end["schedule"], &end["scheduled_for"], &end["outcome"], &end["result"]),
        (&json!("nightly"), &json!("2026-11-16T03:00:00Z"), &json!("ok"), &json!("2026-11-16T03:00:00Z")),
        "[check: name-occurrence-outcome] {end}"
    );
    let last = host.with_backend(&host.hosted(&manifest).unwrap(), |b| b.schedule_last("nightly")).unwrap();
    assert_eq!(last, Some(t("2026-11-16T03:00:00Z")), "[check: last-kept-in-its-catalog]");
    host.shutdown();
}
