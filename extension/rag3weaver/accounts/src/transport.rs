//! Bounded OIDC HTTPS exchanges. No redirects, retries, provider body or credential in an error.
use super::{OidcTransport, Provider};
use serde_json::Value;
use std::{io::Read, time::Duration};

pub struct HttpsOidc {
    agent: ureq::Agent,
}
impl Default for HttpsOidc {
    fn default() -> Self {
        Self {
            agent: ureq::Agent::new_with_config(
                ureq::Agent::config_builder()
                    .max_redirects(0)
                    .timeout_global(Some(Duration::from_secs(10)))
                    .http_status_as_error(false)
                    .build(),
            ),
        }
    }
}
fn read_json(response: &mut ureq::http::Response<ureq::Body>) -> Result<Value, &'static str> {
    if response.status().as_u16() != 200 {
        return Err("oidc_provider_unavailable");
    }
    let mut bytes = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(262_145)
        .read_to_end(&mut bytes)
        .map_err(|_| "oidc_provider_unavailable")?;
    if bytes.len() > 262_144 {
        return Err("oidc_response_too_large");
    }
    serde_json::from_slice(&bytes).map_err(|_| "invalid_oidc_response")
}
impl OidcTransport for HttpsOidc {
    fn exchange(&self, provider: &Provider, code: &str, verifier: &str, secret: &[u8]) -> Result<String, &'static str> {
        let secret = std::str::from_utf8(secret).map_err(|_| "invalid_client_secret")?;
        let form = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("grant_type", "authorization_code")
            .append_pair("code", code)
            .append_pair("redirect_uri", &provider.redirect_uri)
            .append_pair("client_id", &provider.client_id)
            .append_pair("client_secret", secret)
            .append_pair("code_verifier", verifier)
            .finish();
        let mut response = self
            .agent
            .post(&provider.token_endpoint)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .send(form)
            .map_err(|_| "oidc_provider_unavailable")?;
        read_json(&mut response)?["id_token"]
            .as_str()
            .filter(|s| s.len() <= 32_768)
            .map(str::to_string)
            .ok_or("missing_id_token")
    }
    fn keys(&self, provider: &Provider) -> Result<Value, &'static str> {
        let mut response = self.agent.get(&provider.jwks_uri).call().map_err(|_| "oidc_provider_unavailable")?;
        read_json(&mut response)
    }
}
