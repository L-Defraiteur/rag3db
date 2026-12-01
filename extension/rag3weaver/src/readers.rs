//! **How a cell's value reads as a type** (1 December 2026, the study of the office formats; Lucie: « sur une colonne
//! hétéroclite, on peut quand même filtrer comme un nombre ; ça ne marche que sur ce qui se lit, et la réponse le dit »).
//!
//! One declared table, `documents/readers.json` (the user's copy in its place), says for each type how a text reads:
//! the characters a number sheds, the words of true and false, the formats of a date at each precision… [`Readers::read`]
//! gives the value read, or `None`: a value that does not read is skipped by the caller and counted, never guessed. No
//! model is called, and nothing is rewritten.

use serde_json::Value;

/// A value read as a type, comparable with a filter's bounds.
#[derive(Clone, Debug, PartialEq)]
pub enum Read {
    Number(f64),
    Boolean(bool),
    /// An ISO date or date-time at its precision (`2024`, `2024-03`, `2024-03-12`, `2024-03-12T10:00:00`): compared on
    /// the length of the shorter.
    Date(String),
    /// A text matched without case (a link, a value of an enum), as read.
    Text(String),
    /// An interval, its bounds open when absent.
    Range(f64, f64),
}

/// The types a value can be read as.
pub const TYPES: [&str; 8] = ["integer", "number", "boolean", "date", "datetime", "link", "enum", "range"];

pub struct Readers {
    table: Value,
}

fn words(v: &Value, key: &str) -> Vec<String> {
    v.get(key).and_then(Value::as_array).map(|a| a.iter().filter_map(|w| w.as_str().map(str::to_lowercase)).collect()).unwrap_or_default()
}

/// A text against a format of `YYYY MM DD hh mm ss` and literal characters: the ISO text it means, or `None`.
fn by_format(s: &str, format: &str) -> Option<String> {
    let (s, f) = (s.as_bytes(), format.as_bytes());
    let mut parts: std::collections::HashMap<u8, String> = std::collections::HashMap::new();
    let (mut i, mut j) = (0, 0);
    while j < f.len() {
        let token = [b'Y', b'M', b'D', b'h', b'm', b's'].iter().find(|t| f[j] == **t).copied();
        match token {
            Some(t) => {
                let n = f[j..].iter().take_while(|c| **c == t).count();
                if i + n > s.len() || !s[i..i + n].iter().all(u8::is_ascii_digit) {
                    return None;
                }
                parts.insert(t, String::from_utf8_lossy(&s[i..i + n]).into_owned());
                i += n;
                j += n;
            }
            None => {
                if i >= s.len() || s[i] != f[j] {
                    return None;
                }
                i += 1;
                j += 1;
            }
        }
    }
    if i != s.len() {
        return None;
    }
    let num = |t: u8| parts.get(&t).and_then(|p| p.parse::<u32>().ok());
    if num(b'M').is_some_and(|m| !(1..=12).contains(&m)) || num(b'D').is_some_and(|d| !(1..=31).contains(&d)) || num(b'h').is_some_and(|h| h > 23) || num(b'm').is_some_and(|m| m > 59) {
        return None;
    }
    let mut iso = parts.get(&b'Y')?.clone();
    for (t, sep) in [(b'M', "-"), (b'D', "-"), (b'h', "T"), (b'm', ":"), (b's', ":")] {
        match parts.get(&t) {
            Some(p) => {
                iso.push_str(sep);
                iso.push_str(p);
            }
            None => break,
        }
    }
    Some(iso)
}

impl Readers {
    /// The table in force: the user's copy, else the shipped one.
    pub fn load() -> Result<Self, String> {
        let config = crate::code_tree::Roots::of_user().ok().map(|r| r.config);
        let (table, _) = crate::dataflow::table_node::read_table("documents/readers.json", config.as_deref())?;
        Ok(Readers { table })
    }

    #[cfg(test)]
    pub fn shipped() -> Self {
        Readers { table: serde_json::from_slice(crate::builtin_templates::get("documents/readers.json").expect("shipped")).expect("JSON") }
    }

