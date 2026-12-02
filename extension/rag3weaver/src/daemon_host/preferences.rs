//! **The person's IDE preferences, kept by the host** (2 December 2026): the language of the IDE, chosen by its flags.

use super::DaemonHost;
use serde_json::{json, Value};

/// The languages the IDE speaks; English by default.
pub const LANGUAGES: [&str; 2] = ["en", "fr"];

impl DaemonHost {
    /// The file of the person's IDE preferences, in their configuration.
    fn preferences_file(&self) -> Result<std::path::PathBuf, String> {
        Ok(self.racines_de_code()?.config.join("ide/preferences.json"))
    }

    fn preferences(&self) -> Result<Value, String> {
        let file = self.preferences_file()?;
        match std::fs::read_to_string(&file) {
            Ok(text) => serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
            Err(e) => Err(format!("{}: {e}", file.display())),
        }
    }

    /// The language the person chose, `None` before any choice.
    pub fn language(&self) -> Result<Option<String>, String> {
        Ok(self.preferences()?["lang"].as_str().filter(|l| LANGUAGES.contains(l)).map(str::to_string))
    }

    /// **Keeps the person's language**: one the IDE speaks, else refused naming those it speaks. Written beside then
    /// renamed, the file's other keys kept, and said on the stream (state `preferences`) so that every open window
    /// follows.
    pub fn set_language(&self, lang: &str) -> Result<String, String> {
        if !LANGUAGES.contains(&lang) {
            return Err(format!("the IDE does not speak « {lang} »: {}", LANGUAGES.join(", ")));
        }
        let file = self.preferences_file()?;
        let mut prefs = self.preferences()?;
        if !prefs.is_object() {
            prefs = json!({});
        }
        prefs["lang"] = json!(lang);
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let beside = file.with_extension("json.new");
        std::fs::write(&beside, serde_json::to_string_pretty(&prefs).map_err(|e| e.to_string())? + "\n").map_err(|e| format!("{}: {e}", beside.display()))?;
        std::fs::rename(&beside, &file).map_err(|e| format!("{}: {e}", file.display()))?;
        self.ide_flux().publier_etat("preferences", "*", json!({ "lang": lang }));
        Ok(lang.to_string())
    }
}

#[cfg(all(test, feature = "code", feature = "rag3db-native"))]
#[path = "preferences_tests.rs"]
mod tests;
