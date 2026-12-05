//! **The host's MCP client** (5 December 2026, lot M1): the host serves MCP ([`crate::mcp`]) and now also uses the MCP
//! servers a person declares, so that their tools (Slack, Monday…) are offered to a task as a set it loads
//! ([`crate::tool_sets`]), never in the starting catalogue.
//!
//! - **Declared, never guessed**: the servers are the table `mcp/servers.json` (shipped empty); the person's own copy
//!   under her configuration (`templates/mcp/servers.json`) adds servers and replaces those of the same name.
//! - **Two transports**: stdio, the host starting the declared command and speaking JSON-RPC to it one message per line;
//!   and streamable HTTP (lot M2, [`crate::mcp_http`]), to an `https` address (or a loopback one), with a bearer secret
//!   or an OAuth connection the person makes by a command of hers. A secret is named by its handle
//!   ([`crate::secret_handles`]), never written in a table.
//! - **The person's secrets stay hers**: the server gets only `PATH`, `HOME`, `LANG` and the variables its declaration
//!   names in `env`, passed by name from the host's environment; their values are never written by the host, in a
//!   result, a line of a mailbox or a log. The server's own error output is not read.
//! - **A tool is offered under its server's name**: `<server>__<tool>` (OpenAI's tool names take `[a-zA-Z0-9_-]`, 64 at
//!   most); a name that does not fit is set aside and said, never cut.
//! - **A server that dies or does not answer** within its delay is said by its name; the call fails, the turn goes on.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{json, Value};

/// The table of the servers, under `templates/`.
pub const SERVERS_TABLE: &str = "mcp/servers.json";
/// Between a server's name and its tool's.
pub const SEPARATOR: &str = "__";
/// The longest tool name a provider takes.
pub const MAX_TOOL_NAME: usize = 64;
/// The variables every server gets, so that a command (`npx`, `uvx`…) is found and runs.
pub const ALWAYS_PASSED: [&str; 3] = ["PATH", "HOME", "LANG"];
/// The protocol revision asked for.
pub const PROTOCOL_VERSION: &str = "2025-06-18";

fn default_timeout() -> u64 {
    30
}

/// How an HTTP server is authorized: a bearer secret, or an OAuth connection. Exactly one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthDecl {
    /// The handle of a token sent as `Authorization: Bearer` (`secret://mcp/<server>/token`).
    #[serde(default)]
    pub bearer: Option<String>,
    #[serde(default)]
    pub oauth: Option<OAuthDecl>,
}

/// An OAuth connection: the person connects once (`rag3weaver-backend mcp login <server>`); the host keeps and refreshes
/// the tokens under `secret://mcp/<server>/oauth`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OAuthDecl {
    /// A client registered beforehand; without it, the client registers itself (dynamic registration) at each login.
    #[serde(default)]
    pub client_id: Option<String>,
    /// The handle of the client's secret, for a confidential client.
    #[serde(default)]
    pub client_secret: Option<String>,
    #[serde(default)]
    pub scopes: Vec<String>,
}

/// A server, as declared.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerDecl {
    /// `stdio` or `http` (streamable HTTP).
    pub transport: String,
    /// stdio: the command the host starts.
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    /// The names of the variables passed to the server, from the host's environment; never their values.
    #[serde(default)]
    pub env: Vec<String>,
    /// http: the server's address.
    #[serde(default)]
    pub url: String,
    /// http: how it is authorized; none for a server that asks nothing.
    #[serde(default)]
    pub auth: Option<AuthDecl>,
    #[serde(default)]
    pub description: String,
    /// The tools the person says only read, beyond those whose annotations say so (`readOnlyHint`).
    #[serde(default)]
    pub read_only: Vec<String>,
    /// How long a request waits for its answer, in seconds.
    #[serde(default = "default_timeout")]
    pub timeout_s: u64,
}

