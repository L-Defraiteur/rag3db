//! **The model's thinking, kept beside the turn and out of its context** (Lucie, a request renewed on 29 Nov 2026).
//! The table `templates/teammate/graphs/keep_thinking.json` (the user's own file of that name under her configuration
//! takes its place) says the folder and the bound per turn; each piece of thinking the turn's steps receive is
//! appended to `<folder>/turn-<n>.md` in the task's folder, under a head for its step and call. Nothing is read back
//! into the model's context.

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde::Deserialize;

use super::teammate::TeammateFiles;
use super::DaemonHost;

const USER_TABLE: &str = "templates/teammate/graphs/keep_thinking.json";
const SHIPPED_TABLE: &str = include_str!("../../templates/teammate/graphs/keep_thinking.json");

#[derive(Deserialize)]
struct Table {
    #[serde(default = "on")]
    on: bool,
    folder: String,
    max_chars_per_turn: usize,
}

fn on() -> bool {
    true
}

#[derive(Default)]
struct Written {
    chars: usize,
    last: Option<(usize, u64)>,
    cut: bool,
}

/// **The thinking file of one turn**, shared by its steps.
pub(crate) struct ThinkingKeeper {
    path: PathBuf,
    max_chars: usize,
    written: Mutex<Written>,
}

impl ThinkingKeeper {
    /// Appends a piece of the thinking of `step`'s model call `call`, under a head when the call changes; past the
    /// bound, one line says the rest of the turn's thinking is not kept.
    pub(crate) fn keep(&self, step: usize, call: u64, text: &str) {
        let mut w = self.written.lock().unwrap_or_else(|p| p.into_inner());
        if w.cut {
            return;
        }
        let mut out = String::new();
        if w.last != Some((step, call)) {
            out.push_str(&format!("\n\n## Pas {step}, appel {}\n\n", call + 1));
            w.last = Some((step, call));
        }
        let room = self.max_chars.saturating_sub(w.chars);
        let n = text.chars().count();
        if n > room {
            out.extend(text.chars().take(room));
            out.push_str(&format!("\n\n[la suite de la réflexion de ce tour n'est pas gardée : borne de {} caractères, keep_thinking.json]\n", self.max_chars));
            w.cut = true;
        } else {
            out.push_str(text);
        }
        w.chars += n.min(room);
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::OpenOptions::new().create(true).append(true).open(&self.path) {
            Ok(mut f) => {
                let _ = f.write_all(out.as_bytes());
            }
            Err(e) => eprintln!("[équipier] la réflexion ne se garde pas dans {} : {e}", self.path.display()),
        }
    }
}

impl DaemonHost {
    /// **The thinking file of the turn starting now in `files`**: the turn's number is one after the turns ended in
    /// its mailbox. `None` when the table says off, or no table reads (said on stderr).
    pub(crate) fn thinking_keeper(&self, files: &TeammateFiles) -> Option<Arc<ThinkingKeeper>> {
        let read = |text: &str| serde_json::from_str::<Table>(text).map_err(|e| format!("keep_thinking.json : {e}"));
        let user = self.racines_de_code().ok().and_then(|r| std::fs::read_to_string(r.config.join(USER_TABLE)).ok()).filter(|t| !t.trim().is_empty());
        let table = match user.as_deref().map(read) {
            Some(Ok(t)) => t,
            Some(Err(e)) => {
                eprintln!("[équipier] {e} : la table livrée s'applique");
                read(SHIPPED_TABLE).ok()?
            }
            None => read(SHIPPED_TABLE).map_err(|e| eprintln!("[équipier] livrée : {e}")).ok()?,
        };
        if !table.on || table.folder.trim().is_empty() || table.folder.contains("..") {
            return None;
        }
        let turn = files.mailbox().iter().filter(|l| l["kind"] == "ended").count() + 1;
        Some(Arc::new(ThinkingKeeper { path: files.dir.join(&table.folder).join(format!("turn-{turn}.md")), max_chars: table.max_chars_per_turn, written: Mutex::new(Written::default()) }))
    }
}
