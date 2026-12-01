//! **The pull requests of an agent** (`GET /agents/prs`, `/agents/prs/diff`; the IDE's Merge view): a pull request is an
//! agent's when its head branch is one of its own (a view the host opened for its session, or one of its tasks).
//! Read only: `gh pr list`, `gh pr view`, `gh pr diff`, `gh api user`; never a write to GitHub, never `gh auth switch`.

use std::collections::HashMap;

use serde_json::Value;

use super::DaemonHost;

impl DaemonHost {
    /// The `gh` program to run: the one the witnesses give, else `gh`.
    pub fn set_gh_program(&self, program: Option<std::path::PathBuf>) {
        *self.gh_program.lock().unwrap_or_else(|e| e.into_inner()) = program;
    }

    /// `GET /agents/prs?agent=<agent:key>|session=<id>&state=open|all`: RED STUB.
    pub fn agent_prs(&self, _parametres: &HashMap<String, String>) -> Result<Value, String> {
        Err("les PR d'un agent : pas encore".into()) // RED STUB.
    }

    /// `GET /agents/prs/diff?pr=<n>[&path=<file>]&agent=…|session=…`: RED STUB.
    pub fn agent_pr_diff(&self, _parametres: &HashMap<String, String>) -> Result<Value, String> {
        Err("le diff d'une PR d'un agent : pas encore".into()) // RED STUB.
    }
}
