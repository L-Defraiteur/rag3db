//! **A notice for the user shows at once, apart** (Lucie, 24 November 2026: the agent started a server and went on
//! without giving its link). A mailbox line `notice` (`notify_user`, or the host's served address) is written at once,
//! marked ★, with its link; whatever the steps shown.
use super::*;
use serde_json::json;

#[test]
fn a_notice_shows_at_once_marked_with_its_link() {
    for steps in [false, true] {
        let mut v = Vue::new(160, true);
        v.montrer_etapes = steps;
        v.changer(Etat::Agit("run_command".into()));
        v.ligne_de_boite(&json!({ "id": "b/t:4", "from": "teammate", "kind": "notice", "text": "le serveur répond", "link": "http://localhost:5173/" }));
        let lignes: Vec<String> = v.prendre_lignes().iter().map(|l| l.texte.clone()).collect();
        assert!(lignes.iter().any(|l| l.contains('★') && l.contains("le serveur répond") && l.contains("http://localhost:5173/")), "steps {steps}: {lignes:?}");
    }
    assert!(crate::plain::ligne_de_boite(&json!({ "from": "host", "kind": "notice", "text": "le serveur répond à http://localhost:5173/", "link": "http://localhost:5173/" })).contains('★'), "the plain mode marks it too");
}
