#![allow(dead_code)]
use super::*;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};
use serde_json::json;

fn provider() -> Provider {
    serde_json::from_value(json!({
        "issuer": "https://identity.example", "client_id": "site-client", "client_secret": "secret://test/oauth/client",
        "authorization_endpoint": "https://identity.example/authorize", "token_endpoint": "https://identity.example/token",
        "jwks_uri": "https://identity.example/keys", "redirect_uri": "https://api.example/auth/google/callback", "algorithm": "ES256"
    }))
    .unwrap()
}

fn claims() -> Value {
    json!({"iss": "https://identity.example", "aud": "site-client", "sub": "person-1", "exp": 2000,
        "iat": 900, "nonce": "the-request-nonce", "email": "Person@Example.test", "email_verified": true, "name": "Person"})
}

fn signed(claims: Value) -> (String, Value) {
    let rng = ring::rand::SystemRandom::new();
    let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &rng).unwrap();
    let key = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8.as_ref(), &rng).unwrap();
    let public = key.public_key().as_ref();
    let keys = json!({"keys": [{"kty": "EC", "crv": "P-256", "use": "sig", "alg": "ES256", "kid": "test-key",
        "x": B64.encode(&public[1..33]), "y": B64.encode(&public[33..65])}]});
    let message = format!(
        "{}.{}",
        B64.encode(serde_json::to_vec(&json!({"alg": "ES256", "kid": "test-key"})).unwrap()),
        B64.encode(serde_json::to_vec(&claims).unwrap())
    );
    let signature = key.sign(&rng, message.as_bytes()).unwrap();
    (format!("{message}.{}", B64.encode(signature.as_ref())), keys)
}

#[test]
fn a_fake_oidc_provider_authenticates_only_its_signed_verified_identity() {
    let (token, keys) = signed(claims());
    let identity =
        verify_id_token(&token, &keys, &provider(), "the-request-nonce", 1000).expect("the signed, current ID token must authenticate");
    assert_eq!(identity["sub"], "person-1");
}

#[test]
fn signed_tokens_with_wrong_nonce_audience_issuer_expiry_or_email_are_refused() {
    for (field, value) in [
        ("nonce", json!("other")),
        ("aud", json!("other-client")),
        ("iss", json!("https://evil.example")),
        ("exp", json!(999)),
        ("email_verified", json!(false)),
        ("sub", json!("")),
        ("iat", json!(1001)),
    ] {
        let mut c = claims();
        c[field] = value;
        let (token, keys) = signed(c);
        assert!(
            verify_id_token(&token, &keys, &provider(), "the-request-nonce", 1000).is_err(),
            "accepted wrong {field}"
        );
    }
}

#[test]
fn a_token_for_multiple_audiences_requires_the_authorized_party() {
    let mut c = claims();
    c["aud"] = json!(["site-client", "other"]);
    let (token, keys) = signed(c.clone());
    assert!(verify_id_token(&token, &keys, &provider(), "the-request-nonce", 1000).is_err());
    c["azp"] = json!("site-client");
    let (token, keys) = signed(c);
    assert!(verify_id_token(&token, &keys, &provider(), "the-request-nonce", 1000).is_ok());
}