/// Whether `name` can name a server: `[a-z0-9-]`, 1 to 32, without the separator.
pub fn valid_server_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 32 && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// **The servers in force**: the shipped table, then the person's copy under `config`, server by server. A server that is
/// not valid is refused, naming it and its field.
pub fn servers(config: Option<&Path>) -> Result<BTreeMap<String, ServerDecl>, String> {
    let mut all: BTreeMap<String, ServerDecl> = BTreeMap::new();
    let mut layers = vec![crate::dataflow::table_node::read_table(SERVERS_TABLE, None)?.0];
    if let Some(config) = config {
        let (copy, whence) = crate::dataflow::table_node::read_table(SERVERS_TABLE, Some(config))?;
        if whence == "user" {
            layers.push(copy);
        }
    }
    for table in layers {
        let Some(servers) = table.get("servers") else { continue };
        let servers = servers.as_object().ok_or_else(|| format!("{SERVERS_TABLE}: `servers` is not an object"))?;
        for (name, decl) in servers {
            let decl: ServerDecl =
                serde_json::from_value(decl.clone()).map_err(|e| format!("{SERVERS_TABLE}: server « {name} »: {e}"))?;
            check(name, &decl)?;
            all.insert(name.clone(), decl);
        }
    }
    Ok(all)
}

fn check(name: &str, decl: &ServerDecl) -> Result<(), String> {
    let at = |why: String| Err(format!("{SERVERS_TABLE}: server « {name} »: {why}"));
    if !valid_server_name(name) {
        return at("a server's name is [a-z0-9-], 32 at most: it prefixes its tools".into());
    }
    match decl.transport.as_str() {
        "stdio" => {
            if decl.command.trim().is_empty() {
                return at("`command` is empty".into());
            }
            if !decl.url.is_empty() || decl.auth.is_some() {
                return at("a stdio server takes `command`, its secrets by `env`; `url` and `auth` are for http".into());
            }
        }
        "http" if decl.url.is_empty() || !decl.url.is_empty() => return at("red: the http transport is not served yet".into()),
        "http" => {
            if !decl.command.is_empty() || !decl.args.is_empty() || !decl.env.is_empty() {
                return at("an http server takes `url` and `auth`; `command`, `args` and `env` are for stdio".into());
            }
            let url = url::Url::parse(&decl.url).map_err(|e| format!("{SERVERS_TABLE}: server « {name} »: `url`: {e}"))?;
            let loopback = matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
            if url.scheme() != "https" && !(url.scheme() == "http" && loopback) {
                return at("`url` is https (plain http only to this machine)".into());
            }
            if let Some(auth) = &decl.auth {
                match (&auth.bearer, &auth.oauth) {
                    (Some(b), None) => crate::secret_handles::Handle::parse(b).map(|_| ()).map_err(|_| {
                        format!("{SERVERS_TABLE}: server « {name} »: `auth.bearer` is not a secret's handle (secret://<path>): a token is never written in a table")
                    })?,
                    (None, Some(o)) => {
                        if let Some(s) = &o.client_secret {
                            crate::secret_handles::Handle::parse(s).map(|_| ()).map_err(|_| {
                                format!("{SERVERS_TABLE}: server « {name} »: `auth.oauth.client_secret` is not a secret's handle (secret://<path>): a secret is never written in a table")
                            })?;
                        }
                    }
                    _ => return at("`auth` is either `bearer` or `oauth`".into()),
                }
            }
        }
        other => return at(format!("`transport` is `{other}`, neither stdio nor http")),
    }
    // What is refused is not repeated: a token pasted here by mistake must not reach an error, a log or a mailbox.
    if let Some(i) = decl.env.iter().position(|v| v.is_empty() || !v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')) {
        return at(format!("`env[{i}]` is not a variable's name ([A-Za-z0-9_]): a name, never a value"));
    }
    if decl.timeout_s == 0 {
        return at("`timeout_s` is 0".into());
    }
    Ok(())
}

/// **The name a tool is offered under**: `<server>__<tool>`; refused, saying why, when a provider would not take it.
pub fn prefixed(server: &str, tool: &str) -> Result<String, String> {
    let name = format!("{server}{SEPARATOR}{tool}");
    if !tool.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') || tool.is_empty() {
        return Err(format!("« {tool} » of server « {server} » is not offered: a tool's name is [a-zA-Z0-9_-]"));
    }
    if name.len() > MAX_TOOL_NAME {
        return Err(format!(
            "« {tool} » of server « {server} » is not offered: « {name} » has {} characters, more than the {MAX_TOOL_NAME} a provider takes",
            name.len()
        ));
    }
    Ok(name)
}

