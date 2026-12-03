//! Qualified ticket predicates. Unknown evidence is kept apart from proven matches and exclusions.
#[cfg(feature = "code")]
use crate::readers::{Read, Readers, by_format, date_cmp};
use serde_json::{json, Value};

#[cfg(feature = "code")]
pub(super) struct Filters(Vec<CreationPeriod>);
#[cfg(not(feature = "code"))]
pub(super) struct Filters;
#[cfg(feature = "code")]
struct CreationPeriod { from: Option<String>, to: Option<String> }

fn error(code: &str, message: &str) -> Value { json!({"ok":false,"code":code,"error":message}) }

/// Reuse the declared date reader, adding the calendar check needed before a business-date comparison.
#[cfg(feature = "code")]
fn day(value: &str) -> Option<String> {
    let iso = by_format(value, "YYYY-MM-DD")?;
    if iso != value { return None; }
    let y: u32 = iso[..4].parse().ok()?;
    let m: u32 = iso[5..7].parse().ok()?;
    let d: u32 = iso[8..].parse().ok()?;
    let max = match m {
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28, 4 | 6 | 9 | 11 => 30, _ => 31,
    };
    (y > 0 && d <= max).then_some(iso)
}

#[cfg(feature = "code")]
impl Filters {
    pub(super) fn parse(value: Option<&Value>) -> Result<Self, Value> {
        let Some(value) = value else { return Ok(Self(Vec::new())); };
        let rows = value.as_array().ok_or_else(|| error("invalid_filter", "filters must be an array of qualified predicates"))?;
        let mut filters = Vec::new();
        for row in rows {
            let object = row.as_object().ok_or_else(|| error("invalid_filter", "each filter must be an object"))?;
            let kind = row["kind"].as_str().ok_or_else(|| error("invalid_filter", "a date period must name its business occurrence kind"))?;
            if kind != "creation" || object.keys().any(|k| matches!(k.as_str(), "actor" | "contact" | "assignee" | "creator")) {
                return Err(error("unsupported_filter", "actor, comment, mention and assignment filters require canonical ticket occurrences; only declared creation dates are available in this increment"));
            }
            if object.keys().any(|k| !matches!(k.as_str(), "kind" | "from" | "to")) {
                return Err(error("invalid_filter", "unknown field in creation period"));
            }
            let bound = |key| match object.get(key) {
                None => Ok(None),
                Some(Value::String(s)) => day(s).map(Some).ok_or_else(|| error("invalid_filter", "period bounds must be valid ISO calendar days YYYY-MM-DD")),
                _ => Err(error("invalid_filter", "period bounds must be ISO calendar days, not null or instants")),
            };
            let from = bound("from")?;
            let to = bound("to")?;
            if from.is_none() && to.is_none() { return Err(error("invalid_filter", "a creation period needs from or to")); }
            if from.as_ref().zip(to.as_ref()).is_some_and(|(a,b)| date_cmp(a,b).is_gt()) {
                return Err(error("invalid_filter", "period from is after to"));
            }
            filters.push(CreationPeriod {from, to});
        }
        Ok(Self(filters))
    }

    pub(super) fn apply(&self, rows: Vec<Value>, misfiled: &Value) -> Value {
        if self.0.is_empty() { return json!({"tickets":rows,"misfiled":misfiled}); }
        let readers = match Readers::load() {
            Ok(readers) => readers,
            Err(why) => return error("date_reader_unavailable", &why),
        };
        let candidates = rows.len();
        let (mut matches, mut unknown, mut excluded) = (Vec::new(), Vec::new(), 0usize);
        for mut row in rows {
            // Exactly one declared creation fact. Never infer it from another date or from file metadata.
            let raw = &row["fields"]["Ouvert le"];
            let date = match readers.read("date", raw, &[]) { Some(Read::Date(s)) => day(&s), _ => None };
            let mut evidence = Vec::new();
            let mut rejected = false;
            for (index, filter) in self.0.iter().enumerate() {
                let mut e = json!({"kind":"creation","filter_index":index,"source":{"path":row["path"],"field":"Ouvert le","raw":raw,"kind":"declared_header"}});
                match &date {
                    None => {
                        e["result"] = json!("unknown");
                        e["reason"] = json!(if raw.is_null() { "creation_date_missing" } else { "creation_date_unreadable_or_imprecise" });
                    }
                    Some(date) => {
                        let inside = filter.from.as_ref().is_none_or(|b| !date_cmp(date,b).is_lt()) && filter.to.as_ref().is_none_or(|b| !date_cmp(date,b).is_gt());
                        e["date"] = json!(date); e["precision"] = json!("day");
                        e["result"] = json!(if inside { "match" } else { "no_match" });
                        rejected |= !inside;
                    }
                }
                evidence.push(e);
            }
            row["filter_evidence"] = json!(evidence);
            if rejected { excluded += 1; }
            else if date.is_none() { unknown.push(row); }
            else { matches.push(row); }
        }
        json!({"filter_coverage":{"candidates":candidates,"matched":matches.len(),"unknown":unknown.len(),"excluded":excluded},"tickets":matches,"unknown_tickets":unknown,"misfiled":misfiled})
    }
}

#[cfg(not(feature = "code"))]
impl Filters {
    pub(super) fn parse(value: Option<&Value>) -> Result<Self, Value> {
        if value.is_none_or(|v| v.as_array().is_some_and(Vec::is_empty)) { return Ok(Self); }
        Err(error("unsupported_filter_feature", "declared creation-date filters require the code feature; the unfiltered ticket reader remains available"))
    }
    pub(super) fn apply(&self, rows: Vec<Value>, misfiled: &Value) -> Value {
        json!({"tickets":rows,"misfiled":misfiled})
    }
}
