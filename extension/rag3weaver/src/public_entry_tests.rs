//! **The public entry, as a pure function** (lot S2 of the site of Luciform Research): the rate per address, the
//! visitor's address behind a tunnel, CORS by exact origin, the search's answer. No host, no base: a stand-in search.
//! The witnesses through a real host are in `daemon_host/public_entry_tests.rs`.

use super::*;
use serde_json::json;
use std::net::IpAddr;
use std::time::{Duration, Instant};

const SITE: &str = "https://www.luciformresearch.com";

fn table(rate: u32) -> PublicTable {
    serde_json::from_value(json!({
        "cors_origins": [SITE],
        "client_ip_header": "CF-Connecting-IP",
        "rate_per_minute": rate,
        "search": { "manifest": "/nowhere/backend.json", "tool": "search_sections", "limit": 2 }
    }))
    .unwrap()
}

/// The shape of a tool's call: `{ok, result: {result: [rows], metadata}}`, each row's fields under `data`.
fn rows() -> Value {
    let rows: Vec<Value> = flat_rows().into_iter().map(|r| json!({ "entity": "Section", "data": r })).collect();
    json!({ "ok": true, "result": { "result": rows, "metadata": { "render.meta": { "vectorCount": 3, "bm25Count": 2 } } } })
}

fn flat_rows() -> Vec<Value> {
    vec![
        json!({ "key": "/hive/#memory", "title": "A long-term memory", "page": "/hive/", "lang": "en", "text": "Cards written by your agents." }),
        json!({ "key": "/fr/hive/#memory", "title": "Une mémoire longue", "page": "/fr/hive/", "lang": "fr", "text": "Des fiches écrites par vos agents." }),
        json!({ "key": "/nect4r/#memory", "title": "Memory, as tools", "page": "/nect4r/", "lang": "en", "text": "Offer long-term memory to the model as tools." }),
    ]
}

#[test]
fn an_address_past_its_rate_is_refused_before_any_search_and_another_goes_on() {
    let entry = PublicEntry::new(table(2));
    let t0 = Instant::now();
    let mut searched = 0;
    for _ in 0..2 {
        let a = entry.answer("GET", "/public/search?q=memory", "203.0.113.7", Some(SITE), t0, |_, _| {
            searched += 1;
            rows()
        });
        assert_eq!(a.status, 200, "{}", a.body);
    }
    let refused = entry.answer("GET", "/public/search?q=memory", "203.0.113.7", Some(SITE), t0, |_, _| {
        searched += 1;
        rows()
    });
    assert_eq!(refused.status, 429, "{}", refused.body);
    assert_eq!(refused.body["error"], "rate_limited");
    assert!(refused.headers.iter().any(|(k, v)| k == "Retry-After" && v == "60"));
    assert_eq!(searched, 2, "the refused request reaches no search");
    // Another address is not held by the first one's window…
    assert_eq!(entry.answer("GET", "/public/search?q=memory", "198.51.100.1", Some(SITE), t0, |_, _| rows()).status, 200);
    // …and the first one goes on a minute later.
    let later = t0 + Duration::from_secs(61);
    assert_eq!(entry.answer("GET", "/public/search?q=memory", "203.0.113.7", Some(SITE), later, |_, _| rows()).status, 200);
}

#[test]
fn the_tunnels_header_is_believed_from_the_loopback_only() {
    let entry = PublicEntry::new(table(10));
    let header = |name: &str| (name == "CF-Connecting-IP").then(|| "203.0.113.7".to_string());
    let loopback: IpAddr = "127.0.0.1".parse().unwrap();
    let elsewhere: IpAddr = "198.51.100.9".parse().unwrap();
    assert_eq!(entry.client_ip(Some(loopback), header), "203.0.113.7", "behind the tunnel, the visitor's address");
    assert_eq!(entry.client_ip(Some(elsewhere), header), "198.51.100.9", "from elsewhere, the header is a claim, not believed");
    // A header that is no address is ignored.
    assert_eq!(entry.client_ip(Some(loopback), |_| Some("not an ip".into())), "127.0.0.1");
    // Without the declaration, the header is never read.
    let mut t = table(10);
    t.client_ip_header = None;
    assert_eq!(PublicEntry::new(t).client_ip(Some(loopback), header), "127.0.0.1");
}

