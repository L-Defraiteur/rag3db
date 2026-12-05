//! **MCP over streamable HTTP and its OAuth connection, against a throwaway server on this machine** (5 December 2026,
//! lot M2): one `tiny_http` server plays the protected MCP server (401 and its `resource_metadata`, a session, a
//! `tools/list` answered as an event stream), its authorization server (metadata, dynamic registration, an authorize
//! page that redirects at once, a token endpoint that checks the PKCE verifier and refreshes), and counts what it saw.
//! The « browser » follows the redirect to the host's listener. No real server, no network.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use sha2::Digest;

use super::*;
use crate::mcp_client::{connect, servers, AuthDecl, OAuthDecl, ServerDecl};
use crate::secret_handles::{Handle, LocalVault, Resolver, Secret, SecretSource};

/// What the throwaway server does, and what it saw.
#[derive(Default)]
pub(crate) struct Seen {
    /// Offers S256 in its metadata.
    pub(crate) no_s256: bool,
    /// Gives a state other than the one asked for.
    pub(crate) wrong_state: bool,
    /// The expiry of the tokens it gives.
    pub(crate) expires_in: u64,
    /// Accepts this static bearer token too.
    pub(crate) static_token: Option<String>,
    pub(crate) challenge: Option<String>,
    pub(crate) resource_asked: Option<String>,
    pub(crate) verifier_checked: bool,
    pub(crate) refreshed: usize,
    pub(crate) registered: usize,
    pub(crate) tokens: Vec<String>,
    pub(crate) authorizations: Vec<Option<String>>,
}

pub(crate) type Shared = Arc<Mutex<Seen>>;

fn header(k: &str, v: &str) -> tiny_http::Header {
    tiny_http::Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap()
}

fn json_response(v: Value) -> tiny_http::Response<std::io::Cursor<Vec<u8>>> {
    tiny_http::Response::from_string(v.to_string()).with_header(header("content-type", "application/json"))
}

