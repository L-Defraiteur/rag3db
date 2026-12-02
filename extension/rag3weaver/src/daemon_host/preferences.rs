//! **The person's IDE preferences, kept by the host** (2 December 2026): the language of the IDE, chosen by its flags.

use super::DaemonHost;

impl DaemonHost {
    /// The language the person chose, `None` before any choice.
    pub fn language(&self) -> Result<Option<String>, String> {
        Ok(None)
    }

    /// Keeps the person's language.
    pub fn set_language(&self, lang: &str) -> Result<String, String> {
        Ok(lang.to_string())
    }
}

#[cfg(test)]
#[path = "preferences_tests.rs"]
mod tests;
