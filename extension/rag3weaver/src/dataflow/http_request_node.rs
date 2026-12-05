//! **`HttpRequestNode`**: one declared HTTP call, the generic brick of the connectors (`templates/connectors/`). A
//! connector is a template of these nodes; no connector has Rust of its own.
//!
//! - The URL is a template: `{name}` takes a value of `vars`, percent-encoded, so a value never adds a path segment,
//!   a query or a host.
//! - **The destination guard** runs on the URL once templated, and on each page's: https only; never a local or
//!   private address; a host among the node's declared `hosts` (exact, or `*.suffix` for its subdomains); never one
//!   the person's `network.deny_hosts` refuses. Each layer can only narrow.
//! - The body is JSON; a response outside 2xx is an error that names its status, never its body.
//! - A declared cursor pagination follows `next` until it is empty, within `max_pages`.
//! - The transport is a service ([`HTTP_TRANSPORT_SERVICE`]); without one, the node refuses: nothing reaches the
//!   network by default. A dry run never plays it, a read included (`Effect("network")`).
//! - No secret enters here: authentication is `AuthNode`'s, and a `secret://` handle in this node's configuration is
//!   refused.

use std::time::Duration;

use serde::Deserialize;
use serde_json::{Map, Value};

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, DryRun, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType};

/// The service under which a host hands its transport to the graphs: an `Arc<dyn HttpTransport>`.
pub const HTTP_TRANSPORT_SERVICE: &str = "http_transport";
/// The person's network policy (`network.deny_hosts`): an `Arc<NetworkPolicy>`.
pub const NETWORK_POLICY_SERVICE: &str = "network_policy";

#[derive(Debug, Clone, PartialEq)]
pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Value>,
    pub timeout: Duration,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: Value,
}

/// What sends a request. The host's is `ureq`'s, without redirects; tests give a recorded fake.
pub trait HttpTransport: Send + Sync {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, String>;
}

/// The person's restrictions, laid on every connector's own list.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetworkPolicy {
    #[serde(default)]
    pub deny_hosts: Vec<String>,
}

#[allow(dead_code)] // the red: read once the node is written
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pagination {
    /// The query parameter that carries the cursor.
    param: String,
    /// A JSON pointer to the next cursor in a response; absent, null or empty: the last page.
    next: String,
}

#[allow(dead_code)] // the red: read once the node is written
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    #[serde(default = "get")]
    method: String,
    url: String,
    hosts: Vec<String>,
    #[serde(default)]
    vars: Map<String, Value>,
    #[serde(default)]
    headers: Map<String, Value>,
    #[serde(default)]
    body: Option<Value>,
    /// A JSON pointer to the list in a response; with it, the node's `items` gathers every page's.
    #[serde(default)]
    items: Option<String>,
    #[serde(default)]
    pagination: Option<Pagination>,
    #[serde(default = "twenty")]
    max_pages: u32,
    #[serde(default = "thirty")]
    timeout_s: u64,
}

fn get() -> String {
    "GET".into()
}
fn twenty() -> u32 {
    20
}
fn thirty() -> u64 {
    30
}


impl Config {
    fn parse(value: &Value) -> Result<Self, String> {
        let c: Self = serde_json::from_value(value.clone()).map_err(|e| format!("HttpRequestNode configuration: {e}"))?;
        Ok(c)
    }
}





/// **The destination guard**, on a URL already templated: every layer can only narrow.
pub fn check_destination(raw: &str, hosts: &[String], deny: &[String]) -> Result<url::Url, String> {
    let _ = (hosts, deny);
    url::Url::parse(raw).map_err(|e| e.to_string())
}

pub struct HttpRequestNode {
    name: String,
    config: Value,
}

impl Node for HttpRequestNode {
    fn node_type(&self) -> &str {
        "HttpRequestNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn outputs(&self) -> Vec<PortDef> {
        HttpRequestNodeFactory.schema().outputs
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let _ = ctx;
        Err("HttpRequestNode: not written yet".into())
    }
}

pub struct HttpRequestNodeFactory;

impl NodeFactory for HttpRequestNodeFactory {
    fn node_type(&self) -> &'static str {
        "HttpRequestNode"
    }
    /// A read too: a dry run never reaches the network, carries no credential, spends no quota.
    fn dry_run(&self, _: &Value) -> DryRun {
        DryRun::Play
    }
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        Config::parse(config)?;
        Ok(Box::new(HttpRequestNode { name: name.into(), config: config.clone() }))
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
            node_type: "HttpRequestNode".into(),
            description: "One declared HTTPS call to a declared host, JSON in and out; the brick of the connectors.".into(),
            inputs: vec![],
            outputs: vec![PortDef::value("response", PortType::Map, false), PortDef::value("items", PortType::Any, false)],
            config_params: vec![
                param("method", ConfigParamType::String, false, "GET, HEAD, POST, PUT, PATCH or DELETE (GET)."),
                param("url", ConfigParamType::String, true, "https URL; {name} takes vars[name], encoded."),
                param("hosts", ConfigParamType::List, true, "The hosts it may reach: a name, or *.suffix."),
                param("vars", ConfigParamType::Json, false, "The values the url's {names} take."),
                param("headers", ConfigParamType::Json, false, "Headers; never a secret (AuthNode's)."),
                param("body", ConfigParamType::Json, false, "A JSON body."),
                param("items", ConfigParamType::String, false, "A JSON pointer to the list gathered into `items`."),
                param("pagination", ConfigParamType::Json, false, "{param, next}: a cursor query parameter and a pointer to the next one."),
                param("max_pages", ConfigParamType::Int, false, "At most this many pages (20)."),
                param("timeout_s", ConfigParamType::Int, false, "Seconds per request (30)."),
            ],
        }
    }
}

#[cfg(test)]
#[path = "http_request_node_tests.rs"]
mod tests;
