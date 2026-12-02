//! **The hive's relay to nect4r** (2 December 2026, session nect4r-main, on c7's and embarquement's word): the IDE's
//! « my usage » page reads its customer's own usage from nect4r through the host, never with a key in the browser.
//!
//! - The page calls `GET /ide/nect4r/me` and `GET /ide/nect4r/me/usage` on its own origin, with the IDE's cookie; the
//!   host calls nect4r's `GET /v1/me` and `GET /v1/me/usage` with the customer's **Customer key**, which only the host
//!   reads. The key never goes back to the page, nor into an answer, an error or the journal.
//! - **Only those two routes**, and only their `month` and `group_by` parameters, whatever the key would allow.
//! - **nect4r silent is said, never a zero**: `nect4r_unavailable`, and the page says « usage unavailable for now ».
//! - The key comes from a [`CustomerKeySource`]: today a file outside the repository, `0600`, which
//!   `RAG3WEAVER_NECT4R_KEY_FILE` points; tomorrow the host's encrypted secrets (the memory's `Secret` fields).
//!   nect4r's address is `RAG3WEAVER_NECT4R_URL`.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};

/// The routes the relay passes on, and the parameters each may carry.
const ALLOWED: &[(&str, &str, &[&str])] = &[("/ide/nect4r/me", "/v1/me", &[]), ("/ide/nect4r/me/usage", "/v1/me/usage", &["month", "group_by"])];

/// Where the Customer key comes from: a file today, the host's encrypted secrets tomorrow.
pub trait CustomerKeySource: Send + Sync {
    /// The key, or why it cannot be read — never the key itself in the error.
    fn key(&self) -> Result<String, String>;
}

/// A key in a file of its own, outside the repository, readable by its owner only (`0600`).
pub struct KeyFile(pub PathBuf);

impl CustomerKeySource for KeyFile {
    fn key(&self) -> Result<String, String> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&self.0).map_err(|e| format!("the Customer key file {} cannot be read: {}", self.0.display(), e.kind()))?.permissions().mode();
            if mode & 0o077 != 0 {
                return Err(format!("the Customer key file {} is readable by others (mode {:o}): it must be 0600", self.0.display(), mode & 0o777));
            }
        }
        let text = std::fs::read_to_string(&self.0).map_err(|e| format!("the Customer key file {} cannot be read: {}", self.0.display(), e.kind()))?;
        let key = text.trim().to_string();
        if !key.starts_with("nk-") || key.contains(char::is_whitespace) {
            return Err(format!("the Customer key file {} does not hold one nect4r key", self.0.display()));
        }
        Ok(key)
    }
}

/// The relay's settings: nect4r's address and where its key comes from.
#[derive(Clone)]
pub struct Relay {
    pub base: String,
    pub key: Arc<dyn CustomerKeySource>,
}

impl Relay {
    /// From the environment: `RAG3WEAVER_NECT4R_URL` and `RAG3WEAVER_NECT4R_KEY_FILE`; none when either is missing.
    pub fn from_env() -> Option<Relay> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Option<Relay> {
        let base = lookup("RAG3WEAVER_NECT4R_URL").filter(|v| !v.trim().is_empty())?;
        let file = lookup("RAG3WEAVER_NECT4R_KEY_FILE").filter(|v| !v.trim().is_empty())?;
        Some(Relay { base: base.trim().trim_end_matches('/').to_string(), key: Arc::new(KeyFile(PathBuf::from(file))) })
    }
}

/// A test's relay, in place of the environment's (the browser witness serves a stand-in nect4r).
#[cfg(test)]
pub(crate) static TEST_RELAY: std::sync::Mutex<Option<Relay>> = std::sync::Mutex::new(None);

fn configured() -> Option<Relay> {
    #[cfg(test)]
    {
        if let Some(r) = TEST_RELAY.lock().unwrap().as_ref() {
            return Some(r.clone());
        }
    }
    Relay::from_env()
}

/// Whether the host relays this path.
pub fn relays(path: &str) -> bool {
    ALLOWED.iter().any(|(p, _, _)| *p == path)
}

