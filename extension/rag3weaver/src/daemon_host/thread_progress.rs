//! **The progress line of a working teammate** (D3b, 30 November 2026). Not yet written: the witness comes first.
use serde_json::Value;

/// The line for the calls of the step so far.
pub fn compose(_table: &Value, _calls: &[(String, Value)], _writing: bool) -> Value {
    Value::Null
}

#[cfg(test)]
#[path = "thread_progress_tests.rs"]
mod tests;
