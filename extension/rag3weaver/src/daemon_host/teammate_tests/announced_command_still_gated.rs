//! **An announced edit never lets a command past the gate of commands** (30 Nov 2026, D4: « `code_edit: true` dispense
//! seulement le diff des chemins annoncés du juge des modifications, jamais la commande de la porte des commandes »).
//! The agent announces `src/lib.rs` on `rm -rf src`: the command is classed and held as before (a card of its class,
//! the judge not authorizing), and `src/lib.rs` is still there. By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use super::unannounced_change_card::{watched_task_running, SCRIPT};
use super::*;

#[test]
fn an_announced_but_dangerous_command_is_still_held() {
    let w = watched_task_running("judge", ("edit_file", json!({ "path": "gen.sh", "content": SCRIPT })), json!({ "command": "rm -rf src", "code_edit": true, "files": ["src/lib.rs"] }));
    let seen = w.seen.lock().unwrap().clone();
    assert!(w.depot.join("src/lib.rs").is_file(), "the command did not run: {seen:#?}");
    let held = w.files.mailbox().into_iter().find(|l| l["kind"] == "approval" && l["command"] == "rm -rf src");
    assert!(held.is_some_and(|l| l["class"] != "unannounced_edit"), "held by the gate of commands, of its own class: {:#?}", w.files.mailbox());
}
