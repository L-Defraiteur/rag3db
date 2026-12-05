//! **MCP over streamable HTTP, and its OAuth connection** (5 December 2026, lot M2 of the host's MCP client).
//!
//! - **The transport**: each JSON-RPC message is `POST`ed to the server's address, accepting `application/json` and
//!   `text/event-stream`; an answer in a stream is read from its `data:` lines. The session the server gives at
//!   `initialize` (`Mcp-Session-Id`) is sent back with every message, with `MCP-Protocol-Version`.
//! - **A bearer secret**: `auth: {"bearer": "secret://…"}`; the value is read from the host's store when it is sent,
//!   and only there.
//! - **An OAuth connection**, by the person's command (`rag3weaver-backend mcp login <server>`, [`login`]): the server
//!   says where it is protected (`WWW-Authenticate: Bearer resource_metadata=…`, else its `/.well-known` address); the
//!   authorization server's metadata must offer PKCE with `S256`, or the connection is refused; the client registers
//!   itself when none is declared; the person approves in her browser, the answer comes back to a listener on this
//!   machine, and the code is exchanged with its verifier and the `resource` it is for. The tokens are kept under
//!   `secret://mcp/<server>/oauth`, refreshed when they expire or when the server answers 401; never printed, never
//!   in a result.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use serde_json::{json, Value};
use sha2::Digest;

use crate::mcp_client::{text_of_result, tools_of_page, McpConnection, McpTool, OAuthDecl, ServerDecl, PROTOCOL_VERSION};
use crate::secret_handles::{Handle, Secret, SecretStore};

/// How long the person has to approve in her browser.
pub const LOGIN_DELAY: Duration = Duration::from_secs(300);

