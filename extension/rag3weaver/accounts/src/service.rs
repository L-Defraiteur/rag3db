//! The account HTTP boundary. Its dependencies are capabilities, shared by every product host.
use super::Provider;
pub struct Answer {
    pub status: u16,
    pub body: serde_json::Value,
    pub headers: Vec<(String, String)>,
}
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, path::PathBuf, sync::Mutex};

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AuthConfig {
    pub accounts_manifest: PathBuf,
    pub providers: BTreeMap<String, Provider>,
    pub return_to_origins: Vec<String>,
    pub cors_origins: Vec<String>,
    pub cookie: String,
    pub absolute_seconds: u64,
    pub idle_seconds: u64,
    pub same_site: String,
    pub signing_key: String,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Account {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub locale: String,
    pub timezone: String,
    pub state: String,
    pub created_at: u64,
    pub last_seen_at: u64,
}
#[derive(Clone, Deserialize, Serialize)]
pub struct Session {
    pub id: String,
    pub token_hash: String,
    pub account_id: String,
    pub created_at: u64,
    pub last_seen_at: u64,
    pub expires_at: u64,
    pub idle_expires_at: u64,
    pub user_agent: String,
    pub revoked_at: Option<u64>,
}

pub trait AccountRepository: Send {
    /// Atomically finds/creates the identity and person and inserts the session. A disabled account is refused.
    fn login(&mut self, provider: &str, identity: &Value, session: &mut Session, now_ms: u64) -> Result<Account, &'static str>;
    fn authenticate(&mut self, token_hash: &str, now_ms: u64, idle_ms: u64) -> Result<Option<(Account, Session)>, &'static str>;
    fn sessions(&mut self, account: &str, now_ms: u64) -> Result<Vec<Session>, &'static str>;
    fn revoke(&mut self, account: &str, session: Option<&str>, now_ms: u64) -> Result<(), &'static str>;
    /// Keeps a session the host opens itself for an existing, active account (an Admin key's entry, say), refusing
    /// with `unknown_account` or `account_disabled`. A repository that does not offer it keeps this refusal.
    fn open_session(&mut self, session: &Session, now_ms: u64) -> Result<Account, &'static str> {
        let _ = (session, now_ms);
        Err("open_session_unsupported")
    }
}

/// Providers return only an ID token; access/refresh tokens never enter the product's session storage.
pub trait OidcTransport: Send + Sync {
    fn exchange(&self, provider: &Provider, code: &str, verifier: &str, client_secret: &[u8]) -> Result<String, &'static str>;
    fn keys(&self, provider: &Provider) -> Result<Value, &'static str>;
}
/// A deployment supplies the capability to resolve references; values never occur in auth.json.
pub trait SecretSource: Send + Sync {
    fn resolve(&self, reference: &str) -> Result<Vec<u8>, &'static str>;
}

