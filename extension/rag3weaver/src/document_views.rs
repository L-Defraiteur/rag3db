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
    let sheets = book.sheets.iter().map(|s| crate::dataflow::document_nodes::sheet_value(s, None, &[])).collect();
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
    if let Some(given) = args.get("filters").and_then(Value::as_array) {
        let o = open(access, args)?;
        let s = sheet(&o, args)?;
        return find_filtered(&o, s, given, args);
    }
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

fn is_blank(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        _ => false,
    }
}

/// One filter of `filters`, its bounds already read as its type.
struct Filter {
    column: String,
    read_as: Option<String>,
    not_readable_as: Option<String>,
    values: Vec<String>,
    contains: Option<String>,
    equals: Option<Value>,
    equals_read: Option<crate::readers::Read>,
    min: Option<crate::readers::Read>,
    max: Option<crate::readers::Read>,
    empty: Option<bool>,
}

fn parse_filters(given: &[Value], header: &[String], readers: &crate::readers::Readers) -> Result<Vec<Filter>, String> {
    use crate::readers::TYPES;
    let types = TYPES.join(", ");
    given
        .iter()
        .map(|f| {
            let column = f.get("column").and_then(Value::as_str).ok_or("a filter names its `column`")?.to_string();
            if !header.contains(&column) {
                return Err(format!("no column « {column} » (the columns: {})", header.join(", ")));
            }
            let kind = |k: &str| -> Result<Option<String>, String> {
                match f.get(k).and_then(Value::as_str) {
                    None => Ok(None),
                    Some(t) if TYPES.contains(&t) => Ok(Some(t.to_string())),
                    Some(t) => Err(format!("filter on « {column} »: `{k}` « {t} » is not a type that reads ({types})")),
                }
            };
            let (has_bounds, equals) = (f.get("min").is_some() || f.get("max").is_some(), f.get("equals").filter(|v| !v.is_null()).cloned());
            let read_as = kind("read_as")?.or_else(|| has_bounds.then(|| "number".to_string()));
            let not_readable_as = kind("not_readable_as")?;
            let values: Vec<String> = f.get("values").and_then(Value::as_array).map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default();
            if [&read_as, &not_readable_as].iter().any(|k| k.as_deref() == Some("enum")) && values.is_empty() {
                return Err(format!("filter on « {column} »: an enum is read against its `values`"));
            }
            let bound = |k: &str| -> Result<Option<crate::readers::Read>, String> {
                match (f.get(k).filter(|v| !v.is_null()), &read_as) {
                    (None, _) => Ok(None),
                    (Some(b), Some(t)) => readers.read(t, b, &values).map(Some).ok_or_else(|| format!("filter on « {column} »: `{k}` {b} does not read as {t}")),
                    (Some(_), None) => Ok(None),
                }
            };
            let filter = Filter {
                min: bound("min")?,
                max: bound("max")?,
                equals_read: if read_as.is_some() { bound("equals")? } else { None },
                contains: f.get("contains").and_then(Value::as_str).map(str::to_lowercase),
                empty: f.get("empty").and_then(Value::as_bool),
                column,
                read_as,
                not_readable_as,
                values,
                equals,
            };
            if filter.empty.is_none() && filter.not_readable_as.is_none() && filter.contains.is_none() && filter.equals.is_none() && filter.min.is_none() && filter.max.is_none() {
                return Err(format!("filter on « {} »: give what to find (equals, contains, min / max with read_as, not_readable_as, empty)", filter.column));
            }
            Ok(filter)
        })
        .collect()
}

fn read_matches(r: &crate::readers::Read, f: &Filter) -> bool {
    use crate::readers::{date_cmp, Read};
    use std::cmp::Ordering;
    let at_least = |b: &Read| match (r, b) {
        (Read::Number(x), Read::Number(m)) => x >= m,
        (Read::Date(x), Read::Date(m)) => date_cmp(x, m) != Ordering::Less,
        (Read::Range(_, hi), Read::Range(m, _)) => hi >= m,
        _ => false,
    };
    let at_most = |b: &Read| match (r, b) {
        (Read::Number(x), Read::Number(m)) => x <= m,
        (Read::Date(x), Read::Date(m)) => date_cmp(x, m) != Ordering::Greater,
        (Read::Range(lo, _), Read::Range(_, m)) => lo <= m,
        _ => false,
    };
    let equal = |b: &Read| match (r, b) {
        (Read::Date(x), Read::Date(m)) => date_cmp(x, m) == Ordering::Equal,
        (Read::Text(x), Read::Text(m)) => x.to_lowercase() == m.to_lowercase(),
        (Read::Range(lo, hi), Read::Range(m, _)) => lo <= m && m <= hi,
        (a, b) => a == b,
    };
    f.min.as_ref().is_none_or(at_least) && f.max.as_ref().is_none_or(at_most) && f.equals_read.as_ref().is_none_or(equal)
}

