//! **`NormalizeTableNode`: a table cleaned by declared rules, and its dirt counted** (2 December 2026, for the demo of
//! banc; Lucie: « nous fournissons les briques, l'agent compose le graphe qui normalise »).
//!
//! Its port `document` takes what `ReadDocumentNode` reads (each sheet's `header` and `rows`, the values as written:
//! a number stays a number), its `sheet` picks one (the first by default). Its `rules`, declared in the graph and
//! checked when the node is made, say for each column how it reads (`read_as`: the types of `documents/readers.json`,
//! `money` and `ean`; a money column declares its `currency`, and may declare its `scale` and `decimal` separator: a
//! written price reads as exact `{minor, currency}`, never a float, never converted), a date's `formats`, and the **kinds** of dirt to count, each by its key: a written `form` (`number`, `text`,
//! `space_then_currency`, `digit_then_currency`) or a date `format`; and `empty` (columns that must not be blank) and
//! `duplicate` (a row repeated as written); a kind may also declare a `pattern` on the written text (a linear regex) and
//! a `factor` the number read is multiplied by (a rate the rules declare: HT made TTC), and a column the `strip` words and
//! `prefixes` taken off before reading (`km`, `MEC `); the report says how many cells each pattern converted. What reads is rewritten (a number, an ISO date, an EAN of 8 or 13 digits);
//! what does not is kept as written and counted by column; a date that two declared formats read differently
//! (`11/05/2026` as `DD/MM/YYYY` and `MM/DD/YYYY`) is `ambiguous`, kept, never turned; a duplicate is marked
//! `duplicate_of`, never removed. Each kind counts once per row that carries it. No model.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Map, Value};

use crate::dataflow::node::{Node, NodeContext};
use crate::dataflow::node_registry::{ConfigParam, ConfigParamType, DryRun, NodeFactory, NodeSchema};
use crate::dataflow::port::{PortDef, PortType, PortValue};
use crate::readers::{by_format, known_format, Readers};

pub const NODE_TYPE: &str = "NormalizeTableNode";

/// The types a column reads as here: those of `documents/readers.json`, `money` (in its declared currency) and `ean`.
const READ_AS: [&str; 10] = ["integer", "number", "boolean", "date", "datetime", "link", "enum", "range", "money", "ean"];
/// The written forms a kind can name.
const FORMS: [&str; 4] = ["number", "text", "space_then_currency", "digit_then_currency"];
/// The currency signs the forms look at.
const CURRENCIES: [char; 4] = ['€', '$', '£', '¥'];

#[derive(Clone, Debug)]
struct KindRule {
    key: String,
    form: Option<String>,
    format: Option<String>,
    /// A declared pattern on the written text (2 December 2026): Rust's `regex`, linear, no back-reference.
    pattern: Option<regex::Regex>,
    /// What a number read from a cell the pattern takes is multiplied by (a rate the rules declare, never the code).
    factor: Option<f64>,
}

#[derive(Clone, Debug)]
struct ColumnRule {
    column: String,
    read_as: String,
    formats: Vec<String>,
    values: Vec<String>,
    kinds: Vec<KindRule>,
    /// Words stripped from a text before it is read (units: `km`, `HT`…), the longest first, without case.
    strip: Vec<String>,
    /// Heads stripped from a text before it is read (`MEC `), without case.
    prefixes: Vec<String>,
    /// A money column's currency, scale and declared decimal separator.
    money: Option<(String, u8, Option<char>)>,
}

