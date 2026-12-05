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

use std::sync::Arc;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Map, Value};

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, DryRun, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType, PortValue};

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
    /// A form body (`body_encoding: form`): its pairs, in place of `body`.
    pub form: Vec<(String, String)>,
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

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pagination {
    /// The query parameter that carries the cursor.
    param: String,
    /// A JSON pointer to the next cursor in a response; absent, null or empty: the last page.
    #[serde(default)]
    next: Option<String>,
    /// Or: the cursor is this pointer in the last item (`/id`), asked while `more` is true (Stripe).
    #[serde(default)]
    after_last: Option<String>,
    #[serde(default)]
    more: Option<String>,
}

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
    /// `json` (the default) or `form`.
    #[serde(default = "json_encoding")]
    body_encoding: String,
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

fn json_encoding() -> String {
    "json".into()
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

const METHODS: &[&str] = &["GET", "HEAD", "POST", "PUT", "PATCH", "DELETE"];

impl Config {
    fn parse(value: &Value) -> Result<Self, String> {
        if value.to_string().contains("secret://") {
            return Err("HttpRequestNode: a secret handle has no place here; authentication is AuthNode's".into());
        }
        let c: Self = serde_json::from_value(value.clone()).map_err(|e| format!("HttpRequestNode configuration: {e}"))?;
        if !METHODS.contains(&c.method.as_str()) {
            return Err(format!("HttpRequestNode: method {} is not one of {}", c.method, METHODS.join(", ")));
        }
        if c.hosts.is_empty() {
            return Err("HttpRequestNode: declare the hosts it may reach".into());
        }
        if let Some(h) = c.hosts.iter().find(|h| !host_pattern_ok(h)) {
            return Err(format!("HttpRequestNode: « {h} » is not a host name or *.suffix"));
        }
        if !(1..=1000).contains(&c.max_pages) || !(1..=600).contains(&c.timeout_s) {
            return Err("HttpRequestNode: max_pages is 1 to 1000, timeout_s 1 to 600".into());
        }
        Ok(c)
    }
}

fn host_pattern_ok(h: &str) -> bool {
    let name = h.strip_prefix("*.").unwrap_or(h);
    !name.is_empty() && name.contains('.') && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
}

fn matches(pattern: &str, host: &str) -> bool {
    match pattern.strip_prefix("*.") {
        Some(suffix) => host.len() > suffix.len() + 1 && host.ends_with(suffix) && host.as_bytes()[host.len() - suffix.len() - 1] == b'.',
        None => host.eq_ignore_ascii_case(pattern),
    }
}

/// `{name}` replaced by `vars[name]`, percent-encoded (a string as is, any other value as its JSON text).
fn render(template: &str, vars: &Map<String, Value>) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let end = rest[start..].find('}').ok_or("HttpRequestNode: an unclosed { in the url")? + start;
        let name = &rest[start + 1..end];
        let value = vars.get(name).ok_or_else(|| format!("HttpRequestNode: the url names {{{name}}}, which vars does not give"))?;
        let text = match value {
            Value::String(s) => s.clone(),
            v => v.to_string(),
        };
        out.push_str(&url::form_urlencoded::byte_serialize(text.as_bytes()).collect::<String>().replace('+', "%20"));
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

fn is_local(host: &url::Host<&str>) -> bool {
    match host {
        url::Host::Domain(d) => {
            let d = d.to_ascii_lowercase();
            d == "localhost" || d.ends_with(".localhost") || d.ends_with(".local") || d.ends_with(".internal")
        }
        url::Host::Ipv4(ip) => ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.is_unspecified() || ip.is_broadcast() || ip.octets()[0] == 100 && (64..128).contains(&ip.octets()[1]),
        url::Host::Ipv6(ip) => ip.is_loopback() || ip.is_unspecified() || (ip.segments()[0] & 0xfe00) == 0xfc00 || (ip.segments()[0] & 0xffc0) == 0xfe80,
    }
}

/// **The destination guard**, on a URL already templated: every layer can only narrow.
pub fn check_destination(raw: &str, hosts: &[String], deny: &[String]) -> Result<url::Url, String> {
    let url = url::Url::parse(raw).map_err(|e| format!("HttpRequestNode: « {raw} » is not a URL: {e}"))?;
    if url.scheme() != "https" {
        return Err(format!("HttpRequestNode: {} is refused, https only", url.scheme()));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("HttpRequestNode: credentials in a URL are refused".into());
    }
    let host = url.host().ok_or("HttpRequestNode: a URL without a host")?;
    if is_local(&host) {
        return Err(format!("HttpRequestNode: {host} is a local or private address, refused"));
    }
    let name = url.host_str().unwrap_or_default();
    if !hosts.iter().any(|p| matches(p, name)) {
        return Err(format!("HttpRequestNode: {name} is not among the declared hosts ({})", hosts.join(", ")));
    }
    if deny.iter().any(|p| matches(p, name)) {
        return Err(format!("HttpRequestNode: {name} is refused by the network policy"));
    }
    Ok(url)
}

fn header_value(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        v => v.to_string(),
    }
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
    fn inputs(&self) -> Vec<PortDef> {
        HttpRequestNodeFactory.schema().inputs
    }
    fn outputs(&self) -> Vec<PortDef> {
        HttpRequestNodeFactory.schema().outputs
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let c = Config::parse(&self.config)?;
        let _ = (&c.body_encoding, c.pagination.as_ref().map(|p| (&p.after_last, &p.more))); // the red
        let transport = ctx
            .service::<Arc<dyn HttpTransport>>(HTTP_TRANSPORT_SERVICE)
            .cloned()
            .ok_or("HttpRequestNode: no network transport here; nothing reaches the network")?;
        let deny = ctx
            .service::<Arc<NetworkPolicy>>(NETWORK_POLICY_SERVICE)
            .map(|p| p.deny_hosts.clone())
            .unwrap_or_default();
        let first = check_destination(&render(&c.url, &c.vars)?, &c.hosts, &deny)?;
        // AuthNode's credential, if wired: its headers and query parameters, laid on at the last moment; its values are
        // masked in any error.
        let credential = ctx.input("credential").and_then(|v| v.downcast::<super::auth_node::Credential>()).cloned().unwrap_or_default();
        let mut headers: Vec<(String, String)> = c.headers.iter().map(|(k, v)| (k.clone(), header_value(v))).collect();
        headers.extend(credential.headers.iter().cloned());
        let mut items = Vec::new();
        let mut cursor: Option<String> = None;
        let mut last = Value::Null;
        let mut status = 0;
        for page in 0..c.max_pages {
            if ctx.cancellation().is_cancelled() {
                return Err("HttpRequestNode: cancelled".into());
            }
            let mut url = first.clone();
            if let (Some(p), Some(cur)) = (&c.pagination, &cursor) {
                let kept: Vec<(String, String)> = url.query_pairs().filter(|(k, _)| k != &p.param).map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
                url.query_pairs_mut().clear().extend_pairs(kept).append_pair(&p.param, cur);
            }
            let mut url = check_destination(url.as_str(), &c.hosts, &deny)?;
            if !credential.query.is_empty() {
                url.query_pairs_mut().extend_pairs(credential.query.iter());
            }
            let request = HttpRequest { method: c.method.clone(), url: url.to_string(), headers: headers.clone(), body: c.body.clone(), form: vec![], timeout: Duration::from_secs(c.timeout_s) };
            let response = transport
                .send(&request)
                .map_err(|e| credential.mask(&format!("HttpRequestNode: {} {}: {e}", c.method, url.host_str().unwrap_or(""))))?;
            if !(200..300).contains(&response.status) {
                return Err(format!("HttpRequestNode: {} {} answered {}", c.method, url.path(), response.status));
            }
            status = response.status;
            if let Some(pointer) = &c.items {
                match response.body.pointer(pointer) {
                    Some(Value::Array(a)) => items.extend(a.iter().cloned()),
                    Some(Value::Null) | None => {}
                    Some(_) => return Err(format!("HttpRequestNode: {pointer} is not a list in the response")),
                }
            }
            let next = c.pagination.as_ref().and_then(|p| p.next.as_deref()).and_then(|n| response.body.pointer(n)).and_then(|v| match v {
                Value::String(s) if !s.is_empty() => Some(s.clone()),
                Value::Number(n) => Some(n.to_string()),
                _ => None,
            });
            last = response.body;
            match next {
                Some(n) if c.pagination.is_some() => {
                    if page + 1 == c.max_pages {
                        return Err(format!("HttpRequestNode: more than {} pages; raise max_pages or narrow the request", c.max_pages));
                    }
                    cursor = Some(n);
                }
                _ => break,
            }
        }
        ctx.set_output("response", PortValue::new(json!({"status": status, "body": last})));
        ctx.set_output("items", PortValue::new(Value::Array(items)));
        Ok(())
    }
}

pub struct HttpRequestNodeFactory;

impl NodeFactory for HttpRequestNodeFactory {
    fn node_type(&self) -> &'static str {
        "HttpRequestNode"
    }
    /// A read too: a dry run never reaches the network, carries no credential, spends no quota.
    fn dry_run(&self, _: &Value) -> DryRun {
        DryRun::Effect("network")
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
            inputs: vec![PortDef::value("credential", PortType::Any, false)],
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