/// **The rows that pass every filter** (`filters`, 1 December 2026): each on a column — `empty`, `not_readable_as`, or
/// `contains` / `equals` / `min` / `max`, read as `read_as` when given (`number` for bounds by default). A value that does
/// not read as the type is skipped, never guessed: counted under its filter's column, even when another filter would
/// have left its row out, with a few examples as written.
fn find_filtered(o: &Opened, s: &Value, given: &[Value], args: &Value) -> Result<Value, String> {
    let l = crate::bounded_results::limits();
    let readers = crate::readers::Readers::load()?;
    let header = header_of(s);
    let filters = parse_filters(given, &header, &readers)?;
    let columns = columns_asked(args, &header)?;
    // Skipped values, by filter: (count, up to three distinct examples).
    let mut skipped: Vec<(usize, Vec<String>)> = vec![(0, Vec::new()); filters.len()];
    let mut found: Vec<usize> = Vec::new();
    for (i, row) in rows_of(s).iter().enumerate() {
        let mut all = true;
        for (k, f) in filters.iter().enumerate() {
            let v = row.get(&f.column);
            let ok = if let Some(e) = f.empty {
                is_blank(v) == e
            } else if let Some(t) = &f.not_readable_as {
                !is_blank(v) && v.is_some_and(|v| readers.read(t, v, &f.values).is_none())
            } else if is_blank(v) {
                false
            } else {
                let v = v.unwrap_or(&Value::Null);
                let text = text_of(v).to_lowercase();
                let text_ok = f.contains.as_ref().is_none_or(|c| text.contains(c.as_str()));
                match &f.read_as {
                    None => text_ok && f.equals.as_ref().is_none_or(|e| text == text_of(e).to_lowercase()),
                    Some(t) => match readers.read(t, v, &f.values) {
                        Some(r) => text_ok && read_matches(&r, f),
                        None => {
                            let (count, examples) = &mut skipped[k];
                            *count += 1;
                            let written = text_of(v);
                            if examples.len() < 3 && !examples.contains(&written) {
                                examples.push(written);
                            }
                            false
                        }
                    },
                }
            };
            all &= ok;
        }
        if all {
            found.push(i);
        }
    }
    let offset = count(args, "offset", 0);
    let limit = count(args, "limit", l.read_max_items).clamp(1, l.read_max_items);
    let page: Vec<Value> = found.iter().skip(offset).take(limit).map(|&i| json!({"row": i + 1, "values": pick(&rows_of(s)[i], &columns)})).collect();
    let remaining = found.len().saturating_sub(offset + page.len());
    let said: Vec<Value> = filters
        .iter()
        .zip(&skipped)
        .filter(|(_, (n, _))| *n > 0)
        .map(|(f, (n, ex))| json!({"column": f.column, "read_as": f.read_as, "count": n, "examples": ex}))
        .collect();
    let note = said
        .iter()
        .map(|s| {
            let ex: Vec<String> = s["examples"].as_array().into_iter().flatten().filter_map(|e| e.as_str().map(|e| format!("« {e} »"))).collect();
            format!("{} : {} sautée(s), illisible(s) comme {} ({})", s["column"].as_str().unwrap_or_default(), s["count"], s["read_as"].as_str().unwrap_or_default(), ex.join(", "))
        })
        .collect::<Vec<_>>()
        .join(" ; ");
    let mut out = json!({"path": o.path, "sha256": o.sha256, "sheet": s["name"], "matches": found.len(), "offset": offset, "rows": page, "remaining": remaining, "skipped": said});
    if !note.is_empty() {
        out["note"] = json!(note);
    }
    Ok(out)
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
                "filters": {"type": "array", "description": "Several filters at once (AND), each on a column: `empty` (true: absent, empty or only spaces; false: the others), `not_readable_as` (the rows whose value does not read as the type), or `contains`, `equals`, `min`, `max`, read as `read_as` when given (number for bounds by default). Types: integer, number, boolean, date (compared at its precision), datetime, link, enum (with `values`), range. A value that does not read is skipped, never guessed, and counted by column in `skipped` with examples.",
                    "items": {"type": "object", "additionalProperties": false, "required": ["column"], "properties": {
                        "column": {"type": "string"},
                        "read_as": {"enum": ["integer", "number", "boolean", "date", "datetime", "link", "enum", "range"]},
                        "not_readable_as": {"enum": ["integer", "number", "boolean", "date", "datetime", "link", "enum", "range"]},
                        "values": {"type": "array", "items": {"type": "string"}},
                        "equals": {}, "contains": {"type": "string"}, "min": {}, "max": {}, "empty": {"type": "boolean"}
                    }}},
                "offset": {"type": "integer", "minimum": 0}, "limit": {"type": "integer", "minimum": 1},
                "columns": {"type": "array", "items": {"type": "string"}, "description": "The columns to keep (default: all)."}
            }))}}),
    ]
}
