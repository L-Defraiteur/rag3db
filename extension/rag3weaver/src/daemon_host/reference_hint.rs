//! **A result that gives a reference proposes its probable actions** (the catalog's rule, 5 December 2026: « un résultat
//! qui rend une référence propose déjà ses une ou deux actions probables, en une ligne »). The step's façade completes
//! a tool result `{ref, format}` with a one-line `hint`, composed from two declared tables: the menu of its kind
//! (`teammate/menus/document-<format>.json`: `actions[].name`, `actions[].schema`, `probable`) and the hint's text
//! (`teammate/reference_hint.json`, with the names of the two generic reference tools). Both are the person's copy over
//! the shipped one. No menu for the kind: no hint — the façade never invents an action.

use serde_json::{json, Value};
use std::path::Path;

/// The result `content` of a tool, completed with its hint when it gives a reference of a kind that has a menu; `None`
/// when there is nothing to add (not JSON, no `ref`/`format`, a hint already there, or no menu for the kind).
pub(crate) fn complete(content: &str, config: Option<&Path>) -> Option<String> {
    let mut result: Value = serde_json::from_str(content).ok()?;
    let reference = result["ref"].as_str()?.to_string();
    let format = result["format"].as_str()?.to_string();
    if result.get("hint").is_some() || !format.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    let read = |name: &str| crate::dataflow::table_node::read_table(name, config).ok().map(|(v, _)| v);
    let menu = read(&format!("teammate/menus/document-{format}.json"))?;
    let text = read("teammate/reference_hint.json")?;
    let hint = compose(&reference, &result, &menu, &text)?;
    result["hint"] = json!(hint);
    Some(result.to_string())
}

/// The hint's line: the reference, the menu's probable actions (two at most) with an example of their arguments, and
/// the menu tool for the rest.
fn compose(reference: &str, result: &Value, menu: &Value, text: &Value) -> Option<String> {
    let (show_menu, act) = (text["tools"]["show_menu"].as_str()?, text["tools"]["act"].as_str()?);
    let actions = menu["actions"].as_array()?;
    let written: Vec<String> = menu["probable"]
        .as_array()?
        .iter()
        .filter_map(|p| p.as_str())
        .filter_map(|p| actions.iter().find(|a| a["name"] == p))
        .take(2)
        .map(|a| {
            let name = a["name"].as_str().unwrap_or_default();
            text["action"]
                .as_str()
                .unwrap_or("{act} {name}")
                .replace("{label}", a["label"].as_str().unwrap_or(name))
                .replace("{act}", act)
                .replace("{name}", name)
                .replace("{args}", &example_args(&a["schema"], result).to_string())
                .replace("{ref}", reference)
        })
        .collect();
    if written.is_empty() {
        return None;
    }
    let line = text["line"]
        .as_str()?
        .replace("{actions}", &written.join(text["separator"].as_str().unwrap_or(", or ")))
        .replace("{show_menu}", show_menu)
        .replace("{act}", act)
        .replace("{ref}", reference);
    Some(line.replace('\n', " "))
}

/// An example of an action's arguments: each required property of its schema, valued by the result when it lists
/// candidates (`sheets` for `sheet`: its first one), else `"…"` — the façade never invents a value.
fn example_args(schema: &Value, result: &Value) -> Value {
    let mut args = serde_json::Map::new();
    for p in schema["required"].as_array().into_iter().flatten().filter_map(|p| p.as_str()) {
        let candidate = result[format!("{p}s").as_str()].as_array().and_then(|a| a.first()).cloned();
        args.insert(p.to_string(), candidate.unwrap_or_else(|| json!("…")));
    }
    Value::Object(args)
}

#[cfg(test)]
#[path = "reference_hint_tests.rs"]
mod tests;