/// Starts the throwaway server; its base address and what it sees.
pub(crate) fn throwaway(seen: Seen) -> (String, Shared) {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let base = format!("http://{}", server.server_addr().to_ip().unwrap());
    let shared: Shared = Arc::new(Mutex::new(seen));
    let s = shared.clone();
    let b = base.clone();
    std::thread::spawn(move || {
        for mut req in server.incoming_requests() {
            let url = url::Url::parse(&format!("{b}{}", req.url())).unwrap();
            let q: HashMap<String, String> = url.query_pairs().into_owned().collect();
            let mut body = String::new();
            let _ = std::io::Read::read_to_string(req.as_reader(), &mut body);
            let auth = req.headers().iter().find(|h| h.field.equiv("authorization")).map(|h| h.value.to_string());
            let mut seen = s.lock().unwrap();
            let response = match (req.method().as_str(), url.path()) {
                ("POST", "/mcp") => {
                    seen.authorizations.push(auth.clone());
                    let token = auth.as_deref().and_then(|a| a.strip_prefix("Bearer ")).map(str::to_string);
                    let valid = token.as_ref().is_some_and(|t| seen.tokens.contains(t) || seen.static_token.as_ref() == Some(t));
                    if !valid {
                        tiny_http::Response::from_string("").with_status_code(401).with_header(header(
                            "www-authenticate",
                            &format!("Bearer resource_metadata=\"{b}/.well-known/oauth-protected-resource\""),
                        ))
                    } else {
                        let m: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
                        match m["method"].as_str() {
                            Some("initialize") => json_response(json!({"jsonrpc": "2.0", "id": m["id"], "result": {
                                "protocolVersion": "2025-06-18", "capabilities": {"tools": {}}, "serverInfo": {"name": "throwaway"}}}))
                                .with_header(header("mcp-session-id", "session-1")),
                            Some("notifications/initialized") => tiny_http::Response::from_string("").with_status_code(202),
                            Some("tools/list") => {
                                let answer = json!({"jsonrpc": "2.0", "id": m["id"], "result": {"tools": [
                                    {"name": "items", "description": "the board's items", "inputSchema": {"type": "object"}, "annotations": {"readOnlyHint": true}},
                                    {"name": "create_item", "description": "creates an item", "inputSchema": {"type": "object"}}]}});
                                let stream = format!("event: message\ndata: {{\"jsonrpc\":\"2.0\",\"method\":\"notifications/message\"}}\n\nevent: message\ndata: {answer}\n\n");
                                tiny_http::Response::from_string(stream).with_header(header("content-type", "text/event-stream"))
                            }
                            Some("tools/call") => json_response(json!({"jsonrpc": "2.0", "id": m["id"], "result": {
                                "content": [{"type": "text", "text": format!("items of {}", m["params"]["arguments"]["board"].as_str().unwrap_or("?"))}]}})),
                            _ => json_response(json!({"jsonrpc": "2.0", "id": m["id"], "error": {"code": -32601, "message": "unknown"}})),
                        }
                    }
                }
                ("GET", "/.well-known/oauth-protected-resource") => {
                    json_response(json!({"resource": format!("{b}/mcp"), "authorization_servers": [b.clone()]}))
                }
                ("GET", "/.well-known/oauth-authorization-server") => {
                    let mut meta = json!({"issuer": b.clone(), "authorization_endpoint": format!("{b}/authorize"),
                        "token_endpoint": format!("{b}/token"), "registration_endpoint": format!("{b}/register"),
                        "code_challenge_methods_supported": ["S256"]});
                    if seen.no_s256 {
                        meta.as_object_mut().unwrap().remove("code_challenge_methods_supported");
                    }
                    json_response(meta)
                }
                ("POST", "/register") => {
                    seen.registered += 1;
                    json_response(json!({"client_id": "client-1"}))
                }
                ("GET", "/authorize") => {
                    assert_eq!(q.get("code_challenge_method").map(String::as_str), Some("S256"));
                    seen.challenge = q.get("code_challenge").cloned();
                    seen.resource_asked = q.get("resource").cloned();
                    let state = if seen.wrong_state { "not-the-state".to_string() } else { q["state"].clone() };
                    let to = format!("{}?code=code-1&state={state}", q["redirect_uri"]);
                    tiny_http::Response::from_string("").with_status_code(302).with_header(header("location", &to))
                }
                ("POST", "/token") => {
                    let f: HashMap<String, String> = url::form_urlencoded::parse(body.as_bytes()).into_owned().collect();
                    let ok = match f.get("grant_type").map(String::as_str) {
                        Some("authorization_code") => {
                            let verifier = f.get("code_verifier").cloned().unwrap_or_default();
                            let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(verifier.as_bytes()));
                            seen.verifier_checked = seen.challenge.as_ref() == Some(&challenge);
                            seen.verifier_checked && f.get("code").map(String::as_str) == Some("code-1") && f.get("client_id").map(String::as_str) == Some("client-1")
                        }
                        Some("refresh_token") => {
                            seen.refreshed += 1;
                            f.get("refresh_token").map(String::as_str) == Some("refresh-1")
                        }
                        _ => false,
                    };
                    if ok {
                        let token = format!("access-{}", seen.tokens.len() + 1);
                        seen.tokens.push(token.clone());
                        json_response(json!({"access_token": token, "token_type": "Bearer", "expires_in": seen.expires_in, "refresh_token": "refresh-1"}))
                    } else {
                        json_response(json!({"error": "invalid_grant"})).with_status_code(400)
                    }
                }
                _ => tiny_http::Response::from_string("").with_status_code(404),
            };
            drop(seen);
            let _ = req.respond(response);
        }
    });
    (base, shared)
}

fn oauth_server(base: &str) -> ServerDecl {
    ServerDecl {
        transport: "http".into(),
        command: String::new(),
        args: Vec::new(),
        env: Vec::new(),
        url: format!("{base}/mcp"),
        auth: Some(AuthDecl { bearer: None, oauth: Some(OAuthDecl::default()) }),
        description: "a throwaway OAuth server".into(),
        read_only: Vec::new(),
        timeout_s: 10,
    }
}

/// The person's browser: opens the address, follows the redirect to the host's listener, in its own thread.
fn browser() -> impl FnMut(&str) {
    |address: &str| {
        let address = address.to_string();
        std::thread::spawn(move || {
            let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).max_redirects(0).build().into();
            let resp = agent.get(&address).call().unwrap();
            let to = resp.headers().get("location").unwrap().to_str().unwrap().to_string();
            let _ = agent.get(&to).call();
        });
    }
}

