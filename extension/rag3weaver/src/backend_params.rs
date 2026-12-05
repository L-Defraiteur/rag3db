//! **The parameters of a base** (5 December 2026, c7 and embarquement for nect4r: a tenant's currency, chosen at its
//! birth, while every tenant shares one template; to serve tomorrow a time zone, a language, units).
//!
//! A template declares them in its manifest, `"params": {"currency": {"type": "string", "required": true, "description":
//! "…"}}` (a type among string, integer, number and boolean; a `default` when optional). A base gets their values at
//! its birth: at the opening ([`crate::backend::PreparedBackend::load_with_params`]), or written in its own manifest,
//! `"param_values": {"currency": "EUR"}`; two different values for one parameter are refused. A declaration of an
//! entity or a relation, and the JSON Schema of an entity, refer to one by `{"param": "<name>"}`, resolved at the loading:
//! the persisted configuration holds the value, never the reference. At the first opening the values are frozen in the
//! base; a later opening with another value is refused, naming the parameter and both values: a change is a declared
//! evolution, not a reopening.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The types a parameter is declared with.
const TYPES: [&str; 4] = ["string", "integer", "number", "boolean"];

/// A declared parameter.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ParamDecl {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
    #[serde(default)]
    pub description: String,
}

fn of_type(v: &Value, kind: &str) -> bool {
    match kind {
        "string" => v.is_string(),
        "integer" => v.is_i64() || v.is_u64(),
        "number" => v.is_number(),
        "boolean" => v.is_boolean(),
        _ => false,
    }
}

/// **Resolves the parameters of a manifest** (its raw JSON, entity files merged): the values from the opening, else from
/// its `param_values`, else their default; each checked against its declaration; then every `{"param": …}` of its
/// entities and relations replaced by its value. The resolved values are written back in `param_values`.
pub fn resolve(manifest: &mut Value, given: &Map<String, Value>) -> Result<(), String> {
    let decls: BTreeMap<String, ParamDecl> = match manifest.get("params") {
        None | Some(Value::Null) => BTreeMap::new(),
        Some(p) => serde_json::from_value(p.clone()).map_err(|e| format!("params: {e} (each is {{type, required, default, description}})"))?,
    };
    for (name, d) in &decls {
        if !TYPES.contains(&d.kind.as_str()) {
            return Err(format!("the parameter « {name} » is declared of type « {} »: {}", d.kind, TYPES.join(", ")));
        }
        if let Some(v) = d.default.as_ref().filter(|v| !of_type(v, &d.kind)) {
            return Err(format!("the default of the parameter « {name} » is not a {}: {v}", d.kind));
        }
    }
    let written = manifest.get("param_values").and_then(Value::as_object).cloned().unwrap_or_default();
    let declared = || decls.keys().cloned().collect::<Vec<_>>().join(", ");
    for (source, values) in [("the opening", given), ("the manifest's param_values", &written)] {
        if let Some(k) = values.keys().find(|k| !decls.contains_key(*k)) {
            return Err(format!("{source} gives the parameter « {k} », which this template does not declare (declared: {})", declared()));
        }
    }
    let mut values = Map::new();
    for (name, d) in &decls {
        let v = match (given.get(name), written.get(name)) {
            (Some(a), Some(b)) if a != b => {
                return Err(format!("the parameter « {name} » is {b} in the manifest and {a} at the opening: give one value"));
            }
            (Some(a), _) | (None, Some(a)) => a.clone(),
            (None, None) => match &d.default {
                Some(x) => x.clone(),
                None if d.required => {
                    return Err(format!("the parameter « {name} » is required ({}) and has no value: give it at the opening or in param_values", d.description));
                }
                None => continue,
            },
        };
        if !of_type(&v, &d.kind) {
            return Err(format!("the parameter « {name} » is a {}, not {v}", d.kind));
        }
        values.insert(name.clone(), v);
    }
    if !decls.is_empty() || !written.is_empty() {
        manifest["param_values"] = Value::Object(values.clone());
    }
    for key in ["entities", "relations"] {
        if let Some(m) = manifest.get_mut(key) {
            substitute(m, &values, &decls.keys().cloned().collect::<Vec<_>>(), key)?;
        }
    }
    Ok(())
}

/// Replaces every `{"param": "<name>"}` under `v` by the parameter's value (null when it is optional and has none); a
/// name the template does not declare is refused with where it stands (`at`).
pub fn substitute(v: &mut Value, values: &Map<String, Value>, declared: &[String], at: &str) -> Result<(), String> {
    match v {
        Value::Object(o) if o.len() == 1 && o.get("param").is_some_and(Value::is_string) => {
            let name = o["param"].as_str().unwrap_or_default().to_string();
            if !declared.contains(&name) {
                return Err(format!("{at} refers to the parameter « {name} », which this template does not declare (declared: {})", declared.join(", ")));
            }
            *v = values.get(&name).cloned().unwrap_or(Value::Null);
        }
        Value::Object(o) => {
            for (k, x) in o.iter_mut() {
                substitute(x, values, declared, &format!("{at}.{k}"))?;
            }
        }
        Value::Array(a) => {
            for (i, x) in a.iter_mut().enumerate() {
                substitute(x, values, declared, &format!("{at}[{i}]"))?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// The key under which a base keeps a parameter's value, frozen at its first opening.
pub(crate) fn meta_key(name: &str) -> String {
    format!("backend_param:{name}")
}

/// **Freezes the values in the base**: written at the first opening; at a later one, a value that differs is refused.
pub(crate) fn freeze(cat: &crate::catalog::Catalog, values: &Map<String, Value>) -> Result<(), String> {
    for (name, v) in values {
        let now = v.to_string();
        match cat.read_meta_key(&meta_key(name)).map_err(|e| e.to_string())? {
            None => cat.persist_meta_key(&meta_key(name), &now).map_err(|e| e.to_string())?,
            Some(was) if was != now => {
                return Err(format!(
                    "the parameter « {name} » of this base was {was} at its birth, and is {now} now: a base keeps its parameters; a change is a declared evolution"
                ));
            }
            Some(_) => {}
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "backend_params_tests.rs"]
mod tests;
