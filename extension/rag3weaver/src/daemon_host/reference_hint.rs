//! **A result that gives a reference proposes its probable actions** (the catalog's rule, 5 December 2026: « un résultat
//! qui rend une référence propose déjà ses une ou deux actions probables, en une ligne »). The step's façade completes
//! a tool result `{ref, format}` with a one-line `hint`, composed from two declared tables: the menu of its kind
//! (`teammate/menus/<genre>.json`, archi's form: `actions.<name>.{tool, bind, when}`, plus `probable`) and the hint's text
//! (`teammate/reference_hint.json`, with the names of the two generic reference tools). Both are the person's copy over
//! the shipped one. No menu for the kind: no hint — the façade never invents an action.

use serde_json::{json, Value};
use std::path::Path;

/// The result `content` of a tool, completed with its hint when it gives a reference whose kind has a menu; `None` when
/// there is nothing to add (not JSON, no `ref`, a hint already there, no menu for the kind, or no probable action offered
/// in the object's state with a tool of the catalog). `tools` is the task's catalog: each tool's name and its schema.
pub(crate) fn complete(content: &str, config: Option<&Path>, tools: &[(String, Value)]) -> Option<String> {
    let mut result: Value = serde_json::from_str(content).ok()?;
    let reference = result["ref"].as_str()?.to_string();
    if result.get("hint").is_some() {
        return None;
    }
    let read = |name: &str| crate::dataflow::table_node::read_table(name, config).ok().map(|(v, _)| v);
    let menu = read(&format!("teammate/menus/{}.json", genre_of(&reference)?))?;
    let text = read("teammate/reference_hint.json")?;
    // The object's state, as labels: a file's format (the result says it; the `file` resolver says the same).
    let labels: Vec<String> = result["format"].as_str().map(|f| vec![f.to_string()]).unwrap_or_default();
    let hint = compose(&reference, &result, &labels, &menu, &text, tools)?;
    result["hint"] = json!(hint);
    Some(result.to_string())
}

/// The kind of a reference, as the menus are named (archi's note 05-show-menu-et-act): `file:…` → `file`, `#cmd-N` →
/// `command`, `output:…` → `output`. A kind is lower-case letters only.
fn genre_of(reference: &str) -> Option<String> {
    if reference.starts_with('#') {
        return Some("command".into());
    }
    let (genre, _) = reference.split_once(':')?;
    (!genre.is_empty() && genre.chars().all(|c| c.is_ascii_lowercase())).then(|| genre.to_string())
}

/// The hint's line: the reference, the menu's probable actions (two at most) offered in the object's state and whose
/// tool is in the catalog, each with an example of its arguments, and the menu tool for the rest.
fn compose(reference: &str, result: &Value, labels: &[String], menu: &Value, text: &Value, tools: &[(String, Value)]) -> Option<String> {
    let (show_menu, act) = (text["tools"]["show_menu"].as_str()?, text["tools"]["act"].as_str()?);
    let actions = menu["actions"].as_object()?;
    let written: Vec<String> = menu["probable"]
        .as_array()?
        .iter()
        .filter_map(|p| p.as_str())
        .filter_map(|name| actions.get(name).map(|a| (name, a)))
        .filter(|(_, a)| a["when"].as_array().is_none_or(|w| w.iter().any(|l| l.as_str().is_some_and(|l| labels.iter().any(|x| x == l)))))
        .filter_map(|(name, a)| tools.iter().find(|(t, _)| Some(t.as_str()) == a["tool"].as_str()).map(|(_, schema)| (name, a, schema)))
        .take(2)
        .map(|(name, a, schema)| {
            text["action"]
                .as_str()
                .unwrap_or("{act} {name}")
                .replace("{label}", a["label"].as_str().unwrap_or(name))
                .replace("{act}", act)
                .replace("{name}", name)
                .replace("{args}", &example_args(schema, &a["bind"], result).to_string())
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

/// An example of an action's arguments: each required parameter of its tool's schema that the reference does not bind,
/// valued by the result when it lists candidates (`sheets` for `sheet`: its first one), else `"…"` — never invented.
fn example_args(schema: &Value, bind: &Value, result: &Value) -> Value {
    let mut args = serde_json::Map::new();
    for p in schema["required"].as_array().into_iter().flatten().filter_map(|p| p.as_str()) {
        if bind.get(p).is_some() {
            continue;
        }
        let candidate = result[format!("{p}s").as_str()].as_array().and_then(|a| a.first()).cloned();
        args.insert(p.to_string(), candidate.unwrap_or_else(|| json!("…")));
    }
    Value::Object(args)
}

#[cfg(test)]
#[path = "reference_hint_tests.rs"]
mod tests;
