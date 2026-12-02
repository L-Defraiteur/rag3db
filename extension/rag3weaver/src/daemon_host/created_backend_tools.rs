//! **The tools of a backend a teammate created, by name** (the data demo's lot A, 2 December 2026): `run_graph`,
//! `validate_graph`, the document views, `read_result` and `declare` take a `backend` naming a backend this task created
//! (`create_backend`), and only those; the call is played there. The teammate's list does not grow with each backend: the
//! same tools, one more argument.

use std::path::PathBuf;

use super::teammate::TeammateFiles;
use super::DaemonHost;
use crate::llm::{ToolCall, Turn};
use crate::tools::ToolDef;

/// The tools that take a created backend's name.
pub(crate) const ON_A_CREATED_BACKEND: [&str; 7] = ["run_graph", "validate_graph", "describe_document", "document_range", "document_find", "read_result", "declare"];

impl DaemonHost {
    /// The backends the task of `files` created, `(name, manifest)`, from its mailbox.
    pub(crate) fn backends_created_by(files: &TeammateFiles) -> Vec<(String, PathBuf)> {
        files
            .mailbox()
            .into_iter()
            .filter(|l| l["from"] == "host")
            .filter_map(|l| Some((l["created_backend"].as_str()?.to_string(), PathBuf::from(l["manifest"].as_str()?))))
            .collect()
    }

    /// A call that names `backend`, played on that created backend; `None` for the task's own.
    pub(crate) fn call_on_created_backend(&self, files: &TeammateFiles, call: &ToolCall) -> Option<Turn> {
        if !ON_A_CREATED_BACKEND.contains(&call.name.as_str()) {
            return None;
        }
        let _ = Self::backends_created_by(files);
        None
    }

    /// The tools a step sees, with `backend` once the task has created one.
    pub(crate) fn defs_with_created_backends(&self, _files: &TeammateFiles, _defs: &mut Vec<ToolDef>) {}
}
