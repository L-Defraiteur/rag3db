//! **The bounded views of a document, for an agent** (the study of the office formats, 1 December 2026; Lucie:
//! « jamais un agent ne lit un xlsx en recevant tout dans sa sortie, ça fait exploser les coûts »).
//!
//! A document is navigable without being ingested, like a spreadsheet's API: [`describe`] says its sheets, their
//! size, header, the kinds of each column and a few rows; [`range`] gives some rows; [`find`] pages the rows that
//! equal, contain or fall within. Every answer is bounded by the table `dataflow/agent_results.json` (`head`,
//! `read_max_items`) and says how many rows remain. A view takes the document's `path`, read under the backend's file
//! boundary, or the `handle` of a bounded result, read by the path it carries; it reads the file again and checks its
//! fingerprint: a file that changed since a `sha256` the agent gives is said changed, never read in its place. No
//! index: reading and filtering 50,000 rows costs about 150 ms (measured for the study).

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::code_tools::RootPolicy;

/// The names of the three views, as tools.
pub const DESCRIBE: &str = "describe_document";
pub const RANGE: &str = "document_range";
pub const FIND: &str = "document_find";

/// The lowercase hexadecimal SHA-256 of `bytes`: a document's fingerprint.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

struct Opened {
    path: String,
    sha256: String,
    sheets: Vec<Value>,
}

/// The document a view is asked about: its path, and the fingerprint it must still have, if one is given.
fn source_of(args: &Value) -> Result<(String, Option<String>), String> {
    let given_sha = args.get("sha256").and_then(Value::as_str).map(String::from);
    if let Some(p) = args.get("path").and_then(Value::as_str) {
        return Ok((p.to_string(), given_sha));
    }
    if let Some(h) = args.get("handle").and_then(Value::as_str) {
        let v = crate::bounded_results::resolve_handle(h)
            .ok_or_else(|| format!("{h}: no such handle (it may have expired); give the document's `path` instead"))?;
        let p = v.get("path").and_then(Value::as_str).ok_or_else(|| format!("{h}: this value names no file; read it with read_result"))?;
        let sha = given_sha.or_else(|| v.get("sha256").and_then(Value::as_str).map(String::from));
        return Ok((p.to_string(), sha));
    }
    Err("give the document's `path` (under the backend's file boundary) or the `handle` of a bounded result".into())
}

fn open(access: &RootPolicy, args: &Value) -> Result<Opened, String> {
    let (path, expected) = source_of(args)?;
    if crate::commande::secret_file(&path) {
        return Err(crate::commande::secret_refusal(&path));
    }
    let resolved = access.resolve(&path)?;
    let bytes = std::fs::read(&resolved).map_err(|e| format!("{path}: {e}"))?;
    let sha256 = sha256_hex(&bytes);
    if let Some(x) = expected.filter(|x| *x != sha256) {
        return Err(format!("{path} has changed since it was read (sha256 {x}, now {sha256}): describe it again"));
    }
    let book = crate::documents::read_workbook(&resolved)?;
    let sheets = book.sheets.iter().map(|s| crate::dataflow::document_nodes::sheet_value(s, None)).collect();
    Ok(Opened { path, sha256, sheets })
}

fn sheet<'a>(o: &'a Opened, args: &Value) -> Result<&'a Value, String> {
    match args.get("sheet").and_then(Value::as_str) {
        None => o.sheets.first().ok_or_else(|| format!("{}: no sheet", o.path)),
        Some(name) => o.sheets.iter().find(|s| s["name"] == name).ok_or_else(|| {
            let names: Vec<&str> = o.sheets.iter().filter_map(|s| s["name"].as_str()).collect();
            format!("{}: no sheet « {name} » (its sheets: {})", o.path, names.join(", "))
        }),
    }
}

fn rows_of(s: &Value) -> &[Value] {
    s["rows"].as_array().map_or(&[], Vec::as_slice)
}

fn header_of(s: &Value) -> Vec<String> {
    s["header"].as_array().into_iter().flatten().filter_map(|h| h.as_str().map(String::from)).collect()
}

fn count(args: &Value, key: &str, default: usize) -> usize {
    args.get(key).and_then(Value::as_u64).map_or(default, |n| n as usize)
}

