//! **An announcement holds only for paths in the task's space** (30 Nov 2026, D4). The agent announces
//! `../outside.txt`: the call is refused, the path named, and the command does not run. By the host's own path. A
//! module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use super::unannounced_change_card::{watched_task_running, SCRIPT};
use super::*;

#[test]
fn a_path_announced_outside_the_space_is_refused_named() {
    let w = watched_task_running("judge", ("edit_file", json!({ "path": "gen.sh", "content": SCRIPT })), json!({ "command": "sh gen.sh", "code_edit": true, "files": ["../outside.txt"] }));
    let seen = w.seen.lock().unwrap().clone();
    let after_run = seen.get(1).cloned().unwrap_or_default();
    assert!(after_run.contains("outside the task's space") && after_run.contains("../outside.txt"), "refused, the path named: {after_run}");
    assert!(!w.depot.join("notes.txt").exists(), "the command did not run");
}
