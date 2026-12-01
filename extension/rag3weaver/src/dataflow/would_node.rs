//! **The stand-in of a node with an effect, in a dry run** (the catalogue's brick 10b, 30 November 2026). A graph
//! played dry keeps the ports of each node that writes, runs a command, calls the network or asks a human, but puts
//! this node in its place: it notes what it received and what it would have done, and emits only its triggers. A node
//! that waited for a value from it is skipped.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::{json, Value};

use super::node::{Node, NodeContext};
use super::node_registry::{DryRun, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType};
use crate::connection::CypherValue;
use crate::Catalog;

/// The node type of the stand-in.
pub const WOULD_NODE: &str = "WouldNode";

/// What the stand-ins of a run noted, by run.
fn reports() -> &'static Mutex<HashMap<String, Vec<Value>>> {
    static REPORTS: OnceLock<Mutex<HashMap<String, Vec<Value>>>> = OnceLock::new();
    REPORTS.get_or_init(Default::default)
}

/// What the stand-ins of `run` would have done, taken once.
pub fn take_report(run: &str) -> Vec<Value> {
    reports().lock().map(|mut r| r.remove(run).unwrap_or_default()).unwrap_or_default()
}

/// A fresh name for a dry run.
pub fn new_run() -> String {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    format!("dry-{}-{}", std::process::id(), NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
}

/// The configuration of a stand-in for `node_type`, keeping its ports.
pub fn stand_in_config(node_type: &str, config: &Value, effect: &str, run: &str, schema: &NodeSchema) -> Value {
    let ports = |ports: &[PortDef]| -> Value { ports.iter().map(|p| json!({"name": p.name, "type": p.port_type, "required": p.required})).collect() };
    json!({"of": node_type, "config": config, "effect": effect, "run": run, "inputs": ports(&schema.inputs), "outputs": ports(&schema.outputs)})
}

fn ports_of(config: &Value, key: &str) -> Vec<PortDef> {
    config[key]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| {
            let port_type: PortType = serde_json::from_value(p["type"].clone()).ok()?;
            Some(PortDef::value(p["name"].as_str()?.to_string(), port_type, p["required"].as_bool().unwrap_or(false)))
        })
        .collect()
}

struct WouldNode {
    name: String,
    config: Value,
}

impl Node for WouldNode {
    fn name(&self) -> &str {
        &self.name
    }
    fn node_type(&self) -> &str {
        WOULD_NODE
    }
    fn inputs(&self) -> Vec<PortDef> {
        ports_of(&self.config, "inputs")
    }
    fn outputs(&self) -> Vec<PortDef> {
        ports_of(&self.config, "outputs")
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let of = self.config["of"].as_str().unwrap_or_default().to_string();
        let mut received = serde_json::Map::new();
        for p in self.inputs() {
            if let Some(v) = ctx.input(&p.name) {
                received.insert(p.name.to_string(), v.downcast::<Value>().cloned().unwrap_or_else(|| json!("(a value that is not JSON)")));
            }
        }
        let detail = match of.as_str() {
            "IngestEntitiesNode" => ingest_detail(ctx, &self.config["config"], received.get("records")),
            "DeclareEntityNode" | "DeclareRelationNode" => declare_detail(ctx, &of, &self.config["config"], received.get("declaration")),
            // A PDF: rendered in memory, nothing written; the pages and the size it would have written (30 November 2026).
            // A spreadsheet: the table checked, nothing written; its columns and first rows (1 December 2026).
            #[cfg(all(feature = "documents", feature = "code"))]
            "WriteSpreadsheetNode" => {
                let access = ctx
                    .service::<Arc<crate::code_tools::RootPolicy>>(crate::code_tools::FILE_ACCESS_SERVICE)
                    .cloned()
                    .unwrap_or_else(|| Arc::new(crate::code_tools::RootPolicy::closed()));
                crate::dataflow::document_nodes::write_spreadsheet::dry_detail(&access, &self.config["config"], received.get("table"))
            }
            #[cfg(all(feature = "documents", feature = "code", feature = "pdf"))]
            "RenderPdfNode" => {
                let access = ctx
                    .service::<Arc<crate::code_tools::RootPolicy>>(crate::code_tools::FILE_ACCESS_SERVICE)
                    .cloned()
                    .unwrap_or_else(|| Arc::new(crate::code_tools::RootPolicy::closed()));
                crate::dataflow::document_nodes::render_pdf::dry_detail(&access, &self.config["config"], received.get("data"))
            }
            _ => json!({"config": self.config["config"], "inputs": received}),
        };
        let run = self.config["run"].as_str().unwrap_or_default().to_string();
        if let Ok(mut r) = reports().lock() {
            r.entry(run).or_default().push(json!({"node": self.name, "node_type": of, "effect": self.config["effect"], "detail": detail}));
        }
        for p in self.outputs().into_iter().filter(|p| p.port_type == PortType::Empty) {
            ctx.trigger(&p.name);
        }
        Ok(())
    }
}

