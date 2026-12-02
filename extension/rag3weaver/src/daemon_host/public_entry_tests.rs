//! **The public entry through a real host** (lot S2 of the site of Luciform Research): `/public/search` answers a
//! visitor who holds no token, from a declared `site-docs` backend; every other route keeps the token's door; without
//! the public table, nothing is public. The pure function's witnesses are in `public_entry_tests.rs`.

use crate::public_entry::{PublicEntry, PublicTable};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const TOKEN: &str = "jeton-public";
const SITE: &str = "https://www.luciformresearch.com";

/// A host behind its token, with the public entry `entry` (or none), and the host itself for the witness's setup.
fn host_with(entry: Option<PublicEntry>, setup: impl FnOnce(&super::DaemonHost)) -> String {
    let host = super::tests::hote_isole().with_user_token(TOKEN.to_string());
    setup(&host);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    std::thread::spawn(move || {
        super::DaemonServer::new(server, 2).with_public(entry.map(Arc::new)).serve(Arc::new(host), Some(TOKEN.to_string()))
    });
    address
}

/// One raw HTTP request, bounded in time: status and JSON body (Null when empty).
fn request(address: &str, method: &str, path: &str, headers: &[(&str, &str)]) -> (u16, Value) {
    let mut s = std::net::TcpStream::connect(address).unwrap();
    s.set_read_timeout(Some(std::time::Duration::from_secs(30))).unwrap();
    let mut head = format!("{method} {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\nContent-Length: 0\r\n");
    for (k, v) in headers {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    head.push_str("\r\n");
    s.write_all(head.as_bytes()).unwrap();
    let mut raw = String::new();
    s.read_to_string(&mut raw).unwrap_or_else(|e| panic!("{method} {path}: no answer ({e})"));
    let status: u16 = raw.split_whitespace().nth(1).and_then(|c| c.parse().ok()).unwrap_or_else(|| panic!("{raw}"));
    let body = raw.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("");
    (status, serde_json::from_str(body).unwrap_or(Value::Null))
}

/// The shipped `site-docs` template, playable in `dir`.
fn site_docs(dir: &Path) -> PathBuf {
    let template = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/site-docs");
    crate::gabarits::jouable::manifeste_jouable(&template, dir).unwrap()
}

fn table(manifest: Option<&Path>, rate: u32) -> PublicEntry {
    let mut t = json!({ "cors_origins": [SITE], "client_ip_header": "CF-Connecting-IP", "rate_per_minute": rate });
    if let Some(m) = manifest {
        t["search"] = json!({ "manifest": m, "tool": "search_sections", "limit": 5 });
    }
    PublicEntry::new(serde_json::from_value::<PublicTable>(t).unwrap())
}

#[test]
fn without_its_table_nothing_is_public() {
    let address = host_with(None, |_| {});
    let (status, body) = request(&address, "GET", "/public/search?q=memory", &[]);
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["error"], "no_public_entry", "{body}");
    // And the rest of the host still asks for its token.
    let (status, _) = request(&address, "GET", "/etat", &[]);
    assert_eq!(status, 403);
}

#[test]
fn a_visitor_without_a_token_searches_the_declared_texts_and_reaches_nothing_else() {
    let dir = tempfile::tempdir().unwrap();
    let manifest = site_docs(dir.path());
    let address = host_with(Some(table(Some(&manifest), 100)), |host| {
        for (key, title, page, lang, text) in [
            ("/hive/#memory", "A long-term memory", "/hive/", "en", "Cards written by your agents as they work, recalled by meaning and by words."),
            ("/fr/hive/#memory", "Une mémoire longue", "/fr/hive/", "fr", "Des fiches écrites par vos agents en travaillant, rappelées par le sens et par les mots."),
            ("/lucivy/#library", "A library, not a server", "/lucivy/", "en", "In your process, in your transaction, in your browser."),
        ] {
            let session = host.open_session("witness", None, Vec::new(), None);
            let r = host.call_with_deadline(Some(&session), &manifest, "put_section", json!({ "record": { "key": key, "title": title, "page": page, "lang": lang, "text": text } }), Some(60_000));
            assert_eq!(r["ok"], json!(true), "put_section {key}: {r}");
        }
    });
    let (status, body) = request(&address, "GET", "/public/search?q=memory%20cards&lang=en", &[("Origin", SITE)]);
    assert_eq!(status, 200, "{body}");
    let hits = body["hits"].as_array().unwrap_or_else(|| panic!("{body}"));
    assert_eq!(hits.first().map(|h| h["page"].clone()), Some(json!("/hive/")), "{body}");
    assert!(hits[0]["excerpt"].as_str().unwrap().contains("Cards written"), "{body}");
    assert!(["hybrid", "full_text"].contains(&body["mode"].as_str().unwrap()), "{body}");
    // The token's door is still shut to the visitor.
    for (method, path) in [("POST", "/call"), ("GET", "/etat"), ("POST", "/describe")] {
        let (status, body) = request(&address, method, path, &[]);
        assert_eq!(status, 403, "{method} {path} without the token: {body}");
    }
}

#[test]
fn behind_the_tunnel_the_rate_holds_per_visitor_not_per_tunnel() {
    let address = host_with(Some(table(None, 1)), |_| {});
    let ask = |ip: &str| request(&address, "GET", "/public/nothing", &[("CF-Connecting-IP", ip)]).0;
    assert_eq!(ask("203.0.113.7"), 404, "the first request of a visitor passes the bound (an unknown route)");
    assert_eq!(ask("203.0.113.7"), 429, "the second, within the minute, is refused");
    assert_eq!(ask("198.51.100.1"), 404, "another visitor through the same tunnel is not held");
}