#[test]
fn a_person_connects_a_server_by_oauth_and_its_tools_are_reached() {
    let (base, seen) = throwaway(Seen { expires_in: 3600, ..Seen::default() });
    let config = tempfile::tempdir().unwrap();
    let decl = oauth_server(&base);
    let report = login(config.path(), "board", &decl, &mut browser()).unwrap();
    {
        let s = seen.lock().unwrap();
        assert!(s.verifier_checked, "the code is exchanged with the verifier of its challenge");
        assert_eq!(s.resource_asked.as_deref(), Some(format!("{base}/mcp").as_str()), "the resource is asked for");
        assert_eq!(s.registered, 1, "a client without a declared id registers itself");
    }
    assert_eq!(report["connected"], json!(true));
    assert_eq!(report["kept_under"], json!("secret://vault/mcp/board/oauth"));
    assert!(!report.to_string().contains("access-1") && !report.to_string().contains("refresh-1"), "no token in what is said: {report}");
    let kept = config.path().join("secrets/vault/mcp/board/oauth.secret");
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(std::fs::metadata(&kept).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(std::fs::metadata(config.path().join("secrets")).unwrap().permissions().mode() & 0o777, 0o700);

    let mut server = connect("board", &decl, config.path()).unwrap();
    let tools = server.list_tools().unwrap();
    let names: Vec<(&str, bool)> = tools.iter().map(|t| (t.name.as_str(), t.read_only)).collect();
    assert_eq!(names, [("items", true), ("create_item", false)], "read from an event stream");
    assert_eq!(server.call_tool("items", json!({"board": "roadmap"})).unwrap(), ("items of roadmap".to_string(), false));
    let s = seen.lock().unwrap();
    assert!(s.authorizations.iter().flatten().all(|a| a == "Bearer access-1"), "the access token, and only it: {:?}", s.authorizations);
}

#[test]
fn an_expired_token_is_refreshed_and_a_server_never_connected_says_how() {
    let (base, seen) = throwaway(Seen { expires_in: 0, ..Seen::default() });
    let config = tempfile::tempdir().unwrap();
    let decl = oauth_server(&base);
    let e = connect("board", &decl, config.path()).err().expect("not connected yet");
    assert!(e.contains("« board » is not connected") && e.contains("mcp login board"), "{e}");

    login(config.path(), "board", &decl, &mut browser()).unwrap();
    let mut server = connect("board", &decl, config.path()).unwrap();
    assert!(seen.lock().unwrap().refreshed >= 1, "an expired token is refreshed before it is sent");
    assert_eq!(server.list_tools().unwrap().len(), 2);
    assert!(seen.lock().unwrap().authorizations.iter().flatten().any(|a| a.starts_with("Bearer access-2")));
}

#[test]
fn a_connection_without_s256_or_with_another_state_is_refused() {
    let config = tempfile::tempdir().unwrap();
    let (base, _) = throwaway(Seen { no_s256: true, expires_in: 3600, ..Seen::default() });
    let e = login(config.path(), "board", &oauth_server(&base), &mut |_: &str| panic!("never opened")).unwrap_err();
    assert!(e.contains("S256") && e.contains("refused"), "{e}");

    let (base, _) = throwaway(Seen { wrong_state: true, expires_in: 3600, ..Seen::default() });
    let e = login(config.path(), "board", &oauth_server(&base), &mut browser()).unwrap_err();
    assert!(e.contains("state") && e.contains("refused"), "{e}");
    assert!(!config.path().join("secrets/vault/mcp/board/oauth.secret").exists(), "nothing is kept");
}

#[test]
fn a_bearer_secret_is_read_by_its_handle_and_never_written_in_a_table() {
    let (base, seen) = throwaway(Seen { static_token: Some("static-token-7f3a".into()), ..Seen::default() });
    let config = tempfile::tempdir().unwrap();
    let mut decl = oauth_server(&base);
    decl.auth = Some(AuthDecl { bearer: Some("secret://vault/mcp/board/token".into()), oauth: None });
    let e = connect("board", &decl, config.path()).err().expect("the secret is not set yet");
    assert!(e.contains("secret://vault/mcp/board/token") && e.contains("secret set"), "{e}");
    Resolver::of(config.path()).put(&Handle::parse("secret://vault/mcp/board/token").unwrap(), &Secret::new("static-token-7f3a")).unwrap();
    let mut server = connect("board", &decl, config.path()).unwrap();
    assert_eq!(server.list_tools().unwrap().len(), 2);
    assert!(seen.lock().unwrap().authorizations.iter().flatten().all(|a| a == "Bearer static-token-7f3a"));

    // In the person's table, a token or a client secret in clear is refused, without repeating it.
    let copy = config.path().join("templates/mcp");
    std::fs::create_dir_all(&copy).unwrap();
    for auth in [json!({"bearer": "xoxb-123456"}), json!({"oauth": {"client_secret": "s3cr3t-value"}})] {
        std::fs::write(copy.join("servers.json"), json!({"servers": {"board": {"transport": "http", "url": "https://mcp.example/mcp", "auth": auth}}}).to_string()).unwrap();
        let e = servers(Some(config.path())).unwrap_err();
        assert!(e.contains("secret's handle") && !e.contains("xoxb") && !e.contains("s3cr3t"), "{e}");
    }
    std::fs::write(copy.join("servers.json"), json!({"servers": {"board": {"transport": "http", "url": "http://mcp.example/mcp"}}}).to_string()).unwrap();
    assert!(servers(Some(config.path())).unwrap_err().contains("https"), "plain http only to this machine");
}

#[test]
fn one_form_of_handle_one_resolver_and_the_version_always_said() {
    assert_eq!(format!("{:?}", Secret::new("static-token-7f3a")), "Secret(••••)");
    let h = Handle::parse("secret://vault/shop-api/production/DB_URL@local#/url").unwrap();
    assert_eq!((h.source(), h.path().join("/"), h.version(), h.pointer()), ("vault", "shop-api/production/DB_URL".into(), Some("local"), Some("/url")));
    assert_eq!(h.to_string(), "secret://vault/shop-api/production/DB_URL@local#/url");
    for bad in ["mcp/board", "secret://", "secret://vault", "secret://vault/../x", "secret://vault/a//b", "secret://vault/a/./b", "secret://vault/a b"] {
        assert!(Handle::parse(bad).is_err(), "{bad}");
    }
    let e = Handle::parse("secret://keyring/mcp/board").unwrap_err();
    assert!(e.contains("« keyring » is unknown") && e.contains("vault"), "an unknown source is refused with its name: {e}");

    let config = tempfile::tempdir().unwrap();
    let resolver = Resolver::of(config.path());
    let token = Handle::parse("secret://vault/mcp/board/token").unwrap();
    assert_eq!(resolver.resolve(&token).unwrap(), None);
    assert_eq!(resolver.put(&token, &Secret::new("v1")).unwrap(), "local");
    resolver.put(&token, &Secret::new("v2")).unwrap();
    let r = resolver.resolve(&token).unwrap().unwrap();
    assert_eq!((r.value.expose(), r.version.as_str()), ("v2", "local"), "the version resolved is said");
    assert!(resolver.resolve(&Handle::parse("secret://vault/mcp/board/token@7").unwrap()).unwrap_err().contains("one version"));
    let json = Handle::parse("secret://vault/mcp/board/oauth").unwrap();
    resolver.put(&json, &Secret::new(r#"{"access_token": "a-1", "expires_at": 9}"#)).unwrap();
    let at = resolver.resolve(&Handle::parse("secret://vault/mcp/board/oauth#/access_token").unwrap()).unwrap().unwrap();
    assert_eq!(at.value.expose(), "a-1", "a pointer reads into a JSON value");
    assert!(resolver.put(&Handle::parse("secret://vault/mcp/board/token@local").unwrap(), &Secret::new("x")).is_err());
    let e = resolver.resolve(&Handle::parse("secret://fields/org/p/e/u/c@1").unwrap()).unwrap_err();
    assert!(e.contains("« fields » is not served"), "{e}");
    resolver.remove(&token).unwrap();
    assert_eq!(resolver.resolve(&token).unwrap(), None);

    // A source behind the same resolver: the encrypted vault will take this place, nothing else changing.
    struct Fixed;
    impl SecretSource for Fixed {
        fn get(&self, _: &Handle, _: Option<&str>) -> Result<Option<crate::secret_handles::Resolved>, String> {
            Ok(Some(crate::secret_handles::Resolved { value: Secret::new("from-the-vault"), version: "3".into() }))
        }
        fn put(&self, _: &Handle, _: &Secret) -> Result<String, String> {
            Ok("4".into())
        }
        fn remove(&self, _: &Handle) -> Result<(), String> {
            Ok(())
        }
    }
    let swapped = Resolver::of(config.path()).with_source("vault", Box::new(Fixed));
    assert_eq!(swapped.resolve(&token).unwrap().unwrap().version, "3");
    let _ = LocalVault::of(config.path());
}
