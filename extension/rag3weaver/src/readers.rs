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

/// What a written price became (`Readers::money`).
#[derive(Clone, Debug, PartialEq)]
pub enum MoneyRead {
    Read(crate::money::Money),
    /// It reads two ways (« 1,234 € »: a thousand and more, or one and a fraction): never guessed.
    Ambiguous,
    /// No price, a price in another currency, or a decimal too many for the scale.
    Unreadable,
}

pub struct Readers {
    table: Value,
}

fn words(v: &Value, key: &str) -> Vec<String> {
    v.get(key).and_then(Value::as_array).map(|a| a.iter().filter_map(|w| w.as_str().map(str::to_lowercase)).collect()).unwrap_or_default()
}

/// The English months a `Mon` reads, by their first three letters.
const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];

/// **Whether a date format is one this reader knows**: `YYYY`, `YY` (2000 + it), `MM`, `M`, `DD`, `D` (one or two
/// digits), `Mon` (an English month by its three letters), `hh`, `mm`, `ss`, and the separators `-`, `/`, `.`, `:`, `T`
/// and space.
pub fn known_format(format: &str) -> bool {
    let f = format.as_bytes();
    let mut j = 0;
    while j < f.len() {
        if f[j..].starts_with(b"Mon") {
            j += 3;
            continue;
        }
        match f[j] {
            b'Y' | b'M' | b'D' | b'h' | b'm' | b's' => {
                let t = f[j];
                let n = f[j..].iter().take_while(|c| **c == t).count();
                let ok = match t {
                    b'Y' => n == 2 || n == 4,
                    b'M' | b'D' => n == 1 || n == 2,
                    _ => n == 2,
                };
                if !ok {
                    return false;
                }
                j += n;
            }
            b'-' | b'/' | b'.' | b':' | b'T' | b' ' => j += 1,
            _ => return false,
        }
    }
    !f.is_empty()
}

