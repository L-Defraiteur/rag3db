//! **A witness of the session hook never reads the person's configuration** (ticket
//! `2026-12-01-un-temoin-du-crochet-lit-la-configuration-de-l-utilisateur`).
//!
//! `Reglage::defaut()` takes its block templates from `~/.config/rag3weaver/hooks`, the person's overrides of the
//! shipped ones. The witnesses start from it: on a machine holding an override written before the shipped text
//! changed, they judged that override, not the code, and turned red there only (the tablet, 1 December 2026: a
//! `SessionStart.md` of 7 November, before the text of 21 November). Under the witnesses, the templates directory is
//! one of their own, as the journal already is.

use super::Reglage;

#[test]
fn under_the_witnesses_the_default_settings_never_point_at_the_person_s_config() {
    let r = Reglage::defaut();
    let maison = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
    let config = maison.join(".config");
    assert!(
        !r.templates_dir.starts_with(&config),
        "the templates directory of the witnesses is the person's: {}",
        r.templates_dir.display()
    );
    assert!(!r.journal.starts_with(&config), "the journal of the witnesses is the person's: {}", r.journal.display());
}
