//! **The projects** (the catalogue's lot 10d3, 1 December 2026; Lucie's model: a project is a board on which
//! repositories and backends plug in, and one repository or backend may plug into several). Declared in
//! `<config>/projects.json` — `{projects: [{id, name, repos: [<path>], backends: [<manifest>]}]}`, held by the person's
//! copy — and served resolved by `GET /ide/projects`, the open repositories that no project names each an implicit
//! project, as before.

use serde_json::Value;

use super::DaemonHost;

impl DaemonHost {
    /// The projects, resolved: the declared ones in their order, then one implicit project per open repository no
    /// project names, by name.
    pub fn projects(&self) -> Result<Value, String> {
        Err("projects: not written yet".into())
    }

    /// A new empty project, its id derived from its name when not given; an id or a name taken is refused.
    pub fn create_project(&self, id: Option<&str>, name: &str) -> Result<Value, String> {
        let _ = (id, name);
        Err("create_project: not written yet".into())
    }

    /// A repository plugged into a project (by its id or its name).
    pub fn attach_repo(&self, project: &str, path: &std::path::Path) -> Result<Value, String> {
        let _ = (project, path);
        Err("attach_repo: not written yet".into())
    }
}
