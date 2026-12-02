//! The account HTTP boundary. Its dependencies are capabilities, shared by every product host.
use super::Provider;
pub struct Answer { pub status: u16, pub body: serde_json::Value, pub headers: Vec<(String, String)> }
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
    pub id: String, pub email: String, pub display_name: String, pub locale: String, pub timezone: String,
    pub state: String, pub created_at: u64, pub last_seen_at: u64,
}
#[derive(Clone, Deserialize, Serialize)]
pub struct Session {
    pub id: String, pub token_hash: String, pub account_id: String,
    pub created_at: u64, pub last_seen_at: u64, pub expires_at: u64, pub idle_expires_at: u64,
    pub user_agent: String, pub revoked_at: Option<u64>,
}

pub trait AccountRepository: Send {
    /// Atomically finds/creates the identity and person and inserts the session. A disabled account is refused.
    fn login(&mut self, provider: &str, identity: &Value, session: &mut Session, now_ms: u64) -> Result<Account, &'static str>;
    fn authenticate(&mut self, token_hash: &str, now_ms: u64, idle_ms: u64) -> Result<Option<(Account, Session)>, &'static str>;
    fn sessions(&mut self, account: &str, now_ms: u64) -> Result<Vec<Session>, &'static str>;
    fn revoke(&mut self, account: &str, session: Option<&str>, now_ms: u64) -> Result<(), &'static str>;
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
    pub fn new(config: AuthConfig, repository: Box<dyn AccountRepository>, transport: Box<dyn OidcTransport>, secrets: Box<dyn SecretSource>) -> Result<Self, &'static str> {
        Ok(Self { config, repository: Mutex::new(repository), transport, secrets, pending: Mutex::new(BTreeMap::new()) })
    }
    pub fn answer(&self, _method: &str, _url: &str, _cookie: Option<&str>, _origin: Option<&str>, _user_agent: &str, _now_ms: u64) -> Answer {
        Answer { status: 404, body: serde_json::json!({"error":"not_found"}), headers: vec![] }
    }
}

use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use ring::hmac;
use serde_json::json;
use sha2::{Digest, Sha256};
use url::Url;

pub(crate) fn random_token() -> Result<String, &'static str> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| "random_unavailable")?;
    Ok(B64.encode(bytes))
}
pub(crate) fn digest(token: &str) -> String { format!("{:x}", Sha256::digest(token.as_bytes())) }
/// RFC 9562 UUIDv7: 48 timestamp bits, version 7, variant 10 and 74 random bits.
pub(crate) fn identifier(prefix: &str, now_ms: u64) -> Result<String, &'static str> {
    let mut b = [0; 16]; getrandom::fill(&mut b).map_err(|_| "random_unavailable")?;
    b[..6].copy_from_slice(&now_ms.to_be_bytes()[2..]); b[6] = (b[6] & 15) | 0x70; b[8] = (b[8] & 63) | 0x80;
    let h = b.iter().map(|b| format!("{b:02x}")).collect::<String>();
    Ok(format!("{prefix}_{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..]))
}
fn origin_of(raw: &str) -> Option<String> {
    let u = Url::parse(raw).ok()?;
    if u.scheme() != "https" || u.host_str().is_none() || !u.username().is_empty() || u.password().is_some() { return None; }
    Some(u.origin().ascii_serialization())
}
impl AuthConfig {
    pub fn validate(&self) -> Result<(), &'static str> {
        let origin_list = |items: &[String]| !items.is_empty() && items.iter().all(|s| origin_of(s).as_deref() == Some(s));
        if !origin_list(&self.return_to_origins) || !origin_list(&self.cors_origins)
            || !self.cookie.starts_with("__Host-") || self.cookie.len() <= 7
            || !self.cookie.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            || !["Lax", "Strict"].contains(&self.same_site.as_str())
            || self.absolute_seconds == 0 || self.absolute_seconds > 365 * 86400
            || self.idle_seconds == 0 || self.idle_seconds > self.absolute_seconds
            || !self.signing_key.starts_with("secret://") || self.providers.is_empty() { return Err("invalid_auth_config"); }
        for (name,p) in &self.providers {
            if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                || p.client_id.is_empty() || !p.client_secret.starts_with("secret://")
                || !["RS256", "ES256"].contains(&p.algorithm.as_str()) { return Err("invalid_auth_provider"); }
            for endpoint in [&p.issuer, &p.authorization_endpoint, &p.token_endpoint, &p.jwks_uri, &p.redirect_uri] {
                if origin_of(endpoint).is_none() || Url::parse(endpoint).ok().is_some_and(|u| u.fragment().is_some()) { return Err("insecure_auth_endpoint"); }
            }
        }
        Ok(())
    }
    fn allows_return(&self, raw: &str) -> bool {
        !raw.bytes().any(|b| b < 32 || b == 127) && origin_of(raw).is_some_and(|o| self.return_to_origins.contains(&o))
    }
}
#[derive(Deserialize, Serialize)]
struct Attempt { provider: String, state: String, nonce: String, verifier: String, return_to: String, expires_at: u64 }
fn cookie_value<'a>(cookies: Option<&'a str>, name: &str) -> Option<&'a str> {
    let matches: Vec<_> = cookies.unwrap_or("").split(';').filter_map(|s| s.trim().split_once('=')).filter(|(k,_)| *k == name).collect();
    (matches.len() == 1).then(|| matches[0].1)
}
impl AuthEntry {
    fn signed_attempt(&self, a: &Attempt) -> Result<String, &'static str> {
        let raw = B64.encode(serde_json::to_vec(a).map_err(|_| "invalid_attempt")?);
        let bytes = self.secrets.resolve(&self.config.signing_key)?;
        if bytes.len() < 32 { return Err("invalid_signing_key"); }
        let key = hmac::Key::new(hmac::HMAC_SHA256, &bytes);
        Ok(format!("{raw}.{}", B64.encode(hmac::sign(&key, raw.as_bytes()).as_ref())))
    }
    fn read_attempt(&self, raw: &str) -> Result<Attempt, &'static str> {
        if raw.len() > 3800 { return Err("invalid_attempt"); }
        let (payload, sig) = raw.split_once('.').ok_or("invalid_attempt")?;
        let bytes = self.secrets.resolve(&self.config.signing_key)?;
        if bytes.len() < 32 { return Err("invalid_signing_key"); }
        let key = hmac::Key::new(hmac::HMAC_SHA256, &bytes);
        hmac::verify(&key, payload.as_bytes(), &B64.decode(sig).map_err(|_| "invalid_attempt")?).map_err(|_| "invalid_attempt")?;
        serde_json::from_slice(&B64.decode(payload).map_err(|_| "invalid_attempt")?).map_err(|_| "invalid_attempt")
    }
    fn set_cookie(&self, name: &str, value: &str, seconds: u64, transient: bool) -> (String,String) {
        ("Set-Cookie".into(),format!("{name}={value}; Path=/; Secure; HttpOnly; SameSite={}; Max-Age={seconds}", if transient { "Lax" } else { &self.config.same_site }))
    }
    fn transient_cookie(&self) -> String { format!("{}_oidc", self.config.cookie) }
}