pub struct AuthEntry {
    pub(crate) config: AuthConfig,
    pub(crate) repository: Mutex<Box<dyn AccountRepository>>,
    pub(crate) transport: Box<dyn OidcTransport>,
    pub(crate) secrets: Box<dyn SecretSource>,
    pub(crate) pending: Mutex<BTreeMap<String, u64>>,
}
impl AuthEntry {
    pub fn new(
        config: AuthConfig,
        repository: Box<dyn AccountRepository>,
        transport: Box<dyn OidcTransport>,
        secrets: Box<dyn SecretSource>,
    ) -> Result<Self, &'static str> {
        config.validate()?;
        let key = secrets.resolve(&config.signing_key)?;
        if key.len() < 32 {
            return Err("invalid_signing_key");
        }
        for p in config.providers.values() {
            if secrets.resolve(&p.client_secret)?.is_empty() {
                return Err("invalid_client_secret");
            }
        }
        Ok(Self {
            config,
            repository: Mutex::new(repository),
            transport,
            secrets,
            pending: Mutex::new(BTreeMap::new()),
        })
    }
    pub fn answer(&self, method: &str, url: &str, cookie: Option<&str>, origin: Option<&str>, user_agent: &str, now_ms: u64) -> Answer {
        let mut headers = vec![("Vary".into(), "Origin".into())];
        let allowed_origin = origin.is_some_and(|o| self.config.cors_origins.iter().any(|d| d == o));
        if allowed_origin {
            headers.push(("Access-Control-Allow-Origin".into(), origin.unwrap().into()));
            headers.push(("Access-Control-Allow-Credentials".into(), "true".into()));
        }
        if method == "OPTIONS" {
            if allowed_origin {
                headers.push(("Access-Control-Allow-Methods".into(), "GET, POST, DELETE, OPTIONS".into()));
                headers.push(("Access-Control-Allow-Headers".into(), "Content-Type".into()));
            }
            return Answer {
                status: 204,
                body: Value::Null,
                headers,
            };
        }
        if method != "GET" && !allowed_origin {
            return Answer {
                status: 403,
                body: serde_json::json!({"error":"origin_not_allowed"}),
                headers,
            };
        }
        let result = self.route(method, url, cookie, user_agent, now_ms);
        match result {
            Ok(mut a) => {
                a.headers.extend(headers);
                a
            }
            Err((status, error)) => Answer {
                status,
                body: serde_json::json!({"error":error}),
                headers,
            },
        }
    }
    fn route(&self, method: &str, raw_url: &str, cookies: Option<&str>, user_agent: &str, now: u64) -> Result<Answer, (u16, &'static str)> {
        // Anchor UTC once, then include processing and network time without accepting future claims or stale expiry.
        let started = std::time::Instant::now();
        let clock = || now.saturating_add(started.elapsed().as_millis() as u64);
        let bad = |error| (400, error);
        if raw_url.len() > 40_000 {
            return Err(bad("url_too_long"));
        }
        let url = Url::parse(&format!("https://auth.invalid{raw_url}")).map_err(|_| bad("invalid_url"))?;
        let mut params = BTreeMap::new();
        for (k, v) in url.query_pairs() {
            if params.insert(k.into_owned(), v.into_owned()).is_some() {
                return Err(bad("duplicate_parameter"));
            }
        }
        let segments: Vec<_> = url.path().split('/').collect();
        let mut headers = Vec::new();
        if method == "GET" && segments.len() == 4 && segments[1] == "auth" {
            let name = segments[2];
            if let Some(provider) = self.config.providers.get(name) {
                match segments[3] {
                    "start" => {
                        let target = params.get("return_to").ok_or(bad("return_to_required"))?;
                        // prompt=login only: a reauthentication before a sensitive act; any other prompt is refused.
                        let reauth = match params.get("prompt").map(|p| p.as_ref()) {
                            None => false,
                            Some("login") => true,
                            Some(_) => return Err(bad("prompt_not_allowed")),
                        };
                        if target.len() > 1400 || !self.config.allows_return(target) {
                            return Err(bad("return_to_not_allowed"));
                        }
                        let attempt = Attempt {
                            provider: name.into(),
                            state: random_token().map_err(|e| (503, e))?,
                            nonce: random_token().map_err(|e| (503, e))?,
                            verifier: random_token().map_err(|e| (503, e))?,
                            return_to: target.into(),
                            expires_at: now.saturating_add(600_000),
                            reauth,
                        };
                        let cookie = self.signed_attempt(&attempt).map_err(|e| (503, e))?;
                        let mut pending = self.pending.lock().map_err(|_| (503, "auth_unavailable"))?;
                        pending.retain(|_, expiry| *expiry > now);
                        if pending.len() >= 10_000 {
                            return Err((503, "too_many_login_attempts"));
                        }
                        pending.insert(digest(&attempt.state), attempt.expires_at);
                        let mut redirect = Url::parse(&provider.authorization_endpoint).map_err(|_| (503, "invalid_auth_provider"))?;
                        redirect
                            .query_pairs_mut()
                            .append_pair("response_type", "code")
                            .append_pair("client_id", &provider.client_id)
                            .append_pair("redirect_uri", &provider.redirect_uri)
                            .append_pair("scope", "openid email profile")
                            .append_pair("state", &attempt.state)
                            .append_pair("nonce", &attempt.nonce)
                            .append_pair("code_challenge_method", "S256")
                            .append_pair("code_challenge", &B64.encode(Sha256::digest(attempt.verifier.as_bytes())));
                        if reauth {
                            // max_age=0 makes the provider sign in again and return auth_time, checked at the return.
                            redirect.query_pairs_mut().append_pair("prompt", "login").append_pair("max_age", "0");
                        }
                        headers.push(("Location".into(), redirect.into()));
                        headers.push(self.set_cookie(&self.transient_cookie(), &cookie, 600, true));
                        return Ok(Answer {
                            status: 302,
                            body: Value::Null,
                            headers,
                        });
                    }
                    "callback" => {
                        let raw = cookie_value(cookies, &self.transient_cookie()).ok_or(bad("missing_oidc_cookie"))?;
                        let attempt = self.read_attempt(raw).map_err(bad)?;
                        if attempt.provider != name
                            || now >= attempt.expires_at
                            || params.get("state") != Some(&attempt.state)
                            || !self.config.allows_return(&attempt.return_to)
                        {
                            return Err(bad("invalid_oidc_state"));
                        }
                        let code = params.get("code").filter(|c| !c.is_empty()).ok_or(bad("missing_oidc_code"))?;
                        // Consume before the exchange: concurrent callbacks cannot both create sessions.
                        let expiry = self
                            .pending
                            .lock()
                            .map_err(|_| (503, "auth_unavailable"))?
                            .remove(&digest(&attempt.state));
                        if expiry.is_none_or(|t| t <= now) {
                            return Err(bad("oidc_attempt_already_used"));
                        }
                        let secret = self.secrets.resolve(&provider.client_secret).map_err(|e| (503, e))?;
                        let token = self
                            .transport
                            .exchange(provider, code, &attempt.verifier, &secret)
                            .map_err(|e| (503, e))?;
                        let keys = self.transport.keys(provider).map_err(|e| (503, e))?;
                        let now = clock();
                        let identity = super::verify_id_token(&token, &keys, provider, &attempt.nonce, now / 1000).map_err(|e| (401, e))?;
                        if attempt.reauth {
                            // The sign-in must be this request's: no earlier than its start, a minute of clock skew aside.
                            let asked = attempt.expires_at.saturating_sub(600_000) / 1000;
                            if identity["auth_time"].as_u64().is_none_or(|t| t + 60 < asked || t > now / 1000 + 60) {
                                return Err((401, "reauthentication_not_proven"));
                            }
                        }
                        let mut repository = self.repository.lock().map_err(|_| (503, "accounts_unavailable"))?;
                        let now = clock();
                        let (raw_token, mut session) = self.new_session(String::new(), user_agent, now).map_err(|e| (503, e))?;
                        repository
                            .login(name, &identity, &mut session, now)
                            .map_err(|e| (if e == "account_disabled" { 403 } else { 503 }, e))?;
                        headers.push(("Location".into(), attempt.return_to));
                        headers.push(self.set_cookie(&self.config.cookie, &raw_token, self.config.absolute_seconds, false));
                        headers.push(self.set_cookie(&self.transient_cookie(), "", 0, true));
                        return Ok(Answer {
                            status: 302,
                            body: Value::Null,
                            headers,
                        });
                    }
                    _ => return Err((404, "not_found")),
                }
            }
        }
        let path = url.path();
        let known = matches!(
            (method, path),
            ("GET", "/auth/me" | "/auth/sessions") | ("POST", "/auth/logout" | "/auth/logout-all")
        ) || (method == "DELETE" && path.starts_with("/auth/sessions/"));
        if !known {
            return Err((404, "not_found"));
        }
        let raw_token = cookie_value(cookies, &self.config.cookie)
            .filter(|s| s.len() == 43 && B64.decode(s).is_ok_and(|b| b.len() == 32))
            .ok_or((401, "no_session"))?;
        let mut repository = self.repository.lock().map_err(|_| (503, "accounts_unavailable"))?;
        let now = clock();
        let (account, session) = repository
            .authenticate(&digest(raw_token), now, self.config.idle_seconds * 1000)
            .map_err(|e| (503, e))?
            .ok_or((401, "no_session"))?;
        let body = match (method, path) {
            ("GET", "/auth/me") => {
                serde_json::json!({"account":{"id":account.id,"email":account.email,"display_name":account.display_name,"locale":account.locale},
                "session":{"created_at":session.created_at,"expires_at":session.expires_at}})
            }
            ("GET", "/auth/sessions") => {
                let sessions: Vec<_> = repository
                    .sessions(&account.id, now)
                    .map_err(|e| (503, e))?
                    .iter()
                    .map(|s| {
                        serde_json::json!({"id":s.id,"created_at":s.created_at,"last_seen_at":s.last_seen_at,
                    "expires_at":s.expires_at,"user_agent":s.user_agent,"current":s.id == session.id})
                    })
                    .collect();
                serde_json::json!({"sessions":sessions})
            }
            _ => {
                let target = if method == "DELETE" {
                    Some(path.trim_start_matches("/auth/sessions/"))
                } else if path == "/auth/logout" {
                    Some(session.id.as_str())
                } else {
                    None
                };
                repository.revoke(&account.id, target, now).map_err(|e| (503, e))?;
                if target.is_none() || target == Some(&session.id) {
                    headers.push(self.set_cookie(&self.config.cookie, "", 0, false));
                }
                return Ok(Answer {
                    status: 204,
                    body: Value::Null,
                    headers,
                });
            }
        };
        Ok(Answer {
            status: 200,
            body,
            headers,
        })
    }
}

