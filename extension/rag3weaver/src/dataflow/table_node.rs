//! **`ReadTableNode`: a declared table, by its name** (the vehicle catalogue, 29 November 2026). A data template — a
//! JSON file of rules, of patterns, of thresholds — is given to the graph by its name under `templates/`; the user's
//! own copy, `<config>/templates/<name>`, takes the shipped one's place, without recompiling. A name, not a path: no
//! `..`, no root, a `.json` only.

use serde_json::Value;

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType, PortValue};

/// The service that gives the user's configuration folder (a `PathBuf`); without it, the user's own folder.
pub const USER_CONFIG_SERVICE: &str = "user_config_dir";

pub struct ReadTableNode {
    name: String,
    config: Value,
    table: String,
}

fn outputs() -> Vec<PortDef> {
    vec![PortDef::value("table", PortType::Any, false)]
}

impl Node for ReadTableNode {
    fn node_type(&self) -> &'static str {
        "ReadTableNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn outputs(&self) -> Vec<PortDef> {
        outputs()
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let config = match ctx.service::<std::path::PathBuf>(USER_CONFIG_SERVICE) {
            Some(dir) => Some(dir.clone()),
            None => crate::code_tree::Roots::of_user().ok().map(|r| r.config),
        };
        let backend = ctx.service::<std::path::PathBuf>(BACKEND_DIR_SERVICE).cloned();
        let (table, whence) = read_table_in(&self.table, backend.as_deref(), config.as_deref())?;
        ctx.info(&format!("ReadTableNode: {} ({whence})", self.table));
        ctx.set_output("table", PortValue::new(table));
        Ok(())
    }
}

/// The service that gives the folder of the backend a graph runs in (a `PathBuf`), for its own tables.
pub const BACKEND_DIR_SERVICE: &str = "backend_dir";

/// [`read_table`], the backend's own tables first (`<backend>/tables/<name>`, versioned with the backend: what its
/// graphs learn, 29 November 2026); `backend` when it came from there.
pub fn read_table_in(name: &str, backend: Option<&std::path::Path>, config: Option<&std::path::Path>) -> Result<(Value, &'static str), String> {
    check_name(name)?;
    if let Some(own) = backend.map(|b| b.join("tables").join(name)) {
        match std::fs::read(&own) {
            Ok(text) => return serde_json::from_slice::<Value>(&text).map(|v| (v, "backend")).map_err(|e| format!("ReadTableNode: « {name} » (the backend's) is not JSON: {e}")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("ReadTableNode: {}: {e}", own.display())),
        }
    }
    read_table(name, config)
}

/// **A name a graph may read**: a table's name ([`check_name`]), flat or under a prefix of the declared table
/// `dataflow/readable_tables.json` — templates/ also holds templates/secrets/, which no table names.
pub fn readable_name(name: &str) -> Result<(), String> {
    check_name(name)?;
    let Some((first, _)) = name.split_once('/') else { return Ok(()) };
    let config = crate::code_tree::Roots::of_user().ok().map(|r| r.config);
    let prefixes: Vec<String> = read_table("dataflow/readable_tables.json", config.as_deref())
        .ok()
        .and_then(|(v, _)| v["prefixes"].as_array().map(|a| a.iter().filter_map(|p| p.as_str().map(str::to_string)).collect()))
        .unwrap_or_default();
    if prefixes.iter().any(|p| p == first) {
        return Ok(());
    }
    Err(format!(
        "ReadTableNode: « {name} » is not a readable table — a flat name, or under one of the prefixes of dataflow/readable_tables.json ({})",
        prefixes.join(", ")
    ))
}

/// A table's name: under `templates/` or `tables/`, ending in `.json`, without `..` or a root.
fn check_name(name: &str) -> Result<(), String> {
    let path = std::path::Path::new(name);
    let plain = !name.contains('\\')
        && path.extension().is_some_and(|e| e == "json")
        && path.components().all(|c| matches!(c, std::path::Component::Normal(_)));
    if !plain {
        return Err(format!("ReadTableNode: « {name} » is not a table's name — a name under templates/, ending in .json, without .. or a root"));
    }
    Ok(())
}

/// **The table `name`**: the user's copy under `<config>/templates/` first, then the shipped one; with where it came
/// from (`user` or `shipped`).
pub fn read_table(name: &str, config: Option<&std::path::Path>) -> Result<(Value, &'static str), String> {
    check_name(name)?;
    let parse = |text: &[u8], whence: &str| serde_json::from_slice::<Value>(text).map_err(|e| format!("ReadTableNode: « {name} » ({whence}) is not JSON: {e}"));
    if let Some(copy) = config.map(|c| c.join("templates").join(name)) {
        match std::fs::read(&copy) {
            Ok(text) => return parse(&text, "the user's copy").map(|v| (v, "user")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("ReadTableNode: {}: {e}", copy.display())),
        }
    }
    let shipped = crate::builtin_templates::get(name).ok_or_else(|| format!("ReadTableNode: no table named « {name} », neither the user's copy nor a shipped one"))?;
    parse(shipped, "shipped").map(|v| (v, "shipped"))
}

pub struct ReadTableNodeFactory;

impl NodeFactory for ReadTableNodeFactory {
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        let table = match config.get("name") {
            Some(Value::String(s)) if !s.is_empty() => s.clone(),
            _ => return Err("ReadTableNode: `name` (the table's name under templates/, such as catalog/catalog_rules.json) is required".into()),
        };
        readable_name(&table)?;
        Ok(Box::new(ReadTableNode { name: name.to_string(), config: config.clone(), table }))
    }
    fn node_type(&self) -> &str {
        "ReadTableNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "ReadTableNode".into(),
            description: "A declared table (a JSON data template) by its name under templates/: the user's own copy, \
                          <config>/templates/<name>, takes the shipped one's place, without recompiling. A name, not a path."
                .into(),
            inputs: vec![],
            outputs: outputs(),
            config_params: vec![ConfigParam {
                name: "name".into(),
                param_type: ConfigParamType::String,
                required: true,
                default: None,
                description: "the table's name under templates/, such as catalog/catalog_rules.json".into(),
                choices: None,
                json_schema: None,
            }],
        }
    }
}

#[cfg(test)]
mod tests;
