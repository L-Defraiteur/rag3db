//! **`ProfileColumnsNode`**: what each column of a table holds, over all its rows (the vehicle catalogue, 29 November
//! 2026). It describes, and decides nothing: how full the column is, its distinct values with their counts, the share
//! of unique values, a few examples, the kinds of origin, the links, and the shape of its numbers — the native ones,
//! and the texts that read as a number, by their shape (`12 500,50` → `99 999,99`) and the symbols around them.

use serde_json::{json, Map, Value};

use crate::dataflow::node::{Node, NodeContext};
use crate::dataflow::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use crate::dataflow::port::{PortDef, PortType, PortValue};

/// Profiles the columns of one sheet of a document (`ReadDocumentNode`), or of a table `{header, rows, links}`.
pub struct ProfileColumnsNode {
    name: String,
    config: Value,
    sheet: Option<String>,
    examples: usize,
    top: usize,
}

fn inputs() -> Vec<PortDef> {
    vec![PortDef::value("document", PortType::Map, true)]
}

fn outputs() -> Vec<PortDef> {
    vec![PortDef::value("profile", PortType::Map, false)]
}

impl Node for ProfileColumnsNode {
    fn node_type(&self) -> &'static str {
        "ProfileColumnsNode"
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
        let input = ctx.take_input("document").ok_or("ProfileColumnsNode: the input `document` is missing")?;
        let doc = input.downcast::<Value>().map(|v| (*v).clone()).ok_or("ProfileColumnsNode: `document` does not carry JSON")?;
        let (table, sheet) = match doc.get("sheets").and_then(Value::as_array) {
            Some(sheets) => {
                let found = match &self.sheet {
                    Some(n) => sheets.iter().find(|s| s["name"] == n.as_str()),
                    None => sheets.first(),
                };
                let Some(t) = found else {
                    let names: Vec<&str> = sheets.iter().filter_map(|s| s["name"].as_str()).collect();
                    return Err(format!("ProfileColumnsNode: no sheet {} in the document (its sheets: {})", self.sheet.as_deref().unwrap_or("at all"), names.join(", ")));
                };
                (t.clone(), t["name"].as_str().unwrap_or("").to_string())
            }
            None if doc.get("rows").is_some() => {
                let name = doc["name"].as_str().unwrap_or("table").to_string();
                (doc, name)
            }
            None => return Err("ProfileColumnsNode: `document` holds neither `sheets` (ReadDocumentNode) nor `rows` (a table)".into()),
        };
        let profile = profile_table(&table, &sheet, self.examples, self.top);
        ctx.info(&format!("ProfileColumnsNode: {} column(s) over {} row(s) of {sheet}", profile["columns"].as_array().map_or(0, Vec::len), profile["rows"]));
        ctx.set_output("profile", PortValue::new(profile));
        Ok(())
    }
}

pub struct ProfileColumnsNodeFactory;

fn count(config: &Value, key: &str, default: usize) -> Result<usize, String> {
    match config.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v.as_u64().map(|n| n as usize).ok_or_else(|| format!("ProfileColumnsNode: `{key}` is a count, not {v}")),
    }
}

fn param(name: &'static str, param_type: ConfigParamType, default: Option<Value>, description: &'static str) -> ConfigParam {
    ConfigParam { name: name.into(), param_type, required: false, default, description: description.into(), choices: None, json_schema: None }
}