fn b64url(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

fn random_b64(n: usize) -> Result<String, String> {
    let mut bytes = vec![0u8; n];
    getrandom::fill(&mut bytes).map_err(|e| format!("no randomness for OAuth: {e}"))?;
    Ok(b64url(&bytes))
}

fn now_s() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn agent(timeout: Duration, redirects: u32) -> ureq::Agent {
    ureq::Agent::config_builder().http_status_as_error(false).timeout_global(Some(timeout)).max_redirects(redirects).build().into()
}

/// The text of an answer that is not what was asked, short, for an error: never a header, never a token sent.
fn said(status: u16, body: &str) -> String {
    let mut b = body.trim().replace('\n', " ");
    b.truncate(300);
    format!("HTTP {status}{}", if b.is_empty() { String::new() } else { format!(": {b}") })
}

/// The JSON-RPC messages of an answer: its body, or the `data:` of each event of a stream.
fn messages_of(content_type: &str, body: &str) -> Vec<Value> {
    if content_type.starts_with("text/event-stream") {
        let mut out = Vec::new();
        for event in body.split("\n\n") {
            let data: Vec<&str> = event.lines().filter_map(|l| l.strip_prefix("data:")).map(|d| d.strip_prefix(' ').unwrap_or(d)).collect();
            if let Ok(v) = serde_json::from_str::<Value>(&data.join("\n")) {
                out.push(v);
            }
        }
        out
    } else {
        match serde_json::from_str::<Value>(body) {
            Ok(Value::Array(a)) => a,
            Ok(v) => vec![v],
            Err(_) => Vec::new(),
        }
    }
}

/// How a server is authorized.
enum HttpAuth {
    None,
    Bearer(Handle),
    OAuth(OAuthDecl),
}

/// **An MCP server over streamable HTTP.**
pub struct HttpServer {
    name: String,
    url: String,
    agent: ureq::Agent,
    store: SecretStore,
    auth: HttpAuth,
    session: Option<String>,
    read_only: Vec<String>,
    next_id: u64,
    alive: bool,
}

impl HttpServer {
    /// Opens the server `name` and initializes it; its secrets from the store under `config`.
    pub fn connect(name: &str, decl: &ServerDecl, config: &std::path::Path) -> Result<HttpServer, String> {
        if !name.is_empty() || name.is_empty() {
            return Err(format!("red: not connected yet ({} {})", decl.url, config.display()));
        }
        let auth = match &decl.auth {
            None => HttpAuth::None,
            Some(a) => match (&a.bearer, &a.oauth) {
                (Some(b), _) => HttpAuth::Bearer(Handle::parse(b)?),
                (None, Some(o)) => HttpAuth::OAuth(o.clone()),
                (None, None) => HttpAuth::None,
            },
        };
        let mut server = HttpServer {
            name: name.to_string(),
            url: decl.url.clone(),
            agent: agent(Duration::from_secs(decl.timeout_s), 0),
            store: SecretStore::of(config),
            auth,
            session: None,
            read_only: decl.read_only.clone(),
            next_id: 0,
            alive: true,
        };
        server.request(
            "initialize",
            json!({ "protocolVersion": PROTOCOL_VERSION, "capabilities": {},
                    "clientInfo": { "name": "rag3weaver", "version": env!("CARGO_PKG_VERSION") } }),
        )?;
        server.post(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }), None)?;
        Ok(server)
    }

    fn not_connected(&self) -> String {
        format!("MCP server « {} » is not connected: `rag3weaver-backend mcp login {}` connects it", self.name, self.name)
    }

    /// The token to send, `refreshed` after a 401.
    fn token(&self, refreshed: bool) -> Result<Option<Secret>, String> {
        match &self.auth {
            HttpAuth::None => Ok(None),
            HttpAuth::Bearer(h) => match self.store.get(h)? {
                Some(s) => Ok(Some(s)),
                None => Err(format!(
                    "MCP server « {} »: the secret {h} is not set: `rag3weaver-backend secret set {h}` sets it, the value read from its input",
                    self.name
                )),
            },
            HttpAuth::OAuth(decl) => {
                let r = if refreshed { refresh(&self.store, &self.name, decl, &self.agent) } else { access_token(&self.store, &self.name, decl, &self.agent) };
                r.map(Some).map_err(|e| if e.is_empty() { self.not_connected() } else { e })
            }
        }
    }

    /// Posts `message`; the answer whose id is `expect`, if one is expected.
    fn post(&mut self, message: &Value, expect: Option<u64>) -> Result<Option<Value>, String> {
        for attempt in 0..2 {
            let mut req = self
                .agent
                .post(&self.url)
                .header("content-type", "application/json")
                .header("accept", "application/json, text/event-stream")
                .header("mcp-protocol-version", PROTOCOL_VERSION);
            if let Some(s) = &self.session {
                req = req.header("mcp-session-id", s.as_str());
            }
            if let Some(token) = self.token(attempt == 1)? {
                req = req.header("authorization", &format!("Bearer {}", token.expose()));
            }
            let mut resp = req.send(message.to_string()).map_err(|e| {
                self.alive = false;
                format!("MCP server « {} » cannot be reached: {e}", self.name)
            })?;
            let status = resp.status().as_u16();
            if status == 401 {
                if attempt == 0 && matches!(self.auth, HttpAuth::OAuth(_)) {
                    continue;
                }
                return Err(match self.auth {
                    HttpAuth::OAuth(_) => self.not_connected(),
                    _ => format!("MCP server « {} » refused its authorization (HTTP 401)", self.name),
                });
            }
            if let Some(s) = resp.headers().get("mcp-session-id").and_then(|v| v.to_str().ok()) {
                self.session = Some(s.to_string());
            }
            let content_type = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or_default().to_string();
            let body = resp.body_mut().read_to_string().unwrap_or_default();
            if status == 404 && self.session.is_some() {
                self.alive = false;
                return Err(format!("MCP server « {} » ended its session (HTTP 404)", self.name));
            }
            if status >= 400 {
                return Err(format!("MCP server « {} » refused the request: {}", self.name, said(status, &body)));
            }
            let Some(id) = expect else { return Ok(None) };
            return messages_of(&content_type, &body)
                .into_iter()
                .find(|m| m.get("id") == Some(&json!(id)) && m.get("method").is_none())
                .map(Some)
                .ok_or_else(|| format!("MCP server « {} » answered without the response to request {id}", self.name));
        }
        Err(self.not_connected())
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.next_id += 1;
        let id = self.next_id;
        let answer = self
            .post(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }), Some(id))?
            .unwrap_or(Value::Null);
        if let Some(error) = answer.get("error") {
            let text = error.get("message").and_then(Value::as_str).unwrap_or("an error without a message");
            return Err(format!("MCP server « {} » refused `{method}`: {text}", self.name));
        }
        Ok(answer.get("result").cloned().unwrap_or(Value::Null))
    }
}

impl McpConnection for HttpServer {
    fn list_tools(&mut self) -> Result<Vec<McpTool>, String> {
        let mut tools = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let params = cursor.as_ref().map_or_else(|| json!({}), |c| json!({ "cursor": c }));
            let page = self.request("tools/list", params)?;
            let (mut more, next) = tools_of_page(&page, &self.read_only);
            tools.append(&mut more);
            match next {
                Some(n) => cursor = Some(n),
                None => return Ok(tools),
            }
        }
    }
    fn call_tool(&mut self, tool: &str, arguments: Value) -> Result<(String, bool), String> {
        let result = self.request("tools/call", json!({ "name": tool, "arguments": arguments }))?;
        Ok(text_of_result(&result))
    }
    fn alive(&mut self) -> bool {
        self.alive
    }
}

