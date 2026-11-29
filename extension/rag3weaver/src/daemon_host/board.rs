//! **The board of the hive's home** (29 November 2026). Not yet written: the witness comes first.
use serde_json::{json, Value};
use std::path::Path;

/// The column a card goes to.
pub fn column_of(_columns: &[Value], _card: &Value) -> Option<String> {
    None
}

impl super::DaemonHost {
    /// The board, the user's copy of its table at `user_copy`.
    pub fn board_with(&self, _user_copy: &Path) -> Value {
        json!({})
    }
}
