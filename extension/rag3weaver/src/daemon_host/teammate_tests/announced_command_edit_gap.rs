//! **What a command changes beyond its announcement is not announced** (30 Nov 2026, D4). The agent runs its script
//! with `code_edit: true` and `files: ["other.txt"]`, and the script writes `notes.txt`: `notes.txt` goes to the gate
//! (a card at the level `judge`, undone at once), and the result says that `other.txt` was announced without a change.
//! By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use super::unannounced_change_card::{watched_task_running, SCRIPT};
use super::*;

#[test]
fn a_change_beyond_the_announcement_goes_to_the_gate_and_the_gap_is_said() {
    let w = watched_task_running("judge", ("edit_file", json!({ "path": "gen.sh", "content": SCRIPT })), json!({ "command": "sh gen.sh", "code_edit": true, "files": ["other.txt"] }));
    let seen = w.seen.lock().unwrap().clone();
    assert!(!w.depot.join("notes.txt").exists(), "beyond the announcement, a card, undone at once: {seen:#?}");
    assert!(w.files.mailbox().iter().any(|l| l["class"] == "unannounced_edit"), "the card is open");
    let after_run = seen.get(1).cloned().unwrap_or_default();
    assert!(after_run.contains("announced without a change: other.txt"), "the gap is said: {after_run}");
}
