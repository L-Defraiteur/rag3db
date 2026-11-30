//! **A yes on the card of an unannounced change replays it** (30 Nov 2026, the lot after the net: the change was undone
//! at once, its diff kept). The user's yes applies the kept diff to the task's space: `notes.txt` is back as the
//! agent's script wrote it, and the answer says it was replayed. By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use super::unannounced_change_card::{watched_task, SCRIPT};
use super::*;

#[test]
fn a_yes_on_the_card_replays_the_kept_diff() {
    let w = watched_task("judge", ("edit_file", json!({ "path": "gen.sh", "content": SCRIPT })));
    assert!(!w.depot.join("notes.txt").exists(), "undone while the card waits");
    let card = w.files.mailbox().into_iter().find(|l| l["kind"] == "approval" && l["class"] == "unannounced_edit").expect("the card");
    w.host
        .post_to_teammate(&w.id, "t", "lucie", "answer", None, "oui", &json!({ "reply_to": card["id"], "approved": true, "by": { "kind": "human", "client": "tty" } }))
        .expect("the yes");
    let answer = w.files.mailbox().into_iter().find(|l| l["kind"] == "answer" && l["reply_to"] == card["id"]).expect("the answer");
    assert!(answer["granted"].as_str().unwrap_or_default().contains("réappliquée"), "the answer says it was replayed: {answer}");
    assert_eq!(std::fs::read_to_string(w.depot.join("notes.txt")).unwrap_or_default(), "approved by Lucie: keep this change\n", "the change is back");
}