/// The answer to the page for `path` with its parameters: `(status, {ok, result} | {ok: false, error, message})`.
pub fn answer(path: &str, params: &[(String, String)]) -> (u16, Value) {
    match configured() {
        None => (503, refused("nect4r_not_configured", "nect4r is not set up on this host")),
        Some(relay) => answer_with(&relay, path, params),
    }
}

pub fn answer_with(relay: &Relay, path: &str, params: &[(String, String)]) -> (u16, Value) {
    let Some((_, upstream, kept)) = ALLOWED.iter().find(|(p, _, _)| *p == path) else {
        return (404, refused("not_relayed", "the host relays only /v1/me and /v1/me/usage"));
    };
    let key = match relay.key.key() {
        Ok(k) => k,
        Err(why) => return (503, refused("nect4r_key_unreadable", &why)),
    };
    let query: Vec<(&str, &str)> = params.iter().filter(|(n, _)| kept.contains(&n.as_str())).map(|(n, v)| (n.as_str(), v.as_str())).collect();
    let agent = ureq::Agent::new_with_config(ureq::Agent::config_builder().http_status_as_error(false).timeout_global(Some(Duration::from_secs(10))).build());
    let mut request = agent.get(&format!("{}{}", relay.base, upstream)).header("Authorization", &format!("Bearer {key}")).header("Accept", "application/json");
    for (n, v) in &query {
        request = request.query(*n, *v);
    }
    let mut response = match request.call() {
        Ok(r) => r,
        // nect4r silent: said, never a zero. The error names no key, nor the request's headers.
        Err(_) => return (502, refused("nect4r_unavailable", "nect4r did not answer")),
    };
    let status = response.status().as_u16();
    let body: Value = match response.body_mut().read_to_string().map_err(|e| e.to_string()).and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string())) {
        Ok(v) => v,
        Err(_) => return (502, refused("nect4r_unavailable", "nect4r answered something that is not JSON")),
    };
    if (200..300).contains(&status) {
        return (200, json!({ "ok": true, "result": body }));
    }
    if status >= 500 {
        return (502, refused("nect4r_unavailable", "nect4r failed"));
    }
    // nect4r's own refusal (its stable code and translated message), passed on as it said it.
    let code = body["error"]["code"].as_str().unwrap_or("nect4r_refused").to_string();
    let message = body["error"]["message"].as_str().unwrap_or_default().replace(&key, "nk-…");
    (status, refused(&code, &message))
}