#[test]
fn a_declared_origin_gets_its_cors_headers_and_another_gets_none() {
    let entry = PublicEntry::new(table(10));
    let own = entry.answer("GET", "/public/search?q=memory", "a", Some(SITE), Instant::now(), |_, _| rows());
    assert!(own.headers.iter().any(|(k, v)| k == "Access-Control-Allow-Origin" && v == SITE), "{:?}", own.headers);
    assert!(own.headers.iter().any(|(k, v)| k == "Access-Control-Allow-Credentials" && v == "true"));
    let other = entry.answer("GET", "/public/search?q=memory", "b", Some("https://evil.example"), Instant::now(), |_, _| rows());
    assert!(!other.headers.iter().any(|(k, _)| k.starts_with("Access-Control-")), "{:?}", other.headers);
    let preflight = entry.answer("OPTIONS", "/public/search", "c", Some(SITE), Instant::now(), |_, _| unreachable!("a preflight searches nothing"));
    assert_eq!(preflight.status, 204);
    assert!(preflight.headers.iter().any(|(k, _)| k == "Access-Control-Allow-Methods"));
}

#[test]
fn a_search_gives_titles_pages_and_excerpts_the_visitors_language_first() {
    let entry = PublicEntry::new(table(10));
    let mut asked = Value::Null;
    let a = entry.answer("GET", "/public/search?q=m%C3%A9moire+longue&lang=fr", "a", Some(SITE), Instant::now(), |decl, args| {
        assert_eq!(decl.tool, "search_sections");
        asked = args;
        rows()
    });
    assert_eq!(a.status, 200, "{}", a.body);
    assert_eq!(asked["query"], "mémoire longue", "the query is decoded");
    assert_eq!(a.body["hits"][0]["page"], "/fr/hive/", "French first for a French visitor: {}", a.body);
    assert_eq!(a.body["hits"].as_array().unwrap().len(), 2, "the declared limit");
    assert_eq!(a.body["hits"][0]["excerpt"], "Des fiches écrites par vos agents.");
    assert_eq!(a.body["mode"], "hybrid");
}

#[test]
fn an_empty_or_long_query_and_an_unknown_route_are_refused_by_name() {
    let entry = PublicEntry::new(table(100));
    let now = Instant::now();
    assert_eq!(entry.answer("GET", "/public/search?q=", "a", None, now, |_, _| rows()).body["error"], "empty_query");
    let long = format!("/public/search?q={}", "a".repeat(301));
    assert_eq!(entry.answer("GET", &long, "a", None, now, |_, _| rows()).body["error"], "query_too_long");
    assert_eq!(entry.answer("GET", "/public/call", "a", None, now, |_, _| rows()).status, 404);
    let mut t = table(100);
    t.search = None;
    assert_eq!(PublicEntry::new(t).answer("GET", "/public/search?q=x", "a", None, now, |_, _| rows()).status, 404, "no search declared");
}

#[test]
fn a_search_that_fails_says_unavailable_and_a_reply_without_vectors_says_full_text() {
    let entry = PublicEntry::new(table(100));
    let now = Instant::now();
    let failed = entry.answer("GET", "/public/search?q=x", "a", None, now, |_, _| json!({ "ok": false, "error": "base fermée" }));
    assert_eq!(failed.status, 503);
    assert_eq!(failed.body["error"], "search_unavailable", "the inner error stays in the host's log: {}", failed.body);
    let mut reply = rows();
    reply["result"]["metadata"]["render.meta"]["vectorCount"] = json!(0);
    assert_eq!(entry.answer("GET", "/public/search?q=x", "a", None, now, |_, _| reply.clone()).body["mode"], "full_text", "no vector candidate");
    let mut warned = rows();
    warned["result"]["metadata"] = json!({});
    warned["warnings"] = json!(["vecteurs indisponibles : aucun service d'embarquement"]);
    assert_eq!(entry.answer("GET", "/public/search?q=x", "a", None, now, |_, _| warned.clone()).body["mode"], "full_text", "said in a warning");
}

#[test]
fn the_table_refuses_an_unknown_key_and_takes_its_manifest_from_its_folder() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("public.json");
    std::fs::write(&path, r#"{"cors_origins":[],"rate_per_minute":5,"rate_per_minut":9}"#).unwrap();
    let e = PublicEntry::load(&path).err().expect("a misspelt bound is refused");
    assert!(e.contains("rate_per_minut"), "{e}");
    std::fs::write(&path, r#"{"cors_origins":[],"rate_per_minute":5,"search":{"manifest":"docs/backend.json","tool":"search_sections"}}"#).unwrap();
    let entry = PublicEntry::load(&path).unwrap();
    let s = entry.table().search.as_ref().unwrap();
    assert_eq!(s.manifest, d.path().join("docs/backend.json"));
    assert_eq!(s.limit, 8);
}