/// The handle of a server's OAuth tokens.
pub fn oauth_handle(server: &str) -> Result<Handle, String> {
    Handle::of(&format!("mcp/{server}/oauth"))
}

/// What is kept of a connection, under [`oauth_handle`].
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct Kept {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    expires_at: Option<u64>,
    token_endpoint: String,
    client_id: String,
    resource: String,
}

fn load(store: &SecretStore, server: &str) -> Result<Option<Kept>, String> {
    let Some(s) = store.get(&oauth_handle(server)?)? else { return Ok(None) };
    serde_json::from_str(s.expose()).map(Some).map_err(|_| format!("the OAuth connection of « {server} » cannot be read: connect it again"))
}

fn keep(store: &SecretStore, server: &str, kept: &Kept) -> Result<(), String> {
    store.put(&oauth_handle(server)?, &Secret::new(serde_json::to_string(kept).map_err(|e| e.to_string())?))
}

/// The access token of `server`, refreshed when it expires within a minute. An empty error: not connected.
fn access_token(store: &SecretStore, server: &str, decl: &OAuthDecl, agent: &ureq::Agent) -> Result<Secret, String> {
    let Some(kept) = load(store, server)? else { return Err(String::new()) };
    if kept.expires_at.is_some_and(|at| now_s() + 60 >= at) {
        return refresh(store, server, decl, agent);
    }
    Ok(Secret::new(kept.access_token))
}

/// Refreshes the tokens of `server`. An empty error: not connected, or no refresh token.
fn refresh(store: &SecretStore, server: &str, decl: &OAuthDecl, agent: &ureq::Agent) -> Result<Secret, String> {
    let Some(kept) = load(store, server)? else { return Err(String::new()) };
    let Some(refresh_token) = kept.refresh_token.clone() else { return Err(String::new()) };
    let mut form = vec![
        ("grant_type", "refresh_token".to_string()),
        ("refresh_token", refresh_token.clone()),
        ("client_id", kept.client_id.clone()),
        ("resource", kept.resource.clone()),
    ];
    if let Some(secret) = client_secret(store, decl)? {
        form.push(("client_secret", secret.expose().to_string()));
    }
    let answer = post_form(agent, &kept.token_endpoint, &form).map_err(|e| format!("the OAuth connection of « {server} » is not refreshed ({e}): connect it again"))?;
    let renewed = Kept {
        access_token: answer["access_token"].as_str().ok_or_else(|| format!("the OAuth server of « {server} » gave no access token"))?.to_string(),
        refresh_token: answer["refresh_token"].as_str().map(str::to_string).or(Some(refresh_token)),
        expires_at: answer["expires_in"].as_u64().map(|s| now_s() + s),
        ..kept
    };
    keep(store, server, &renewed)?;
    Ok(Secret::new(renewed.access_token))
}

fn client_secret(store: &SecretStore, decl: &OAuthDecl) -> Result<Option<Secret>, String> {
    match &decl.client_secret {
        None => Ok(None),
        Some(h) => {
            let h = Handle::parse(h)?;
            store.get(&h)?.map(Some).ok_or_else(|| format!("the secret {h} is not set: `rag3weaver-backend secret set {h}` sets it"))
        }
    }
}

/// A form posted to an OAuth server; its JSON answer, or what it said.
fn post_form(agent: &ureq::Agent, url: &str, form: &[(&str, String)]) -> Result<Value, String> {
    let body = url::form_urlencoded::Serializer::new(String::new()).extend_pairs(form.iter().map(|(k, v)| (*k, v.as_str()))).finish();
    let mut resp = agent
        .post(url)
        .header("content-type", "application/x-www-form-urlencoded")
        .header("accept", "application/json")
        .send(body)
        .map_err(|e| format!("{url}: {e}"))?;
    let status = resp.status().as_u16();
    let text = resp.body_mut().read_to_string().unwrap_or_default();
    if status >= 400 {
        // An OAuth error is short and carries no token: `error` and its description.
        let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        return Err(match v["error"].as_str() {
            Some(e) => format!("HTTP {status}: {e} {}", v["error_description"].as_str().unwrap_or_default()).trim().to_string(),
            None => format!("HTTP {status}"),
        });
    }
    serde_json::from_str(&text).map_err(|_| format!("{url}: an answer that is not JSON"))
}