impl NodeFactory for ProfileColumnsNodeFactory {
    // It computes a profile.
    fn dry_run(&self, _config: &serde_json::Value) -> crate::dataflow::node_registry::DryRun {
        crate::dataflow::node_registry::DryRun::Play
    }
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        let sheet = match config.get("sheet") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) => Some(s.clone()).filter(|s| !s.is_empty()),
            Some(v) => return Err(format!("ProfileColumnsNode: `sheet` is a sheet's name, not {v}")),
        };
        Ok(Box::new(ProfileColumnsNode {
            name: name.to_string(),
            config: config.clone(),
            sheet,
            examples: count(config, "examples", 5)?,
            top: count(config, "top", 20)?,
        }))
    }
    fn node_type(&self) -> &str {
        "ProfileColumnsNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "ProfileColumnsNode".into(),
            description: "What each column of a table holds, over all its rows: filled and empty, distinct values with \
                          their counts, the share of unique values, examples, kinds of origin, links, and the shape of \
                          its numbers (native, and texts that read as a number by their shape and the symbols around \
                          them). It describes; it decides nothing."
                .into(),
            inputs: inputs(),
            outputs: outputs(),
            config_params: vec![
                param("sheet", ConfigParamType::String, None, "the sheet to profile, by its name; by default the first"),
                param("examples", ConfigParamType::Int, Some(serde_json::json!(5)), "how many distinct examples per column"),
                param("top", ConfigParamType::Int, Some(serde_json::json!(20)), "how many distinct values, the most frequent first"),
            ],
        }
    }
}

/// The separators a number written as text may hold between its digits.
const SEPARATORS: [char; 6] = [' ', '.', ',', '\'', '\u{a0}', '\u{202f}'];

/// A text read as a number: its shape (each digit as `9`, separators as they are) and the symbols or words around it
/// (`€`, `€ TTC`, `env.`); `None` when it holds no digit, or something between its digits that is not a separator.
fn number_in_text(s: &str) -> Option<(String, String)> {
    let first = s.find(|c: char| c.is_ascii_digit())?;
    let last = s.rfind(|c: char| c.is_ascii_digit())?;
    let core = &s[first..=last];
    if !core.chars().all(|c| c.is_ascii_digit() || SEPARATORS.contains(&c)) {
        return None;
    }
    let shape: String = core.chars().map(|c| if c.is_ascii_digit() { '9' } else { c }).collect();
    let affix = [s[..first].trim(), s[last + 1..].trim()].into_iter().filter(|a| !a.is_empty()).collect::<Vec<_>>().join(" ");
    Some((shape, affix))
}

/// The kind of origin of a value of a row.
fn kind(v: &Value) -> &'static str {
    match v {
        Value::String(_) => "text",
        Value::Number(_) => "number",
        Value::Bool(_) => "bool",
        Value::Object(o) if o.contains_key("datetime") => "datetime",
        Value::Object(o) if o.contains_key("error") => "error",
        _ => "other",
    }
}

fn is_empty(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        _ => false,
    }
}

/// Counts in the order things were first seen; `sorted` gives them most frequent first, ties in that order.
#[derive(Default)]
struct Tally {
    keys: Vec<String>,
    values: Vec<Value>,
    counts: Vec<usize>,
}

impl Tally {
    fn add(&mut self, key: String, value: Value) {
        match self.keys.iter().position(|k| *k == key) {
            Some(i) => self.counts[i] += 1,
            None => {
                self.keys.push(key);
                self.values.push(value);
                self.counts.push(1);
            }
        }
    }
    fn sorted(&self, top: usize, name: &str) -> Vec<Value> {
        let mut order: Vec<usize> = (0..self.keys.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(self.counts[i]));
        order.into_iter().take(top).map(|i| json!({ (name): self.values[i], "count": self.counts[i] })).collect()
    }
}

/// **The profile of a table** `{header, rows, links}` named `sheet`: for each column, in the header's order (then the
/// columns only rows name), over all the rows.
/// The share of its filled values a column's main kind must cover, else it is `mixed` (`dataflow/profile_rules.json`).
fn mixed_below() -> f64 {
    const SHIPPED: &str = include_str!("../../../templates/dataflow/profile_rules.json");
    crate::dataflow::table_node::read_table("dataflow/profile_rules.json", None)
        .map(|(v, _)| v)
        .ok()
        .and_then(|v| v["mixed_below"].as_f64())
        .or_else(|| serde_json::from_str::<Value>(SHIPPED).ok().and_then(|v| v["mixed_below"].as_f64()))
        .unwrap_or(0.9)
}

