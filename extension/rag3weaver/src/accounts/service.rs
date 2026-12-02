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