/// **The description of a document**: each sheet's name, rows, header, the profile of its columns (kinds, fill rate,
/// distinct values, two examples) and its first `head` rows.
pub fn describe(access: &RootPolicy, args: &Value) -> Result<Value, String> {
    let o = open(access, args)?;
    let l = crate::bounded_results::limits();
    let sheets: Vec<Value> = o
        .sheets
        .iter()
        .map(|s| {
            let name = s["name"].as_str().unwrap_or_default();
            let profile = crate::dataflow::document_nodes::profile::profile_table(s, name, 2, 3);
            let columns: Vec<Value> = profile["columns"]
                .as_array()
                .into_iter()
                .flatten()
                .take(l.read_max_items)
                .map(|c| json!({"name": c["name"], "kinds": c["kinds"], "fill_rate": c["fill_rate"], "distinct": c["distinct"], "examples": c["examples"]}))
                .collect();
            json!({
                "name": name,
                "rows": rows_of(s).len(),
                "header": header_of(s),
                "columns": columns,
                "sample": rows_of(s).iter().take(l.head).cloned().collect::<Vec<_>>(),
                "merged": s["merged"].as_array().map_or(0, Vec::len),
            })
        })
        .collect();
    Ok(json!({
        "path": o.path,
        "sha256": o.sha256,
        "sheets": sheets,
        "next": format!("{RANGE} for rows, {FIND} for the rows that equal, contain or fall within; give `sha256` to be told if the file changes"),
    }))
}

fn pick(row: &Value, columns: &Option<Vec<String>>) -> Value {
    match columns {
        None => row.clone(),
        Some(cols) => Value::Object(cols.iter().filter_map(|c| row.get(c).map(|v| (c.clone(), v.clone()))).collect::<Map<_, _>>()),
    }
}

fn columns_asked(args: &Value, header: &[String]) -> Result<Option<Vec<String>>, String> {
    let Some(asked) = args.get("columns").and_then(Value::as_array) else { return Ok(None) };
    let cols: Vec<String> = asked.iter().filter_map(|c| c.as_str().map(String::from)).collect();
    if let Some(unknown) = cols.iter().find(|c| !header.contains(c)) {
        return Err(format!("no column « {unknown} » (the columns: {})", header.join(", ")));
    }
    Ok(Some(cols))
}

/// **Some rows of a sheet**: from `start` (0, the first row after the header), at most `limit`, capped by the table's
/// `read_max_items`; `columns` to keep some. Each row says its number (1, the first after the header).
pub fn range(access: &RootPolicy, args: &Value) -> Result<Value, String> {
    let o = open(access, args)?;
    let l = crate::bounded_results::limits();
    let s = sheet(&o, args)?;
    let rows = rows_of(s);
    let columns = columns_asked(args, &header_of(s))?;
    let start = count(args, "start", 0);
    let limit = count(args, "limit", l.read_max_items).clamp(1, l.read_max_items);
    let page: Vec<Value> = rows.iter().enumerate().skip(start).take(limit).map(|(i, r)| json!({"row": i + 1, "values": pick(r, &columns)})).collect();
    let remaining = rows.len().saturating_sub(start + page.len());
    Ok(json!({"path": o.path, "sha256": o.sha256, "sheet": s["name"], "total_rows": rows.len(), "start": start, "rows": page, "remaining": remaining}))
}

fn text_of(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.as_f64().map_or_else(|| n.to_string(), |f| if f.fract() == 0.0 { format!("{}", f as i64) } else { f.to_string() }),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn number_of(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().replace(' ', "").replace(',', ".").parse().ok()))
}

