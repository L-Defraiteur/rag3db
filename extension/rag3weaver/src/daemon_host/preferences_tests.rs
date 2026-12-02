//! **The person's IDE preferences, kept by the host** (2 December 2026: the IDE in English by default, French by a
//! flag, the choice kept per person and valid at the next opening, in every window). `GET /ide/preferences` gives the
//! language chosen, `null` before any choice; `POST /ide/preferences {lang}` keeps it in the person's configuration and
//! says it on the stream; a language the IDE does not speak is refused.

use crate::daemon_host::atelier_fichiers::tests::atelier;

#[test]
fn the_persons_language_is_kept_by_the_host_and_an_unknown_one_refused() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    assert_eq!(a.host.language().unwrap(), None, "no choice yet");
    assert_eq!(a.host.set_language("fr").unwrap(), "fr");
    assert_eq!(a.host.language().unwrap().as_deref(), Some("fr"), "kept");
    let file = a.host.racines_de_code().unwrap().config.join("ide/preferences.json");
    assert!(std::fs::read_to_string(&file).unwrap_or_default().contains("\"fr\""), "in the person's configuration: {}", file.display());
    let e = a.host.set_language("de").expect_err("a language the IDE does not speak");
    assert!(e.contains("de") && e.contains("en") && e.contains("fr"), "the refusal names it and the languages spoken: {e}");
    assert_eq!(a.host.language().unwrap().as_deref(), Some("fr"), "a refusal keeps the choice");
    assert_eq!(a.host.set_language("en").unwrap(), "en");
    assert_eq!(a.host.language().unwrap().as_deref(), Some("en"));
}
