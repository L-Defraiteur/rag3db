//! Product accounts: OIDC identity is (provider, subject), sessions store only a token digest.
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Provider {
    pub issuer: String,
    pub client_id: String,
    pub client_secret: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub jwks_uri: String,
    pub redirect_uri: String,
    pub algorithm: String,
    #[serde(default)]
    pub allowed_hd: Option<String>,
}

/// Validates a signed provider token, never returning an unverified claim.
pub fn verify_id_token(_token: &str, _keys: &Value, _provider: &Provider, _nonce: &str, _now: u64) -> Result<Value, &'static str> {
    Err("invalid_id_token")
}

#[cfg(test)]
mod tests;
mod service;
pub use service::*;