#[derive(Clone, Debug)]
pub struct Rules {
    columns: Vec<ColumnRule>,
    empty: Option<(String, Vec<String>)>,
    duplicate: Option<String>,
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

impl Rules {
    /// **Reads and checks the rules**, naming what is wrong: an unknown type, a date format this reader does not know,
    /// an unknown form, a kind's format not among its column's.
    pub fn from(v: &Value) -> Result<Self, String> {
        let o = v.as_object().ok_or("NormalizeTableNode: `rules` is an object {columns, empty, duplicate}")?;
        let mut columns = Vec::new();
        for (column, r) in o.get("columns").and_then(Value::as_object).into_iter().flatten() {
            let at = format!("NormalizeTableNode: rules of « {column} »");
            let read_as = r.get("read_as").and_then(Value::as_str).ok_or_else(|| format!("{at}: `read_as` is one of {}", READ_AS.join(", ")))?.to_string();
            if !READ_AS.contains(&read_as.as_str()) {
                return Err(format!("{at}: `read_as` « {read_as} » is not one of {}", READ_AS.join(", ")));
            }
            let formats = strings(&r["formats"]);
            if let Some(f) = formats.iter().find(|f| !known_format(f)) {
                return Err(format!("{at}: the date format « {f} » is not one this reader knows (YYYY, YY, MM, M, DD, D, Mon, hh, mm, ss and - / . : T space)"));
            }
            let mut kinds = Vec::new();
            for k in r.get("kinds").and_then(Value::as_array).into_iter().flatten() {
                let key = k.get("key").and_then(Value::as_str).ok_or_else(|| format!("{at}: a kind has its `key`"))?.to_string();
                let form = k.get("form").and_then(Value::as_str).map(String::from);
                let format = k.get("format").and_then(Value::as_str).map(String::from);
                if let Some(f) = form.as_deref().filter(|f| !FORMS.contains(f)) {
                    return Err(format!("{at}: the form « {f} » of the kind « {key} » is not one of {}", FORMS.join(", ")));
                }
                if let Some(f) = format.as_deref().filter(|f| !formats.iter().any(|x| x == f)) {
                    return Err(format!("{at}: the format « {f} » of the kind « {key} » is not among the column's formats ({})", formats.join(", ")));
                }
                let pattern = match k.get("pattern").and_then(Value::as_str) {
                    None => None,
                    Some(p) => Some(regex::Regex::new(p).map_err(|e| format!("{at}: the pattern « {p} » of the kind « {key} » does not compile (a linear regex, no back-reference): {e}"))?),
                };
                let factor = match k.get("factor") {
                    None | Some(Value::Null) => None,
                    Some(f) => {
                        let f = f.as_f64().filter(|f| f.is_finite() && *f > 0.0).ok_or_else(|| format!("{at}: the factor of the kind « {key} » is a number above 0, not {f}"))?;
                        if !matches!(read_as.as_str(), "number" | "integer") {
                            return Err(format!("{at}: the kind « {key} » has a factor, and only a number or an integer is multiplied (read_as is {read_as})"));
                        }
                        if pattern.is_none() {
                            return Err(format!("{at}: the factor of the kind « {key} » applies where its `pattern` takes: give it one"));
                        }
                        Some(f)
                    }
                };
                if form.is_none() && format.is_none() && pattern.is_none() {
                    return Err(format!("{at}: the kind « {key} » names a `form`, a `format` or a `pattern`"));
                }
                kinds.push(KindRule { key, form, format, pattern, factor });
            }
            let mut strip = strings(&r["strip"]);
            strip.sort_by_key(|w| std::cmp::Reverse(w.chars().count()));
            let money = money_rule(&at, &read_as, r)?;
            columns.push(ColumnRule { column: column.clone(), read_as, formats, values: strings(&r["values"]), kinds, strip, prefixes: strings(&r["prefixes"]), money });
        }
        let empty = o.get("empty").map(|e| (e.get("key").and_then(Value::as_str).unwrap_or("empty").to_string(), strings(&e["columns"])));
        let duplicate = o.get("duplicate").map(|d| d.get("key").and_then(Value::as_str).unwrap_or("duplicate").to_string());
        Ok(Rules { columns, empty, duplicate })
    }

    fn pattern_keys(&self) -> Vec<String> {
        self.columns.iter().flat_map(|c| c.kinds.iter().filter(|k| k.pattern.is_some()).map(|k| k.key.clone())).collect()
    }

    fn keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.columns.iter().flat_map(|c| c.kinds.iter().map(|k| k.key.clone())).collect();
        keys.push("ambiguous".into());
        keys.extend(self.empty.as_ref().map(|(k, _)| k.clone()));
        keys.extend(self.duplicate.clone());
        keys
    }
}

fn blank(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        _ => false,
    }
}

fn written(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.as_f64().map_or_else(|| n.to_string(), |f| if f.fract() == 0.0 && f.abs() < 1e15 { format!("{}", f as i64) } else { f.to_string() }),
        other => other.to_string(),
    }
}