#[test]
fn a_different_key_or_an_algorithm_downgrade_never_authenticates() {
    let (token, _) = signed(claims());
    let (_, other_keys) = signed(claims());
    assert!(verify_id_token(&token, &other_keys, &provider(), "the-request-nonce", 1000).is_err());
    let (_, keys) = signed(claims());
    let unsigned = format!(
        "{}.{}.",
        B64.encode(br#"{"alg":"none","kid":"test-key"}"#),
        B64.encode(serde_json::to_vec(&claims()).unwrap())
    );
    assert!(verify_id_token(&unsigned, &keys, &provider(), "the-request-nonce", 1000).is_err());
}

use super::service::Answer;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct Memory {
    people: BTreeMap<String, Account>,
    identities: BTreeMap<(String, String), String>,
    sessions: BTreeMap<String, Session>,
}
/// Accounts, identities and sessions in memory: a store for a host's witnesses. Clones share the same memory.
#[derive(Clone, Default)]
pub struct MemoryStore(Arc<Mutex<Memory>>);
impl MemoryStore {
    /// The accounts kept so far.
    pub fn accounts(&self) -> Vec<Account> {
        self.0.lock().unwrap().people.values().cloned().collect()
    }
}
impl AccountRepository for MemoryStore {
    fn login(&mut self, provider: &str, identity: &Value, session: &mut Session, now: u64) -> Result<Account, &'static str> {
        let mut db = self.0.lock().unwrap();
        let key = (provider.to_string(), identity["sub"].as_str().unwrap().into());
        let id = db
            .identities
            .get(&key)
            .cloned()
            .unwrap_or_else(|| format!("acc_person{}", db.people.len()));
        let account = db
            .people
            .entry(id.clone())
            .or_insert_with(|| Account {
                id: id.clone(),
                email: identity["email"].as_str().unwrap().to_lowercase(),
                display_name: "Person".into(),
                locale: "en".into(),
                timezone: "UTC".into(),
                state: "active".into(),
                created_at: now,
                last_seen_at: now,
            })
            .clone();
        if account.state != "active" {
            return Err("account_disabled");
        }
        db.identities.insert(key, id.clone());
        session.account_id = id;
        db.sessions.insert(session.id.clone(), session.clone());
        Ok(account)
    }
    fn authenticate(&mut self, hash: &str, now: u64, idle: u64) -> Result<Option<(Account, Session)>, &'static str> {
        let mut db = self.0.lock().unwrap();
        let account_id = {
            let Some(s) = db.sessions.values_mut().find(|s| s.token_hash == hash) else {
                return Ok(None);
            };
            if s.revoked_at.is_some() || now >= s.expires_at || now >= s.idle_expires_at {
                return Ok(None);
            }
            s.last_seen_at = now;
            s.idle_expires_at = s.expires_at.min(now + idle);
            s.account_id.clone()
        };
        let a = db.people[&account_id].clone();
        if a.state != "active" {
            return Ok(None);
        }
        Ok(Some((a, db.sessions.values().find(|s| s.token_hash == hash).unwrap().clone())))
    }
    fn sessions(&mut self, account: &str, now: u64) -> Result<Vec<Session>, &'static str> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .sessions
            .values()
            .filter(|s| s.account_id == account && s.revoked_at.is_none() && s.expires_at > now && s.idle_expires_at > now)
            .cloned()
            .collect())
    }
    fn revoke(&mut self, account: &str, session: Option<&str>, now: u64) -> Result<(), &'static str> {
        for s in self
            .0
            .lock()
            .unwrap()
            .sessions
            .values_mut()
            .filter(|s| s.account_id == account && session.is_none_or(|id| id == s.id))
        {
            s.revoked_at = Some(now);
        }
        Ok(())
    }
    fn open_session(&mut self, session: &Session, _now: u64) -> Result<Account, &'static str> {
        let mut db = self.0.lock().unwrap();
        let account = db.people.get(&session.account_id).cloned().ok_or("unknown_account")?;
        if account.state != "active" {
            return Err("account_disabled");
        }
        db.sessions.insert(session.id.clone(), session.clone());
        Ok(account)
    }
}

/// A fake OpenID provider for a host's witnesses: the code a callback carries is the request's nonce (as
/// [`sign_in`] plays it), and the provider answers with an ID token for the person last named by [`FakeOidc::person`],
/// signed by the provider's declared algorithm (ES256 by a key made here, RS256 by a synthetic key of this crate's)
/// for its issuer and client, valid from 1970 to 2100. Clones share the same person and keys.
#[derive(Clone, Default)]
pub struct FakeOidc(Arc<Mutex<(Option<(String, String)>, Value)>>);
impl FakeOidc {
    pub fn new() -> Self {
        Self::default()
    }
    /// The person the next exchange signs in: the provider's subject and an email (verified).
    pub fn person(&self, subject: &str, email: &str) {
        self.0.lock().unwrap().0 = Some((subject.into(), email.into()));
    }
}
impl OidcTransport for FakeOidc {
    fn exchange(&self, p: &Provider, code: &str, verifier: &str, secret: &[u8]) -> Result<String, &'static str> {
        if verifier.len() < 43 || secret.is_empty() {
            return Err("invalid_exchange");
        }
        let mut state = self.0.lock().unwrap();
        let (subject, email) = state.0.clone().ok_or("no_person")?;
        let claims = json!({"iss": p.issuer, "aud": p.client_id, "sub": subject, "email": email, "email_verified": true,
            "name": subject, "nonce": code, "iat": 0, "exp": 4_102_444_800u64});
        let (token, keys) = match p.algorithm.as_str() {
            "RS256" => signed_rs256(claims),
            _ => signed(claims),
        };
        state.1 = keys;
        Ok(token)
    }
    fn keys(&self, _p: &Provider) -> Result<Value, &'static str> {
        Ok(self.0.lock().unwrap().1.clone())
    }
}

