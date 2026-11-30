//! **A kept diff that no longer applies is not forced** (30 Nov 2026: « si les fichiers ont bougé depuis et que le diff
//! ne s'applique plus proprement, elle le dit sur la carte et au modèle, sans forcer »). Before the yes, `notes.txt` is
//! written otherwise: the yes replays nothing, the answer says the change no longer applies cleanly, and the file keeps
//! what was written since. By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use super::unannounced_change_card::{watched_task, SCRIPT};
use super::*;

#[test]
fn a_kept_diff_that_no_longer_applies_is_said_and_not_forced() {
    let w = watched_task("judge", ("edit_file", json!({ "path": "gen.sh", "content": SCRIPT })));
    let card = w.files.mailbox().into_iter().find(|l| l["kind"] == "approval" && l["class"] == "unannounced_edit").expect("the card");
    std::fs::write(w.depot.join("notes.txt"), "written since\n").unwrap();
    w.host
        .post_to_teammate(&w.id, "t", "lucie", "answer", None, "oui", &json!({ "reply_to": card["id"], "approved": true, "by": { "kind": "human", "client": "tty" } }))
        .expect("the yes");
    let answer = w.files.mailbox().into_iter().find(|l| l["kind"] == "answer" && l["reply_to"] == card["id"]).expect("the answer");
    assert!(answer["granted"].as_str().unwrap_or_default().contains("ne s'applique plus proprement"), "said, not forced: {answer}");
    assert_eq!(std::fs::read_to_string(w.depot.join("notes.txt")).unwrap(), "written since\n", "what was written since stays");
}
