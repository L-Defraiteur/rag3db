//! **A command that announces its edit is not sent to the gate** (30 Nov 2026, D4: « le petit annonce qu'une commande
//! va modifier le code, `code_edit: true` avec les fichiers attendus »). The agent runs its script with `code_edit: true`
//! and `files: ["notes.txt"]`: at the gate's level `judge`, no card opens, `notes.txt` is kept, and the result says what
//! was announced and what was seen. By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use super::unannounced_change_card::{watched_task_running, SCRIPT};
use super::*;

#[test]
fn a_command_that_announces_its_edit_is_kept_and_its_gap_said() {
    let w = watched_task_running("judge", ("edit_file", json!({ "path": "gen.sh", "content": SCRIPT })), json!({ "command": "sh gen.sh", "code_edit": true, "files": ["notes.txt"] }));
    let seen = w.seen.lock().unwrap().clone();
    assert!(w.depot.join("notes.txt").is_file(), "the announced change is kept: {seen:#?}");
    assert!(!w.files.mailbox().iter().any(|l| l["class"] == "unannounced_edit"), "no card for an announced change");
    let after_run = seen.get(1).cloned().unwrap_or_default();
    assert!(after_run.contains("announced: notes.txt") && after_run.contains("seen: notes.txt"), "the result says what was announced and seen: {after_run}");
}