fn signed_rs256(claims: Value) -> (String, Value) {
    use ring::signature::{RsaKeyPair, RSA_PKCS1_SHA256};
    let rng = ring::rand::SystemRandom::new();
    // Synthetic: made for this crate's witnesses, it signs only the fake provider's tokens.
    let key = RsaKeyPair::from_pkcs8(include_bytes!("fake_provider_rsa.pk8")).unwrap();
    let public = key.public();
    let parts = ring::rsa::PublicKeyComponents::<Vec<u8>>::from(public);
    let keys = json!({"keys": [{"kty": "RSA", "use": "sig", "alg": "RS256", "kid": "fake-rsa",
        "n": B64.encode(&parts.n), "e": B64.encode(&parts.e)}]});
    let message = format!(
        "{}.{}",
        B64.encode(serde_json::to_vec(&json!({"alg": "RS256", "kid": "fake-rsa"})).unwrap()),
        B64.encode(serde_json::to_vec(&claims).unwrap())
    );
    let mut signature = vec![0; public.modulus_len()];
    key.sign(&RSA_PKCS1_SHA256, &rng, message.as_bytes(), &mut signature).unwrap();
    (format!("{message}.{}", B64.encode(signature)), keys)
}

/// Play a whole sign-in on `entry` as a browser would: start, then the provider's return with the request's nonce as
/// its code (see [`FakeOidc`]). Returns the callback's answer: 302 with the session's Set-Cookie when it signs in.
pub fn sign_in(entry: &AuthEntry, provider: &str, return_to: &str, user_agent: &str, now_ms: u64) -> Answer {
    let mut start = url::Url::parse("https://host.invalid/").unwrap();
    start.set_path(&format!("/auth/{provider}/start"));
    start.query_pairs_mut().append_pair("return_to", return_to);
    let a = entry.answer("GET", &format!("{}?{}", start.path(), start.query().unwrap()), None, None, user_agent, now_ms);
    if a.status != 302 {
        return a;
    }
    let location = a.headers.iter().find(|(k, _)| k == "Location").map(|(_, v)| v.clone()).unwrap_or_default();
    let params: BTreeMap<String, String> = url::Url::parse(&location).unwrap().query_pairs().into_owned().collect();
    let transient = a
        .headers
        .iter()
        .find(|(k, v)| k == "Set-Cookie" && v.starts_with(&format!("{}_oidc=", entry.config.cookie)))
        .map(|(_, v)| v.split(';').next().unwrap().to_string())
        .unwrap_or_default();
    let mut back = url::Url::parse("https://host.invalid/").unwrap();
    back.set_path(&format!("/auth/{provider}/callback"));
    back.query_pairs_mut().append_pair("state", &params["state"]).append_pair("code", &params["nonce"]);
    entry.answer("GET", &format!("{}?{}", back.path(), back.query().unwrap()), Some(&transient), None, user_agent, now_ms + 1)
}
struct TestSecrets;
impl SecretSource for TestSecrets {
    fn resolve(&self, reference: &str) -> Result<Vec<u8>, &'static str> {
        match reference {
            "secret://test/oauth/client" => Ok(b"synthetic-client-secret".to_vec()),
            "secret://test/auth/signing" => Ok(vec![42; 32]),
            _ => Err("secret_unavailable"),
        }
    }
}
struct StaticOidc;
impl OidcTransport for StaticOidc {
    fn exchange(&self, _p: &Provider, code: &str, verifier: &str, secret: &[u8]) -> Result<String, &'static str> {
        assert_eq!(secret, b"synthetic-client-secret");
        assert!(verifier.len() >= 43);
        Ok(code.to_string()) // the fixture hands the signed token in place of its single-use code
    }
    fn keys(&self, _p: &Provider) -> Result<Value, &'static str> {
        unreachable!("replaced per witness")
    }
}
struct SignedOidc(Value);
impl OidcTransport for SignedOidc {
    fn exchange(&self, p: &Provider, code: &str, v: &str, s: &[u8]) -> Result<String, &'static str> {
        StaticOidc.exchange(p, code, v, s)
    }
    fn keys(&self, _p: &Provider) -> Result<Value, &'static str> {
        Ok(self.0.clone())
    }
}
fn config() -> AuthConfig {
    serde_json::from_value(
        json!({"accounts_manifest":"accounts/backend.json", "providers":{"google": provider()},
        "return_to_origins":["https://site.example"], "cors_origins":["https://site.example"], "cookie":"__Host-site_session",
        "absolute_seconds":3600, "idle_seconds":600, "same_site":"Lax", "signing_key":"secret://test/auth/signing"}),
    )
    .unwrap()
}
fn fixture(keys: Value) -> (AuthEntry, Arc<Mutex<Memory>>) {
    let db = Arc::new(Mutex::new(Memory::default()));
    let entry = AuthEntry::new(
        config(),
        Box::new(MemoryStore(db.clone())),
        Box::new(SignedOidc(keys)),
        Box::new(TestSecrets),
    )
    .unwrap();
    (entry, db)
}
fn header<'a>(answer: &'a Answer, name: &str) -> &'a str {
    answer
        .headers
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
        .unwrap_or_else(|| panic!("missing {name}: {}", answer.body))
}
fn start(entry: &AuthEntry) -> (String, String, String) {
    let a = entry.answer(
        "GET",
        "/auth/google/start?return_to=https%3A%2F%2Fsite.example%2Fwelcome",
        None,
        None,
        "test-browser",
        1_000_000,
    );
    assert_eq!(a.status, 302, "{}", a.body);
    let url = url::Url::parse(header(&a, "Location")).unwrap();
    let params: BTreeMap<String, String> = url.query_pairs().into_owned().collect();
    assert_eq!(params["code_challenge_method"], "S256");
    assert_eq!(params["scope"], "openid email profile");
    let cookie = header(&a, "Set-Cookie");
    assert!(cookie.contains("Secure") && cookie.contains("HttpOnly") && cookie.contains("SameSite=Lax") && !cookie.contains("Domain="));
    (
        cookie.split(';').next().unwrap().to_string(),
        params["state"].clone(),
        params["nonce"].clone(),
    )
}
fn callback(entry: &AuthEntry, cookie: &str, state: &str, token: &str) -> Answer {
    let mut url = url::Url::parse("https://api.example/auth/google/callback").unwrap();
    url.query_pairs_mut().append_pair("state", state).append_pair("code", token);
    entry.answer(
        "GET",
        &format!("{}?{}", url.path(), url.query().unwrap()),
        Some(cookie),
        None,
        "test-browser",
        1_000_001,
    )
}