/// **The rows that match**, paged: `equals` (text without case, or a number), `contains` (text without case), `min`
/// and `max` (a number within), in `column` or in any column; from `offset`, at most `limit`, capped by the table.
pub fn find(access: &RootPolicy, args: &Value) -> Result<Value, String> {
    let equals = args.get("equals").filter(|v| !v.is_null());
    let contains = args.get("contains").and_then(Value::as_str).map(str::to_lowercase);
    let (min, max) = (args.get("min").and_then(Value::as_f64), args.get("max").and_then(Value::as_f64));
    if equals.is_none() && contains.is_none() && min.is_none() && max.is_none() {
        return Err("give what to find: `equals`, `contains`, or `min` / `max`".into());
    }
    let o = open(access, args)?;
    let l = crate::bounded_results::limits();
    let s = sheet(&o, args)?;
    let header = header_of(s);
    let column = args.get("column").and_then(Value::as_str);
    if let Some(c) = column.filter(|c| !header.iter().any(|h| h == c)) {
        return Err(format!("no column « {c} » (the columns: {})", header.join(", ")));
    }
    let columns = columns_asked(args, &header)?;
    let matches_value = |v: &Value| -> bool {
        let text = text_of(v).to_lowercase();
        let n = number_of(v);
        equals.is_none_or(|e| match (number_of(e), n) {
            (Some(a), Some(b)) if e.is_number() => a == b,
            _ => text == text_of(e).to_lowercase(),
        }) && contains.as_ref().is_none_or(|c| text.contains(c.as_str()))
            && (min.is_none() && max.is_none() || n.is_some_and(|x| min.is_none_or(|m| x >= m) && max.is_none_or(|m| x <= m)))
    };
    let found: Vec<usize> = rows_of(s)
        .iter()
        .enumerate()
        .filter(|(_, r)| match column {
            Some(c) => r.get(c).is_some_and(matches_value),
            None => r.as_object().is_some_and(|o| o.values().any(matches_value)),
        })
        .map(|(i, _)| i)
        .collect();
    let offset = count(args, "offset", 0);
    let limit = count(args, "limit", l.read_max_items).clamp(1, l.read_max_items);
    let page: Vec<Value> = found.iter().skip(offset).take(limit).map(|&i| json!({"row": i + 1, "values": pick(&rows_of(s)[i], &columns)})).collect();
    let remaining = found.len().saturating_sub(offset + page.len());
    Ok(json!({"path": o.path, "sha256": o.sha256, "sheet": s["name"], "matches": found.len(), "offset": offset, "rows": page, "remaining": remaining}))
}

#[cfg(test)]
#[path = "document_views_tests.rs"]
mod tests;

/// The three views, as tool definitions.
pub fn definitions() -> Vec<Value> {
    let source = json!({
        "path": {"type": "string", "description": "The document's path, under the backend's file boundary (relative: under its first root, files/ by default)."},
        "handle": {"type": "string", "description": "The handle of a bounded result that holds a document."},
        "sha256": {"type": "string", "description": "The fingerprint a view gave: the view refuses if the file changed since."},
        "sheet": {"type": "string", "description": "The sheet (default: the first)."}
    });
    let with = |extra: Value| {
        let mut p = source.as_object().cloned().unwrap_or_default();
        p.extend(extra.as_object().cloned().unwrap_or_default());
        Value::Object(p)
    };
    vec![
        json!({"name": DESCRIBE,
            "description": "Describe a document (a spreadsheet) without reading it whole: its sheets, their size, header, the kinds of each column and a few rows, with its sha256. Then document_range or document_find.",
            "inputSchema": {"type": "object", "additionalProperties": false, "properties": with(json!({}))}}),
        json!({"name": RANGE,
            "description": "Some rows of a sheet of a document, a bounded page at a time, with how many remain.",
            "inputSchema": {"type": "object", "additionalProperties": false, "properties": with(json!({
                "start": {"type": "integer", "minimum": 0, "description": "The first row, 0 for the first after the header."},
                "limit": {"type": "integer", "minimum": 1, "description": "How many rows at most (capped by the table)."},
                "columns": {"type": "array", "items": {"type": "string"}, "description": "The columns to keep (default: all)."}
            }))}}),
        json!({"name": FIND,
            "description": "The rows of a sheet that equal, contain or fall within, in one column or in any, a bounded page at a time, with how many match and remain.",
            "inputSchema": {"type": "object", "additionalProperties": false, "properties": with(json!({
                "column": {"type": "string", "description": "The column to look in (default: any)."},
                "equals": {"description": "A value: a text without case, or a number."},
                "contains": {"type": "string", "description": "A text, without case."},
                "min": {"type": "number"}, "max": {"type": "number"},
                "offset": {"type": "integer", "minimum": 0}, "limit": {"type": "integer", "minimum": 1},
                "columns": {"type": "array", "items": {"type": "string"}, "description": "The columns to keep (default: all)."}
            }))}}),
    ]
}
