//! **A large result never comes back whole to an agent** (the ticket « un document lu revient entier à l'agent », 30
//! November 2026; Lucie's rule: never a large content whole in an agent's output). Beyond the size the table
//! `dataflow/agent_results.json` declares, a value of a graph's result is replaced by its bounded form — what it is,
//! a summary, its first elements, and a handle — which [`read_result`] reads a bounded slice at a time. A document
//! (the form of `ReadDocumentNode`) also carries its source, `{path, sha256}`, for the views that read the file again.

use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use serde_json::{json, Value};

const SHIPPED: &str = include_str!("../templates/dataflow/agent_results.json");

/// The bounds of the table.
#[derive(Debug, Clone)]
pub struct Limits {
    pub max_value_bytes: usize,
    pub head: usize,
    pub text_head_chars: usize,
    pub ttl_s: u64,
    pub store_max_bytes: usize,
    pub read_max_items: usize,
    pub read_max_chars: usize,
    /// A graph's value read without a limit: this many elements (or characters).
    pub read_default_items: usize,
    /// A kept tool output read without a limit: this many lines ([`crate::tool_outputs`]).
    pub read_default_lines: usize,
    pub read_max_lines: usize,
    /// How long a kept tool output stays on disk.
    pub output_ttl_s: u64,
}

/// The bounds in force: the user's table in its place, else the shipped one.
pub fn limits() -> Limits {
    let t = crate::dataflow::table_node::read_table("dataflow/agent_results.json", None)
        .map(|(v, _)| v)
        .ok()
        .filter(|v| v["max_value_bytes"].is_u64())
        .unwrap_or_else(|| serde_json::from_str(SHIPPED).unwrap_or(Value::Null));
    let n = |k: &str, d: u64| t[k].as_u64().unwrap_or(d) as usize;
    Limits {
        max_value_bytes: n("max_value_bytes", 8192),
        head: n("head", 5),
        text_head_chars: n("text_head_chars", 500),
        ttl_s: t["store_ttl_s"].as_u64().unwrap_or(3600),
        store_max_bytes: n("store_max_bytes", 64 << 20),
        read_max_items: n("read_max_items", 50),
        read_max_chars: n("read_max_chars", 8000),
        read_default_items: n("read_default_items", 20),
        read_default_lines: n("read_default_lines", 200),
        read_max_lines: n("read_max_lines", 2000),
        output_ttl_s: t["output_ttl_s"].as_u64().unwrap_or(7 * 86_400),
    }
}

struct Kept {
    handle: String,
    at: Instant,
    value: Value,
    size: usize,
}

/// The values behind the handles, the oldest first.
fn store() -> &'static Mutex<Vec<Kept>> {
    static STORE: OnceLock<Mutex<Vec<Kept>>> = OnceLock::new();
    STORE.get_or_init(Default::default)
}

fn expire(kept: &mut Vec<Kept>, l: &Limits) {
    kept.retain(|k| k.at.elapsed().as_secs() < l.ttl_s);
}

fn keep(handle: String, value: Value, size: usize, l: &Limits) {
    let Ok(mut kept) = store().lock() else { return };
    expire(&mut kept, l);
    kept.retain(|k| k.handle != handle);
    kept.push(Kept { handle, at: Instant::now(), value, size });
    while kept.iter().map(|k| k.size).sum::<usize>() > l.store_max_bytes && kept.len() > 1 {
        kept.remove(0);
    }
}

/// The value behind a handle, while it is kept.
pub fn resolve_handle(handle: &str) -> Option<Value> {
    let l = limits();
    let mut kept = store().lock().ok()?;
    expire(&mut kept, &l);
    kept.iter().find(|k| k.handle == handle).map(|k| k.value.clone())
}

fn size_of(v: &Value) -> usize {
    serde_json::to_string(v).map(|s| s.len()).unwrap_or(0)
}

/// `v` as it may come back to an agent, under the handle prefix `result:<run>`.
pub fn bound(v: Value, run: &str) -> Value {
    bound_at(v, &format!("result:{run}"), &limits())
}

