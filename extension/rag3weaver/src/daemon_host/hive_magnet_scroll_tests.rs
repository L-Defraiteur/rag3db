//! The witnesses of the magnet scroll (30 November 2026, Lucie, for the chat and a task's thread): near the bottom (less
//! than about 80 px), what arrives is followed; scrolled up, nothing moves, and a « nouveaux messages ↓ » pill brings
//! back to the bottom. One shared component, `MagnetScroll` / `useMagnet` (`components/hive/MagnetScroll.tsx`), played
//! here on the components page, where a button adds a message on demand; the chat and the thread are seen using it.

use serde_json::json;

use crate::daemon_host::navigateur::Navigateur;

fn open(binary: &std::path::Path) -> (Navigateur, String, std::thread::JoinHandle<()>) {
    let (address, thread) = super::tests::hote_garde("j");
    let base = format!("http://{address}");
    let mut n = Navigateur::lancer(binary);
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    n.aller(&format!("{base}/ide/composants"), "!!document.querySelector('[data-magnet-demo] [data-magnet]')");
    // Enough messages for the box to scroll.
    for _ in 0..30 {
        n.evaluer("document.querySelector('[data-magnet-add]').click()");
    }
    n.attendre("(() => { const b = document.querySelector('[data-magnet-demo] [data-magnet]'); return b.scrollHeight > b.clientHeight + 200; })()", "a box that scrolls");
    (n, base, thread)
}

fn close(n: Navigateur, base: &str, thread: std::thread::JoinHandle<()>) {
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}

const BOX: &str = "document.querySelector('[data-magnet-demo] [data-magnet]')";

/// **At the bottom, a message that arrives keeps the view at the bottom.**
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn at_the_bottom_a_new_message_keeps_the_view_at_the_bottom() {
    let Some(binary) = crate::daemon_host::navigateur::navigateur_ou_saut("at_the_bottom_a_new_message_keeps_the_view_at_the_bottom") else {
        return;
    };
    let (mut n, base, thread) = open(&binary);
    n.evaluer(&format!("(() => {{ const b = {BOX}; b.scrollTop = b.scrollHeight; b.dispatchEvent(new Event('scroll')); return true; }})()"));
    n.attendre(&format!("{BOX}.scrollHeight - {BOX}.scrollTop - {BOX}.clientHeight < 2"), "the view at the bottom");
    let before = n.evaluer(&format!("{BOX}.scrollHeight"));
    n.evaluer("document.querySelector('[data-magnet-add]').click()");
    n.attendre(&format!("{BOX}.scrollHeight > {before}"), "the new message");
    n.attendre(&format!("{BOX}.scrollHeight - {BOX}.scrollTop - {BOX}.clientHeight < 2"), "the view followed to the bottom");
    assert_eq!(n.evaluer("!!document.querySelector('[data-magnet-demo] [data-new-below]')"), json!(false), "no pill when followed");
    close(n, &base, thread);
}

/// **Scrolled up, a message that arrives does not move the view, and the pill appears**; a click on it brings back to
/// the bottom and the following again. The chat and a task's thread use the same component.
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn scrolled_up_a_new_message_moves_nothing_and_a_pill_brings_back_down() {
    let Some(binary) = crate::daemon_host::navigateur::navigateur_ou_saut("scrolled_up_a_new_message_moves_nothing_and_a_pill_brings_back_down") else {
        return;
    };
    let (mut n, base, thread) = open(&binary);
    n.evaluer(&format!("(() => {{ const b = {BOX}; b.scrollTop = 100; b.dispatchEvent(new Event('scroll')); return true; }})()"));
    n.attendre(&format!("{BOX}.scrollTop === 100"), "the view scrolled up");
    let before = n.evaluer(&format!("{BOX}.scrollHeight"));
    n.evaluer("document.querySelector('[data-magnet-add]').click()");
    n.attendre(&format!("{BOX}.scrollHeight > {before}"), "the new message");
    n.attendre("!!document.querySelector('[data-magnet-demo] [data-new-below]')", "the « nouveaux messages » pill");
    assert_eq!(n.evaluer(&format!("{BOX}.scrollTop")), json!(100), "the view did not move");
    n.cliquer("[data-magnet-demo] [data-new-below]");
    n.attendre(&format!("{BOX}.scrollHeight - {BOX}.scrollTop - {BOX}.clientHeight < 2 && !document.querySelector('[data-magnet-demo] [data-new-below]')"), "back at the bottom, the pill gone");
    n.evaluer("document.querySelector('[data-magnet-add]').click()");
    n.attendre(&format!("{BOX}.scrollHeight - {BOX}.scrollTop - {BOX}.clientHeight < 2"), "following again");
    // The same component in the chat and in a task's thread (their source carries its mark).
    let src = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/ide/src/views/Chat.tsx")).unwrap();
    assert!(src.contains("useMagnet("), "the chat uses the shared magnet");
    let src = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/ide/src/views/TaskThread.tsx")).unwrap();
    assert!(src.contains("<MagnetScroll"), "a task's thread uses the shared magnet");
    close(n, &base, thread);
}
