//! **The last visit is kept per person** (D5 of the demos' IDE, 30 Nov 2026, `POST /ide/journal/visite`): recorded, it
//! is the journal's instant when none is given; a person who never came is shown the last 24 hours. By the host's own
//! path. A module of its own.

use crate::daemon_host::chat_qui_code::hote;
use super::*;

fn no_model() -> ChatModel {
    Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn crate::llm::Llm>, String> { Err("no model in this witness".into()) })
}

#[test]
fn the_last_visit_is_kept_per_person_and_is_the_journals_instant() {
    let d = tempfile::tempdir().unwrap();
    let host = Arc::new(hote(d.path(), no_model()));
    let ledger = crate::usage_ledger::Ledger::new(d.path().join("usage"), d.path().join("prices.json"));
    host.record_visit("lucie", Some(1_796_000_000_000)).expect("recorded");
    let j = host.journal(None, "lucie", &ledger);
    assert_eq!(j["last_visit"]["at"].as_u64(), Some(1_796_000_000_000), "kept: {j:#}");
    assert_eq!(j["since"].as_u64(), Some(1_796_000_000_000), "the journal's instant: {j:#}");
    let other = host.journal(None, "bob", &ledger);
    let (since, until) = (other["since"].as_u64().unwrap_or(0), other["until"].as_u64().unwrap_or(0));
    assert!(other["last_visit"]["at"].is_null() && until.saturating_sub(since) == 24 * 3_600_000, "never came: the last 24 hours: {other:#}");
}