/// `(server, tool)` of a prefixed name.
pub fn split(name: &str) -> Option<(&str, &str)> {
    name.split_once(SEPARATOR).filter(|(s, t)| valid_server_name(s) && !t.is_empty())
}

/// A tool a server lists.
#[derive(Debug, Clone, PartialEq)]
pub struct McpTool {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
    /// It says it only reads (`annotations.readOnlyHint`), or the person's declaration does.
    pub read_only: bool,
}

/// **A connection to an MCP server**, whatever its transport.
pub trait McpConnection: Send {
    /// The server's tools, every page.
    fn list_tools(&mut self) -> Result<Vec<McpTool>, String>;
    /// Calls `tool`: its text, and whether the server says it failed (`isError`).
    fn call_tool(&mut self, tool: &str, arguments: Value) -> Result<(String, bool), String>;
    /// Whether it can still be used.
    fn alive(&mut self) -> bool;
}

/// **Connects to the server `name`**: starts a stdio one, or opens an http one (its secrets read from the store under
/// `config`).
pub fn connect(name: &str, decl: &ServerDecl, config: &Path) -> Result<Box<dyn McpConnection>, String> {
    match decl.transport.as_str() {
        "stdio" => Ok(Box::new(StdioServer::start(name, decl)?)),
        #[cfg(feature = "daemon")]
        "http" => Ok(Box::new(crate::mcp_http::HttpServer::connect(name, decl, config)?)),
        other => {
            let _ = config;
            Err(format!("MCP server « {name} »: the transport `{other}` is not built in this binary"))
        }
    }
}

/// The tools of one page of `tools/list`, and the next page's cursor.
pub(crate) fn tools_of_page(page: &Value, read_only: &[String]) -> (Vec<McpTool>, Option<String>) {
    let mut tools = Vec::new();
    for t in page.get("tools").and_then(Value::as_array).into_iter().flatten() {
        let Some(name) = t.get("name").and_then(Value::as_str) else { continue };
        let declared = read_only.iter().any(|r| r == name);
        tools.push(McpTool {
            name: name.to_string(),
            description: t.get("description").and_then(Value::as_str).unwrap_or_default().to_string(),
            input_schema: t.get("inputSchema").cloned().unwrap_or_else(|| json!({ "type": "object" })),
            read_only: declared || t["annotations"]["readOnlyHint"] == json!(true),
        });
    }
    let next = page.get("nextCursor").and_then(Value::as_str).filter(|c| !c.is_empty()).map(str::to_string);
    (tools, next)
}

/// The text of a `tools/call` result, and its `isError`.
pub(crate) fn text_of_result(result: &Value) -> (String, bool) {
    let mut parts: Vec<String> = Vec::new();
    for c in result.get("content").and_then(Value::as_array).into_iter().flatten() {
        match c.get("type").and_then(Value::as_str) {
            Some("text") => parts.push(c.get("text").and_then(Value::as_str).unwrap_or_default().to_string()),
            Some(other) => parts.push(format!("[{other} content, not shown]")),
            None => {}
        }
    }
    if parts.is_empty() {
        if let Some(structured) = result.get("structuredContent") {
            parts.push(structured.to_string());
        }
    }
    (parts.join("\n"), result.get("isError") == Some(&json!(true)))
}

/// **A running stdio server.** Dropping it stops the process.
pub struct StdioServer {
    name: String,
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    next_id: u64,
    timeout: Duration,
    read_only: Vec<String>,
    /// Lines of its output that were not JSON-RPC, set aside.
    pub skipped_lines: usize,
}

