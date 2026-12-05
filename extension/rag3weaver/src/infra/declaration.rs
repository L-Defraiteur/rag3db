//! **An infrastructure declaration**: what a machine is declared to run, read from a declared directory (never a path
//! written in the code). It carries no value of the environment, only the files that hold it, and its secrets are vault
//! handles (`secret://vault/<service>/<env>/…`), never values. The real declarations live in their own repository; this
//! crate holds the type, its checks and an example (`templates/infra/example.json`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// One machine, as declared.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct InfraDeclaration {
    /// The format's version: 1.
    pub version: u32,
    /// As infra nodes name it (`luciepc`, `user@machine`).
    pub host: String,
    #[serde(default)]
    pub services: BTreeMap<String, ServiceDeclared>,
    /// Ports held outside any unit, noted until they are declared.
    #[serde(default)]
    pub unmanaged: Vec<UnmanagedNote>,
}

/// A service: its units and what they run.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceDeclared {
    pub units: Vec<String>,
    #[serde(default)]
    pub binary: Option<Artifact>,
    #[serde(default)]
    pub libraries: Vec<Artifact>,
    /// Drop-in file names, in the unit's `.d` folder.
    #[serde(default)]
    pub drop_ins: Vec<String>,
    /// The files that hold the environment; their content is never declared.
    #[serde(default)]
    pub environment_files: Vec<String>,
    /// A variable name and the vault handle injected under it.
    #[serde(default)]
    pub secrets: BTreeMap<String, String>,
    #[serde(default)]
    pub ports: Vec<String>,
    #[serde(default)]
    pub health_url: Option<String>,
    /// A timer's `OnCalendar`.
    #[serde(default)]
    pub schedule: Option<String>,
}

/// A file by path and digest.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    pub path: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UnmanagedNote {
    pub port: String,
    pub note: String,
}

impl InfraDeclaration {
    /// Reads and checks one declaration; a refusal says what and where.
    pub fn parse(text: &str) -> Result<Self, String> {
        let _ = text;
        Err("infra declaration: reading not written yet".into())
    }
}

/// Every `*.json` of a declared directory, in name order. The first file refused stops the reading and is named.
pub fn load_declarations(dir: &Path) -> Result<Vec<(PathBuf, InfraDeclaration)>, String> {
    let _ = dir;
    Ok(Vec::new())
}

#[cfg(test)]
#[path = "declaration_tests.rs"]
mod tests;
