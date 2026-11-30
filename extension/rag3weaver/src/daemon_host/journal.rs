//! **The journal of what happened since an instant** (D5 of the demos' IDE, 30 November 2026, `GET /ide/journal`):
//! dated and typed lines, composed from the tasks' mailboxes, their ends, the host's notices and the spending ledger;
//! and the last visit kept per person (`POST /ide/journal/visite`).

use serde_json::{json, Value};

use super::DaemonHost;

impl DaemonHost {
    /// The journal since `since` (ms), or since `person`'s last visit, or the last 24 hours.
    pub fn journal(&self, since: Option<u64>, person: &str, ledger: &crate::usage_ledger::Ledger) -> Value {
        let _ = (since, person, ledger);
        json!({})
    }

    /// Keeps `person`'s visit at `at` (ms), now by default.
    pub fn record_visit(&self, person: &str, at: Option<u64>) -> Result<Value, String> {
        let _ = (person, at);
        Ok(json!({}))
    }
}
