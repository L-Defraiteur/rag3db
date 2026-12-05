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
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    #[schemars(title = "Path")]
    pub path: String,
    #[schemars(title = "SHA-256")]
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UnmanagedNote {
    pub port: String,
    pub note: String,
}

fn unit_name_ok(u: &str) -> bool {
    u.len() <= 256
        && u.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && u.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-@:\\".contains(&b))
        && [".service", ".socket", ".timer", ".scope"].iter().any(|s| u.ends_with(s))
}

fn variable_name_ok(n: &str) -> bool {
    n.as_bytes().first().is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
        && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

impl InfraDeclaration {
    /// Reads and checks one declaration; a refusal says what and where.
    pub fn parse(text: &str) -> Result<Self, String> {
        let d: Self = serde_json::from_str(text).map_err(|e| format!("infra declaration: {e}"))?;
        d.check()?;
        Ok(d)
    }

    fn check(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err(format!("infra declaration: version {} is unknown (1 expected)", self.version));
        }
        let host_part = |s: &str| {
            !s.is_empty()
                && s.as_bytes()[0].is_ascii_alphanumeric()
                && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        };
        let parts: Vec<_> = self.host.split('@').collect();
        if parts.len() > 2 || !parts.iter().all(|p| host_part(p)) {
            return Err(format!("infra declaration: host « {} » is not a hostname or user@hostname", self.host));
        }
        for (name, s) in &self.services {
            let at = |what: String| format!("infra declaration, service {name}: {what}");
            if s.units.is_empty() {
                return Err(at("no unit declared".into()));
            }
            if let Some(u) = s.units.iter().find(|u| !unit_name_ok(u)) {
                return Err(at(format!("« {u} » is not a unit name")));
            }
            for a in s.binary.iter().chain(&s.libraries) {
                if !a.path.starts_with('/') {
                    return Err(at(format!("« {} » is not an absolute path", a.path)));
                }
                if a.sha256.len() != 64 || !a.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(at(format!("the digest of {} is not 64 hexadecimal digits", a.path)));
                }
            }
            for (variable, handle) in &s.secrets {
                if !variable_name_ok(variable) {
                    return Err(at(format!("« {variable} » is not a variable name")));
                }
                // Never the value: a handle of the vault, with a service, an environment and a name at least.
                let path = handle.strip_prefix("secret://vault/").unwrap_or("");
                if path.split('/').filter(|s| !s.is_empty()).count() < 3 {
                    return Err(at(format!("the secret {variable} is not a vault handle (secret://vault/<service>/<env>/<NAME>)")));
                }
            }
        }
        Ok(())
    }
}

/// Every `*.json` of a declared directory, in name order. The first file refused stops the reading and is named.
pub fn load_declarations(dir: &Path) -> Result<Vec<(PathBuf, InfraDeclaration)>, String> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("infra declarations: {}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json") && p.is_file())
        .collect();
    paths.sort();
    paths
        .into_iter()
        .map(|p| {
            let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            let d = InfraDeclaration::parse(&text).map_err(|e| format!("{}: {e}", p.display()))?;
            Ok((p, d))
        })
        .collect()
}

#[cfg(test)]
#[path = "declaration_tests.rs"]
mod tests;
