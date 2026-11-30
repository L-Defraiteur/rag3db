//! **`ReadTableNode`: a declared table, by its name** (the vehicle catalogue, 29 November 2026). A data template — a
//! JSON file of rules, of patterns, of thresholds — is given to the graph by its name under `templates/`; the user's
//! own copy, `<config>/templates/<name>`, takes the shipped one's place, without recompiling. A name, not a path: no
//! `..`, no root, a `.json` only.

use serde_json::Value;

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{take_or_clone, PortDef, PortType, PortValue};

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

/// **A writing a graph prepares**, declared by the host when the call has returned (`declare_set`), all or nothing with
/// its result: a call that fails declares nothing.
#[derive(Debug, Clone)]
pub struct PendingDeclaration {
    /// Under the backend's folder: `tables/<name>`.
    pub path: String,
    pub text: String,
    pub reason: String,
}

/// The writings a call's graphs prepare, which the host declares at its end.
pub type PendingDeclarations = std::sync::Arc<std::sync::Mutex<Vec<PendingDeclaration>>>;

/// The service of the writings a call prepares (a [`PendingDeclarations`]); a graph that runs outside a backend's call
/// has none.
pub const PENDING_DECLARATIONS_SERVICE: &str = "pending_declarations";

/// **`WriteTableNode`: a table a graph declares in its backend** (the catalogue's accepted synonyms, 29 November 2026).
/// Its input `table`, as JSON, is prepared for `tables/<name>`; the host declares it at the end of the call. A tool
/// that holds it declares `declare_tables`; a table past `max_bytes` (`dataflow/declared_tables.json`) is refused by
/// its name.
pub struct WriteTableNode {
    name: String,
    config: Value,
    table: String,
    reason: String,
}

fn write_inputs() -> Vec<PortDef> {
    vec![PortDef::value("table", PortType::Any, true)]
}

fn write_outputs() -> Vec<PortDef> {
    vec![PortDef::value("pending", PortType::Map, false)]
}

impl Node for WriteTableNode {
    fn node_type(&self) -> &'static str {
        "WriteTableNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn inputs(&self) -> Vec<PortDef> {
        write_inputs()
    }
    fn outputs(&self) -> Vec<PortDef> {
        write_outputs()
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let pending = ctx
            .service::<PendingDeclarations>(PENDING_DECLARATIONS_SERVICE)
            .cloned()
            .ok_or("WriteTableNode: no backend to declare into — this graph runs outside a backend's call")?;
        let table = ctx.take_input("table").and_then(take_or_clone::<Value>).ok_or("WriteTableNode: the input `table` is missing")?;
        let text = serde_json::to_string_pretty(&table).map_err(|e| e.to_string())?;
        let backend = ctx.service::<std::path::PathBuf>(BACKEND_DIR_SERVICE).cloned();
        let config = crate::code_tree::Roots::of_user().ok().map(|r| r.config);
        let most = read_table_in("dataflow/declared_tables.json", backend.as_deref(), config.as_deref())
            .ok()
            .and_then(|(v, _)| v["max_bytes"].as_u64())
            .unwrap_or(1 << 20) as usize;
        if text.len() > most {
            return Err(format!(
                "WriteTableNode: « {} » is {} bytes, past the most a declared table may hold ({most}, dataflow/declared_tables.json)",
                self.table,
                text.len()
            ));
        }
        let path = format!("tables/{}", self.table);
        pending.lock().unwrap_or_else(|p| p.into_inner()).push(PendingDeclaration { path: path.clone(), text, reason: self.reason.clone() });
        ctx.set_output("pending", PortValue::new(serde_json::json!({ "path": path, "reason": self.reason })));
        Ok(())
    }
}

pub struct WriteTableNodeFactory;

impl NodeFactory for WriteTableNodeFactory {
    // It writes a table.
    fn dry_run(&self, _config: &serde_json::Value) -> crate::dataflow::node_registry::DryRun {
        crate::dataflow::node_registry::DryRun::Effect("write")
    }
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        let table = config.get("name").and_then(Value::as_str).filter(|s| !s.is_empty()).ok_or("WriteTableNode: `name` (the table's name under tables/) is required")?.to_string();
        check_name(&table)?;
        let reason = config.get("reason").and_then(Value::as_str).filter(|s| !s.trim().is_empty()).ok_or("WriteTableNode: `reason` (why it is declared, in its commit) is required")?.to_string();
        Ok(Box::new(WriteTableNode { name: name.to_string(), config: config.clone(), table, reason }))
    }
    fn node_type(&self) -> &str {
        "WriteTableNode"
    }
    fn schema(&self) -> NodeSchema {
        let param = |name: &'static str, description: &'static str| ConfigParam {
            name: name.into(),
            param_type: ConfigParamType::String,
            required: true,
            default: None,
            description: description.into(),
            choices: None,
            json_schema: None,
        };
        NodeSchema {
            node_type: "WriteTableNode".into(),
            description: "Declares a table in its backend: `table` (JSON) written as tables/<name> when the call has \
                          returned, committed with `reason`; a call that fails declares nothing. The tool declares \
                          declare_tables; a table past dataflow/declared_tables.json's max_bytes is refused."
                .into(),
            inputs: write_inputs(),
            outputs: write_outputs(),
            config_params: vec![param("name", "the table's name under tables/, ending in .json"), param("reason", "why it is declared, in its commit")],
        }
    }
}

#[cfg(test)]
mod tests;