/// What an ingestion would have written: its entity, how many records, the first three, and the refusals it would
/// have met (two records of one identity, a value outside a closed vocabulary).
fn ingest_detail(ctx: &NodeContext, config: &Value, records: Option<&Value>) -> Value {
    let entity = config["entity"].as_str().unwrap_or_default();
    let records: Value = match records {
        Some(r) => r.clone(),
        None => config["records_json"].as_str().and_then(|t| serde_json::from_str(t).ok()).unwrap_or(Value::Null),
    };
    let count = records.as_array().map_or(0, Vec::len);
    let first: Vec<Value> = records.as_array().map(|a| a.iter().take(3).cloned().collect()).unwrap_or_default();
    let mut refusals = Vec::new();
    let rows: Result<Vec<BTreeMap<String, CypherValue>>, _> = serde_json::from_value(records.clone());
    match (rows, ctx.service::<Arc<Mutex<Catalog>>>("catalog")) {
        (Err(e), _) => refusals.push(format!("the records are not an array of record objects: {e}")),
        (Ok(rows), Some(catalog)) => {
            if let Ok(catalog) = catalog.lock() {
                if config["on_duplicate"].as_str() != Some("last") {
                    match catalog.duplicate_identities(entity, &rows) {
                        Ok(twice) if !twice.is_empty() => refusals.push(crate::catalog::duplicates_refusal(entity, &twice)),
                        Err(e) => refusals.push(e.to_string()),
                        _ => {}
                    }
                }
                if config["on_unknown_value"].as_str() != Some("keep") {
                    match catalog.values_outside_vocabulary(entity, &rows) {
                        Ok(outside) if !outside.is_empty() => refusals.push(crate::catalog::vocabulary_refusal(entity, &outside)),
                        Err(e) => refusals.push(e.to_string()),
                        _ => {}
                    }
                }
            }
        }
        (Ok(_), None) => refusals.push("no catalog to check the records against".into()),
    }
    json!({"entity": entity, "records": count, "first": first, "refusals": refusals})
}

/// What a declaration would declare, or the refusal it would meet ([`super::declare_nodes::plan`]).
fn declare_detail(ctx: &NodeContext, of: &str, config: &Value, declaration: Option<&Value>) -> Value {
    let name = config["name"].as_str().unwrap_or_default();
    let declaration = declaration.cloned().unwrap_or_else(|| config["declaration"].clone());
    let (Some(kind), Some(dir), Some(catalog)) = (
        super::declare_nodes::Kind::of(of),
        ctx.service::<std::path::PathBuf>(super::table_node::BACKEND_DIR_SERVICE),
        ctx.service::<Arc<Mutex<Catalog>>>("catalog"),
    ) else {
        return json!({"name": name, "refusal": "no backend folder or catalog to check the declaration against"});
    };
    let Ok(catalog) = catalog.lock() else { return json!({"name": name, "refusal": "the catalog is poisoned"}) };
    match super::declare_nodes::plan(kind, dir, &catalog, name, &declaration) {
        Ok(changes) => json!({"name": name, "changes": changes}),
        Err(e) => json!({"name": name, "refusal": e}),
    }
}

pub struct WouldNodeFactory;

impl NodeFactory for WouldNodeFactory {
    fn node_type(&self) -> &str {
        WOULD_NODE
    }
    // It writes nothing: it notes.
    fn snapshot_safe(&self, _config: &Value) -> bool {
        true
    }
    fn dry_run(&self, _config: &Value) -> DryRun {
        DryRun::Play
    }
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        Ok(Box::new(WouldNode { name: name.into(), config: config.clone() }))
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: WOULD_NODE.into(),
            description: "In a dry run, stands in for a node with an effect: keeps its ports, notes what it would have done, emits only its triggers".into(),
            inputs: vec![],
            outputs: vec![],
            config_params: vec![],
        }
    }
    fn schema_for(&self, config: &Value) -> NodeSchema {
        NodeSchema { inputs: ports_of(config, "inputs"), outputs: ports_of(config, "outputs"), ..self.schema() }
    }
}
