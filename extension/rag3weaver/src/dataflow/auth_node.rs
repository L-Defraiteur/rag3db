//! **`AuthNode`**: a connector's authentication, declared. Its `scheme` is a closed choice (`none`, `bearer`,
//! `api_key`, `basic`, `headers`; `oauth2` comes with its own lot), and an unknown one is refused with the list.
//!
//! - Every credential is a **handle** (`secret://…`), resolved by the host's [`CredentialSource`] at the last moment;
//!   a value written in clear in a template is refused.
//! - What it hands on is a [`Credential`]: an opaque value that only `HttpRequestNode` applies to its request, that
//!   prints as « •••• », and that is never JSON, so no journal, trace or output carries it.
//! - A dry run stands it in (`Effect("credential")`): no secret is resolved without a real run.
//!
//! Until the vault, the host's source is [`EnvCredentialSource`]: `secret://env/<NAME>` reads a variable of the host's
//! environment, **only a name the person allowed** in the host's configuration, never one a template asks for.

use serde::Deserialize;
use serde_json::{Map, Value};

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, DryRun, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType};

/// The service under which the host hands its source of credentials: an `Arc<dyn CredentialSource>`.
pub const CREDENTIAL_SOURCE_SERVICE: &str = "credential_source";

/// Resolves a handle to its value, host side. An error names the handle, never a value.
pub trait CredentialSource: Send + Sync {
    fn resolve(&self, handle: &str) -> Result<String, String>;
}

/// `secret://env/<NAME>`, for the names the person allowed and no other.
pub struct EnvCredentialSource {
    allowed: Vec<String>,
}

impl EnvCredentialSource {
    pub fn new(allowed: impl IntoIterator<Item = String>) -> Self {
        Self { allowed: allowed.into_iter().collect() }
    }
}

impl CredentialSource for EnvCredentialSource {
    fn resolve(&self, handle: &str) -> Result<String, String> {
        let name = handle
            .strip_prefix("secret://env/")
            .ok_or_else(|| format!("{handle}: this host resolves secret://env/<NAME> only, until the vault"))?;
        let _ = &self.allowed;
        match std::env::var(name) {
            Ok(v) if !v.is_empty() => Ok(v),
            _ => Err(format!("{handle}: {name} is not set on this host")),
        }
    }
}

/// What `HttpRequestNode` lays on its request. Never printed, never JSON.
#[allow(dead_code)] // the red
#[derive(Clone, Default)]
pub struct Credential {
    pub headers: Vec<(String, String)>,
    pub query: Vec<(String, String)>,
    secrets: Vec<String>,
}

impl std::fmt::Debug for Credential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Credential(••••, {} header(s), {} query parameter(s))", self.headers.len(), self.query.len())
    }
}

impl Credential {
    /// `text` with every value of this credential masked, for an error that would have repeated it.
    pub fn mask(&self, text: &str) -> String {
        let _ = &self.secrets;
        text.to_string()
    }
}


#[allow(dead_code)] // the red
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ApiKey {
    key: String,
    #[serde(rename = "in", default = "header")]
    location: String,
    name: String,
}

fn header() -> String {
    "header".into()
}

#[allow(dead_code)] // the red
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Basic {
    username: String,
    password: String,
}

#[allow(dead_code)] // the red
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    scheme: String,
    #[serde(default)]
    token: Option<String>,
    #[serde(default)]
    api_key: Option<ApiKey>,
    #[serde(default)]
    basic: Option<Basic>,
    #[serde(default)]
    headers: Map<String, Value>,
}

impl Config {
    fn parse(value: &Value) -> Result<Self, String> {
        serde_json::from_value(value.clone()).map_err(|e| format!("AuthNode configuration: {e}"))
    }
}


pub struct AuthNode {
    name: String,
    config: Value,
}

impl Node for AuthNode {
    fn node_type(&self) -> &str {
        "AuthNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn outputs(&self) -> Vec<PortDef> {
        AuthNodeFactory.schema().outputs
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let _ = ctx;
        Err("AuthNode: not written yet".into())
    }
}

pub struct AuthNodeFactory;

impl NodeFactory for AuthNodeFactory {
    fn node_type(&self) -> &'static str {
        "AuthNode"
    }
    /// No secret is resolved in a dry run.
    fn dry_run(&self, _: &Value) -> DryRun {
        DryRun::Play
    }
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        Config::parse(config)?;
        Ok(Box::new(AuthNode { name: name.into(), config: config.clone() }))
    }
    fn schema(&self) -> NodeSchema {
        let param = |name: &'static str, param_type, required, description: &'static str| ConfigParam {
            name: name.into(),
            param_type,
            required,
            description: description.into(),
            default: None,
            choices: None,
            json_schema: None,
        };
        NodeSchema {
            node_type: "AuthNode".into(),
            description: "A connector's declared authentication; its credentials are handles resolved by the host, never values.".into(),
            inputs: vec![],
            outputs: vec![PortDef::value("credential", PortType::Any, false)],
            config_params: vec![
                param("scheme", ConfigParamType::String, true, "none, bearer, api_key, basic or headers."),
                param("token", ConfigParamType::String, false, "bearer: a secret:// handle."),
                param("api_key", ConfigParamType::Json, false, "{key: a secret:// handle, in: header | query, name}."),
                param("basic", ConfigParamType::Json, false, "{username, password: a secret:// handle}."),
                param("headers", ConfigParamType::Json, false, "{Header-Name: a secret:// handle}."),
            ],
        }
    }
}

#[cfg(test)]
#[path = "auth_node_tests.rs"]
mod tests;
