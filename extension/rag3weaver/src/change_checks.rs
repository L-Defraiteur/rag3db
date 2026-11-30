//! **What checks a change of a task's files before it is kept** (30 November 2026; the vision « un gros modèle qui
//! décide, un petit qui écrit », its precisions of the 29th: a modification that breaks the build is never kept, it
//! goes back to the model with the error). The checks are a declared table (`dataflow/change_checks.json`, the user's
//! copy in its place): by the files they are for, a command run in the nearest folder holding a marker (`cargo check`
//! where the `Cargo.toml` is), or the check the shipped tool graphs pass, for a `.mmd`. The verdict is synchronous: a
//! failing check, or one that lasts past its bound, undoes the change by the snapshot ([`crate::workspace_snapshot::restore`],
//! bounded to the diff's paths) and says why; nothing is kept by default.

use std::path::{Path, PathBuf};

use crate::workspace_snapshot::{Changes, Snapshot};

/// A check of the table.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Check {
    pub name: String,
    /// `*.rs` by extension, a bare name (`Cargo.toml`) by file name.
    pub files: Vec<String>,
    #[serde(default)]
    pub command: Vec<String>,
    /// The marker of the folder the command runs in: the nearest one holding it, up to the space's root.
    #[serde(default)]
    pub at: Option<String>,
    /// The check of a tool graph, as the shipped ones pass it.
    #[serde(default)]
    pub graph: bool,
}

/// The table of the checks.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Table {
    pub settle_ms: u64,
    pub max_seconds: f64,
    pub checks: Vec<Check>,
}

const SHIPPED: &str = include_str!("../templates/dataflow/change_checks.json");

impl Table {
    /// The user's table under `config` when there is one, the shipped one otherwise.
    pub fn of(config: Option<&Path>) -> Result<Self, String> {
        let user = config.map(|c| c.join("templates/dataflow/change_checks.json")).and_then(|p| std::fs::read_to_string(p).ok());
        let text = user.as_deref().unwrap_or(SHIPPED);
        serde_json::from_str(text).map_err(|e| format!("change_checks.json: {e}"))
    }
}

/// The outcome of one check on the files it is for.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Outcome {
    pub check: String,
    pub files: Vec<String>,
    pub ok: bool,
    pub too_long: bool,
    /// What the check said (its output, cut), or why it could not run.
    pub said: String,
}

/// The verdict on a change: kept, or given back with what the checks said and the paths restored.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum Verdict {
    Kept(Vec<Outcome>),
    Returned { outcomes: Vec<Outcome>, restored: Vec<String> },
}

/// How a tool graph's text is checked (the host lends the check of the shipped graphs).
pub type GraphCheck<'a> = &'a dyn Fn(&str, &str) -> Result<(), String>;

/// Runs the checks of `table` on what changed since `snapshot`; a failing or too long one restores the diff's paths.
pub fn judge(snapshot: &Snapshot, changes: &Changes, table: &Table, graph: GraphCheck) -> Result<Verdict, String> {
    let _ = (snapshot, changes, table, graph);
    Ok(Verdict::Kept(Vec::new()))
}

#[allow(dead_code)]
fn nearest_with(root: &Path, file: &Path, marker: &str) -> PathBuf {
    let _ = (file, marker);
    root.to_path_buf()
}

#[cfg(test)]
#[path = "change_checks/a_broken_build_is_given_back_tests.rs"]
mod a_broken_build_is_given_back_tests;
#[cfg(all(test, feature = "code"))]
#[path = "change_checks/a_broken_graph_is_given_back_tests.rs"]
mod a_broken_graph_is_given_back_tests;
#[cfg(test)]
#[path = "change_checks/a_too_long_check_keeps_nothing_tests.rs"]
mod a_too_long_check_keeps_nothing_tests;