#[test]
fn a_foreign_return_to_is_refused_before_any_oidc_request() {
    let (entry, _) = fixture(json!({}));
    for target in [
        "https://evil.example/",
        "https://site.example.evil.test",
        "https://site.example@evil.test",
        "//evil.example",
        "/welcome",
    ] {
        let url = format!("/auth/google/start?return_to={target}");
        assert_eq!(entry.answer("GET", &url, None, None, "", 1_000_000).status, 400, "{target}");
    }
}

#[test]
fn the_oidc_cookie_binds_state_and_pkce_and_cannot_be_forged_or_replayed() {
    let (entry, _) = fixture(json!({}));
    let (cookie, state, _) = start(&entry);
    assert_eq!(callback(&entry, &cookie, "other-state", "unused").status, 400);
    let forged = format!("{}x", cookie);
    assert_eq!(callback(&entry, &forged, &state, "unused").status, 400);
    assert_eq!(callback(&entry, "", &state, "unused").status, 400);
    assert_eq!(
        entry
            .answer(
                "GET",
                &format!("/auth/google/callback?state={state}&code=unused"),
                Some(&cookie),
                None,
                "",
                1_600_001
            )
            .status,
        400
    );
}

#[test]
fn the_session_cookie_is_opaque_only_its_hash_is_stored_and_logout_revokes_it() {
    // Start first, then supply the signed response with precisely that request's nonce.
    let (mut entry, db) = fixture(json!({}));
    let (pending, state, nonce) = start(&entry);
    let mut c = claims();
    c["nonce"] = json!(nonce);
    let (token, keys) = signed(c);
    entry.transport = Box::new(SignedOidc(keys));
    let a = callback(&entry, &pending, &state, &token);
    assert_eq!(a.status, 302, "{}", a.body);
    assert_eq!(header(&a, "Location"), "https://site.example/welcome");
    let cookie = a
        .headers
        .iter()
        .find(|(k, v)| k == "Set-Cookie" && v.starts_with("__Host-site_session="))
        .unwrap()
        .1
        .clone();
    let cookie = cookie.split(';').next().unwrap();
    let raw = cookie.split_once('=').unwrap().1;
    assert_eq!(B64.decode(raw).unwrap().len(), 32);
    let snapshot = serde_json::to_string(&db.lock().unwrap().sessions).unwrap();
    assert!(!snapshot.contains(raw), "raw session credential stored");
    assert_eq!(db.lock().unwrap().sessions.values().next().unwrap().token_hash.len(), 64);
    let me = entry.answer("GET", "/auth/me", Some(cookie), None, "", 1_000_002);
    assert_eq!(me.status, 200, "{}", me.body);
    assert_eq!(me.body["account"]["email"], "person@example.test");
    assert!(!me.body.to_string().contains("token_hash"));
    assert_eq!(callback(&entry, &pending, &state, &token).status, 400, "callback replay");
    assert_eq!(
        entry
            .answer("POST", "/auth/logout", Some(cookie), Some("https://evil.example"), "", 1_000_003)
            .status,
        403
    );
    assert_eq!(entry.answer("POST", "/auth/logout", Some(cookie), None, "", 1_000_003).status, 403);
    assert_eq!(
        entry
            .answer("POST", "/auth/logout", Some(cookie), Some("https://site.example"), "", 1_000_003)
            .status,
        204
    );
    assert_eq!(entry.answer("GET", "/auth/me", Some(cookie), None, "", 1_000_004).status, 401);
}

