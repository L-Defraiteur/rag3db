//! **The public entry of the host** (2 December 2026, the site of Luciform Research, lot S2).
//!
//! The host has two doors: the local token (`Authorization: Bearer`) for its clients, and the IDE's own. The public
//! entry is a third one, for visitors of a public site who hold no token: `/public/…` (and `/auth/…`, lot S3). It
//! gives access to nothing else — `/call`, `/backend/*` and `/ide/*` keep their door.
//!
//! - **Absent without its table.** A declared table (`public.json`, named by `RAG3WEAVER_PUBLIC_TABLE`) says the
//!   origins of the site, where to read the visitor's address, the rate per address and what search serves. Without
//!   it, every public path answers 404: nothing is public by default (ticket « l'entrée publique : les trois bornes »).
//! - **The first bound, the rate per address**, refused (429) before any work: a fixed window of one minute.
//! - **The visitor's address.** Behind a tunnel the host only sees the loopback; a declared header
//!   (`CF-Connecting-IP`) is believed only on a request that comes from the loopback, never from elsewhere.
//! - **CORS by exact origin**: a declared origin gets its headers, with credentials; any other gets none.
//! - **`GET /public/search?q=&lang=`** calls the declared search tool of a declared backend, by the same path as
//!   `/call`, with no model call; it answers `{hits: [{title, page, excerpt}], mode}`, `mode` being `full_text` when
//!   the vectors could not be used.

use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::daemon_host::DaemonHost;

/// The environment variable that names the public table; unset, the host has no public entry.
pub const TABLE_ENV: &str = "RAG3WEAVER_PUBLIC_TABLE";

/// How long a public search may take before the host answers that it could not.
const SEARCH_DEADLINE_MS: u64 = 5_000;
/// The longest question a visitor may ask.
const MAX_QUERY_CHARS: usize = 300;
/// The longest excerpt given back per hit.
const MAX_EXCERPT_CHARS: usize = 320;
/// Public requests served at once; past it, 503 at once, without a thread: the public door cannot exhaust the host.
pub const MAX_IN_FLIGHT: usize = 32;

/// A public path: the entry answers it, never the token's door.
pub fn is_public(path: &str) -> bool {
    path.starts_with("/public/") || path.starts_with("/auth/")
}

/// **The public table**, as declared. Unknown keys are refused: a misspelt bound must not pass for an absent one.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicTable {
    /// The origins of the site, exactly (`https://www.luciformresearch.com`).
    pub cors_origins: Vec<String>,
    /// The header that carries the visitor's address behind a tunnel (`CF-Connecting-IP`), believed only from the
    /// loopback. Absent: the connection's address.
    #[serde(default)]
    pub client_ip_header: Option<String>,
    /// The first bound: requests per address and per minute.
    pub rate_per_minute: u32,
    /// What `/public/search` serves; absent, the route answers 404.
    #[serde(default)]
    pub search: Option<SearchDecl>,
    /// Public requests served at once; absent, [`MAX_IN_FLIGHT`].
    #[serde(default)]
    pub max_in_flight: Option<usize>,
    /// Product authentication policy; absent, every /auth route is absent.
    #[serde(default)]
    pub auth: Option<PathBuf>,
}

/// The backend and the tool `/public/search` calls.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchDecl {
    /// The backend's manifest; relative to the table's folder.
    pub manifest: PathBuf,
    /// Its search tool (`search_sections`).
    pub tool: String,
    /// How many passages a search gives at most.
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    8
}

/// **The public entry**: its table and the windows of its first bound.
pub struct PublicEntry {
    auth: Option<Arc<crate::accounts::AuthEntry>>,
    table: PublicTable,
    windows: Mutex<HashMap<String, (Instant, u32)>>,
    /// The host session of the public calls: one, opened at the first search.
    session: std::sync::OnceLock<String>,
    in_flight: std::sync::atomic::AtomicUsize,
}

/// A place in the public entry, owned (see [`PublicEntry::reserve`]); its drop frees it.
pub struct Place(Arc<PublicEntry>);