/// **The bound on public requests in flight holds under a burst** (ticket « garder la place d'une requête publique entre
/// réception et fin du traitement », 2 December 2026): with two places, of eight requests arriving at once on a route
/// that holds its place a moment (`/public/__hold`, compiled for the tests only), exactly six are refused with 503 at
/// once — the place taken at reception is the one the handler keeps, and no handler serves without one.
#[test]
fn a_burst_of_public_requests_gets_no_more_places_than_declared() {
    let entry: PublicTable =
        serde_json::from_value(json!({ "cors_origins": [], "rate_per_minute": 1000, "max_in_flight": 2 })).unwrap();
    let address = host_with(Some(PublicEntry::new(entry)), |_| {});
    let start = Arc::new(std::sync::Barrier::new(8));
    let asks: Vec<_> = (0..8)
        .map(|_| {
            let (address, start) = (address.clone(), start.clone());
            std::thread::spawn(move || {
                let mut s = std::net::TcpStream::connect(&address).unwrap();
                s.set_read_timeout(Some(std::time::Duration::from_millis(800))).unwrap();
                start.wait();
                s.write_all(b"GET /public/__hold HTTP/1.1\r\nHost: x\r\nConnection: close\r\nContent-Length: 0\r\n\r\n").unwrap();
                let mut first = [0u8; 12];
                // Refused at once (503), or still held by its handler when the 800 ms are over.
                matches!(s.read(&mut first), Ok(n) if n > 0 && String::from_utf8_lossy(&first[..n]).contains("503"))
            })
        })
        .collect();
    let refused = asks.into_iter().map(|t| t.join().unwrap()).filter(|r| *r).count();
    assert_eq!(refused, 6, "of 8 requests at once with 2 places, 6 are refused at once; {refused} were");
    // The places come back when their requests are answered: once the two held ones are done, two more get through.
    std::thread::sleep(std::time::Duration::from_millis(700));
    for _ in 0..2 {
        let (status, _) = request(&address, "GET", "/public/nothing", &[]);
        assert_eq!(status, 404, "a place freed by an answered request is taken again");
    }
}

#[test]
fn a_browser_signs_in_through_the_public_host_and_revokes_only_its_product_session() {
    fn raw(address: &str, method: &str, path: &str, headers: &[(&str,&str)]) -> (u16,Vec<(String,String)>,Value) {
        let mut s = std::net::TcpStream::connect(address).unwrap();
        s.set_read_timeout(Some(std::time::Duration::from_secs(30))).unwrap();
        let mut message = format!("{method} {path} HTTP/1.1\r\nHost: api.example\r\nConnection: close\r\nContent-Length: 0\r\n");
        for (k,v) in headers { message.push_str(&format!("{k}: {v}\r\n")); }
        message.push_str("\r\n"); s.write_all(message.as_bytes()).unwrap();
        let mut text = String::new(); s.read_to_string(&mut text).unwrap();
        let (head,body) = text.split_once("\r\n\r\n").unwrap();
        let status = head.split_whitespace().nth(1).unwrap().parse().unwrap();
        let headers = head.lines().skip(1).filter_map(|line| line.split_once(':')).map(|(k,v)|(k.to_lowercase(),v.trim().to_string())).collect();
        (status,headers,serde_json::from_str(body).unwrap_or(Value::Null))
    }
    let entry = table(None,100).with_auth(Arc::new(crate::accounts::tests::for_host()));
    let address = host_with(Some(entry), |_| {});
    let (status,headers,body) = raw(&address,"GET","/auth/google/start?return_to=https%3A%2F%2Fsite.example%2Fwelcome",&[]);
    assert_eq!(status,302,"{body}");
    let location = headers.iter().find(|(k,_)| k == "location").unwrap().1.clone();
    let params: std::collections::BTreeMap<_,_> = url::Url::parse(&location).unwrap().query_pairs().into_owned().collect();
    let cookie = headers.iter().find(|(k,_)| k == "set-cookie").unwrap().1.split(';').next().unwrap();
    let path = format!("/auth/google/callback?state={}&code={}", params["state"],params["nonce"]);
    let (status,headers,body) = raw(&address,"GET",&path,&[("Cookie",cookie)]);
    assert_eq!(status,302,"{body}");
    let session = headers.iter().find(|(k,v)| k == "set-cookie" && v.starts_with("__Host-site_session=")).unwrap().1.split(';').next().unwrap();
    let (status,_,body) = raw(&address,"GET","/auth/me",&[("Cookie",session)]);
    assert_eq!(status,200,"{body}");
    assert_eq!(body["account"]["email"],"person@example.test");
    assert_eq!(raw(&address,"GET","/etat",&[("Cookie",session)]).0,403);
    assert_eq!(raw(&address,"POST","/auth/logout",&[("Cookie",session),("Origin","https://site.example")]).0,204);
    assert_eq!(raw(&address,"GET","/auth/me",&[("Cookie",session)]).0,401);
    let bearer = format!("Bearer {TOKEN}");
    assert_eq!(raw(&address,"POST","/arret",&[("Authorization",&bearer)]).0,200);
}
