//! Product accounts: sign-in with an OpenID Connect provider (Google first), PKCE, and sessions that keep only a
//! digest of their token. A product's host mounts one [`AuthEntry`] and hands it each request under `/auth/`: the
//! entry answers with a status, a JSON body and headers, so that any HTTP server (tiny_http, axum…) can carry it.
//!
//! Its dependencies are capabilities the host supplies: where accounts and sessions are kept
//! ([`AccountRepository`]), how the provider is reached ([`OidcTransport`], [`HttpsOidc`] by default) and where its
//! credentials come from ([`SecretSource`], [`FileSecrets`] for a local file). This crate depends on no database.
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
pub fn verify_id_token(token: &str, keys: &Value, provider: &Provider, nonce: &str, now: u64) -> Result<Value, &'static str> {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
    use ring::signature;
    let bad = "invalid_id_token";
    if token.len() > 32_768 {
        return Err(bad);
    }
    let parts: Vec<_> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(bad);
    }
    let header: Value = serde_json::from_slice(&B64.decode(parts[0]).map_err(|_| bad)?).map_err(|_| bad)?;
    if header["alg"].as_str() != Some(&provider.algorithm) || header.get("crit").is_some() {
        return Err(bad);
    }
    let kid = header["kid"].as_str().ok_or(bad)?;
    let matching: Vec<_> = keys["keys"].as_array().ok_or(bad)?.iter().filter(|k| k["kid"] == kid).collect();
    if matching.len() != 1 {
        return Err(bad);
    }
    let key = matching[0];
    if key.get("use").is_some_and(|v| v != "sig")
        || key.get("alg").is_some_and(|v| v != &provider.algorithm)
        || key
            .get("key_ops")
            .is_some_and(|ops| !ops.as_array().is_some_and(|a| a.iter().any(|op| op == "verify")))
    {
        return Err(bad);
    }
    let sig = B64.decode(parts[2]).map_err(|_| bad)?;
    let message = format!("{}.{}", parts[0], parts[1]);
    let component = |name: &str| B64.decode(key[name].as_str().ok_or(bad)?).map_err(|_| bad);
    match provider.algorithm.as_str() {
        "RS256" if key["kty"] == "RSA" => {
            let (n, e) = (component("n")?, component("e")?);
            signature::RsaPublicKeyComponents { n: &n, e: &e }
                .verify(&signature::RSA_PKCS1_2048_8192_SHA256, message.as_bytes(), &sig)
                .map_err(|_| bad)?;
        }
        "ES256" if key["kty"] == "EC" && key["crv"] == "P-256" => {
            let (x, y) = (component("x")?, component("y")?);
            if x.len() != 32 || y.len() != 32 {
                return Err(bad);
            }
            let public = [vec![4], x, y].concat();
            signature::UnparsedPublicKey::new(&signature::ECDSA_P256_SHA256_FIXED, public)
                .verify(message.as_bytes(), &sig)
                .map_err(|_| bad)?;
        }
        _ => return Err(bad),
    }
    let claims: Value = serde_json::from_slice(&B64.decode(parts[1]).map_err(|_| bad)?).map_err(|_| bad)?;
    let audiences: Vec<&str> = match &claims["aud"] {
        Value::String(a) => vec![a],
        Value::Array(a) => a.iter().map(|v| v.as_str().ok_or(bad)).collect::<Result<_, _>>()?,
        _ => return Err(bad),
    };
    if claims["iss"].as_str() != Some(&provider.issuer)
        || !audiences.contains(&provider.client_id.as_str())
        || (audiences.len() > 1 && claims["azp"] != provider.client_id)
        || claims.get("azp").is_some_and(|v| v != &provider.client_id)
        || claims["exp"].as_u64().is_none_or(|exp| exp <= now)
        || claims["iat"].as_u64().is_none_or(|iat| iat > now)
        || claims.get("nbf").is_some_and(|nbf| nbf.as_u64().is_none_or(|nbf| nbf > now))
        || claims["nonce"].as_str() != Some(nonce)
        || claims["sub"].as_str().is_none_or(|s| s.is_empty() || s.len() > 255)
        || claims["email_verified"] != true
        || claims["email"].as_str().is_none_or(|s| s.is_empty() || s.len() > 320)
        || provider.allowed_hd.as_ref().is_some_and(|hd| claims["hd"] != *hd)
    {
        return Err(bad);
    }
    Ok(claims)
}

mod service;
/// The witnesses, and with the `test-support` feature a ready entry on a fake provider for a host's own witnesses.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub mod tests;
pub use service::*;

#[cfg(feature = "https")]
mod transport;
#[cfg(feature = "https")]
pub use transport::HttpsOidc;
mod secrets;
pub use secrets::{FileSecrets, MemorySecrets, SECRET_FILE_ENV};
