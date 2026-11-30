//! The witnesses of the progress line the host composes while a teammate works (D3b, 30 November 2026, Lucie: « il
//! disait rien, il faisait que ses outils »): composed from the shared table `teammate/thread.json`, the same for the
//! IDE and the terminal, which show it as it is.
use serde_json::{json, Value};

use super::*;

fn table() -> Value {
    serde_json::from_slice(crate::builtin_templates::get("teammate/thread.json").unwrap()).unwrap()
}

/// **Reading files says the folder and the count**: seven `read_file` under `docs/tickets/`.
#[test]
fn reading_files_says_the_folder_and_the_count() {
    let calls: Vec<(String, Value)> = (0..7).map(|i| ("read_file".to_string(), json!({ "path": format!("docs/tickets/t{i}.md") }))).collect();
    let p = compose(&table(), &calls, false);
    assert_eq!(p, json!({ "line": "lit docs/tickets/… 7 fichiers lus", "phase": "tools", "n": 7 }));
}

/// **A search says what it looks for; a tool the table does not name says its name.**
#[test]
fn a_search_says_its_query_and_an_unknown_tool_its_name() {
    let p = compose(&table(), &[("grep_files".to_string(), json!({ "pattern": "Gravité" }))], false);
    assert_eq!(p["line"], json!("cherche « Gravité »…"));
    let p = compose(&table(), &[("fetch".to_string(), json!({ "url": "https://example.org" }))], false);
    assert_eq!(p["line"], json!("utilise fetch…"));
}

/// **Writing its report** (step_done, report): « rédige son compte rendu… ».
#[test]
fn closing_the_step_says_it_writes_its_report() {
    let calls = vec![("read_file".to_string(), json!({ "path": "a.md" }))];
    assert_eq!(compose(&table(), &calls, true), json!({ "line": "rédige son compte rendu…", "phase": "writing", "n": 1 }));
}

/// **The task's files keep the last line and relay it**: `progress.json` beside the mailbox, read back for who arrives
/// during the turn; the relay is called with it.
#[test]
fn the_tasks_files_keep_and_relay_the_last_line() {
    let dir = tempfile::tempdir().unwrap();
    let mut files = super::super::teammate::TeammateFiles::new(dir.path().to_path_buf(), "p/t");
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::<Value>::new()));
    let s = seen.clone();
    files.progress_relay = Some(super::super::teammate::MailboxRelay(std::sync::Arc::new(move |v: &Value| s.lock().unwrap().push(v.clone()))));
    let line = json!({ "line": "lit src/… 2 fichiers lus", "phase": "tools", "n": 2 });
    files.say_progress(&line);
    assert_eq!(files.progress(), Some(line.clone()));
    assert_eq!(*seen.lock().unwrap(), vec![line]);
}