fn has_form(v: &Value, form: &str) -> bool {
    let s = v.as_str().map(str::trim_end).unwrap_or_default();
    let ends_currency = s.chars().last().is_some_and(|c| CURRENCIES.contains(&c));
    let before: Vec<char> = s.chars().rev().skip(1).take(1).collect();
    match form {
        "number" => v.is_number(),
        "text" => v.is_string(),
        "digit_then_currency" => ends_currency && before.first().is_some_and(char::is_ascii_digit),
        "space_then_currency" => ends_currency && before.first().is_some_and(|c| c.is_whitespace()) && s.trim_end_matches(CURRENCIES).trim_end().chars().last().is_some_and(|c| c.is_ascii_digit()),
        _ => false,
    }
}

/// An EAN: 8 or 13 digits kept; a number that lost its leading zeros completed to 8 or 13; anything else does not read.
fn ean(v: &Value) -> Option<String> {
    let digits = match v {
        Value::Number(n) => {
            let f = n.as_f64()?;
            (f.fract() == 0.0 && f >= 0.0 && f < 1e13).then(|| format!("{}", f as u64))?
        }
        Value::String(s) => {
            let d: String = s.chars().filter(|c| !c.is_whitespace()).collect();
            d.chars().all(|c| c.is_ascii_digit()).then_some(d)?
        }
        _ => return None,
    };
    match digits.len() {
        8 | 13 => Some(digits),
        1..=7 if v.is_number() => Some(format!("{digits:0>8}")),
        9..=12 if v.is_number() => Some(format!("{digits:0>13}")),
        _ => None,
    }
}

/// A money column's declaration: its currency, known to the shipped table; its scale, at most 9, else the currency's
/// exponent; its decimal separator, « , » or « . », else found in each cell. Only a money column declares them.
fn money_rule(at: &str, read_as: &str, r: &Value) -> Result<Option<(String, u8, Option<char>)>, String> {
    if read_as != "money" {
        if ["currency", "scale", "decimal"].iter().any(|k| r.get(*k).is_some()) {
            return Err(format!("{at}: `currency`, `scale` and `decimal` belong to a money column (read_as money)"));
        }
        return Ok(None);
    }
    let currency = r.get("currency").and_then(Value::as_str).ok_or_else(|| format!("{at}: a money column declares its `currency`, an ISO 4217 code"))?;
    let exponent = crate::money::Currencies::shipped()?.exponent(currency).ok_or_else(|| format!("{at}: the currency « {currency} » is not an ISO 4217 code of money/currencies.json"))?;
    let scale = match r.get("scale") {
        None => exponent,
        Some(s) => s.as_u64().filter(|s| *s <= crate::money::MAX_SCALE as u64).ok_or_else(|| format!("{at}: `scale` is a whole number up to {}", crate::money::MAX_SCALE))? as u8,
    };
    let decimal = match r.get("decimal").map(|d| d.as_str()) {
        None => None,
        Some(Some(",")) => Some(','),
        Some(Some(".")) => Some('.'),
        Some(_) => return Err(format!("{at}: `decimal` is « , » or « . »")),
    };
    Ok(Some((currency.to_string(), scale, decimal)))
}

/// What a cell became: rewritten, kept as written because it did not read, or kept because it read two ways.
enum Outcome {
    Read(Value, Vec<String>),
    Unreadable,
    Ambiguous,
}

/// A text with its column's declared heads and words stripped, before it is read; any other value as it is.
fn prepared(rule: &ColumnRule, v: &Value) -> Value {
    let Some(s) = v.as_str() else { return v.clone() };
    let mut s = s.trim().to_string();
    for p in &rule.prefixes {
        if s.to_lowercase().starts_with(&p.to_lowercase()) {
            s = s[p.len()..].trim_start().to_string();
            break;
        }
    }
    for w in &rule.strip {
        let (lower, word) = (s.to_lowercase(), w.to_lowercase());
        let mut out = String::new();
        let mut rest = 0;
        for (at, _) in lower.match_indices(word.as_str()) {
            out.push_str(&s[rest..at]);
            rest = at + word.len();
        }
        out.push_str(&s[rest..]);
        s = out;
    }
    Value::String(s.trim().to_string())
}