use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use ring::hmac;
use sha2::{Digest, Sha256};
use url::Url;

/// 256 random bits from the system, base64url.
pub fn random_token() -> Result<String, &'static str> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| "random_unavailable")?;
    Ok(B64.encode(bytes))
}
/// The SHA-256 of a token, in hexadecimal: what a session keeps instead of its token.
pub fn digest(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}
/// RFC 9562 UUIDv7: 48 timestamp bits, version 7, variant 10 and 74 random bits.
pub fn identifier(prefix: &str, now_ms: u64) -> Result<String, &'static str> {
    let mut b = [0; 16];
    getrandom::fill(&mut b).map_err(|_| "random_unavailable")?;
    b[..6].copy_from_slice(&now_ms.to_be_bytes()[2..]);
    b[6] = (b[6] & 15) | 0x70;
    b[8] = (b[8] & 63) | 0x80;
    let h = b.iter().map(|b| format!("{b:02x}")).collect::<String>();
    Ok(format!(
        "{prefix}_{}-{}-{}-{}-{}",
        &h[..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..]
    ))
}
fn origin_of(raw: &str) -> Option<String> {
    let u = Url::parse(raw).ok()?;
    let loopback = match u.host() {
        // `localhost` and the names under it are the loopback (RFC 6761 § 6.3): a product's local subdomain too.
        Some(url::Host::Domain(d)) => d == "localhost" || d.ends_with(".localhost"),
        Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
        Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
        _ => false,
    };
    if !(u.scheme() == "https" || (u.scheme() == "http" && loopback))
        || u.host_str().is_none()
        || !u.username().is_empty()
        || u.password().is_some()
    {
        return None;
    }
    Some(u.origin().ascii_serialization())
}
impl AuthConfig {
    pub fn validate(&self) -> Result<(), &'static str> {
        let origin_list = |items: &[String]| !items.is_empty() && items.iter().all(|s| origin_of(s).as_deref() == Some(s));
        if !origin_list(&self.return_to_origins)
            || !origin_list(&self.cors_origins)
            || !self.cookie.starts_with("__Host-")
            || self.cookie.len() <= 7
            || !self.cookie.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            || !["Lax", "Strict"].contains(&self.same_site.as_str())
            || self.absolute_seconds == 0
            || self.absolute_seconds > 365 * 86400
            || self.idle_seconds == 0
            || self.idle_seconds > self.absolute_seconds
            || !self.signing_key.starts_with("secret://")
            || self.providers.is_empty()
        {
            return Err("invalid_auth_config");
        }
        for (name, p) in &self.providers {
            if name.is_empty()
                || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                || p.client_id.is_empty()
                || !p.client_secret.starts_with("secret://")
                || !["RS256", "ES256"].contains(&p.algorithm.as_str())
            {
                return Err("invalid_auth_provider");
            }
            for endpoint in [
                &p.issuer,
                &p.authorization_endpoint,
                &p.token_endpoint,
                &p.jwks_uri,
                &p.redirect_uri,
            ] {
                if origin_of(endpoint).is_none() || Url::parse(endpoint).ok().is_some_and(|u| u.fragment().is_some()) {
                    return Err("insecure_auth_endpoint");
                }
            }
        }
        Ok(())
    }
    fn allows_return(&self, raw: &str) -> bool {
        !raw.bytes().any(|b| b < 32 || b == 127) && origin_of(raw).is_some_and(|o| self.return_to_origins.contains(&o))
    }
}
#[derive(Deserialize, Serialize)]
struct Attempt {
    provider: String,
    state: String,
    nonce: String,
    verifier: String,
    return_to: String,
    expires_at: u64,
    /// Asked with prompt=login: the provider must sign the person in again, and its auth_time must say so.
    #[serde(default)]
    reauth: bool,
}
impl AuthEntry {
    fn new_session(&self, account_id: String, user_agent: &str, now: u64) -> Result<(String, Session), &'static str> {
        let raw_token = random_token()?;
        let session = Session {
            id: identifier("ses", now)?,
            token_hash: digest(&raw_token),
            account_id,
            created_at: now,
            last_seen_at: now,
            expires_at: now.saturating_add(self.config.absolute_seconds * 1000),
            idle_expires_at: now.saturating_add(self.config.idle_seconds * 1000),
            user_agent: user_agent.chars().take(512).collect(),
            revoked_at: None,
        };
        Ok((raw_token, session))
    }

    /// Open a session for an existing account by the host's own decision (an Admin key's entry): the same token, the
    /// same cookie and the same bounds as a sign-in's. 200 {"session": {id, created_at, expires_at}} with its
    /// Set-Cookie; 404 `unknown_account`, 403 `account_disabled`, 503 otherwise.
    pub fn open_session(&self, account_id: &str, user_agent: &str, now_ms: u64) -> Answer {
        let refused = |status: u16, error: &str| Answer {
            status,
            body: serde_json::json!({ "error": error }),
            headers: vec![("Cache-Control".into(), "no-store".into())],
        };
        let (raw_token, session) = match self.new_session(account_id.to_string(), user_agent, now_ms) {
            Ok(x) => x,
            Err(e) => return refused(503, e),
        };
        let Ok(mut repository) = self.repository.lock() else {
            return refused(503, "accounts_unavailable");
        };
        match repository.open_session(&session, now_ms) {
            Ok(_) => Answer {
                status: 200,
                body: serde_json::json!({"session": {"id": session.id, "created_at": session.created_at, "expires_at": session.expires_at}}),
                headers: vec![
                    ("Cache-Control".into(), "no-store".into()),
                    self.set_cookie(&self.config.cookie, &raw_token, self.config.absolute_seconds, false),
                ],
            },
            Err(e @ "unknown_account") => refused(404, e),
            Err(e @ "account_disabled") => refused(403, e),
            Err(e) => refused(503, e),
        }
    }
}

