//! **The infrastructure declaration, version 2**: one file per project and environment, one service shape for every
//! host. What only one host understands sits in a service's `extras` under the adapter's name, never in the common
//! trunk. The JSON schema the console's forms are built from is generated from these types
//! ([`declaration_schema`]), with the rendering hints of [`HINTS`] laid on it, and kept in
//! `templates/infra/declaration.schema.json`.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::declaration::InfraDeclaration;

/// One project in one environment, on one adapter.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Infrastructure declaration")]
pub struct DeclarationV2 {
    /// The format's version: 2.
    #[schemars(range(min = 2, max = 2))]
    pub version: u32,
    /// The project, as the vault and the console name it.
    #[schemars(regex(pattern = r"^[a-z0-9][a-z0-9-]{0,62}$"))]
    pub project: String,
    /// The environment: prod, staging, demo, preview-<branch>…
    #[schemars(regex(pattern = r"^[a-z0-9][a-z0-9-]{0,62}$"))]
    pub environment: String,
    pub target: Target,
    #[serde(default)]
    pub services: BTreeMap<String, Service>,
    /// What an adapter needs beyond the common trunk, under its name (`cloud-run`: its GCP project, its region).
    #[serde(default)]
    pub provider: BTreeMap<String, Value>,
}

/// Where the services run.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Target {
    /// The adapter: cloud-run, scaleway, hetzner, systemd.
    #[schemars(regex(pattern = r"^[a-z0-9][a-z0-9-]{0,31}$"))]
    pub adapter: String,
}

/// What the service is; where it runs is the adapter's business.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Answers requests.
    #[default]
    Web,
    /// Works in the background.
    Worker,
    /// Runs on a schedule.
    Cron,
    /// A managed database.
    Database,
}

/// One service, the same for every host.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Service")]
pub struct Service {
    /// What the service is: web, worker, cron or database.
    #[serde(default)]
    pub role: Role,
    /// Where its code comes from. Required on every adapter but `systemd`, where the unit's extras say what runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    /// How it is built, for a source in git.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<Build>,
    /// Its ports, its address and its health.
    #[serde(default)]
    pub network: Network,
    /// Its processor, memory and instances.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resources: Option<Resources>,
    /// Its variables, and its secrets as vault handles.
    #[serde(default)]
    pub environment: Environment,
    /// A cron's schedule (systemd OnCalendar or cron syntax).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<String>,
    /// What only one adapter understands, under its name (`systemd`: units, drop-ins, environment files).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extras: BTreeMap<String, Value>,
}

/// Where the code comes from: one of git, an image, a binary.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Source {
    /// A repository, built by the host.
    #[schemars(title = "Git repository")]
    Git(GitSource),
    /// An image from a registry.
    #[schemars(title = "Container image")]
    Image(ImageSource),
    /// A binary on a machine, by its digest.
    #[schemars(title = "Binary")]
    Binary(BinarySource),
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GitSource {
    /// The repository's address.
    pub repository: String,
    /// The branch to deploy.
    #[serde(default = "main_branch")]
    pub branch: String,
    /// The folder of the service in the repository.
    #[serde(default = "dot")]
    pub root: String,
}

fn main_branch() -> String {
    "main".into()
}
fn dot() -> String {
    ".".into()
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImageSource {
    /// registry/name:tag
    pub reference: String,
    /// The digest that pins the image (sha256:…); a plan always resolves one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = r"^sha256:[0-9a-f]{64}$"))]
    pub digest: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BinarySource {
    /// The binary's absolute path.
    #[schemars(regex(pattern = r"^/"))]
    pub path: String,
    #[schemars(regex(pattern = r"^[0-9a-f]{64}$"))]
    pub sha256: String,
    /// The native libraries it loads, by digest.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub libraries: Vec<super::declaration::Artifact>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum BuildMode {
    /// Build from a Dockerfile.
    #[default]
    Dockerfile,
    /// Let the host detect the language.
    Auto,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Build {
    #[serde(default)]
    pub mode: BuildMode,
    /// The Dockerfile's path, from the service's root.
    #[serde(default = "dockerfile")]
    pub dockerfile_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_command: Option<String>,
}

fn dockerfile() -> String {
    "Dockerfile".into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    #[default]
    Http,
    Tcp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Exposure {
    /// Reachable from the Internet.
    Public,
    /// Reachable from the project's services only.
    #[default]
    Internal,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Port {
    #[schemars(range(min = 1, max = 65535))]
    pub port: u16,
    #[serde(default)]
    pub protocol: Protocol,
    #[serde(default)]
    pub exposure: Exposure,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Health {
    /// The path that answers when the service is well.
    #[serde(default = "health_path")]
    #[schemars(regex(pattern = r"^/"))]
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 1, max = 65535))]
    pub port: Option<u16>,
    /// Seconds between two probes.
    #[serde(default = "thirty")]
    #[schemars(range(min = 1, max = 3600))]
    pub interval_s: u32,
}

fn health_path() -> String {
    "/health".into()
}
fn thirty() -> u32 {
    30
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Network {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ports: Vec<Port>,
    /// The address; proposed from the service, the environment and the project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health: Option<Health>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Instances {
    #[schemars(range(min = 0, max = 1000))]
    pub min: u32,
    #[schemars(range(min = 1, max = 1000))]
    pub max: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Resources {
    /// Thousandths of a processor: 1000 is one vCPU.
    #[serde(default = "thousand")]
    #[schemars(range(min = 100, max = 64000))]
    pub cpu_millis: u32,
    #[serde(default = "five_twelve")]
    #[schemars(range(min = 128, max = 262144))]
    pub memory_mib: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instances: Option<Instances>,
}

fn thousand() -> u32 {
    1000
}
fn five_twelve() -> u32 {
    512
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Environment {
    /// Plain values (PORT, RUST_LOG); one that looks like a secret is refused.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub variables: BTreeMap<String, String>,
    /// Vault handles of this project and environment: secret://vault/<project>/<env>/<NAME>[@v].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub secrets: BTreeMap<String, String>,
}

impl DeclarationV2 {
    /// Reads and checks a version 2 declaration; a refusal says what, where, and never repeats a value.
    pub fn parse(text: &str) -> Result<Self, String> {
        let _ = text;
        Err("infra declaration v2: reading not written yet".into())
    }
}

impl InfraDeclaration {
    /// A version 1 declaration as a version 2 one for the `systemd` adapter.
    pub fn into_v2(self, project: &str, environment: &str) -> Result<DeclarationV2, String> {
        let _ = (self, project, environment);
        Err("infra declaration v2: conversion not written yet".into())
    }
}

/// The declaration's JSON schema: generated from the types, then the hints laid on it.
pub fn declaration_schema() -> Result<Value, String> {
    serde_json::to_value(schemars::schema_for!(DeclarationV2)).map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "declaration_v2_tests.rs"]
mod tests;