fn read_cell(rule: &ColumnRule, v: &Value, readers: &Readers) -> Outcome {
    let v = &prepared(rule, v);
    if rule.read_as == "date" || rule.read_as == "datetime" {
        if let Some(serial) = v.get("datetime").and_then(Value::as_f64) {
            return Outcome::Read(json!(crate::spreadsheet::serial_iso(serial).0), Vec::new());
        }
        let Some(s) = v.as_str().map(str::trim) else { return Outcome::Unreadable };
        let readings: Vec<(&String, String)> = rule.formats.iter().filter_map(|f| by_format(s, f).map(|iso| (f, iso))).collect();
        let isos: BTreeSet<&String> = readings.iter().map(|(_, iso)| iso).collect();
        return match isos.len() {
            0 => match readers.read(&rule.read_as, v, &rule.values) {
                Some(crate::readers::Read::Date(iso)) if rule.formats.is_empty() => Outcome::Read(json!(iso), Vec::new()),
                _ => Outcome::Unreadable,
            },
            1 => Outcome::Read(json!(readings[0].1), readings.iter().map(|(f, _)| (*f).clone()).collect()),
            _ => Outcome::Ambiguous,
        };
    }
    if rule.read_as == "ean" {
        return ean(v).map_or(Outcome::Unreadable, |d| Outcome::Read(json!(d), Vec::new()));
    }
    if let Some((currency, scale, decimal)) = &rule.money {
        return match readers.money(v, currency, *scale, *decimal) {
            crate::readers::MoneyRead::Read(m) => Outcome::Read(m.to_json(), Vec::new()),
            crate::readers::MoneyRead::Ambiguous => Outcome::Ambiguous,
            crate::readers::MoneyRead::Unreadable => Outcome::Unreadable,
        };
    }
    match readers.read(&rule.read_as, v, &rule.values) {
        Some(crate::readers::Read::Number(n)) => Outcome::Read(json!(n), Vec::new()),
        Some(crate::readers::Read::Boolean(b)) => Outcome::Read(json!(b), Vec::new()),
        Some(crate::readers::Read::Date(d)) | Some(crate::readers::Read::Text(d)) => Outcome::Read(json!(d), Vec::new()),
        Some(crate::readers::Read::Range(a, b)) => Outcome::Read(json!({"min": a, "max": b}), Vec::new()),
        None => Outcome::Unreadable,
    }
}