    fn number(&self, v: &Value) -> Option<f64> {
        if let Some(n) = v.as_f64() {
            return Some(n);
        }
        let rule = &self.table["number"];
        let mut s = v.as_str()?.trim().to_lowercase();
        let mut strip = words(rule, "strip");
        strip.sort_by_key(|w| std::cmp::Reverse(w.len()));
        for w in &strip {
            s = s.replace(w.as_str(), "");
        }
        let (commas, dots) = (s.matches(',').count(), s.matches('.').count());
        let s = match (commas, dots) {
            (0, 0) => s,
            (_, 0) if commas == 1 && rule["decimal_comma"].as_bool().unwrap_or(true) => s.replace(',', "."),
            (_, 0) => s.replace(',', ""),
            (0, _) if dots > 1 => s.replace('.', ""),
            (0, _) => s,
            _ if s.rfind(',') > s.rfind('.') => s.replace('.', "").replace(',', "."),
            _ => s.replace(',', ""),
        };
        let n: f64 = s.parse().ok()?;
        n.is_finite().then_some(n)
    }

    fn date(&self, v: &Value, kind: &str) -> Option<String> {
        if let Some(serial) = v.get("datetime").and_then(Value::as_f64) {
            return Some(crate::spreadsheet::serial_iso(serial).0);
        }
        let s = v.as_str()?.trim();
        let formats: Vec<&str> = match kind {
            "datetime" => self.table["datetime"]["formats"].as_array().into_iter().flatten().filter_map(Value::as_str).collect(),
            _ => ["day", "month", "year"].iter().flat_map(|p| self.table["date"]["formats"][*p].as_array().into_iter().flatten().filter_map(Value::as_str)).collect(),
        };
        formats.iter().find_map(|f| by_format(s, f))
    }

    fn range(&self, v: &Value) -> Option<(f64, f64)> {
        if let Some(o) = v.as_object() {
            let b = |k: &str| o.get(k).and_then(|x| self.number(x));
            return match (b("min"), b("max")) {
                (None, None) => None,
                (lo, hi) => Some((lo.unwrap_or(f64::NEG_INFINITY), hi.unwrap_or(f64::INFINITY))),
            };
        }
        if let Some(n) = v.as_f64() {
            return Some((n, n));
        }
        let rule = &self.table["range"];
        let s = v.as_str()?.trim().to_lowercase();
        for w in words(rule, "from") {
            if let Some(rest) = s.strip_prefix(w.as_str()) {
                return self.number(&Value::String(rest.trim().into())).map(|n| (n, f64::INFINITY));
            }
        }
        for w in words(rule, "to") {
            if let Some(rest) = s.strip_prefix(w.as_str()) {
                return self.number(&Value::String(rest.trim().into())).map(|n| (f64::NEG_INFINITY, n));
            }
        }
        for sep in words(rule, "separators") {
            if let Some((a, b)) = s.split_once(sep.as_str()).filter(|(a, _)| !a.trim().is_empty()) {
                if let (Some(lo), Some(hi)) = (self.number(&Value::String(a.into())), self.number(&Value::String(b.into()))) {
                    return Some((lo, hi));
                }
            }
        }
        self.number(&Value::String(s)).map(|n| (n, n))
    }

    /// **Reads `v` as `kind`**; `values` are an enum's. `None`: it does not read.
    pub fn read(&self, kind: &str, v: &Value, values: &[String]) -> Option<Read> {
        match kind {
            "number" => self.number(v).map(Read::Number),
            "integer" => self.number(v).filter(|n| n.fract() == 0.0).map(Read::Number),
            "boolean" => match v {
                Value::Bool(b) => Some(Read::Boolean(*b)),
                _ => {
                    let s = match v {
                        Value::Number(n) => n.to_string(),
                        other => other.as_str()?.trim().to_lowercase(),
                    };
                    let rule = &self.table["boolean"];
                    if words(rule, "true").contains(&s) {
                        Some(Read::Boolean(true))
                    } else if words(rule, "false").contains(&s) {
                        Some(Read::Boolean(false))
                    } else {
                        None
                    }
                }
            },
            "date" | "datetime" => self.date(v, kind).map(Read::Date),
            "link" => v.as_str().map(str::trim).filter(|s| words(&self.table["link"], "prefixes").iter().any(|p| s.to_lowercase().starts_with(p.as_str()))).map(|s| Read::Text(s.to_string())),
            "enum" => {
                let s = v.as_str().map(str::trim)?;
                let sensitive = self.table["enum"]["case_sensitive"].as_bool().unwrap_or(false);
                values.iter().find(|x| if sensitive { x.as_str() == s } else { x.to_lowercase() == s.to_lowercase() }).map(|x| Read::Text(x.clone()))
            }
            "range" => self.range(v).map(|(a, b)| Read::Range(a, b)),
            _ => None,
        }
    }
}

/// Two ISO dates compared on the length of the shorter: `2018-05-01` is within the year `2018`.
pub fn date_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let n = a.len().min(b.len());
    a[..n].cmp(&b[..n])
}