impl Drop for Place {
    fn drop(&mut self) {
        self.0.in_flight.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// One answer of the entry: status, JSON body and extra headers.
pub struct Answer {
    pub status: u16,
    pub body: Value,
    pub headers: Vec<(String, String)>,
}

impl PublicEntry {
    /// Reads the table at `path`; the search manifest, if relative, is taken from the table's folder.
    pub fn load(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read(path).map_err(|e| format!("{} : {e}", path.display()))?;
        let mut table: PublicTable = serde_json::from_slice(&raw).map_err(|e| format!("{} : {e}", path.display()))?;
        if let Some(s) = table.search.as_mut() {
            if s.manifest.is_relative() {
                s.manifest = path.parent().unwrap_or(Path::new(".")).join(&s.manifest);
            }
        }
        let auth = match &table.auth {
            None => None,
            Some(relative) => {
                let auth_path = if relative.is_absolute() { relative.clone() } else { path.parent().unwrap_or(Path::new(".")).join(relative) };
                let credentials = std::env::var_os(crate::accounts::SECRET_FILE_ENV).ok_or("authentication requires an explicitly supplied secret source")?;
                let source = crate::accounts::FileSecrets::load(Path::new(&credentials)).map_err(str::to_string)?;
                Some(Arc::new(crate::accounts::AuthEntry::load(&auth_path,Box::new(source))?))
            }
        };
        let mut entry = Self::new(table); entry.auth = auth;
        Ok(entry)
    }

    pub fn new(table: PublicTable) -> Self {
        Self { auth: None, table, windows: Mutex::new(HashMap::new()), session: std::sync::OnceLock::new(), in_flight: Default::default() }
    }

    /// **A place for one public request, taken once at reception** and owned: moved into the request's thread, it is
    /// freed when the request is done (its drop). `None` past the declared bound ([`MAX_IN_FLIGHT`] by default): the
    /// request is refused at once, without a thread.
    pub fn reserve(self: &Arc<Self>) -> Option<Place> {
        let bound = self.table.max_in_flight.unwrap_or(MAX_IN_FLIGHT);
        let before = self.in_flight.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let place = Place(self.clone());
        (before < bound).then_some(place)
    }


    /// The host session of the public calls, opened once (as the IDE's own).
    fn session(&self, host: &DaemonHost) -> String {
        self.session.get_or_init(|| host.open_session("public", None, Vec::new(), None)).clone()
    }

    /// Attach the product account capability; no other host routes become public.
    pub fn with_auth(mut self, auth: Arc<crate::accounts::AuthEntry>) -> Self {
        self.auth = Some(auth);
        self
    }

    pub fn auth(&self) -> Option<&crate::accounts::AuthEntry> { self.auth.as_deref() }

    pub fn table(&self) -> &PublicTable {
        &self.table
    }

    /// **The visitor's address**: the declared header, believed only when the connection comes from the loopback
    /// (the tunnel on the same machine); otherwise the connection's own address.
    pub fn client_ip(&self, remote: Option<IpAddr>, header: impl Fn(&str) -> Option<String>) -> String {
        let from_loopback = remote.is_some_and(|ip| ip.is_loopback());
        if from_loopback {
            if let Some(name) = &self.table.client_ip_header {
                if let Some(v) = header(name).map(|v| v.trim().to_string()).filter(|v| v.parse::<IpAddr>().is_ok()) {
                    return v;
                }
            }
        }
        remote.map(|ip| ip.to_string()).unwrap_or_else(|| "unknown".into())
    }

    /// **The first bound**: one more request for `ip` in its window of a minute, or refused.
    pub fn admit(&self, ip: &str, now: Instant) -> bool {
        let mut windows = self.windows.lock().unwrap_or_else(|p| p.into_inner());
        // The windows of addresses gone quiet leave the table, so that it never grows without end.
        if windows.len() > 10_000 {
            windows.retain(|_, (start, _)| now.duration_since(*start) < Duration::from_secs(60));
        }
        let entry = windows.entry(ip.to_string()).or_insert((now, 0));
        if now.duration_since(entry.0) >= Duration::from_secs(60) {
            *entry = (now, 0);
        }
        if entry.1 >= self.table.rate_per_minute {
            return false;
        }
        entry.1 += 1;
        true
    }

    /// **CORS by exact origin**: a declared origin gets its headers; any other, none.
    pub fn cors_headers(&self, origin: Option<&str>) -> Vec<(String, String)> {
        match origin {
            Some(o) if self.table.cors_origins.iter().any(|d| d == o) => vec![
                ("Access-Control-Allow-Origin".into(), o.to_string()),
                ("Access-Control-Allow-Credentials".into(), "true".into()),
                ("Vary".into(), "Origin".into()),
            ],
            _ => vec![("Vary".into(), "Origin".into())],
        }
    }

    /// **One public request**, as a pure function of what it carries; `search` runs the declared search (the host's
    /// call in service, a stand-in in the witnesses).
    pub fn answer(
        &self,
        method: &str,
        url: &str,
        ip: &str,
        origin: Option<&str>,
        now: Instant,
        search: impl FnOnce(&SearchDecl, Value) -> Value,
    ) -> Answer {
        let path = url.split('?').next().unwrap_or("");
        let mut headers = self.cors_headers(origin);
        // The preflight of a declared origin: the methods and headers the site uses.
        if method == "OPTIONS" {
            if headers.len() > 1 {
                headers.push(("Access-Control-Allow-Methods".into(), "GET, POST, OPTIONS".into()));
                headers.push(("Access-Control-Allow-Headers".into(), "Content-Type".into()));
                headers.push(("Access-Control-Max-Age".into(), "600".into()));
            }
            return Answer { status: 204, body: Value::Null, headers };
        }
        if !self.admit(ip, now) {
            headers.push(("Retry-After".into(), "60".into()));
            return Answer {
                status: 429,
                body: json!({ "ok": false, "error": "rate_limited", "message": "too many requests from this address: try again in a minute" }),
                headers,
            };
        }
        let answer = match (method, path) {
            ("GET", "/public/search") => match &self.table.search {
                None => not_found(path),
                Some(decl) => {
                    let params = query_params(url);
                    let q = params.get("q").map(|s| s.trim().to_string()).unwrap_or_default();
                    let lang = params.get("lang").cloned().filter(|l| l == "en" || l == "fr");
                    if q.is_empty() {
                        (400, json!({ "ok": false, "error": "empty_query", "message": "q is empty" }))
                    } else if q.chars().count() > MAX_QUERY_CHARS {
                        (400, json!({ "ok": false, "error": "query_too_long", "message": format!("q is longer than {MAX_QUERY_CHARS} characters") }))
                    } else {
                        // Both languages are searched, then the visitor's comes first: a page exists in both.
                        let args = json!({ "query": q, "options": { "limit": decl.limit * 2 } });
                        let reply = search(decl, args);
                        match hits_of(&reply, lang.as_deref(), decl.limit) {
                            Ok((hits, mode)) => (200, json!({ "hits": hits, "mode": mode })),
                            Err(e) => {
                                eprintln!("[public] search: {e}");
                                (503, json!({ "ok": false, "error": "search_unavailable", "message": "the search could not answer" }))
                            }
                        }
                    }
                }
            },
            _ => not_found(path),
        };
        Answer { status: answer.0, body: answer.1, headers }
    }
}

fn not_found(path: &str) -> (u16, Value) {
    (404, json!({ "ok": false, "error": "not_found", "message": format!("{path}: no such public route") }))
}

/// The query's parameters, decoded.
fn query_params(url: &str) -> HashMap<String, String> {
    url.split_once('?')
        .map(|(_, q)| {
            q.split('&')
                .filter_map(|kv| kv.split_once('=').or(Some((kv, ""))))
                .map(|(k, v)| (decode(k), decode(v)))
                .collect()
        })
        .unwrap_or_default()
}

fn decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => match u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("zz"), 16) {
                Ok(b) => {
                    out.push(b);
                    i += 2;
                }
                Err(_) => out.push(b'%'),
            },
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// **The hits of a search reply**: each result's title, page and an excerpt of its text, the visitor's language first,
/// `limit` at most; `full_text` when the reply says the vectors could not be used.
pub fn hits_of(reply: &Value, lang: Option<&str>, limit: usize) -> Result<(Vec<Value>, &'static str), String> {
    if reply["ok"] == json!(false) {
        return Err(reply["error"].as_str().unwrap_or("the search failed").to_string());
    }
    // A tool's call answers `{ok, result: {result: [rows], metadata, presentation}}`; a bare list is taken too.
    let result = reply.get("result").unwrap_or(reply);
    let rows = result
        .as_array()
        .or_else(|| result["result"].as_array())
        .or_else(|| result["results"].as_array())
        .ok_or_else(|| format!("no results in the reply: {}", truncate(&reply.to_string(), 300)))?;
    let field = |r: &Value, k: &str| -> String {
        r.get(k).or_else(|| r["data"].get(k)).and_then(Value::as_str).unwrap_or("").to_string()
    };
    let mut hits: Vec<(bool, Value)> = rows
        .iter()
        .filter_map(|r| {
            let page = field(r, "page");
            let title = field(r, "title");
            if page.is_empty() || title.is_empty() {
                return None;
            }
            let same_lang = lang.is_none_or(|l| field(r, "lang") == l);
            let excerpt = truncate(&field(r, "text"), MAX_EXCERPT_CHARS);
            Some((same_lang, json!({ "title": title, "page": page, "excerpt": excerpt })))
        })
        .collect();
    // The visitor's language first, the search's order kept within each.
    hits.sort_by_key(|(same, _)| !*same);
    let hits = hits.into_iter().map(|(_, h)| h).take(limit).collect();
    Ok((hits, if vectors_missing(reply) { "full_text" } else { "hybrid" }))
}

/// Whether the reply says the vectors were not used (no embedding service): the search's own count of vector
/// candidates when it gives one, else its metadata or its warnings.
fn vectors_missing(reply: &Value) -> bool {
    if let Some(n) = reply["result"]["metadata"]["render.meta"]["vectorCount"].as_u64() {
        return n == 0;
    }
    let text = [&reply["meta"], &reply["metadata"], &reply["warnings"], &reply["result"]["meta"]]
        .iter()
        .map(|v| v.to_string().to_lowercase())
        .collect::<String>();
    ["vector unavailable", "vectors unavailable", "vecteurs indisponibles", "dense indisponible", "embedding service", "service d'embarquement"]
        .iter()
        .any(|m| text.contains(m))
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(n).collect::<String>().trim_end())
    }
}

