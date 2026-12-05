//! The kit a product's host uses for its own witnesses (feature test-support): its own policy, its own store, a fake
//! provider and secrets in memory; a whole sign-in played without Google, then a session opened by the host itself
//! (an Admin key's entry) under the same cookie. Run: cargo test --features test-support --test host_kit
use rag3weaver_accounts::tests::{sign_in, FakeOidc, MemoryStore};
use rag3weaver_accounts::{AuthConfig, AuthEntry, MemorySecrets};
use serde_json::json;

fn policy() -> AuthConfig {
    serde_json::from_value(json!({
        "accounts_manifest": "people/backend.json",
        "providers": {"google": {
            "issuer": "https://accounts.google.com", "client_id": "nect4r-client", "client_secret": "secret://nect4r/google/client_secret",
            "authorization_endpoint": "https://accounts.google.com/o/oauth2/v2/auth", "token_endpoint": "https://oauth2.googleapis.com/token",
            "jwks_uri": "https://www.googleapis.com/oauth2/v3/certs",
            "redirect_uri": "https://nect4r.luciformresearch.com/auth/google/callback", "algorithm": "RS256"}},
        "return_to_origins": ["https://nect4r.luciformresearch.com"], "cors_origins": ["https://nect4r.luciformresearch.com"],
        "cookie": "__Host-nect4r_session", "absolute_seconds": 2592000, "idle_seconds": 604800, "same_site": "Lax",
        "signing_key": "secret://nect4r/prod/cookie_key"}))
    .unwrap()
}

fn secrets() -> MemorySecrets {
    MemorySecrets::new([
        ("secret://nect4r/google/client_secret", b"synthetic-client-secret".to_vec()),
        ("secret://nect4r/prod/cookie_key", vec![7; 32]),
    ])
}

fn cookie_of(answer: &rag3weaver_accounts::Answer, name: &str) -> String {
    answer
        .headers
        .iter()
        .find(|(k, v)| k == "Set-Cookie" && v.starts_with(&format!("{name}=")))
        .map(|(_, v)| v.split(';').next().unwrap().to_string())
        .unwrap_or_else(|| panic!("no {name} cookie in {:?}", answer.headers))
}

#[test]
fn a_host_plays_a_whole_sign_in_with_its_own_policy_store_and_a_fake_provider() {
    let store = MemoryStore::default();
    let google = FakeOidc::new();
    google.person("google-subject-1", "Ada@Example.test");
    let entry = AuthEntry::new(policy(), Box::new(store.clone()), Box::new(google.clone()), Box::new(secrets())).unwrap();
    let back = sign_in(&entry, "google", "https://nect4r.luciformresearch.com/console/", "browser", 1_000_000);
    assert_eq!(back.status, 302, "{}", back.body);
    let cookie = cookie_of(&back, "__Host-nect4r_session");
    let me = entry.answer("GET", "/auth/me", Some(&cookie), None, "browser", 1_000_002);
    assert_eq!(me.status, 200, "{}", me.body);
    assert_eq!(me.body["account"]["email"], "ada@example.test");
    assert_eq!(store.accounts().len(), 1);
    // A second person through the same fake provider is a second account.
    google.person("google-subject-2", "bob@example.test");
    let again = sign_in(&entry, "google", "https://nect4r.luciformresearch.com/console/", "browser", 1_000_010);
    assert_eq!(again.status, 302, "{}", again.body);
    assert_eq!(store.accounts().len(), 2);
}

#[test]
fn a_host_opens_a_session_for_an_account_under_the_same_cookie() {
    let store = MemoryStore::default();
    let google = FakeOidc::new();
    google.person("google-subject-1", "ada@example.test");
    let entry = AuthEntry::new(policy(), Box::new(store.clone()), Box::new(google), Box::new(secrets())).unwrap();
    sign_in(&entry, "google", "https://nect4r.luciformresearch.com/console/", "browser", 1_000_000);
    let account = store.accounts()[0].id.clone();
    let opened = entry.open_session(&account, "admin-key browser", 1_000_100);
    assert_eq!(opened.status, 200, "{}", opened.body);
    let cookie = cookie_of(&opened, "__Host-nect4r_session");
    let set = opened.headers.iter().find(|(k, _)| k == "Set-Cookie").unwrap().1.clone();
    for attribute in ["Secure", "HttpOnly", "Path=/", "SameSite=Lax"] {
        assert!(set.contains(attribute), "{attribute} missing from {set}");
    }
    let me = entry.answer("GET", "/auth/me", Some(&cookie), None, "admin-key browser", 1_000_101);
    assert_eq!(me.status, 200, "{}", me.body);
    assert_eq!(me.body["account"]["id"], account.as_str());
    assert_eq!(entry.open_session("acc_nobody", "x", 1_000_102).status, 404);
}
