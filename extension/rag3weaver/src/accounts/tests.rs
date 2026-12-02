use super::*;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};
use serde_json::json;

fn provider() -> Provider {
    serde_json::from_value(json!({
        "issuer": "https://identity.example", "client_id": "site-client", "client_secret": "secret://test/oauth/client",
        "authorization_endpoint": "https://identity.example/authorize", "token_endpoint": "https://identity.example/token",
        "jwks_uri": "https://identity.example/keys", "redirect_uri": "https://api.example/auth/google/callback", "algorithm": "ES256"
    })).unwrap()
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
    let message = format!("{}.{}", B64.encode(serde_json::to_vec(&json!({"alg": "ES256", "kid": "test-key"})).unwrap()), B64.encode(serde_json::to_vec(&claims).unwrap()));
    let signature = key.sign(&rng, message.as_bytes()).unwrap();
    (format!("{message}.{}", B64.encode(signature.as_ref())), keys)
}

#[test]
fn a_fake_oidc_provider_authenticates_only_its_signed_verified_identity() {
    let (token, keys) = signed(claims());
    let identity = verify_id_token(&token, &keys, &provider(), "the-request-nonce", 1000).expect("the signed, current ID token must authenticate");
    assert_eq!(identity["sub"], "person-1");
}

#[test]
fn signed_tokens_with_wrong_nonce_audience_issuer_expiry_or_email_are_refused() {
    for (field, value) in [("nonce", json!("other")), ("aud", json!("other-client")), ("iss", json!("https://evil.example")),
        ("exp", json!(999)), ("email_verified", json!(false)), ("sub", json!("")), ("iat", json!(1001))] {
        let mut c = claims(); c[field] = value;
        let (token, keys) = signed(c);
        assert!(verify_id_token(&token, &keys, &provider(), "the-request-nonce", 1000).is_err(), "accepted wrong {field}");
    }
}

#[test]
fn a_token_for_multiple_audiences_requires_the_authorized_party() {
    let mut c = claims(); c["aud"] = json!(["site-client", "other"]);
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
    let unsigned = format!("{}.{}.", B64.encode(br#"{"alg":"none","kid":"test-key"}"#), B64.encode(serde_json::to_vec(&claims()).unwrap()));
    assert!(verify_id_token(&unsigned, &keys, &provider(), "the-request-nonce", 1000).is_err());
}
