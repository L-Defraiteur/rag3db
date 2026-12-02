//! **The progress line of a working teammate** (D3b, 30 November 2026, Lucie: « il disait rien, il faisait que ses
//! outils »). While a step runs, the host composes one line from the step's calls so far and the shared table
//! `teammate/thread.json` (`progress`): the phrase of the last tool, with the folder, query, path or command it aimed at,
//! and the count of that tool's calls in the step when the table counts it — « lit docs/tickets/… 7 fichiers lus »;
//! « rédige son compte rendu… » once the teammate closes its step. The line goes to the task's files (`progress.json`)
//! and to the host's stream (state `teammate_progress`), and the IDE and the terminal show it as it is.
use serde_json::{json, Value};

impl super::DaemonHost {
    /// **A thread table of the witness's own** (2 December 2026): the host's steps read it in place of the person's.
    pub fn with_thread_table(mut self, table: Value) -> Self {
        self.thread_table = Some(table);
        self
    }
    /// The thread table the host's steps read.
    pub(crate) fn thread_table(&self) -> Value {
        self.thread_table.clone().unwrap_or_else(table)
    }
}

/// The table: the person's copy in its place, else the shipped one.
pub fn table() -> Value {
    let config = crate::code_tree::Roots::of_user().ok().map(|r| r.config);
    table_in(config.as_deref())
}

/// **The table under the configuration `config`, key by key** (1 Dec 2026): each top key from the person's copy when it
/// has it, else from the shipped table; a copy older than a key never loses it. The one reading of the thread, the
/// progress line and the journal.
pub(crate) fn table_in(config: Option<&std::path::Path>) -> Value {
    let mut table = crate::dataflow::table_node::read_table("teammate/thread.json", None).map(|(v, _)| v).unwrap_or(Value::Null);
    let copy = config.and_then(|c| crate::dataflow::table_node::read_table("teammate/thread.json", Some(c)).ok()).filter(|(_, from)| *from == "user");
    if let (Some(t), Some((Value::Object(own), _))) = (table.as_object_mut(), copy) {
        for (k, v) in own {
            t.insert(k, v);
        }
    }
    table
}

/// The folder of a path, as said: `docs/tickets/`, or `./` at the root.
fn folder_of(path: &str) -> String {
    match path.trim_start_matches("./").rsplit_once('/') {
        Some((dir, _)) if !dir.is_empty() => format!("{dir}/"),
        _ => "./".to_string(),
    }
}

/// The line for the calls of the step so far (`{tool, arguments}` each, in order); `writing` once the step is closing.
pub fn compose(table: &Value, calls: &[(String, Value)], writing: bool) -> Value {
    let p = &table["progress"];
    let n = calls.len();
    if writing {
        return json!({ "line": p["writing"].as_str().unwrap_or("…"), "phase": "writing", "n": n });
    }
    let Some((tool, args)) = calls.last() else {
        return json!({ "line": p["thinking"].as_str().unwrap_or("…"), "phase": "thinking", "n": 0 });
    };
    let short = |s: &str| -> String { s.chars().take(60).collect() };
    let path = args["path"].as_str().unwrap_or_default();
    let query = args["query"].as_str().or_else(|| args["pattern"].as_str()).unwrap_or_default();
    let phrase = match p["tools"][tool.as_str()].as_str() {
        Some(t) => t
            .replace("{folder}", &folder_of(path))
            .replace("{path}", path)
            .replace("{query}", &format!("« {} »", short(query)))
            .replace("{command}", &format!("`{}`", short(args["command"].as_str().unwrap_or_default()))),
        None => p["other"].as_str().unwrap_or("{tool}").replace("{tool}", tool),
    };
    let line = match p["counts"][tool.as_str()].as_str() {
        Some(c) => format!("{phrase}… {}", c.replace("{n}", &calls.iter().filter(|(t, _)| t == tool).count().to_string())),
        None => format!("{phrase}…"),
    };
    json!({ "line": line, "phase": "tools", "n": n })
}

/// **The progress while a call to the model has not answered** (2 December 2026: a first call to DeepSeek took 3 min 30 s
/// with an empty line): the model named, the instant the call started (the page counts the seconds from it), and the
/// table's threshold past which the page says the provider is slow.
pub fn waiting(table: &Value, model: &str, since_ms: u64) -> Value {
    let p = &table["progress"];
    json!({
        "line": p["waiting"].as_str().unwrap_or("en attente du modèle {model}").replace("{model}", model),
        "phase": "waiting",
        "since_ms": since_ms,
        "slow_after_s": p["slow_after_s"].as_u64().unwrap_or(30),
        "slow": p["slow"].as_str().unwrap_or("réponse lente du fournisseur"),
    })
}

#[cfg(test)]
#[path = "thread_progress_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "thread_table_per_key_tests.rs"]
mod per_key_tests;
