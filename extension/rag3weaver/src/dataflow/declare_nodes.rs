//! **An agent declares an entity or a relation by a graph** (the catalogue's bricks 7c and 7e, 1 December 2026).
//! `DeclareEntityNode` writes `entities/<name>.json` — and its schema under `schemas/` when given inline — and registers the
//! entity at once; `DeclareRelationNode` writes `relations/<name>.json` and registers the relation. An evolution keeps
//! what is written ([`crate::entity_evolution`]): a loss on an entity with records, or on a relation with links, is
//! refused with the count. An entity or a relation the manifest declares is not the agent's to redeclare. Played dry,
//! the stand-in says what would be declared, or the refusal it would meet ([`plan`]).

use std::path::Path;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, DryRun, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType, PortValue};
use crate::Catalog;

/// What a declaration declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Entity,
    Relation,
}

impl Kind {
    pub fn of(node_type: &str) -> Option<Kind> {
        match node_type {
            "DeclareEntityNode" => Some(Kind::Entity),
            "DeclareRelationNode" => Some(Kind::Relation),
            _ => None,
        }
    }
    fn node_type(self) -> &'static str {
        match self {
            Kind::Entity => "DeclareEntityNode",
            Kind::Relation => "DeclareRelationNode",
        }
    }
    fn folder(self) -> &'static str {
        match self {
            Kind::Entity => "entities",
            Kind::Relation => "relations",
        }
    }
    fn what(self) -> &'static str {
        match self {
            Kind::Entity => "entity",
            Kind::Relation => "relation",
        }
    }
}

/// **An entity's config as the backend will load it**: its `config`, with every field of its schema the config does not
/// name — the schema inline, or the path of a schema under the backend's folder — as a backend that loads an entity's
/// file adds them (2 December 2026: declared with its config alone, a property only the schema gives had no column until
/// the backend reopened). A field typed one way by the config and another by the schema is refused, as at loading.
pub fn entity_config(dir: &Path, name: &str, declaration: &Value) -> Result<crate::config::EntityConfig, String> {
    let mut config: crate::config::EntityConfig =
        serde_json::from_value(declaration["config"].clone()).map_err(|e| format!("{}: its config: {e}", Kind::Entity.node_type()))?;
    let schema = match &declaration["schema"] {
        Value::Object(_) => declaration["schema"].clone(),
        Value::String(path) => {
            let at = dir.join(path);
            let text = std::fs::read_to_string(&at).map_err(|e| format!("{name}: its schema {}: {e}", at.display()))?;
            serde_json::from_str(&text).map_err(|e| format!("{name}: its schema {}: {e}", at.display()))?
        }
        _ => return Ok(config),
    };
    let mapping = crate::json_schema::JsonSchemaMapping::from_schema(&schema).map_err(|e| format!("{name}: its schema: {e}"))?;
    for (field, declared) in &config.fields {
        if let Some(mapped) = mapping.fields.get(field) {
            if mapped.field_type != declared.field_type {
                return Err(format!("{name}.{field}: typed one way by its config, another by its schema"));
            }
        }
    }
    for (field, definition) in mapping.fields {
        config.fields.entry(field).or_insert(definition);
    }
    Ok(config)
}

/// **What a declaration would do**, writing nothing: the changes it says, or its refusal.
pub fn plan(kind: Kind, dir: &Path, catalog: &Catalog, name: &str, declaration: &Value) -> Result<Vec<String>, String> {
    crate::schema::validate_identifier(name, kind.what()).map_err(|e| e.to_string())?;
    let own_file = dir.join(kind.folder()).join(format!("{name}.json")).is_file();
    match kind {
        Kind::Entity => {
            let config = entity_config(dir, name, declaration)?;
            config.validate()?;
            match catalog.entity_config(name).cloned() {
                None => Ok(vec![format!("the entity « {name} » is created")]),
                Some(_) if !own_file => Err(format!(
                    "the entity « {name} » is declared by the manifest: an agent evolves only the entities of their own file, entities/<name>.json"
                )),
                Some(old) => {
                    let records = catalog.count(name).map_err(|e| format!("the records of « {name} » cannot be counted: {e}"))? as u64;
                    crate::entity_evolution::check_evolution(name, &old, &config, records)
                }
            }
        }
        Kind::Relation => {
            let new: crate::backend::BackendRelation =
                serde_json::from_value(declaration.clone()).map_err(|e| format!("{}: its declaration: {e}", kind.node_type()))?;
            for (end, entity) in [("from", &new.def.from), ("to", &new.def.to)] {
                if catalog.entity_config(entity).is_none() {
                    return Err(format!("relation « {name} »: its {end} « {entity} » is not an entity of this backend"));
                }
            }
            if let Some(m) = &new.matching {
                for (end, entity, field) in [("from", &new.def.from, &m.from), ("to", &new.def.to, &m.to)] {
                    if !catalog.entity_config(entity).is_some_and(|c| c.fields.contains_key(field)) {
                        return Err(format!("relation « {name} »: its match {end} « {field} » is not a field of {entity}"));
                    }
                }
            }
            if own_file {
                let text = std::fs::read_to_string(dir.join(kind.folder()).join(format!("{name}.json"))).map_err(|e| e.to_string())?;
                let old: crate::backend::BackendRelation = serde_json::from_str(&text).map_err(|e| e.to_string())?;
                let links = catalog.count_links(name).map_err(|e| format!("the links of « {name} » cannot be counted: {e}"))? as u64;
                crate::entity_evolution::check_relation_evolution(name, &old, &new, links)
            } else if catalog.has_relation(name) {
                Err(format!("the relation « {name} » is declared by the manifest: an agent evolves only the relations of their own file, relations/<name>.json"))
            } else {
                Ok(vec![format!("the relation « {name} » is created, from {} to {}", new.def.from, new.def.to)])
            }
        }
    }
}