/// **Cleans one sheet** (`{name, header, rows}`) by the rules: the table in the intermediate format, and the report.
pub fn normalize(sheet: &Value, rules: &Rules, readers: &Readers) -> (Value, Value) {
    let header: Vec<String> = sheet["header"].as_array().into_iter().flatten().filter_map(|h| h.as_str().map(String::from)).collect();
    let rows: Vec<Map<String, Value>> = sheet["rows"].as_array().into_iter().flatten().filter_map(|r| r.as_object().cloned()).collect();
    let mut counts: BTreeMap<String, usize> = rules.keys().into_iter().map(|k| (k, 0)).collect();
    let mut unreadable: Vec<(usize, Vec<String>)> = vec![(0, Vec::new()); rules.columns.len()];
    let mut ambiguous: Vec<(usize, Vec<String>)> = vec![(0, Vec::new()); rules.columns.len()];
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    // Cells converted by each kind with a pattern (2 December 2026: a wrong rate or pattern shows in this count).
    let mut converted: BTreeMap<String, usize> = rules.pattern_keys().into_iter().map(|k| (k, 0)).collect();
    let mut out_rows = Vec::with_capacity(rows.len());
    let note = |slot: &mut (usize, Vec<String>), v: &Value| {
        slot.0 += 1;
        let w = written(v);
        if slot.1.len() < 3 && !slot.1.contains(&w) {
            slot.1.push(w);
        }
    };
    for (r, row) in rows.iter().enumerate() {
        let mut hit: BTreeSet<String> = BTreeSet::new();
        // The kinds whose pattern takes on each cell, and the factor that applies (one at most: two are ambiguous).
        let mut out = row.clone();
        for (c, rule) in rules.columns.iter().enumerate() {
            let Some(v) = row.get(&rule.column).filter(|v| !blank(Some(v))) else { continue };
            for k in rule.kinds.iter().filter(|k| k.form.as_deref().is_some_and(|f| has_form(v, f))) {
                hit.insert(k.key.clone());
            }
            let text = written(v);
            let taken: Vec<&KindRule> = rule.kinds.iter().filter(|k| k.pattern.as_ref().is_some_and(|p| p.is_match(&text))).collect();
            for k in &taken {
                hit.insert(k.key.clone());
            }
            let factors: Vec<f64> = taken.iter().filter_map(|k| k.factor).collect();
            let outcome = if factors.len() > 1 { Outcome::Ambiguous } else { read_cell(rule, v, readers) };
            match outcome {
                Outcome::Read(value, formats) => {
                    for k in rule.kinds.iter().filter(|k| k.format.as_ref().is_some_and(|f| formats.contains(f))) {
                        hit.insert(k.key.clone());
                    }
                    for k in &taken {
                        *converted.entry(k.key.clone()).or_default() += 1;
                    }
                    let value = match (factors.first(), value.as_f64()) {
                        (Some(f), Some(n)) => json!(((n * f) * 1e6).round() / 1e6),
                        _ => value,
                    };
                    out.insert(rule.column.clone(), value);
                }
                Outcome::Unreadable => note(&mut unreadable[c], v),
                Outcome::Ambiguous => {
                    note(&mut ambiguous[c], v);
                    hit.insert("ambiguous".into());
                }
            }
        }
        if let Some((key, cols)) = &rules.empty {
            if cols.iter().any(|c| blank(row.get(c))) {
                hit.insert(key.clone());
            }
        }
        if let Some(key) = &rules.duplicate {
            let as_written = serde_json::to_string(row).unwrap_or_default();
            match seen.get(&as_written) {
                Some(first) => {
                    out.insert("duplicate_of".into(), json!(first));
                    hit.insert(key.clone());
                }
                None => {
                    seen.insert(as_written, r + 1);
                }
            }
        }
        for k in hit {
            *counts.entry(k).or_default() += 1;
        }
        out_rows.push(Value::Object(out));
    }
    let mut names = header.clone();
    if out_rows.iter().any(|r| r.get("duplicate_of").is_some()) {
        names.push("duplicate_of".into());
    }
    let columns: Vec<Value> = names
        .iter()
        .map(|h| {
            let values: Vec<&Value> = out_rows.iter().filter_map(|r| r.get(h)).filter(|v| !v.is_null()).collect();
            let all = |f: &dyn Fn(&Value) -> bool| !values.is_empty() && values.iter().all(|v| f(v));
            let date_of = |n: usize| move |v: &Value| v.as_str().is_some_and(|s| s.len() == n && by_format(s, ["YYYY", "YYYY-MM", "YYYY-MM-DD"][[4, 7, 10].iter().position(|x| *x == n).unwrap_or(0)]).is_some());
            let (kind, format) = if h == "duplicate_of" || all(&|v| v.is_i64() || v.is_u64()) {
                ("integer", None)
            } else if all(&Value::is_number) {
                ("number", None)
            } else if all(&Value::is_boolean) {
                ("boolean", None)
            } else if all(&date_of(10)) {
                ("date", Some("day"))
            } else if all(&date_of(7)) {
                ("date", Some("month"))
            } else if values.is_empty() || all(&Value::is_string) {
                ("text", None)
            } else {
                ("mixed", None)
            };
            let mut c = json!({"key": h, "label": h, "type": kind});
            if let Some(f) = format {
                c["format"] = json!(f);
            }
            c
        })
        .collect();
    // Said in the sheet's order of columns (the rules' map is sorted by name).
    let at = |c: &str| header.iter().position(|h| h == c).unwrap_or(usize::MAX);
    let said = |slots: &[(usize, Vec<String>)], with_type: bool| -> Vec<Value> {
        let mut by: Vec<(&ColumnRule, &(usize, Vec<String>))> = rules.columns.iter().zip(slots).collect();
        by.sort_by_key(|(r, _)| at(&r.column));
        by.into_iter()
            .filter(|(_, (n, _))| *n > 0)
            .map(|(r, (n, ex))| if with_type { json!({"column": r.column, "read_as": r.read_as, "count": n, "examples": ex}) } else { json!({"column": r.column, "count": n, "examples": ex}) })
            .collect()
    };
    let table = json!({"sheets": [{"name": sheet["name"], "columns": columns, "rows": out_rows}]});
    let mut report = json!({"rows": rows.len(), "counts": counts, "converted": converted, "unreadable": said(&unreadable, true), "ambiguous": said(&ambiguous, false)});
    let money: serde_json::Map<String, Value> = rules.columns.iter()
        .filter_map(|r| r.money.as_ref().map(|(c, s, _)| (r.column.clone(), json!({"currency": c, "scale": s}))))
        .collect();
    if !money.is_empty() {
        // The scale the money values are in: it belongs to the column, never to a value.
        report["money"] = Value::Object(money);
    }
    (table, report)
}