fn cookie_value<'a>(cookies: Option<&'a str>, name: &str) -> Option<&'a str> {
    let matches: Vec<_> = cookies
        .unwrap_or("")
        .split(';')
        .filter_map(|s| s.trim().split_once('='))
        .filter(|(k, _)| *k == name)
        .collect();
    (matches.len() == 1).then(|| matches[0].1)
}
impl AuthEntry {
    fn signed_attempt(&self, a: &Attempt) -> Result<String, &'static str> {
        let raw = B64.encode(serde_json::to_vec(a).map_err(|_| "invalid_attempt")?);
        let bytes = self.secrets.resolve(&self.config.signing_key)?;
        if bytes.len() < 32 {
            return Err("invalid_signing_key");
        }
        let key = hmac::Key::new(hmac::HMAC_SHA256, &bytes);
        Ok(format!("{raw}.{}", B64.encode(hmac::sign(&key, raw.as_bytes()).as_ref())))
    }
    fn read_attempt(&self, raw: &str) -> Result<Attempt, &'static str> {
        if raw.len() > 3800 {
            return Err("invalid_attempt");
        }
        let (payload, sig) = raw.split_once('.').ok_or("invalid_attempt")?;
        let bytes = self.secrets.resolve(&self.config.signing_key)?;
        if bytes.len() < 32 {
            return Err("invalid_signing_key");
        }
        let key = hmac::Key::new(hmac::HMAC_SHA256, &bytes);
        hmac::verify(&key, payload.as_bytes(), &B64.decode(sig).map_err(|_| "invalid_attempt")?).map_err(|_| "invalid_attempt")?;
        serde_json::from_slice(&B64.decode(payload).map_err(|_| "invalid_attempt")?).map_err(|_| "invalid_attempt")
    }
    fn set_cookie(&self, name: &str, value: &str, seconds: u64, transient: bool) -> (String, String) {
        (
            "Set-Cookie".into(),
            format!(
                "{name}={value}; Path=/; Secure; HttpOnly; SameSite={}; Max-Age={seconds}",
                if transient { "Lax" } else { &self.config.same_site }
            ),
        )
    }
    fn transient_cookie(&self) -> String {
        format!("{}_oidc", self.config.cookie)
    }
}

impl AuthEntry {
    /// Read an authentication policy (auth.json), validate it, and open its repository by the host's own means:
    /// `open` receives the accounts manifest, resolved against the policy's folder.
    #[cfg(feature = "https")]
    pub fn load_with(
        path: &std::path::Path,
        secrets: Box<dyn SecretSource>,
        open: impl FnOnce(&std::path::Path) -> Result<Box<dyn AccountRepository>, String>,
    ) -> Result<Self, String> {
        let raw = std::fs::read(path).map_err(|_| "authentication policy is unavailable")?;
        let mut config: AuthConfig = serde_json::from_slice(&raw).map_err(|_| "invalid authentication policy")?;
        config.validate().map_err(str::to_string)?;
        if config.accounts_manifest.is_relative() {
            config.accounts_manifest = path.parent().unwrap_or(std::path::Path::new(".")).join(&config.accounts_manifest);
        }
        let repository = open(&config.accounts_manifest)?;
        Self::new(config, repository, Box::new(super::HttpsOidc::default()), secrets).map_err(str::to_string)
    }
}