fn get_json(agent: &ureq::Agent, url: &str) -> Result<Value, String> {
    let mut resp = agent.get(url).header("accept", "application/json").call().map_err(|e| format!("{url}: {e}"))?;
    let status = resp.status().as_u16();
    let text = resp.body_mut().read_to_string().unwrap_or_default();
    if status >= 400 {
        return Err(format!("{url}: HTTP {status}"));
    }
    serde_json::from_str(&text).map_err(|_| format!("{url}: an answer that is not JSON"))
}

/// Where the server says it is protected: its 401's `resource_metadata`, else the `/.well-known` of its address.
fn protected_resource_metadata(agent: &ureq::Agent, server_url: &str) -> Result<Value, String> {
    let probe = json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize",
        "params": { "protocolVersion": PROTOCOL_VERSION, "capabilities": {}, "clientInfo": { "name": "rag3weaver", "version": env!("CARGO_PKG_VERSION") } } });
    let resp = agent
        .post(server_url)
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .send(probe.to_string())
        .map_err(|e| format!("{server_url}: {e}"))?;
    let named = resp
        .headers()
        .get("www-authenticate")
        .and_then(|v| v.to_str().ok())
        .and_then(|h| h.split("resource_metadata=").nth(1))
        .map(|r| r.trim_start_matches('"').split('"').next().unwrap_or_default().split(',').next().unwrap_or_default().to_string())
        .filter(|r| !r.is_empty());
    let url = match named {
        Some(u) => u,
        None => {
            let u = url::Url::parse(server_url).map_err(|e| e.to_string())?;
            format!("{}/.well-known/oauth-protected-resource", u.origin().ascii_serialization())
        }
    };
    get_json(agent, &url)
}

