//! **A note received during a turn is shown, marked** (recherche's ticket of 28 November 2026: since the mid-turn
//! note, a message sent to the chat during a turn is a note of the turn; the host says it by `NoteReceived` on the
//! `chat` subject, the IDE shows it marked « reçu pendant le tour », the terminal showed nothing). The view writes the
//! note at once, with the same mark.
use super::*;
use serde_json::json;

#[test]
fn a_note_received_during_a_turn_is_written_marked() {
    let mut v = Vue::new(160, true);
    v.trame(&json!({ "evenement": { "kind": "RunStarted", "run": "r1" } }));
    v.changer(Etat::Reflechit);
    v.trame(&json!({ "evenement": { "kind": "NoteReceived", "backend": "b", "turn_run": "r1", "text": "ajoute aussi un README", "at_ms": 1 } }));
    let lignes: Vec<String> = v.prendre_lignes().iter().map(|l| l.texte.clone()).collect();
    assert!(lignes.iter().any(|l| l.contains("ajoute aussi un README") && l.contains("reçu pendant le tour")), "{lignes:?}");
}
