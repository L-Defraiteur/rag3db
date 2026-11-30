//! **The themes derived from « ruche »** (30 November 2026). Not yet written: the witness comes first.
use serde_json::Value;

/// A theme with its IDE tokens derived from its principal colour, when it does not declare them.
pub fn derive_theme(theme: Value) -> Value {
    theme
}

#[cfg(test)]
#[path = "theme_derivation_tests.rs"]
mod tests;