pub fn profile_table(table: &Value, sheet: &str, examples: usize, top: usize) -> Value {
    let mixed_below = mixed_below();
    let rows: &[Value] = table["rows"].as_array().map_or(&[], Vec::as_slice);
    let links: &[Value] = table["links"].as_array().map_or(&[], Vec::as_slice);
    let mut names: Vec<String> = table["header"].as_array().into_iter().flatten().filter_map(|h| h.as_str().map(str::to_string)).collect();
    for r in rows {
        for k in r.as_object().into_iter().flat_map(Map::keys) {
            if !names.contains(k) {
                names.push(k.clone());
            }
        }
    }
    let columns: Vec<Value> = names
        .iter()
        .map(|name| {
            let (mut values, mut kinds, mut shapes, mut affixes) = (Tally::default(), Map::new(), Tally::default(), Tally::default());
            let (mut filled, mut native, mut text_numbers) = (0usize, 0usize, 0usize);
            for r in rows {
                let v = r.get(name);
                if is_empty(v) {
                    continue;
                }
                let v = v.cloned().unwrap_or_default();
                filled += 1;
                let k = kind(&v);
                let seen = kinds.get(k).and_then(Value::as_u64).unwrap_or(0);
                kinds.insert(k.to_string(), json!(seen + 1));
                match &v {
                    Value::Number(_) => native += 1,
                    Value::String(s) => {
                        if let Some((shape, affix)) = number_in_text(s) {
                            text_numbers += 1;
                            shapes.add(shape.clone(), json!(shape));
                            if !affix.is_empty() {
                                affixes.add(affix.clone(), json!(affix));
                            }
                        }
                    }
                    _ => {}
                }
                values.add(match &v {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                }, v);
            }
            let distinct = values.keys.len();
            let total = rows.len();
            let linked = links.iter().filter(|l| l.get(name).is_some()).count();
            let numbers = (native + text_numbers > 0).then(|| {
                json!({ "native": native, "text": text_numbers, "shapes": shapes.sorted(top, "shape"), "affixes": affixes.sorted(top, "affix") })
            });
            // **Its shares and its type** (1 December 2026): the kinds over all the rows — a number written as a text
            // counts as a number — and the kind that covers the declared share of the filled values, else `mixed`.
            let mut counts: Vec<(String, usize)> = Vec::new();
            for (k, n) in &kinds {
                let n = n.as_u64().unwrap_or(0) as usize;
                let (k, n) = match k.as_str() {
                    "text" => ("text".to_string(), n - text_numbers),
                    "number" => ("number".to_string(), n + text_numbers),
                    other => (other.to_string(), n),
                };
                match counts.iter_mut().find(|(c, _)| *c == k) {
                    Some((_, m)) => *m += n,
                    None => counts.push((k, n)),
                }
            }
            if text_numbers > 0 && !counts.iter().any(|(k, _)| k == "number") {
                counts.push(("number".into(), text_numbers));
            }
            counts.retain(|(_, n)| *n > 0);
            let share = |n: usize| if total == 0 { 0.0 } else { (n as f64 / total as f64 * 10_000.0).round() / 10_000.0 };
            let mut shares = Map::new();
            for (k, n) in &counts {
                shares.insert(k.clone(), json!(share(*n)));
            }
            if total > filled {
                shares.insert("empty".into(), json!(share(total - filled)));
            }
            let main = counts.iter().max_by_key(|(_, n)| *n);
            let column_type = match main {
                None => "empty".to_string(),
                Some((k, n)) if (*n as f64) >= mixed_below * filled as f64 => k.clone(),
                Some(_) => "mixed".to_string(),
            };
            json!({
                "name": name,
                "type": column_type,
                "shares": shares,
                "filled": filled,
                "empty": total - filled,
                "fill_rate": if total == 0 { 0.0 } else { filled as f64 / total as f64 },
                "distinct": distinct,
                "unique_share": if filled == 0 { 0.0 } else { distinct as f64 / filled as f64 },
                "values": values.sorted(top, "value"),
                "examples": values.values.iter().take(examples).cloned().collect::<Vec<_>>(),
                "kinds": kinds,
                "links": linked,
                "numbers": numbers,
            })
        })
        .collect();
    json!({ "sheet": sheet, "rows": rows.len(), "columns": columns })
}