fn refused(code: &str, message: &str) -> Value {
    json!({ "ok": false, "error": code, "message": message })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    struct Fixed(&'static str);
    impl CustomerKeySource for Fixed {
        fn key(&self) -> Result<String, String> {
            Ok(self.0.to_string())
        }
    }

    const KEY: &str = "nk-cus-relay-witness-0001";

    /// A stand-in nect4r: answers `/v1/me` and `/v1/me/usage` to the key `KEY` only, and records what it was asked.
    fn stand_in(status_for_me: u16) -> (String, Arc<Mutex<Vec<(String, Option<String>)>>>) {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let base = format!("http://{}", server.server_addr().to_ip().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let seen2 = seen.clone();
        std::thread::spawn(move || {
            for mut request in server.incoming_requests() {
                let auth = request.headers().iter().find(|h| h.field.equiv("Authorization")).map(|h| h.value.to_string());
                seen2.lock().unwrap().push((request.url().to_string(), auth.clone()));
                let mut ignored = String::new();
                let _ = request.as_reader().read_to_string(&mut ignored);
                let (status, body) = if auth.as_deref() != Some(&format!("Bearer {KEY}")) {
                    (401, json!({ "error": { "message": "this API key is not valid", "type": "authentication_error", "param": null, "code": "invalid_api_key" } }))
                } else if request.url().starts_with("/v1/me/usage") {
                    (200, json!({ "month": "2026-12", "rows": [], "totals": { "calls": 0, "cost_micro": 0, "currency": "EUR" }, "next_cursor": null }))
                } else if status_for_me == 200 {
                    (200, json!({ "account": { "id": "acc_lea", "name": "Léa" }, "month": "2026-12", "month_spend_micro": 11_600_000, "currency": "EUR" }))
                } else {
                    (status_for_me, json!({ "error": { "message": format!("refused for {KEY}"), "type": "permission_error", "param": null, "code": "insufficient_scope" } }))
                };
                let r = tiny_http::Response::from_string(body.to_string()).with_status_code(status).with_header("Content-Type: application/json".parse::<tiny_http::Header>().unwrap());
                let _ = request.respond(r);
            }
        });
        (base, seen)
    }

    fn relay(base: &str) -> Relay {
        Relay { base: base.to_string(), key: Arc::new(Fixed(KEY)) }
    }

    #[test]
    fn the_host_relays_the_customers_summary_with_its_key_and_never_hands_the_key_back() {
        let (base, seen) = stand_in(200);
        let (status, body) = answer_with(&relay(&base), "/ide/nect4r/me", &[]);
        assert_eq!(status, 200, "{body}");
        assert_eq!(body["ok"], json!(true));
        assert_eq!(body["result"]["month_spend_micro"], json!(11_600_000));
        assert!(!body.to_string().contains(KEY), "the key never goes back to the page: {body}");
        assert_eq!(seen.lock().unwrap()[0], ("/v1/me".to_string(), Some(format!("Bearer {KEY}"))));
    }

    #[test]
    fn only_month_and_group_by_reach_nect4r() {
        let (base, seen) = stand_in(200);
        let params = vec![("month".into(), "2026-12".into()), ("group_by".into(), "day".into()), ("ledger".into(), "own".into()), ("key".into(), "x".into())];
        let (status, _) = answer_with(&relay(&base), "/ide/nect4r/me/usage", &params);
        assert_eq!(status, 200);
        let url = seen.lock().unwrap()[0].0.clone();
        assert!(url.starts_with("/v1/me/usage?"), "{url}");
        assert!(url.contains("month=2026-12") && url.contains("group_by=day"), "{url}");
        assert!(!url.contains("ledger") && !url.contains("key="), "nothing else is passed on: {url}");
    }

    #[test]
    fn no_other_route_is_relayed_whatever_the_key_allows() {
        let (base, seen) = stand_in(200);
        for path in ["/ide/nect4r/accounts", "/ide/nect4r/v1/keys", "/ide/nect4r/me/../accounts"] {
            let (status, body) = answer_with(&relay(&base), path, &[]);
            assert_eq!((status, body["error"].clone()), (404, json!("not_relayed")), "{path}");
        }
        assert!(seen.lock().unwrap().is_empty(), "nect4r was never asked");
        assert!(!relays("/ide/nect4r/accounts") && relays("/ide/nect4r/me") && relays("/ide/nect4r/me/usage"));
    }

    #[test]
    fn a_silent_nect4r_is_said_never_a_zero() {
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let (status, body) = answer_with(&relay(&format!("http://127.0.0.1:{port}")), "/ide/nect4r/me", &[]);
        assert_eq!(status, 502);
        assert_eq!(body, json!({ "ok": false, "error": "nect4r_unavailable", "message": "nect4r did not answer" }));
    }

    #[test]
    fn nect4rs_own_refusal_is_passed_on_without_the_key() {
        let (base, _) = stand_in(403);
        let (status, body) = answer_with(&relay(&base), "/ide/nect4r/me", &[]);
        assert_eq!(status, 403);
        assert_eq!(body["error"], json!("insufficient_scope"));
        assert!(!body.to_string().contains(KEY), "{body}");
    }

    #[test]
    fn the_key_file_must_be_its_owners_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("customer.key");
        std::fs::write(&path, format!("{KEY}\n")).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
            let refused = KeyFile(path.clone()).key().unwrap_err();
            assert!(refused.contains("0600") && !refused.contains(KEY), "{refused}");
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        assert_eq!(KeyFile(path).key().unwrap(), KEY);
    }

    #[test]
    fn without_its_two_settings_the_relay_says_it_is_not_set_up() {
        assert!(Relay::from_lookup(|_| None).is_none());
        assert!(Relay::from_lookup(|n| (n == "RAG3WEAVER_NECT4R_URL").then(|| "http://x".to_string())).is_none());
        let r = Relay::from_lookup(|n| Some(if n == "RAG3WEAVER_NECT4R_URL" { "http://nect4r.test/".into() } else { "/k".into() })).unwrap();
        assert_eq!(r.base, "http://nect4r.test");
    }
}
