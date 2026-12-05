//! **The infrastructure declaration, version 2**: one file per project and environment, one service shape for every
//! host. What only one host understands sits in a service's `extras` under the adapter's name, never in the common
//! trunk. The JSON schema the console's forms are built from is generated from these types
//! ([`declaration_schema`]), with the rendering hints of [`HINTS`] laid on it, and kept in
//! `templates/infra/declaration.schema.json`.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::declaration::InfraDeclaration;

/// One project in one environment, on one adapter.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Infrastructure declaration")]
pub struct DeclarationV2 {
    /// The format's version: 2.
    #[schemars(range(min = 2, max = 2))]
    #[schemars(title = "Format version")]
    pub version: u32,
    /// The project, as the vault and the console name it.
    #[schemars(regex(pattern = r"^[a-z0-9][a-z0-9-]{0,62}$"))]
    #[schemars(title = "Project")]
    pub project: String,
    /// The environment: prod, staging, demo, preview-<branch>…
    #[schemars(regex(pattern = r"^[a-z0-9][a-z0-9-]{0,62}$"))]
    #[schemars(title = "Environment")]
    pub environment: String,
    #[schemars(title = "Target")]
    pub target: Target,
    #[serde(default)]
    #[schemars(title = "Services")]
    pub services: BTreeMap<String, Service>,
    /// What an adapter needs beyond the common trunk, under its name (`cloud-run`: its GCP project, its region).
    #[serde(default)]
    #[schemars(title = "Adapter settings")]
    pub provider: BTreeMap<String, Value>,
}

/// Where the services run.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Target {
    /// The adapter: cloud-run, scaleway, hetzner, systemd.
    #[schemars(regex(pattern = r"^[a-z0-9][a-z0-9-]{0,31}$"))]
    #[schemars(title = "Adapter")]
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
    #[schemars(title = "Role")]
    pub role: Role,
    /// Where its code comes from. Required on every adapter but `systemd`, where the unit's extras say what runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "Source")]
    pub source: Option<Source>,
    /// How it is built, for a source in git.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "Build")]
    pub build: Option<Build>,
    /// Its ports, its address and its health.
    #[serde(default)]
    #[schemars(title = "Network")]
    pub network: Network,
    /// Its processor, memory and instances.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "Resources")]
    pub resources: Option<Resources>,
    /// Its variables, and its secrets as vault handles.
    #[serde(default)]
    #[schemars(title = "Environment")]
    pub environment: Environment,
    /// A cron's schedule (systemd OnCalendar or cron syntax).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "Schedule")]
    pub schedule: Option<String>,
    /// What only one adapter understands, under its name (`systemd`: units, drop-ins, environment files).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[schemars(title = "Adapter extras")]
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
    #[schemars(title = "Repository")]
    pub repository: String,
    /// The branch to deploy.
    #[serde(default = "main_branch")]
    #[schemars(title = "Branch")]
    pub branch: String,
    /// The folder of the service in the repository.
    #[serde(default = "dot")]
    #[schemars(title = "Root folder")]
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
    #[schemars(title = "Image")]
    pub reference: String,
    /// The digest that pins the image (sha256:…); a plan always resolves one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = r"^sha256:[0-9a-f]{64}$"))]
    #[schemars(title = "Digest")]
    pub digest: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BinarySource {
    /// The binary's absolute path.
    #[schemars(regex(pattern = r"^/"))]
    #[schemars(title = "Binary path")]
    pub path: String,
    #[schemars(regex(pattern = r"^[0-9a-f]{64}$"))]
    #[schemars(title = "SHA-256")]
    pub sha256: String,
    /// The native libraries it loads, by digest.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(title = "Native libraries")]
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
    #[schemars(title = "Build mode")]
    pub mode: BuildMode,
    /// The Dockerfile's path, from the service's root.
    #[serde(default = "dockerfile")]
    #[schemars(title = "Dockerfile")]
    pub dockerfile_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "Build command")]
    pub build_command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "Start command")]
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
    #[schemars(title = "Port")]
    pub port: u16,
    #[serde(default)]
    #[schemars(title = "Protocol")]
    pub protocol: Protocol,
    #[serde(default)]
    #[schemars(title = "Exposure")]
    pub exposure: Exposure,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Health {
    /// The path that answers when the service is well.
    #[serde(default = "health_path")]
    #[schemars(regex(pattern = r"^/"))]
    #[schemars(title = "Health check path")]
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 1, max = 65535))]
    #[schemars(title = "Health check port")]
    pub port: Option<u16>,
    /// Seconds between two probes.
    #[serde(default = "thirty")]
    #[schemars(range(min = 1, max = 3600))]
    #[schemars(title = "Health check interval (s)")]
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
    #[schemars(title = "Ports")]
    pub ports: Vec<Port>,
    /// The address; proposed from the service, the environment and the project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "Domain")]
    pub domain: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "Health check")]
    pub health: Option<Health>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Instances {
    #[schemars(range(min = 0, max = 1000))]
    #[schemars(title = "Minimum instances")]
    pub min: u32,
    #[schemars(range(min = 1, max = 1000))]
    #[schemars(title = "Maximum instances")]
    pub max: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Resources {
    /// Thousandths of a processor: 1000 is one vCPU.
    #[serde(default = "thousand")]
    #[schemars(range(min = 100, max = 64000))]
    #[schemars(title = "CPU")]
    pub cpu_millis: u32,
    #[serde(default = "five_twelve")]
    #[schemars(range(min = 128, max = 262144))]
    #[schemars(title = "Memory")]
    pub memory_mib: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "Instances")]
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
    #[schemars(title = "Variables")]
    pub variables: BTreeMap<String, String>,
    /// Vault handles of this project and environment: secret://vault/<project>/<env>/<NAME>[@v].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[schemars(title = "Secrets")]
    pub secrets: BTreeMap<String, String>,
}