/// **Serve one public request** on the host: the visitor's address, the bound, the route, the CORS headers. Without a
/// table, 404 for every public path.
pub fn serve(entry: Option<&PublicEntry>, host: &Arc<DaemonHost>, mut request: tiny_http::Request) {
    let method = request.method().as_str().to_string();
    let url = request.url().to_string();
    let header = |name: &str| {
        request.headers().iter().find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name)).map(|h| h.value.as_str().to_string())
    };
    let origin = header("Origin");
    // A route for the witnesses only: it holds its place a moment, as a slow search would (the burst witness of the
    // public places, `daemon_host/public_entry_tests.rs`). Not compiled outside the tests.
    #[cfg(test)]
    if url.starts_with("/public/__hold") {
        std::thread::sleep(Duration::from_millis(1200));
    }
    let answer = match entry {
        None => {
            let (status, body) = not_found(url.split('?').next().unwrap_or(""));
            Answer { status, body: json!({ "ok": false, "error": "no_public_entry", "message": format!("{} — the public entry is not declared", body["message"].as_str().unwrap_or("")) }), headers: vec![] }
        }
        Some(entry) => {
            let ip = entry.client_ip(request.remote_addr().map(|a| a.ip()), &header);
            if url.split('?').next().is_some_and(|p| p.starts_with("/auth/")) && entry.auth.is_some() {
                if method != "OPTIONS" && !entry.admit(&ip,Instant::now()) {
                    let mut headers = entry.cors_headers(origin.as_deref()); headers.push(("Retry-After".into(),"60".into()));
                    Answer {status:429,body:json!({"error":"rate_limited"}),headers}
                } else {
                    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
                    let answer = entry.auth.as_ref().expect("declared auth").answer(&method,&url,header("Cookie").as_deref(),origin.as_deref(),&header("User-Agent").unwrap_or_default(),now);
                    Answer {status:answer.status,body:answer.body,headers:answer.headers}
                }
            } else {
                entry.answer(&method, &url, &ip, origin.as_deref(), Instant::now(), |decl, args| {
                    let session = entry.session(host);
                    host.call_with_deadline(Some(&session), &decl.manifest, &decl.tool, args, Some(SEARCH_DEADLINE_MS))
                })
            }
        }
    };
    // Drain whatever body came: a public route reads none.
    let _ = std::io::copy(request.as_reader(), &mut std::io::sink());
    let body = if answer.body.is_null() { String::new() } else { answer.body.to_string() };
    let mut response = tiny_http::Response::from_string(body).with_status_code(answer.status);
    if !answer.body.is_null() {
        response = response.with_header(tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).expect("literal header"));
    }
    response = response.with_header(tiny_http::Header::from_bytes(&b"Cache-Control"[..], &b"no-store"[..]).expect("literal header"));
    for (k, v) in answer.headers {
        if let Ok(h) = tiny_http::Header::from_bytes(k.as_bytes(), v.as_bytes()) {
            response = response.with_header(h);
        }
    }
    let _ = request.respond(response);
}

/// Answer at once, without reading on: the public door is full.
pub fn refuse_busy(request: tiny_http::Request) {
    let body = json!({ "ok": false, "error": "busy", "message": "too many public requests at once: try again shortly" }).to_string();
    let response = tiny_http::Response::from_string(body)
        .with_status_code(503)
        .with_header(tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).expect("literal header"))
        .with_header(tiny_http::Header::from_bytes(&b"Retry-After"[..], &b"5"[..]).expect("literal header"));
    let _ = request.respond(response);
}

#[cfg(test)]
#[path = "public_entry_tests.rs"]
mod tests;
