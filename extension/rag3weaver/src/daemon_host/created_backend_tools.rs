//! **The tools of a backend a teammate created, by name** (the data demo's lot A, 2 December 2026): `run_graph`,
//! `validate_graph`, the document views, `read_result` and `declare` take a `backend` naming a backend this task created
//! (`create_backend`), and only those; the call is played there. The teammate's list does not grow with each backend: the
//! same tools, one more argument.

use std::path::PathBuf;

use serde_json::{json, Value};

use super::teammate::TeammateFiles;
use super::DaemonHost;
use crate::llm::{ToolCall, Turn};
use crate::tools::ToolDef;

/// The tools that take a created backend's name.
pub(crate) const ON_A_CREATED_BACKEND: [&str; 9] = ["run_graph", "validate_graph", "describe_document", "document_range", "document_find", "read_result", "declare", "list_declarations", "read_declaration"];

/// Only the host's runtime or its created-backend tool route constructs this address.
pub(super) enum CreatedBackendAddress<'a> { Name(&'a str), Manifest(&'a std::path::Path) }

impl DaemonHost {
    /// One authority check for both the outer route and a delegated runtime context.
    pub(super) fn resolve_created_backend(&self, files: &TeammateFiles, address: CreatedBackendAddress<'_>) -> Result<std::sync::Arc<super::Hosted>, String> {
        let created = Self::backends_created_by(files);
        let selected = created.iter().find(|(name, manifest)| match &address {
            CreatedBackendAddress::Name(n) => name.as_str() == *n,
            CreatedBackendAddress::Manifest(p) => manifest.as_path() == *p,
        });
        let Some((_, manifest)) = selected else {
            let names: Vec<_> = created.iter().map(|(n,_)| n.as_str()).collect();
            return Err(match address {
                CreatedBackendAddress::Name(n) if names.is_empty() => format!("backend « {n} »: this task created no backend — create_backend makes one"),
                CreatedBackendAddress::Name(n) => format!("backend « {n} » is not one this task created; it created: {}", names.join(", ")),
                CreatedBackendAddress::Manifest(_) => "the graph's backend is outside this task's backend scope".into(),
            });
        };
        self.hosted(manifest)
    }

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
        let mut args: Value = serde_json::from_str(&call.arguments).unwrap_or(Value::Null);
        let address = args.get("backend")?;
        let refuse = |why: String| Turn::tool_result(&call.id, &call.name, json!({ "ok": false, "error": why }).to_string());
        let Some(name) = address.as_str().filter(|s| !s.trim().is_empty()) else {
            return Some(refuse("backend: a nonempty created-backend name is required".into()));
        };
        let target = match self.resolve_created_backend(files, CreatedBackendAddress::Name(name)) {
            Ok(target) => target,
            Err(why) => return Some(refuse(why)),
        };
        if let Some(o) = args.as_object_mut() {
            o.remove("backend");
        }
        let inner = ToolCall::new(call.id.clone(), call.name.clone(), args.to_string());
        let played = self.with_backend(&target, |b| {
                let outils = crate::backend_tools::BackendTools { backend: b };
                let declares = crate::declare::DeclarationTools { backend: b, inner: &outils };
                crate::agent::ToolBox::call(&declares, &inner)
            });
        Some(played.unwrap_or_else(refuse))
    }

    /// The tools a step sees, with `backend` once the task has created one: the task's own take it as an option (absent,
    /// the task's backend); those its backend does not serve are taken from a created one, the name required.
    pub(crate) fn defs_with_created_backends(&self, files: &TeammateFiles, defs: &mut Vec<ToolDef>) {
        let created = Self::backends_created_by(files);
        if created.is_empty() {
            return;
        }
        let names: Vec<&str> = created.iter().map(|(n, _)| n.as_str()).collect();
        let property = json!({ "type": "string", "enum": names, "description": "A backend this task created (create_backend): the call is played there." });
        let mut theirs: Vec<ToolDef> = Vec::new();
        for (_, manifest) in &created {
            let found = self.hosted(manifest).and_then(|h| {
                self.with_backend(&h, |b| {
                    let outils = crate::backend_tools::BackendTools { backend: b };
                    crate::agent::ToolBox::tool_defs(&crate::declare::DeclarationTools { backend: b, inner: &outils })
                })
            });
            if let Err(e) = &found {
                eprintln!("[équipier] les outils du backend créé {} ne sont pas offerts : {e}", manifest.display());
            }
            for d in found.unwrap_or_default() {
                if ON_A_CREATED_BACKEND.contains(&d.name.as_str()) && !theirs.iter().any(|t| t.name == d.name) {
                    theirs.push(d);
                }
            }
        }
        for d in defs.iter_mut().filter(|d| ON_A_CREATED_BACKEND.contains(&d.name.as_str())) {
            d.parameters["properties"]["backend"] = property.clone();
        }
        for mut d in theirs {
            if defs.iter().any(|t| t.name == d.name) {
                continue;
            }
            d.parameters["properties"]["backend"] = property.clone();
            let mut required: Vec<Value> = d.parameters["required"].as_array().cloned().unwrap_or_default();
            required.push(json!("backend"));
            d.parameters["required"] = Value::Array(required);
            defs.push(d);
        }
    }
}