impl StdioServer {
    /// Starts the server `name` and initializes it.
    pub fn start(name: &str, decl: &ServerDecl) -> Result<StdioServer, String> {
        let mut command = Command::new(&decl.command);
        command.args(&decl.args).env_clear().stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        for var in ALWAYS_PASSED.iter().copied().chain(decl.env.iter().map(String::as_str)) {
            if let Some(value) = std::env::var_os(var) {
                command.env(var, value);
            }
        }
        let mut child = command.spawn().map_err(|e| format!("MCP server « {name} »: `{}` does not start: {e}", decl.command))?;
        let stdin = child.stdin.take().ok_or_else(|| format!("MCP server « {name} »: no input"))?;
        let stdout = child.stdout.take().ok_or_else(|| format!("MCP server « {name} »: no output"))?;
        let (tx, lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        let mut server = StdioServer {
            name: name.to_string(),
            child,
            stdin,
            lines,
            next_id: 0,
            timeout: Duration::from_secs(decl.timeout_s),
            read_only: decl.read_only.clone(),
            skipped_lines: 0,
        };
        server.request(
            "initialize",
            json!({ "protocolVersion": PROTOCOL_VERSION, "capabilities": {},
                    "clientInfo": { "name": "rag3weaver", "version": env!("CARGO_PKG_VERSION") } }),
        )?;
        server.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))?;
        Ok(server)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether the process still runs.
    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    fn send(&mut self, message: &Value) -> Result<(), String> {
        let mut line = message.to_string();
        line.push('\n');
        self.stdin
            .write_all(line.as_bytes())
            .and_then(|_| self.stdin.flush())
            .map_err(|e| format!("MCP server « {} » does not take requests any more: {e}", self.name))
    }

    /// One request and its answer; a request of the server is answered « not supported », a notification set aside.
    fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.next_id += 1;
        let id = self.next_id;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))?;
        let deadline = Instant::now() + self.timeout;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let line = match self.lines.recv_timeout(left) {
                Ok(line) => line,
                Err(RecvTimeoutError::Timeout) => {
                    return Err(format!("MCP server « {} » did not answer `{method}` within {} s", self.name, self.timeout.as_secs()))
                }
                Err(RecvTimeoutError::Disconnected) => {
                    let status = self.child.try_wait().ok().flatten().map(|s| s.to_string()).unwrap_or_else(|| "running".into());
                    return Err(format!("MCP server « {} » ended before answering `{method}` ({status})", self.name));
                }
            };
            let Ok(message) = serde_json::from_str::<Value>(&line) else {
                self.skipped_lines += 1;
                continue;
            };
            if !message.is_object() {
                self.skipped_lines += 1;
                continue;
            }
            if message.get("method").is_some() {
                if let Some(their_id) = message.get("id") {
                    let refusal = json!({ "jsonrpc": "2.0", "id": their_id,
                        "error": { "code": -32601, "message": "rag3weaver's client serves no request" } });
                    self.send(&refusal)?;
                }
                continue;
            }
            if message.get("id") != Some(&json!(id)) {
                continue;
            }
            if let Some(error) = message.get("error") {
                let text = error.get("message").and_then(Value::as_str).unwrap_or("an error without a message");
                return Err(format!("MCP server « {} » refused `{method}`: {text}", self.name));
            }
            return Ok(message.get("result").cloned().unwrap_or(Value::Null));
        }
    }

    /// The server's tools, every page.
    pub fn list_tools(&mut self) -> Result<Vec<McpTool>, String> {
        let mut tools = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let params = match &cursor {
                Some(c) => json!({ "cursor": c }),
                None => json!({}),
            };
            let page = self.request("tools/list", params)?;
            let (mut more, next) = tools_of_page(&page, &self.read_only);
            tools.append(&mut more);
            match next {
                Some(next) => cursor = Some(next),
                None => return Ok(tools),
            }
        }
    }

    /// Calls `tool` with `arguments`: its text, and whether the server says it failed (`isError`).
    pub fn call_tool(&mut self, tool: &str, arguments: Value) -> Result<(String, bool), String> {
        let result = self.request("tools/call", json!({ "name": tool, "arguments": arguments }))?;
        Ok(text_of_result(&result))
    }
}

impl McpConnection for StdioServer {
    fn list_tools(&mut self) -> Result<Vec<McpTool>, String> {
        StdioServer::list_tools(self)
    }
    fn call_tool(&mut self, tool: &str, arguments: Value) -> Result<(String, bool), String> {
        StdioServer::call_tool(self, tool, arguments)
    }
    fn alive(&mut self) -> bool {
        StdioServer::alive(self)
    }
}

impl Drop for StdioServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(all(test, unix))]
#[path = "mcp_client_tests.rs"]
pub(crate) mod tests;
