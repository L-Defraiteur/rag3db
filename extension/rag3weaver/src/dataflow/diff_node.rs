//! **`DiffNode`**: the plan between what is declared and what is read, pure. Each item is known by its **identity**
//! (one or several fields: `["type", "name"]` for a DNS record); only the fields the declaration gives are compared,
//! less the ignored ones; a field the host has and the declaration does not say is not managed.
//!
//! The plan lists each change (`added`, `changed`, `removed`) with its `before` and `after`, and carries a
//! **fingerprint**: the sha256 of the canonical plan. An application is accorded on that fingerprint, and on no other.
//! An item read but not declared is **left alone** unless `prune` says otherwise: a DNS plan never removes the records
//! nobody declared.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, DryRun, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType, PortValue};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    identity: Vec<String>,
    #[serde(default)]
    ignore: Vec<String>,
    #[serde(default)]
    prune: bool,
}

impl Config {
    fn parse(value: &Value) -> Result<Self, String> {
        let c: Self = serde_json::from_value(value.clone()).map_err(|e| format!("DiffNode configuration: {e}"))?;
        if c.identity.is_empty() || c.identity.iter().any(String::is_empty) {
            return Err("DiffNode: identity names one field or more".into());
        }
        Ok(c)
    }
}

fn key_of(item: &Value, identity: &[String], side: &str, index: usize) -> Result<String, String> {
    let o = item.as_object().ok_or_else(|| format!("DiffNode: {side} item {index} is not an object"))?;
    let parts = identity
        .iter()
        .map(|f| match o.get(f) {
            Some(Value::Null) | None => Err(format!("DiffNode: {side} item {index} has no {f}")),
            Some(Value::String(s)) => Ok(s.clone()),
            Some(v) => Ok(v.to_string()),
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(parts.join(" "))
}

fn index(items: &[Value], identity: &[String], side: &str) -> Result<BTreeMap<String, Value>, String> {
    let mut by_key = BTreeMap::new();
    for (i, item) in items.iter().enumerate() {
        let key = key_of(item, identity, side, i)?;
        if by_key.insert(key.clone(), item.clone()).is_some() {
            return Err(format!("DiffNode: two {side} items are « {key} »"));
        }
    }
    Ok(by_key)
}

/// The plan, and its fingerprint: the sha256 of its canonical JSON (keys sorted, changes by key).
pub fn plan(desired: &[Value], current: &[Value], identity: &[String], ignore: &[String], prune: bool) -> Result<Value, String> {
    let wanted = index(desired, identity, "declared")?;
    let read = index(current, identity, "read")?;
    let mut changes = Vec::new();
    for (key, want) in &wanted {
        match read.get(key) {
            None => changes.push(json!({"kind": "added", "key": key, "before": Value::Null, "after": want})),
            Some(have) => {
                let w = want.as_object().cloned().unwrap_or_default();
                let fields: Vec<String> = w
                    .iter()
                    .filter(|(f, _)| !ignore.contains(f) && !identity.contains(f))
                    .filter(|(f, v)| have.get(f.as_str()) != Some(*v))
                    .map(|(f, _)| f.clone())
                    .collect();
                if !fields.is_empty() {
                    let before: Map<String, Value> = fields.iter().map(|f| (f.clone(), have.get(f.as_str()).cloned().unwrap_or(Value::Null))).collect();
                    let after: Map<String, Value> = fields.iter().map(|f| (f.clone(), w[f].clone())).collect();
                    changes.push(json!({"kind": "changed", "key": key, "fields": fields, "before": before, "after": after, "current": have}));
                }
            }
        }
    }
    if prune {
        for (key, have) in &read {
            if !wanted.contains_key(key) {
                changes.push(json!({"kind": "removed", "key": key, "before": have, "after": Value::Null}));
            }
        }
    }
    changes.sort_by(|a, b| a["key"].as_str().cmp(&b["key"].as_str()).then(a["kind"].as_str().cmp(&b["kind"].as_str())));
    let fingerprint = hex(&Sha256::digest(serde_json::to_string(&changes).map_err(|e| e.to_string())?.as_bytes()));
    Ok(json!({"changes": changes, "fingerprint": fingerprint, "nothing_to_do": changes.is_empty()}))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn list(ctx: &NodeContext, port: &str) -> Result<Vec<Value>, String> {
    match ctx.input(port).and_then(|v| v.downcast::<Value>()) {
        Some(Value::Array(a)) => Ok(a.clone()),
        Some(Value::Null) | None => Ok(vec![]),
        Some(_) => Err(format!("DiffNode: {port} is not a list")),
    }
}

pub struct DiffNode {
    name: String,
    config: Value,
}

impl Node for DiffNode {
    fn node_type(&self) -> &str {
        "DiffNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn inputs(&self) -> Vec<PortDef> {
        DiffNodeFactory.schema().inputs
    }
    fn outputs(&self) -> Vec<PortDef> {
        DiffNodeFactory.schema().outputs
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let c = Config::parse(&self.config)?;
        let plan = plan(&list(ctx, "desired")?, &list(ctx, "current")?, &c.identity, &c.ignore, c.prune)?;
        ctx.set_output("plan", PortValue::new(plan));
        Ok(())
    }
}

pub struct DiffNodeFactory;

impl NodeFactory for DiffNodeFactory {
    fn node_type(&self) -> &'static str {
        "DiffNode"
    }
    /// Pure: it only compares what it is given.
    fn dry_run(&self, _: &Value) -> DryRun {
        DryRun::Play
    }
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        Config::parse(config)?;
        Ok(Box::new(DiffNode { name: name.into(), config: config.clone() }))
    }
    fn schema(&self) -> NodeSchema {
        let param = |name: &'static str, param_type, required, description: &'static str| ConfigParam {
            name: name.into(),
            param_type,
            required,
            description: description.into(),
            default: None,
            choices: None,
            json_schema: None,
        };
        NodeSchema {
            node_type: "DiffNode".into(),
            description: "The plan between declared and read items, by identity, with its fingerprint.".into(),
            inputs: vec![PortDef::value("desired", PortType::Any, false), PortDef::value("current", PortType::Any, false)],
            outputs: vec![PortDef::value("plan", PortType::Map, false)],
            config_params: vec![
                param("identity", ConfigParamType::List, true, "The fields that make an item itself (type, name)."),
                param("ignore", ConfigParamType::List, false, "Fields never compared (id, created_on)."),
                param("prune", ConfigParamType::Bool, false, "Plan the removal of read items nobody declared (false)."),
            ],
        }
    }
}

#[cfg(test)]
#[path = "diff_node_tests.rs"]
mod tests;