/// **The declaration made**: its plan first; then its file written (and an inline schema beside it), and the entity or
/// the relation registered at once.
pub fn declare(kind: Kind, dir: &Path, catalog: &mut Catalog, name: &str, declaration: &Value) -> Result<Value, String> {
    let changes = plan(kind, dir, catalog, name, declaration)?;
    let folder = dir.join(kind.folder());
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut written = declaration.clone();
    // An inline schema goes to `schemas/<name>.json`, where a backend keeps its schemas: never among the entities.
    if kind == Kind::Entity && declaration["schema"].is_object() {
        let schemas = dir.join("schemas");
        std::fs::create_dir_all(&schemas).map_err(|e| format!("{}: {e}", schemas.display()))?;
        let schema = schemas.join(format!("{name}.json"));
        std::fs::write(&schema, serde_json::to_string_pretty(&declaration["schema"]).map_err(|e| e.to_string())? + "\n").map_err(|e| format!("{}: {e}", schema.display()))?;
        written["schema"] = json!(format!("schemas/{name}.json"));
    }
    let file = folder.join(format!("{name}.json"));
    std::fs::write(&file, serde_json::to_string_pretty(&written).map_err(|e| e.to_string())? + "\n").map_err(|e| format!("{}: {e}", file.display()))?;
    match kind {
        Kind::Entity => {
            catalog.register_entity(name, entity_config(dir, name, declaration)?).map_err(|e| e.to_string())?;
        }
        Kind::Relation => {
            let r: crate::backend::BackendRelation = serde_json::from_value(declaration.clone()).map_err(|e| e.to_string())?;
            catalog.register_relation_with(name, &r.def.from, &r.def.to, r.def.properties.clone().unwrap_or_default()).map_err(|e| e.to_string())?;
        }
    }
    Ok(json!({ "declared": name, "file": format!("{}/{name}.json", kind.folder()), "changes": changes }))
}

struct DeclareNode {
    name: String,
    kind: Kind,
    declared: String,
    declaration: Option<Value>,
}

impl Node for DeclareNode {
    fn name(&self) -> &str {
        &self.name
    }
    fn node_type(&self) -> &str {
        self.kind.node_type()
    }
    fn inputs(&self) -> Vec<PortDef> {
        schema_of(self.kind).inputs
    }
    fn outputs(&self) -> Vec<PortDef> {
        schema_of(self.kind).outputs
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        let mut c = json!({ "name": self.declared });
        if let Some(d) = &self.declaration {
            c["declaration"] = d.clone();
        }
        Some(Box::new(c))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let kind = self.kind;
        let declaration = match ctx.input("declaration") {
            Some(v) => v.downcast::<Value>().cloned().ok_or_else(|| format!("{}: the declaration input is JSON", kind.node_type()))?,
            None => self.declaration.clone().ok_or_else(|| format!("{}: no declaration — wire the declaration input or give it in the configuration", kind.node_type()))?,
        };
        let dir = ctx.service::<std::path::PathBuf>(super::table_node::BACKEND_DIR_SERVICE).cloned().ok_or_else(|| format!("{}: no backend folder", kind.node_type()))?;
        let catalog = ctx.service::<Arc<Mutex<Catalog>>>("catalog").cloned().ok_or_else(|| format!("{}: catalog service missing", kind.node_type()))?;
        let mut catalog = catalog.lock().map_err(|e| e.to_string())?;
        let done = declare(kind, &dir, &mut catalog, &self.declared, &declaration).map_err(|e| format!("{}: {e}", kind.node_type()))?;
        ctx.set_output("result", PortValue::new(done));
        Ok(())
    }
}

fn schema_of(kind: Kind) -> NodeSchema {
    let what = kind.what();
    NodeSchema {
        node_type: kind.node_type().into(),
        description: format!("Declares an {what} of this backend in its own file ({}/<name>.json) and registers it at once; an evolution with loss on an {what} that holds data is refused", kind.folder()).into(),
        inputs: vec![PortDef::value("trigger", PortType::Empty, false), PortDef::value("declaration", PortType::Any, false)],
        outputs: vec![PortDef::value("result", PortType::Map, false)],
        config_params: vec![
            ConfigParam { name: "name".into(), description: format!("The {what}'s name").into(), param_type: ConfigParamType::String, required: true, default: None, choices: None, json_schema: None },
            ConfigParam { name: "declaration".into(), description: format!("The {what}'s declaration, in the manifest's form, when not wired").into(), param_type: ConfigParamType::Json, required: false, default: None, choices: None, json_schema: None },
        ],
    }
}

pub struct DeclareNodeFactory(pub Kind);

impl NodeFactory for DeclareNodeFactory {
    fn node_type(&self) -> &str {
        self.0.node_type()
    }
    // It writes the backend's declarations.
    fn dry_run(&self, _config: &Value) -> DryRun {
        DryRun::Effect("write")
    }
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        let declared = config["name"].as_str().ok_or_else(|| format!("{}: name missing", self.0.node_type()))?.to_string();
        crate::schema::validate_identifier(&declared, self.0.what()).map_err(|e| e.to_string())?;
        Ok(Box::new(DeclareNode { name: name.into(), kind: self.0, declared, declaration: config.get("declaration").filter(|d| !d.is_null()).cloned() }))
    }
    fn schema(&self) -> NodeSchema {
        schema_of(self.0)
    }
}