pub fn for_host() -> AuthEntry {
    struct DynamicOidc(Mutex<Value>);
    impl OidcTransport for DynamicOidc {
        fn exchange(&self, _p: &Provider, code: &str, verifier: &str, _secret: &[u8]) -> Result<String, &'static str> {
            assert!(verifier.len() >= 43);
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            let mut c = claims();
            c["nonce"] = json!(code);
            c["exp"] = json!(now + 3600);
            c["iat"] = json!(now);
            let (token, keys) = signed(c);
            *self.0.lock().unwrap() = keys;
            Ok(token)
        }
        fn keys(&self, _p: &Provider) -> Result<Value, &'static str> {
            Ok(self.0.lock().unwrap().clone())
        }
    }
    let (mut entry, _) = fixture(json!({}));
    entry.transport = Box::new(DynamicOidc(Mutex::new(Value::Null)));
    entry
}

fn login_cookie(entry: &mut AuthEntry, subject: &str) -> String {
    let (pending, state, nonce) = start(entry);
    let mut c = claims();
    c["nonce"] = json!(nonce);
    c["sub"] = json!(subject);
    let (token, keys) = signed(c);
    entry.transport = Box::new(SignedOidc(keys));
    let a = callback(entry, &pending, &state, &token);
    assert_eq!(a.status, 302, "{}", a.body);
    a.headers
        .into_iter()
        .find(|(k, v)| k == "Set-Cookie" && v.starts_with("__Host-site_session="))
        .unwrap()
        .1
        .split(';')
        .next()
        .unwrap()
        .to_string()
}
#[test]
fn sessions_are_scoped_to_the_person_and_disabled_expired_or_revoked_sessions_cannot_return() {
    let (mut entry, db) = fixture(json!({}));
    let first = login_cookie(&mut entry, "person-1");
    let second = login_cookie(&mut entry, "person-1");
    let other = login_cookie(&mut entry, "person-2");
    let list = entry.answer("GET", "/auth/sessions", Some(&first), None, "", 1_000_002);
    assert_eq!(list.status, 200);
    assert_eq!(list.body["sessions"].as_array().unwrap().len(), 2);
    assert!(!list.body.to_string().contains("token_hash"));
    let other_id = entry.answer("GET", "/auth/sessions", Some(&other), None, "", 1_000_002).body["sessions"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let target = format!("/auth/sessions/{other_id}");
    assert_eq!(
        entry
            .answer("DELETE", &target, Some(&first), Some("https://site.example"), "", 1_000_003)
            .status,
        204
    );
    assert_eq!(entry.answer("GET", "/auth/me", Some(&other), None, "", 1_000_004).status, 200);
    let second_id = list.body["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["current"] == false)
        .unwrap()["id"]
        .as_str()
        .unwrap();
    assert_eq!(
        entry
            .answer(
                "DELETE",
                &format!("/auth/sessions/{second_id}"),
                Some(&first),
                Some("https://site.example"),
                "",
                1_000_005
            )
            .status,
        204
    );
    assert_eq!(entry.answer("GET", "/auth/me", Some(&second), None, "", 1_000_006).status, 401);
    assert_eq!(
        entry
            .answer(
                "POST",
                "/auth/logout-all",
                Some(&first),
                Some("https://site.example"),
                "",
                1_000_007
            )
            .status,
        204
    );
    assert_eq!(entry.answer("GET", "/auth/me", Some(&first), None, "", 1_000_008).status, 401);
    let other_account = entry.answer("GET", "/auth/me", Some(&other), None, "", 1_000_009).body["account"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    db.lock().unwrap().people.get_mut(&other_account).unwrap().state = "disabled".into();
    assert_eq!(entry.answer("GET", "/auth/me", Some(&other), None, "", 1_000_010).status, 401);
    for absolute in [false, true] {
        let (mut entry, db) = fixture(json!({}));
        if absolute {
            entry.config.idle_seconds = entry.config.absolute_seconds;
        }
        let cookie = login_cookie(&mut entry, "person-1");
        let expiry = {
            let db = db.lock().unwrap();
            let s = db.sessions.values().next().unwrap();
            if absolute {
                s.expires_at
            } else {
                s.idle_expires_at
            }
        };
        assert_eq!(entry.answer("GET", "/auth/me", Some(&cookie), None, "", expiry).status, 401);
    }
}

#[cfg(unix)]
#[test]
fn the_local_secret_source_refuses_links_public_permissions_and_value_bearing_errors() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-credentials.json");
    std::fs::write(&path, br#"{"secret://test/auth/signing":"synthetic-only"}"#).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(FileSecrets::load(&path).is_err());
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(
        FileSecrets::load(&path).unwrap().resolve("secret://test/auth/signing").unwrap(),
        b"synthetic-only"
    );
    let link = dir.path().join("link");
    std::os::unix::fs::symlink(&path, &link).unwrap();
    assert!(FileSecrets::load(&link).is_err());
    std::fs::write(&path, b"synthetic-sensitive-text-this-error-must-not-repeat").unwrap();
    let error = FileSecrets::load(&path).err().unwrap();
    assert!(!error.contains("synthetic-sensitive-text"));
}

#[test]
fn development_loopback_endpoints_are_explicitly_configurable_but_remote_http_is_refused() {
    let mut c = config();
    let p = c.providers.get_mut("google").unwrap();
    p.redirect_uri = "http://localhost:7970/auth/google/callback".into();
    assert!(c.validate().is_ok(), "Google's declared local development callback must be usable");
    c.providers.get_mut("google").unwrap().redirect_uri = "http://remote.example/auth/google/callback".into();
    assert!(c.validate().is_err());
}

/// **A product's local subdomain is a development loopback too** (the bridge, 5 December 2026): the three sites run side by
/// side on `nect4r.localhost`, `t0w3r.localhost`… as in production on their own subdomains. Names under `.localhost` are
/// reserved for the loopback (RFC 6761 § 6.3) and browsers resolve them themselves, so plain HTTP is accepted there as on
/// `localhost`; a name that merely contains « localhost » stays remote.
#[test]
fn a_product_subdomain_of_localhost_is_a_development_loopback_but_a_lookalike_is_not() {
    let mut c = config();
    c.return_to_origins = vec!["http://nect4r.localhost:8766".into()];
    c.cors_origins = vec!["http://nect4r.localhost:8766".into()];
    c.providers.get_mut("google").unwrap().redirect_uri = "http://nect4r.localhost:7971/auth/google/callback".into();
    assert_eq!(c.validate().err(), None, "a product's subdomain of localhost serves its sign-in in development");
    for remote in ["http://nect4r.localhost.example:8766", "http://localhost.example", "http://nect4r-localhost:8766"] {
        let mut c = config();
        c.return_to_origins = vec![remote.into()];
        assert!(c.validate().is_err(), "{remote} is not a loopback");
    }
}

#[test]
fn the_real_transport_exchanges_the_code_with_pkce_and_fetches_only_the_declared_keys() {
    use std::{io::Read, time::Duration};
    let (token, keys) = signed(claims());
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let address = server.server_addr().to_string();
    let (expected_token, expected_keys) = (token.clone(), keys.clone());
    let serving = std::thread::spawn(move || {
        let mut req = server.recv_timeout(Duration::from_secs(10)).unwrap().unwrap();
        assert_eq!(req.url(), "/token");
        assert_eq!(req.method().as_str(), "POST");
        let mut body = String::new();
        req.as_reader().take(16_384).read_to_string(&mut body).unwrap();
        let fields: BTreeMap<_, _> = url::form_urlencoded::parse(body.as_bytes()).into_owned().collect();
        assert_eq!(fields["grant_type"], "authorization_code");
        assert_eq!(fields["code"], "single-use-code");
        assert_eq!(fields["code_verifier"], "synthetic-pkce-verifier");
        assert_eq!(fields["client_secret"], "synthetic-client-secret");
        req.respond(tiny_http::Response::from_string(json!({"id_token":expected_token}).to_string()))
            .unwrap();
        let req = server.recv_timeout(Duration::from_secs(10)).unwrap().unwrap();
        assert_eq!(req.url(), "/keys");
        assert_eq!(req.method().as_str(), "GET");
        req.respond(tiny_http::Response::from_string(expected_keys.to_string())).unwrap();
    });
    let mut p = provider();
    p.token_endpoint = format!("http://{address}/token");
    p.jwks_uri = format!("http://{address}/keys");
    let transport = HttpsOidc::default();
    let actual = transport
        .exchange(&p, "single-use-code", "synthetic-pkce-verifier", b"synthetic-client-secret")
        .unwrap();
    let actual_keys = transport.keys(&p).unwrap();
    assert_eq!(actual, token);
    assert_eq!(actual_keys, keys);
    assert!(verify_id_token(&actual, &actual_keys, &p, "the-request-nonce", 1000).is_ok());
    serving.join().unwrap();
}

#[test]
fn a_google_style_rs256_token_is_verified_against_its_rsa_jwk() {
    use ring::signature::{RsaKeyPair, RsaPublicKeyComponents, RSA_PKCS1_SHA256};
    let der = base64::engine::general_purpose::STANDARD
        .decode(include_str!("../../tests/data/test_rsa_pkcs8.b64").replace('\n', "").trim())
        .unwrap();
    let key = RsaKeyPair::from_pkcs8(&der).unwrap();
    let parts: RsaPublicKeyComponents<Vec<u8>> = key.public().into();
    let keys = json!({"keys":[{"kty":"RSA","kid":"rsa-test","use":"sig","alg":"RS256","n":B64.encode(parts.n),"e":B64.encode(parts.e)}]});
    let mut p = provider();
    p.algorithm = "RS256".into();
    let message = format!(
        "{}.{}",
        B64.encode(br#"{"alg":"RS256","kid":"rsa-test"}"#),
        B64.encode(serde_json::to_vec(&claims()).unwrap())
    );
    let mut signature = vec![0; key.public().modulus_len()];
    key.sign(
        &RSA_PKCS1_SHA256,
        &ring::rand::SystemRandom::new(),
        message.as_bytes(),
        &mut signature,
    )
    .unwrap();
    let token = format!("{message}.{}", B64.encode(signature));
    assert!(verify_id_token(&token, &keys, &p, "the-request-nonce", 1000).is_ok());
    assert!(verify_id_token(&token, &keys, &p, "wrong-nonce", 1000).is_err());
}

#[test]
fn rejected_oidc_claims_never_create_a_session() {
    for (field, value) in [
        ("nonce", json!("other")),
        ("aud", json!("other")),
        ("exp", json!(900)),
        ("email_verified", json!(false)),
    ] {
        let (mut entry, db) = fixture(json!({}));
        let (pending, state, nonce) = start(&entry);
        let mut c = claims();
        c["nonce"] = json!(nonce);
        c[field] = value;
        let (token, keys) = signed(c);
        entry.transport = Box::new(SignedOidc(keys));
        assert_eq!(callback(&entry, &pending, &state, &token).status, 401, "{field}");
        assert!(db.lock().unwrap().sessions.is_empty());
    }
}

#[test]
fn oidc_claim_times_are_checked_when_the_response_arrives_not_before_the_exchange() {
    struct DelayedOidc(Value);
    impl OidcTransport for DelayedOidc {
        fn exchange(&self, _p: &Provider, code: &str, _v: &str, _s: &[u8]) -> Result<String, &'static str> {
            std::thread::sleep(std::time::Duration::from_millis(1100));
            Ok(code.into())
        }
        fn keys(&self, _p: &Provider) -> Result<Value, &'static str> {
            Ok(self.0.clone())
        }
    }
    for (issued, expiry, expected) in [(1001, 2000, 302), (900, 1001, 401)] {
        let (mut entry, db) = fixture(json!({}));
        let (pending, state, nonce) = start(&entry);
        let mut c = claims();
        c["nonce"] = json!(nonce);
        c["iat"] = json!(issued);
        c["exp"] = json!(expiry);
        let (token, keys) = signed(c);
        entry.transport = Box::new(DelayedOidc(keys));
        let answer = callback(&entry, &pending, &state, &token);
        assert_eq!(answer.status, expected, "iat={issued}, exp={expiry}: {}", answer.body);
        if expected == 302 {
            assert!(db.lock().unwrap().sessions.values().next().unwrap().created_at >= 1_001_000);
        } else {
            assert!(db.lock().unwrap().sessions.is_empty());
        }
    }
}

#[test]
fn a_reauthentication_asks_the_provider_to_sign_in_again_and_is_proven_by_a_fresh_auth_time() {
    let start_with = |entry: &AuthEntry, prompt: &str| {
        entry.answer(
            "GET",
            &format!("/auth/google/start?return_to=https%3A%2F%2Fsite.example%2Fwelcome&prompt={prompt}"),
            None,
            None,
            "test-browser",
            1_000_000,
        )
    };
    let (mut entry, _) = fixture(json!({}));
    for refused in ["consent", "none", "select_account", "login%20consent", ""] {
        assert_eq!(start_with(&entry, refused).status, 400, "prompt={refused} must be refused");
    }
    let play = |entry: &mut AuthEntry, auth_time: Option<u64>| {
        let a = start_with(entry, "login");
        assert_eq!(a.status, 302, "{}", a.body);
        let url = url::Url::parse(header(&a, "Location")).unwrap();
        let params: BTreeMap<String, String> = url.query_pairs().into_owned().collect();
        assert_eq!(params["prompt"], "login");
        assert_eq!(params["max_age"], "0");
        let pending = header(&a, "Set-Cookie").split(';').next().unwrap().to_string();
        let mut c = claims();
        c["nonce"] = json!(params["nonce"]);
        if let Some(t) = auth_time {
            c["auth_time"] = json!(t);
        }
        let (token, keys) = signed(c);
        entry.transport = Box::new(SignedOidc(keys));
        callback(entry, &pending, &params["state"], &token)
    };
    // The provider says nothing of when the person signed in: the reauthentication is not proven.
    let a = play(&mut entry, None);
    assert_eq!((a.status, a.body["error"].as_str()), (401, Some("reauthentication_not_proven")));
    // A sign-in older than the request (a provider that ignored prompt=login) is not one either.
    let a = play(&mut entry, Some(500));
    assert_eq!((a.status, a.body["error"].as_str()), (401, Some("reauthentication_not_proven")));
    // A sign-in made for this request is.
    let a = play(&mut entry, Some(1000));
    assert_eq!(a.status, 302, "{}", a.body);
}