fn name_ok(n: &str) -> bool {
    n.as_bytes().first().is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        && n.len() <= 63
        && n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn variable_ok(n: &str) -> bool {
    n.as_bytes().first().is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
        && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

impl DeclarationV2 {
    /// Reads and checks a version 2 declaration; a refusal says what, where, and never repeats a value.
    pub fn parse(text: &str) -> Result<Self, String> {
        let d: Self = serde_json::from_str(text).map_err(|e| format!("infra declaration: {e}"))?;
        d.check()?;
        Ok(d)
    }

    fn check(&self) -> Result<(), String> {
        if self.version != 2 {
            return Err(format!("infra declaration: version {} is not 2", self.version));
        }
        if !name_ok(&self.project) || !name_ok(&self.environment) || !name_ok(&self.target.adapter) {
            return Err("infra declaration: project, environment and adapter are lowercase names".into());
        }
        let handle_prefix = format!("secret://vault/{}/{}/", self.project, self.environment);
        let patterns = crate::script::secrets::shipped_patterns();
        for (name, s) in &self.services {
            let at = |what: String| format!("infra declaration, service {name}: {what}");
            if !name_ok(name) {
                return Err(at("a service name is a lowercase name".into()));
            }
            if s.role == Role::Cron && s.schedule.is_none() {
                return Err(at("a cron declares its schedule".into()));
            }
            if s.source.is_none() && self.target.adapter != "systemd" {
                return Err(at("a service declares its source (git, image or binary)".into()));
            }
            if s.build.is_some() && !matches!(s.source, Some(Source::Git(_))) {
                return Err(at("build applies to a source in git only".into()));
            }
            if let Some(i) = s.resources.as_ref().and_then(|r| r.instances.as_ref()) {
                if i.min > i.max {
                    return Err(at(format!("instances: min {} is above max {}", i.min, i.max)));
                }
            }
            for (variable, value) in &s.environment.variables {
                if !variable_ok(variable) {
                    return Err(at(format!("« {variable} » is not a variable name")));
                }
                if crate::script::secrets::mask_secrets(value, patterns).1 > 0 {
                    return Err(at(format!(
                        "the variable {variable} looks like a secret: declare it under secrets as {handle_prefix}{variable}"
                    )));
                }
            }
            for (variable, handle) in &s.environment.secrets {
                if !variable_ok(variable) {
                    return Err(at(format!("« {variable} » is not a variable name")));
                }
                let rest = handle.strip_prefix(&handle_prefix).unwrap_or("");
                if rest.is_empty() || rest.starts_with('/') || rest.starts_with('@') {
                    return Err(at(format!(
                        "the secret {variable} is not a handle of this project and environment ({handle_prefix}<NAME>)"
                    )));
                }
            }
        }
        Ok(())
    }
}

impl InfraDeclaration {
    /// A version 1 declaration (systemd units of one machine, P1) as a version 2 one for the `systemd` adapter: each
    /// service keeps its binary as its source and its units, drop-ins and environment files as `extras.systemd`.
    pub fn into_v2(self, project: &str, environment: &str) -> Result<DeclarationV2, String> {
        let mut services = BTreeMap::new();
        for (name, s) in self.services {
            // No binary declared (a script, a timer): no source is invented, the unit's extras say what runs.
            let source = s.binary.as_ref().map(|b| {
                Source::Binary(BinarySource { path: b.path.clone(), sha256: b.sha256.clone(), libraries: s.libraries.clone() })
            });
            let health = s.health_url.as_deref().and_then(|u| {
                let rest = u.strip_prefix("http://127.0.0.1:")?;
                let (port, path) = rest.split_once('/')?;
                Some(Health { path: format!("/{path}"), port: port.parse().ok(), interval_s: thirty() })
            });
            let ports = s
                .ports
                .iter()
                .filter_map(|p| p.rsplit(':').next()?.parse().ok())
                .map(|port| Port { port, protocol: Protocol::Http, exposure: Exposure::Internal })
                .collect();
            let role = if s.schedule.is_some() { Role::Cron } else { Role::Web };
            let mut systemd = json!({"units": s.units});
            if !s.drop_ins.is_empty() {
                systemd["drop_ins"] = json!(s.drop_ins);
            }
            if !s.environment_files.is_empty() {
                systemd["environment_files"] = json!(s.environment_files);
            }
            let environment = Environment {
                variables: BTreeMap::new(),
                secrets: s
                    .secrets
                    .iter()
                    .map(|(k, v)| {
                        let tail = v.strip_prefix("secret://vault/").unwrap_or(v);
                        let tail = tail.splitn(3, '/').nth(2).unwrap_or(tail);
                        (k.clone(), format!("secret://vault/{project}/{environment}/{tail}"))
                    })
                    .collect(),
            };
            services.insert(
                name,
                Service {
                    role,
                    source,
                    build: None,
                    network: Network { ports, domain: None, health },
                    resources: None,
                    environment,
                    schedule: s.schedule,
                    extras: BTreeMap::from([("systemd".to_string(), systemd)]),
                },
            );
        }
        let mut provider = BTreeMap::new();
        provider.insert("systemd".to_string(), json!({"host": self.host, "unmanaged": self.unmanaged}));
        let d = DeclarationV2 {
            version: 2,
            project: project.into(),
            environment: environment.into(),
            target: Target { adapter: "systemd".into() },
            services,
            provider,
        };
        d.check()?;
        Ok(d)
    }
}

/// **The rendering hints** laid on the generated schema: a JSON pointer into it, and the members added there.
/// `x-step` on each step of a service, `x-widget` and `x-unit` for the form, `x-default-from` for a value proposed
/// from others, `x-value-pattern` on the secrets so a form refuses a value in clear.
pub const HINTS: &[(&str, &str)] = &[
    ("/$defs/Service/properties/role", r#"{"x-widget": "segmented"}"#),
    ("/$defs/Service/properties/source", r#"{"x-step": "source"}"#),
    ("/$defs/Service/properties/build", r#"{"x-step": "build"}"#),
    ("/$defs/Service/properties/network", r#"{"x-step": "network"}"#),
    ("/$defs/Service/properties/resources", r#"{"x-step": "resources"}"#),
    ("/$defs/Service/properties/environment", r#"{"x-step": "environment"}"#),
    ("/$defs/Service/properties/schedule", r#"{"x-step": "build"}"#),
    ("/$defs/Network/properties/domain", r#"{"x-default-from": "{service}-{environment}.{project}.{zone}"}"#),
    ("/$defs/Resources/properties/cpu_millis", r#"{"x-unit": "m"}"#),
    ("/$defs/Resources/properties/memory_mib", r#"{"x-unit": "MiB"}"#),
    ("/$defs/Port/properties/exposure", r#"{"x-widget": "segmented"}"#),
    ("/$defs/Port/properties/protocol", r#"{"x-widget": "segmented"}"#),
    ("/$defs/Build/properties/mode", r#"{"x-widget": "segmented"}"#),
    ("/$defs/Environment/properties/variables", r#"{"x-widget": "pairs"}"#),
    ("/$defs/Environment/properties/secrets", r#"{"x-widget": "pairs", "x-value-pattern": "^secret://vault/"}"#),
    ("/properties/services", r#"{"propertyNames": {"pattern": "^[a-z0-9][a-z0-9-]{0,62}$"}}"#),
];

/// **The order of each object's fields**, as declared (the schema's maps sort their keys): a JSON pointer to the object,
/// and its properties in declaration order. A witness checks each list names each property once.
pub const ORDER: &[(&str, &[&str])] = &[
    ("", &["version", "project", "environment", "target", "services", "provider"]),
    ("/$defs/Target", &["adapter"]),
    ("/$defs/Service", &["role", "source", "build", "network", "resources", "environment", "schedule", "extras"]),
    ("/$defs/GitSource", &["repository", "branch", "root"]),
    ("/$defs/ImageSource", &["reference", "digest"]),
    ("/$defs/BinarySource", &["path", "sha256", "libraries"]),
    ("/$defs/Build", &["mode", "dockerfile_path", "build_command", "start_command"]),
    ("/$defs/Port", &["port", "protocol", "exposure"]),
    ("/$defs/Health", &["path", "port", "interval_s"]),
    ("/$defs/Network", &["ports", "domain", "health"]),
    ("/$defs/Instances", &["min", "max"]),
    ("/$defs/Resources", &["cpu_millis", "memory_mib", "instances"]),
    ("/$defs/Environment", &["variables", "secrets"]),
    ("/$defs/Artifact", &["path", "sha256"]),
];

/// The ordered steps of the « new service » form.
pub const STEPS: &str = r#"[
  {"id": "source", "title": "Source", "help": "Where the service's code comes from: a repository, an image or a binary."},
  {"id": "build", "title": "Build", "help": "How a repository becomes something that runs, and a cron's schedule."},
  {"id": "network", "title": "Network", "help": "Ports, address and health check."},
  {"id": "resources", "title": "Resources", "help": "Processor, memory and instances."},
  {"id": "environment", "title": "Environment", "help": "Variables in clear, and secrets as vault handles only."}
]"#;

/// The declaration's JSON schema: generated from the types, then the hints laid on it. A hint whose pointer no
/// longer reaches a field is an error, never silently dropped.
pub fn declaration_schema() -> Result<Value, String> {
    let mut schema = serde_json::to_value(schemars::schema_for!(DeclarationV2)).map_err(|e| e.to_string())?;
    for (pointer, members) in HINTS {
        let members: serde_json::Map<String, Value> = serde_json::from_str(members).map_err(|e| format!("{pointer}: {e}"))?;
        let at = schema
            .pointer_mut(pointer)
            .and_then(Value::as_object_mut)
            .ok_or_else(|| format!("schema hint: {pointer} reaches no field"))?;
        at.extend(members);
    }
    for (pointer, fields) in ORDER {
        let at = schema
            .pointer_mut(pointer)
            .and_then(Value::as_object_mut)
            .ok_or_else(|| format!("schema order: {pointer} reaches no object"))?;
        at.insert("x-order".into(), json!(fields));
    }
    schema["x-steps"] = serde_json::from_str(STEPS).map_err(|e| e.to_string())?;
    for (language, dictionary) in LANGUAGES {
        let dictionary: BTreeMap<String, String> =
            serde_json::from_str(dictionary).map_err(|e| format!("schema i18n {language}: {e}"))?;
        translate(&mut schema, language, &dictionary)?;
    }
    Ok(schema)
}

/// **The schema's other languages** (5 December 2026: Lucie wants every product in French): a dictionary from each
/// English title, description and help to its translation, laid on as `x-i18n.<language>`. A text without its
/// translation is an error, never left in English.
pub const LANGUAGES: &[(&str, &str)] = &[("fr", include_str!("../../templates/infra/i18n/fr.json"))];

fn translate(v: &mut Value, language: &str, dictionary: &BTreeMap<String, String>) -> Result<(), String> {
    match v {
        Value::Object(o) => {
            let mut said = serde_json::Map::new();
            for key in ["title", "description", "help"] {
                if let Some(text) = o.get(key).and_then(Value::as_str) {
                    let t = dictionary
                        .get(text)
                        .ok_or_else(|| format!("schema i18n {language}: « {text} » has no translation"))?;
                    said.insert(key.into(), json!(t));
                }
            }
            for (k, child) in o.iter_mut() {
                if k != "x-i18n" {
                    translate(child, language, dictionary)?;
                }
            }
            if !said.is_empty() {
                o.entry("x-i18n").or_insert_with(|| json!({}))[language] = Value::Object(said);
            }
            Ok(())
        }
        Value::Array(a) => a.iter_mut().try_for_each(|child| translate(child, language, dictionary)),
        _ => Ok(()),
    }
}

#[cfg(test)]
#[path = "declaration_v2_tests.rs"]
mod tests;