fn bound_at(v: Value, handle: &str, l: &Limits) -> Value {
    let size = size_of(&v);
    if size <= l.max_value_bytes {
        return v;
    }
    let out = if let Some(sheets) = v.get("sheets").and_then(Value::as_array) {
        let rows: usize = sheets.iter().map(|s| s["rows"].as_array().map_or(0, Vec::len)).sum();
        let mut o = json!({
            "bounded": true, "kind": "document",
            "summary": format!("document : {} feuille(s), {} ligne(s)", sheets.len(), rows),
            "size_bytes": size, "count": rows,
            "head": sheets.iter().take(l.head).map(|s| json!({"name": s["name"], "rows": s["rows"].as_array().map_or(0, Vec::len)})).collect::<Vec<_>>(),
            "handle": handle,
            "views": ["read_result", "describe_document", "document_range", "document_find"],
        });
        if let (Some(path), Some(sha)) = (v.get("path"), v.get("sha256")) {
            o["source"] = json!({"path": path, "sha256": sha});
        }
        o
    } else {
        match &v {
            Value::Array(a) => json!({
                "bounded": true, "kind": "list",
                "summary": format!("liste : {} élément(s), voici les {} premiers", a.len(), l.head.min(a.len())),
                "size_bytes": size, "count": a.len(),
                "head": a.iter().take(l.head).enumerate().map(|(i, x)| bound_at(x.clone(), &format!("{handle}/{i}"), l)).collect::<Vec<_>>(),
                "handle": handle, "views": ["read_result"],
            }),
            Value::String(s) => {
                let count = s.chars().count();
                json!({
                    "bounded": true, "kind": "text",
                    "summary": format!("texte : {count} caractère(s)"),
                    "size_bytes": size, "count": count,
                    "head": s.chars().take(l.text_head_chars).collect::<String>(),
                    "handle": handle, "views": ["read_result"],
                })
            }
            Value::Object(o) => {
                // Its fields bounded one by one first: an object of small fields and one large stays readable.
                let fields: serde_json::Map<String, Value> = o.iter().map(|(k, x)| (k.clone(), bound_at(x.clone(), &format!("{handle}/{k}"), l))).collect();
                let fields = Value::Object(fields);
                if size_of(&fields) <= l.max_value_bytes {
                    return fields;
                }
                json!({
                    "bounded": true, "kind": "object",
                    "summary": format!("objet : {} clé(s)", o.len()),
                    "size_bytes": size, "count": o.len(),
                    "head": o.keys().take(l.head).cloned().collect::<Vec<_>>(),
                    "handle": handle, "views": ["read_result"],
                })
            }
            _ => return v,
        }
    };
    keep(handle.to_string(), v, size, l);
    out
}

/// **A bounded slice of a kept value**: a list's elements, a text's characters, an object's fields, a document's
/// sheets, from `offset`, at most `limit` (and the table's cap), each element bounded in its turn; with how many remain.
pub fn read_result(handle: &str, offset: usize, limit: usize) -> Result<Value, String> {
    let l = limits();
    if handle.starts_with(crate::tool_outputs::PREFIX) {
        return Err(format!("read_result: the handle « {handle} » is a tool's output kept for an agent's session: read it with read_result in that session"));
    }
    let value = resolve_handle(handle).ok_or_else(|| {
        format!("read_result: the handle « {handle} » is unknown or expired (a result is kept {} s)", l.ttl_s)
    })?;
    let items_of = |items: Vec<(String, Value)>, kind: &str| -> Value {
        let n = items.len();
        let take = limit.min(l.read_max_items);
        let slice: Vec<Value> = items
            .into_iter()
            .skip(offset)
            .take(take)
            .map(|(at, x)| bound_at(x, &format!("{handle}/{at}"), &l))
            .collect();
        let remaining = n.saturating_sub(offset + slice.len());
        json!({"handle": handle, "kind": kind, "unit": if kind == "document" { "sheets" } else { "items" }, "offset": offset, "items": slice, "remaining": remaining})
    };
    Ok(match value {
        Value::Object(ref o) if o.get("sheets").is_some_and(Value::is_array) => {
            let sheets = o["sheets"].as_array().cloned().unwrap_or_default();
            items_of(sheets.into_iter().enumerate().map(|(i, s)| (format!("sheets/{i}"), s)).collect(), "document")
        }
        Value::Array(a) => items_of(a.into_iter().enumerate().map(|(i, x)| (i.to_string(), x)).collect(), "list"),
        Value::Object(o) => items_of(o.into_iter().map(|(k, x)| (k.clone(), json!({"key": k, "value": x}))).collect(), "object"),
        Value::String(s) => {
            let count = s.chars().count();
            let text: String = s.chars().skip(offset).take(limit.min(l.read_max_chars)).collect();
            let remaining = count.saturating_sub(offset + text.chars().count());
            json!({"handle": handle, "kind": "text", "unit": "chars", "offset": offset, "text": text, "remaining": remaining})
        }
        other => json!({"handle": handle, "kind": "value", "value": other}),
    })
}