/// A text against a date format (see [`known_format`]): the ISO text it means, at the format's precision, or `None`.
pub fn by_format(s: &str, format: &str) -> Option<String> {
    let (s, f) = (s.as_bytes(), format.as_bytes());
    let mut parts: std::collections::HashMap<u8, u32> = std::collections::HashMap::new();
    let (mut i, mut j) = (0, 0);
    while j < f.len() {
        if f[j..].starts_with(b"Mon") {
            let name = s.get(i..i + 3)?;
            let m = MONTHS.iter().position(|x| x.as_bytes().eq_ignore_ascii_case(name))?;
            parts.insert(b'M', m as u32 + 1);
            i += 3;
            j += 3;
            continue;
        }
        match [b'Y', b'M', b'D', b'h', b'm', b's'].iter().find(|t| f[j] == **t).copied() {
            Some(t) => {
                let n = f[j..].iter().take_while(|c| **c == t).count();
                let width = if n == 1 { s.get(i..)?.iter().take(2).take_while(|c| c.is_ascii_digit()).count() } else { n };
                if width == 0 || i + width > s.len() || !s[i..i + width].iter().all(u8::is_ascii_digit) {
                    return None;
                }
                let mut v: u32 = std::str::from_utf8(&s[i..i + width]).ok()?.parse().ok()?;
                if t == b'Y' && n == 2 {
                    v += 2000;
                }
                parts.insert(t, v);
                i += width;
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
    let get = |t: u8| parts.get(&t).copied();
    if get(b'M').is_some_and(|m| !(1..=12).contains(&m)) || get(b'D').is_some_and(|d| !(1..=31).contains(&d)) || get(b'h').is_some_and(|h| h > 23) || get(b'm').is_some_and(|m| m > 59) || get(b's').is_some_and(|s| s > 59) {
        return None;
    }
    let mut iso = format!("{:04}", get(b'Y')?);
    for (t, sep) in [(b'M', "-"), (b'D', "-"), (b'h', "T"), (b'm', ":"), (b's', ":")] {
        match get(t) {
            Some(v) => iso.push_str(&format!("{sep}{v:02}")),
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
    /// **A written price read as exact money** in `currency` at `scale` (5 December 2026): the declared signs and words
    /// of `readers.json` → `money` removed, an ISO 4217 code read as a word, the grouping removed, then the decimal
    /// separator: the declared one, else the last of « , » and « . » when both are written, else the only one unless it
    /// is followed by exactly three digits in an ungrouped text, which reads two ways. Never a float, never a rounding,
    /// never a conversion: a price in another currency does not read.
    pub fn money(&self, v: &Value, currency: &str, scale: u8, decimal: Option<char>) -> MoneyRead {
        use MoneyRead::{Ambiguous, Unreadable};
        let mut s = match v {
            Value::Number(n) => n.to_string(),
            Value::String(s) => s.trim().to_lowercase(),
            _ => return Unreadable,
        };
        let rule = &self.table["money"];
        let mut signs: Vec<(String, Vec<String>)> = rule["symbols"].as_object().map(|o| {
            o.iter().map(|(k, v)| (k.to_lowercase(), v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect())).collect()
        }).unwrap_or_default();
        signs.sort_by_key(|(k, _)| std::cmp::Reverse(k.chars().count()));
        let mut named: Vec<Vec<String>> = Vec::new();
        for (sign, codes) in &signs {
            if s.contains(sign.as_str()) {
                s = s.replace(sign.as_str(), " ");
                named.push(codes.clone());
            }
        }
        static CURRENCIES: std::sync::OnceLock<Option<crate::money::Currencies>> = std::sync::OnceLock::new();
        let known = CURRENCIES.get_or_init(|| crate::money::Currencies::shipped().ok());
        let tokens: Vec<String> = s.split(|c: char| !c.is_alphabetic()).filter(|w| w.chars().count() == 3).map(str::to_string).collect();
        for w in tokens {
            if known.as_ref().is_some_and(|c| c.exponent(&w.to_uppercase()).is_some()) {
                named.push(vec![w.to_uppercase()]);
                s = s.replace(w.as_str(), " ");
            }
        }
        let mut strip = words(rule, "strip");
        strip.sort_by_key(|w| std::cmp::Reverse(w.chars().count()));
        for w in &strip {
            s = s.replace(w.as_str(), " ");
        }
        if named.iter().any(|codes| !codes.iter().any(|c| c == currency)) {
            return Unreadable;
        }
        let grouping: Vec<char> = words(rule, "grouping").iter().filter_map(|g| g.chars().next()).collect();
        let s = s.trim();
        let grouped = s.chars().any(|c| c.is_whitespace() || grouping.contains(&c));
        let body: String = s.chars().filter(|c| !c.is_whitespace() && !grouping.contains(c)).collect();
        let (sign, digits) = match body.strip_prefix('-') {
            Some(d) => ("-", d.to_string()),
            None => ("", body.strip_prefix('+').unwrap_or(&body).to_string()),
        };
        if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit() || c == ',' || c == '.') || !digits.starts_with(|c: char| c.is_ascii_digit()) {
            return Unreadable;
        }
        let (commas, dots) = (digits.matches(',').count(), digits.matches('.').count());
        let point = match decimal {
            Some(d) => {
                let other = if d == ',' { '.' } else { ',' };
                if digits.matches(d).count() > 1 || digits.rfind(other).zip(digits.rfind(d)).is_some_and(|(o, d)| o > d) {
                    return Unreadable;
                }
                digits.contains(d).then_some(d)
            }
            None => match (commas, dots) {
                (0, 0) => None,
                (n, 0) | (0, n) if n > 1 => None,
                (1, 0) | (0, 1) => {
                    let sep = if commas == 1 { ',' } else { '.' };
                    let after = digits.len() - digits.rfind(sep).unwrap_or(0) - 1;
                    if !grouped && after == 3 {
                        return Ambiguous;
                    }
                    Some(sep)
                }
                _ => {
                    let last = if digits.rfind(',') > digits.rfind('.') { ',' } else { '.' };
                    if digits.matches(last).count() > 1 {
                        return Unreadable;
                    }
                    Some(last)
                }
            },
        };
        let plain: String = digits.chars().filter_map(|c| match c {
            c if Some(c) == point => Some('.'),
            ',' | '.' => None,
            c => Some(c),
        }).collect();
        crate::money::Money::parse(&format!("{sign}{plain}"), currency, scale).map_or(Unreadable, MoneyRead::Read)
    }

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