pub struct NormalizeTableNode {
    name: String,
    config: Value,
    rules: Rules,
    sheet: Option<String>,
}

fn inputs() -> Vec<PortDef> {
    vec![PortDef::value("document", PortType::Map, true)]
}

fn outputs() -> Vec<PortDef> {
    vec![PortDef::value("table", PortType::Map, false), PortDef::value("report", PortType::Map, false)]
}

impl Node for NormalizeTableNode {
    fn node_type(&self) -> &'static str {
        NODE_TYPE
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn inputs(&self) -> Vec<PortDef> {
        inputs()
    }
    fn outputs(&self) -> Vec<PortDef> {
        outputs()
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let doc = ctx.input("document").and_then(|v| v.downcast::<Value>().cloned()).ok_or("NormalizeTableNode: the input `document` is missing")?;
        let sheets = doc["sheets"].as_array().cloned().unwrap_or_default();
        let sheet = match &self.sheet {
            Some(n) => sheets.iter().find(|s| s["name"] == n.as_str()).cloned().ok_or_else(|| {
                format!("NormalizeTableNode: no sheet « {n} » (the sheets: {})", sheets.iter().filter_map(|s| s["name"].as_str()).collect::<Vec<_>>().join(", "))
            })?,
            None => sheets.first().cloned().ok_or("NormalizeTableNode: the document has no sheet")?,
        };
        if sheet.get("header").is_none() {
            return Err("NormalizeTableNode: the sheet has no `header` — give it what ReadDocumentNode reads (its cells shape), not shape table".into());
        }
        let readers = Readers::load()?;
        let (table, report) = normalize(&sheet, &self.rules, &readers);
        ctx.info(&format!("NormalizeTableNode: {} row(s) of « {} », counts {}", report["rows"], sheet["name"].as_str().unwrap_or_default(), report["counts"]));
        ctx.set_output("table", PortValue::new(table));
        ctx.set_output("report", PortValue::new(report));
        Ok(())
    }
}

pub struct NormalizeTableNodeFactory;

impl NodeFactory for NormalizeTableNodeFactory {
    // It writes nothing: a dry run plays it as it is.
    fn dry_run(&self, _config: &Value) -> DryRun {
        DryRun::Play
    }
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        let rules = Rules::from(config.get("rules").unwrap_or(&Value::Null))?;
        Ok(Box::new(NormalizeTableNode { name: name.to_string(), config: config.clone(), rules, sheet: config.get("sheet").and_then(Value::as_str).map(String::from) }))
    }
    fn node_type(&self) -> &str {
        NODE_TYPE
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: NODE_TYPE.into(),
            description: "Cleans a sheet that ReadDocumentNode read, by declared rules: for each column its read_as (integer, \
                          number, boolean, date, datetime, link, enum, range, money, ean), a money column's currency (ISO 4217, required), \
                          scale (default: its exponent, up to 9) and decimal (« , » or « . »), a date's formats (YYYY-MM-DD, DD/MM/YYYY, \
                          DD/MM/YY, D Mon YYYY, MM/DD/YYYY…), the kinds of dirt to count by key (a form: number, text, \
                          space_then_currency, digit_then_currency; or a date format), and empty / duplicate. What reads is \
                          rewritten, what does not is kept and counted by column, a date read two ways is ambiguous and kept, a \
                          duplicate is marked duplicate_of, never removed; each kind counts once per row. Gives `table` (the \
                          intermediate format of a spreadsheet) and `report` {rows, counts, unreadable, ambiguous, money: \
                          {<column>: {currency, scale}}}. A written price (« 12 500 € », « 9,99 EUR ») reads as exact money \
                          {minor, currency}; another currency or a decimal too many is kept and counted, « 1,234 € » is ambiguous. No model."
                .into(),
            inputs: inputs(),
            outputs: outputs(),
            config_params: vec![
                ConfigParam { name: "rules".into(), param_type: ConfigParamType::Json, required: true, default: None, description: "{columns: {<column>: {read_as, currency, scale, decimal, formats, values, kinds: [{key, form | format}]}}, empty: {key, columns}, duplicate: {key}}".into(), choices: None, json_schema: None },
                ConfigParam { name: "sheet".into(), param_type: ConfigParamType::String, required: false, default: None, description: "the sheet to clean (default: the first)".into(), choices: None, json_schema: None },
            ],
        }
    }
}

#[cfg(test)]
#[path = "normalize_tests.rs"]
mod tests;
