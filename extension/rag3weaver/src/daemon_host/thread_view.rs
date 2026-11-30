//! **A task's thread, composed by the host** (D3b, 30 November 2026). Not yet written: the witness comes first.
use serde_json::{json, Value};

/// The thread of a task from its mailbox and its chat's turns, by the table, in a verbosity.
pub fn compose(_table: &Value, _lines: &[Value], _turns: &[Value], verbosity: &str) -> Value {
    json!({ "verbosity": verbosity, "items": [] })
}

#[cfg(test)]
#[path = "thread_view_tests.rs"]
mod tests;