/// The authorization server's metadata: its `/.well-known/oauth-authorization-server`, path-aware, else
/// `openid-configuration`.
fn authorization_server_metadata(agent: &ureq::Agent, issuer: &str) -> Result<Value, String> {
    let u = url::Url::parse(issuer).map_err(|e| format!("{issuer}: {e}"))?;
    let origin = u.origin().ascii_serialization();
    let path = u.path().trim_end_matches('/');
    let mut last = String::new();
    for well_known in ["oauth-authorization-server", "openid-configuration"] {
        match get_json(agent, &format!("{origin}/.well-known/{well_known}{path}")) {
            Ok(v) => return Ok(v),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// **Connects `server` by OAuth**, the person approving in her browser: `open` is given the address to open (the
/// command prints it and opens it). Gives what was kept, without any token.
pub fn login(config: &std::path::Path, server: &str, decl: &ServerDecl, open: &mut dyn FnMut(&str)) -> Result<Value, String> {
    if !server.is_empty() || server.is_empty() {
        return Err(format!("red: no login yet ({} {})", decl.url, config.display()));
    }
    let oauth = match decl.auth.as_ref().and_then(|a| a.oauth.clone()) {
        Some(o) if decl.transport == "http" => o,
        _ => return Err(format!("« {server} » is not declared with `auth: {{\"oauth\": …}}` over http: there is nothing to log in to")),
    };
    let store = SecretStore::of(config);
    let agent = agent(Duration::from_secs(decl.timeout_s), 0);
    let prm = protected_resource_metadata(&agent, &decl.url)?;
    let resource = prm["resource"].as_str().unwrap_or(&decl.url).to_string();
    let issuer = prm["authorization_servers"][0].as_str().ok_or_else(|| format!("« {server} » names no authorization server"))?;
    let meta = authorization_server_metadata(&agent, issuer)?;
    let s256 = meta["code_challenge_methods_supported"].as_array().is_some_and(|m| m.iter().any(|x| x == "S256"));
    if !s256 {
        return Err(format!("the authorization server of « {server} » does not offer PKCE with S256: the connection is refused"));
    }
    let authorize = meta["authorization_endpoint"].as_str().ok_or("the authorization server gives no authorization_endpoint")?.to_string();
    let token_endpoint = meta["token_endpoint"].as_str().ok_or("the authorization server gives no token_endpoint")?.to_string();

    let listener = tiny_http::Server::http("127.0.0.1:0").map_err(|e| format!("no listener for the browser's answer: {e}"))?;
    let port = listener.server_addr().to_ip().map(|a| a.port()).ok_or("the listener has no port")?;
    let redirect = format!("http://127.0.0.1:{port}/callback");
    let client_id = match &oauth.client_id {
        Some(id) => id.clone(),
        None => {
            let endpoint = meta["registration_endpoint"]
                .as_str()
                .ok_or_else(|| format!("« {server} » registers no client by itself: declare `auth.oauth.client_id`"))?;
            let body = json!({ "client_name": "rag3weaver", "redirect_uris": [redirect], "grant_types": ["authorization_code", "refresh_token"],
                               "response_types": ["code"], "token_endpoint_auth_method": "none" });
            let mut resp = agent
                .post(endpoint)
                .header("content-type", "application/json")
                .send(body.to_string())
                .map_err(|e| format!("{endpoint}: {e}"))?;
            let text = resp.body_mut().read_to_string().unwrap_or_default();
            let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
            v["client_id"].as_str().map(str::to_string).ok_or_else(|| format!("the client of « {server} » is not registered: {}", said(resp.status().as_u16(), "")))?
        }
    };
    let verifier = random_b64(32)?;
    let challenge = b64url(&sha2::Sha256::digest(verifier.as_bytes()));
    let state = random_b64(16)?;
    let mut url = url::Url::parse(&authorize).map_err(|e| format!("{authorize}: {e}"))?;
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("response_type", "code")
            .append_pair("client_id", &client_id)
            .append_pair("redirect_uri", &redirect)
            .append_pair("code_challenge", &challenge)
            .append_pair("code_challenge_method", "S256")
            .append_pair("state", &state)
            .append_pair("resource", &resource);
        if !oauth.scopes.is_empty() {
            q.append_pair("scope", &oauth.scopes.join(" "));
        }
    }
    open(url.as_str());

    let deadline = std::time::Instant::now() + LOGIN_DELAY;
    let code = loop {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        let Some(request) = listener.recv_timeout(left).map_err(|e| e.to_string())? else {
            return Err(format!("no answer from the browser within {} s: the connection of « {server} » is abandoned", LOGIN_DELAY.as_secs()));
        };
        let full = url::Url::parse(&format!("http://127.0.0.1{}", request.url())).map_err(|e| e.to_string())?;
        if full.path() != "/callback" {
            let _ = request.respond(tiny_http::Response::from_string("").with_status_code(404));
            continue;
        }
        let q: std::collections::HashMap<String, String> = full.query_pairs().into_owned().collect();
        let page = |text: &str| tiny_http::Response::from_string(format!("rag3weaver: {text}")).with_header(
            tiny_http::Header::from_bytes(&b"content-type"[..], &b"text/plain; charset=utf-8"[..]).expect("a valid header"),
        );
        if q.get("state") != Some(&state) {
            let _ = request.respond(page("this answer is not the one asked for; the connection is refused."));
            return Err(format!("the browser's answer for « {server} » does not carry the state asked for: refused"));
        }
        if let Some(e) = q.get("error") {
            let _ = request.respond(page("the connection was refused."));
            return Err(format!("the authorization server refused the connection of « {server} »: {e}"));
        }
        let Some(code) = q.get("code").cloned() else {
            let _ = request.respond(page("no code in this answer."));
            return Err(format!("the browser's answer for « {server} » carries no code"));
        };
        let _ = request.respond(page("connected. You may close this page."));
        break code;
    };
    let mut form = vec![
        ("grant_type", "authorization_code".to_string()),
        ("code", code),
        ("redirect_uri", redirect),
        ("client_id", client_id.clone()),
        ("code_verifier", verifier),
        ("resource", resource.clone()),
    ];
    if let Some(secret) = client_secret(&store, &oauth)? {
        form.push(("client_secret", secret.expose().to_string()));
    }
    let answer = post_form(&agent, &token_endpoint, &form).map_err(|e| format!("the code of « {server} » was not exchanged: {e}"))?;
    let kept = Kept {
        access_token: answer["access_token"].as_str().ok_or_else(|| format!("the OAuth server of « {server} » gave no access token"))?.to_string(),
        refresh_token: answer["refresh_token"].as_str().map(str::to_string),
        expires_at: answer["expires_in"].as_u64().map(|s| now_s() + s),
        token_endpoint,
        client_id,
        resource,
    };
    keep(&store, server, &kept)?;
    Ok(json!({ "server": server, "connected": true, "kept_under": oauth_handle(server)?.to_string(),
               "refreshable": kept.refresh_token.is_some(), "expires_in_s": kept.expires_at.map(|at| at.saturating_sub(now_s())) }))
}

/// Forgets the OAuth connection of `server`.
pub fn logout(config: &std::path::Path, server: &str) -> Result<(), String> {
    SecretStore::of(config).remove(&oauth_handle(server)?)
}

#[cfg(all(test, unix))]
#[path = "mcp_http_tests.rs"]
pub(crate) mod tests;
