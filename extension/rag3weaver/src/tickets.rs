//! **A repository's tickets, for the board** (29 November 2026, lot A of the hive's home): the open tickets of a
//! repository, each with its header's fields, read by the declared table `templates/tickets/tickets.json` — the one
//! `scripts/check_tickets.py` checks them by, so the board and the check never disagree on what a header says.
//!
//! Where a ticket lives is `check_tickets.py`'s rule: `docs/tickets/<name>.md` and `docs/<session>/tickets/<name>.md`
//! are open, `docs/tickets/closed/<name>.md` closed. A ticket out of `closed/` whose State's first word closes it is
//! listed apart, as misfiled, for someone to move.
use serde_json::{json, Value};
use std::path::Path;

/// The table a ticket's header reads by: its field line, the first word of a State, the words that close it, and the
/// board's names for the fields it shows.
pub struct TicketTable {
    field: regex::Regex,
    first_word: regex::Regex,
    canonical: Vec<String>,
    closed_words: Vec<String>,
    board: serde_json::Map<String, Value>,
}

impl TicketTable {
    /// The shipped table, compiled into the binary.
    pub fn shipped() -> Result<Self, String> {
        Self::from_json(include_str!("../templates/tickets/tickets.json"))
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        let t: Value = serde_json::from_str(text).map_err(|e| format!("tickets.json : {e}"))?;
        let words = |k: &str| -> Vec<String> { t[k].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect() };
        let re = |k: &str| regex::Regex::new(t[k].as_str().unwrap_or_default()).map_err(|e| format!("tickets.json, {k} : {e}"));
        // As Python's `re.match`, which check_tickets.py reads the first word with: from the start of the State.
        let first_word = regex::Regex::new(&format!("^(?:{})", t["first_word"].as_str().unwrap_or_default())).map_err(|e| format!("tickets.json, first_word : {e}"))?;
        Ok(TicketTable {
            field: re("field")?,
            first_word,
            canonical: words("required").into_iter().chain(words("known")).collect(),
            closed_words: words("closed_words"),
            board: t["board"].as_object().cloned().unwrap_or_default(),
        })
    }

    /// The title and the header's fields of a ticket (names brought to their canonical form), as `check_tickets.entete`.
    pub fn header(&self, text: &str) -> (Option<String>, Vec<(String, String)>) {
        let mut title = None;
        let mut fields: Vec<(String, String)> = Vec::new();
        let mut current = false;
        for line in text.lines() {
            if title.is_none() && line.starts_with("# ") {
                title = Some(line[2..].trim().to_string());
                continue;
            }
            if line.starts_with("## ") {
                break;
            }
            if let Some(m) = self.field.captures(line) {
                let raw = m[1].trim();
                let name = self.canonical.iter().find(|c| c.to_lowercase() == raw.to_lowercase()).cloned().unwrap_or_else(|| raw.to_string());
                fields.retain(|(n, _)| *n != name);
                fields.push((name, m[2].trim().to_string()));
                current = true;
            } else if current && line.starts_with("  ") && !line.trim().is_empty() {
                if let Some((_, v)) = fields.last_mut() {
                    v.push(' ');
                    v.push_str(line.trim());
                }
            } else {
                current = false;
            }
        }
        (title, fields)
    }

    /// Whether a State closes the ticket: its first word is one of the closing words.
    pub fn closes(&self, state: &str) -> bool {
        let word = self.first_word.captures(state).map(|m| m[1].to_lowercase()).unwrap_or_default();
        self.closed_words.iter().any(|w| *w == word)
    }
}

fn is_ticket(name: &str) -> bool {
    name.ends_with(".md") && name != "README.md" && name != "INDEX.md"
}

/// The open tickets of a repository: `{tickets: [{path, title, state, family, gravity, reachable, fields}], misfiled:
/// [path]}`, sorted by path. Nothing is written.
pub fn open_tickets(repo: &Path, table: &TicketTable) -> Value {
    read_tickets(repo, table, false)
}

/// The same canonical locations and header table, including explicitly requested closed tickets.
pub fn all_tickets(repo: &Path, table: &TicketTable) -> Value {
    read_tickets(repo, table, true)
}

/// Resolve a ticket source only inside the captured repository. Never follow a link outside it.
pub(crate) fn ticket_source(repo: &Path, rel: &str) -> Result<std::path::PathBuf, String> {
    let root = repo.canonicalize().map_err(|e| format!("ticket project: {e}"))?;
    let path = Path::new(rel);
    if path.is_absolute() || path.components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
        return Err("ticket id must name a source in this project".into());
    }
    let source = root.join(path).canonicalize().map_err(|e| format!("ticket source: {e}"))?;
    if !source.starts_with(&root) { return Err("ticket source is outside this project".into()); }
    Ok(source)
}

fn read_tickets(repo: &Path, table: &TicketTable, include_closed: bool) -> Value {
    let docs = repo.join("docs");
    let mut candidates: Vec<String> = Vec::new();
    let mut list = |dir: &Path, rel: &str| {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if e.path().is_file() && is_ticket(&name) {
                candidates.push(format!("{rel}/{name}"));
            }
        }
    };
    list(&docs.join("tickets"), "docs/tickets");
    if include_closed { list(&docs.join("tickets/closed"), "docs/tickets/closed"); }
    for e in std::fs::read_dir(&docs).into_iter().flatten().flatten() {
        let session = e.file_name().to_string_lossy().to_string();
        if session != "tickets" && e.path().join("tickets").is_dir() {
            list(&e.path().join("tickets"), &format!("docs/{session}/tickets"));
        }
    }
    candidates.sort();
    let name_of = |key: &str| table.board.get(key).and_then(Value::as_str).unwrap_or(key).to_string();
    let (mut tickets, mut misfiled) = (Vec::new(), Vec::new());
    for rel in candidates {
        let Ok(source) = ticket_source(repo, &rel) else { continue };
        let Ok(text) = std::fs::read_to_string(source) else { continue };
        let (title, fields) = table.header(&text);
        let get = |key: &str| fields.iter().find(|(n, _)| *n == name_of(key)).map(|(_, v)| v.clone());
        let closed_by_state = get("state").is_some_and(|s| table.closes(&s));
        let filed_closed = rel.starts_with("docs/tickets/closed/");
        if closed_by_state && !filed_closed { misfiled.push(rel.clone()); }
        if !include_closed && closed_by_state { continue; }
        let family = get("family").and_then(|f| f.split_whitespace().next().map(|w| w.trim_matches(|c| ".,;".contains(c)).to_string()));
        tickets.push(json!({
            "source_hash": crate::hash::content_hash(&text),
            "closed": closed_by_state || filed_closed,
            "path": rel,
            "title": title,
            "state": get("state"),
            "family": family,
            "gravity": get("gravity"),
            "reachable": get("reachable"),
            "fields": Value::Object(fields.iter().map(|(k, v)| (k.clone(), json!(v))).collect()),
        }));
    }
    json!({ "tickets": tickets, "misfiled": misfiled })
}

#[cfg(test)]
#[path = "tickets_tests.rs"]
mod tests;
