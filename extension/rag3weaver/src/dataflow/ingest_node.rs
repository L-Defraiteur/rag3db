//! A declarative call to the catalog's complete ingestion pipeline.
//! Records are configuration, so graph/checkpoint persistence owns their bytes.
use super::{
    node::{Node, NodeContext},
    node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema},
    port::{PortDef, PortType},
};
use crate::{connection::CypherValue, Catalog};
use std::{
    any::Any,
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

pub struct IngestEntitiesNode {
    name: String,
    entity: String,
    /// The records given in the configuration, persisted with the graph; absent when they come by the `records`
    /// input (30 November 2026).
    records_json: Option<String>,
    records: Vec<BTreeMap<String, CypherValue>>,
    /// Two records of one identity: refused (the default), or the last one wins (`on_duplicate: "last"`).
    last_wins: bool,
    /// A value outside a field's closed vocabulary: refused (the default), or written as it is
    /// (`on_unknown_value: "keep"`).
    keep_unknown: bool,
}
impl Node for IngestEntitiesNode {
    fn name(&self) -> &str {
        &self.name
    }
    fn node_type(&self) -> &str {
        "IngestEntitiesNode"
    }
    fn inputs(&self) -> Vec<PortDef> {
        IngestEntitiesNodeFactory.schema().inputs
    }
    fn outputs(&self) -> Vec<PortDef> {
        IngestEntitiesNodeFactory.schema().outputs
    }
    fn node_config(&self) -> Option<Box<dyn Any + Send>> {
        Some(Box::new(
            // The choices only when they are not the default: a persisted graph keeps its bytes.
            {
                let mut config = serde_json::json!({"entity":self.entity});
                if let Some(records_json) = &self.records_json {
                    config["records_json"] = records_json.clone().into();
                }
                if self.last_wins {
                    config["on_duplicate"] = "last".into();
                }
                if self.keep_unknown {
                    config["on_unknown_value"] = "keep".into();
                }
                config
            },
        ))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let catalog = ctx
            .service::<Arc<Mutex<Catalog>>>("catalog")
            .cloned()
            .ok_or("IngestEntitiesNode: catalog service missing")?;
        // **The records by a port** (30 November 2026): wired, the `records` input stands for `records_json`.
        let records: Vec<BTreeMap<String, CypherValue>> = match ctx.input("records") {
            Some(v) => {
                let json = v.downcast::<serde_json::Value>().ok_or("IngestEntitiesNode: records input requires a JSON array of record objects")?;
                serde_json::from_value(json.clone()).map_err(|e| format!("IngestEntitiesNode: records input is not an array of record objects: {e}"))?
            }
            None if self.records_json.is_some() => self.records.clone(),
            None => return Err("IngestEntitiesNode: no records — wire the records input or give records_json".into()),
        };
        let mut catalog = catalog.lock().map_err(|e| e.to_string())?;
        // Two records of one identity are never merged in silence (30 November 2026).
        if !self.last_wins {
            let twice = catalog.duplicate_identities(&self.entity, &records).map_err(|e| e.to_string())?;
            if !twice.is_empty() {
                return Err(format!("IngestEntitiesNode: {}", crate::catalog::duplicates_refusal(&self.entity, &twice)));
            }
        }
        // Nor a value outside a closed vocabulary (30 November 2026).
        if !self.keep_unknown {
            let outside = catalog.values_outside_vocabulary(&self.entity, &records).map_err(|e| e.to_string())?;
            if !outside.is_empty() {
                return Err(format!("IngestEntitiesNode: {}", crate::catalog::vocabulary_refusal(&self.entity, &outside)));
            }
        }
        let ingested = records.clone();
        let result = catalog.ingest_entities(&self.entity, records).map_err(|e| e.to_string())?;
        if result.failed != 0 {
            return Err(format!(
                "IngestEntitiesNode: {} failed: {:?}",
                result.failed, result.warnings
            ));
        }
        ctx.metric("processed", result.processed as f64);
        // **The links by a relation's matching key** (brick 7f, 1 December 2026): each declared relation with a
        // `match` that has this entity at one end links the records just written; the report says it.
        let mut links = serde_json::Map::new();
        if let Some(relations) = ctx.service::<std::collections::HashMap<String, crate::backend::BackendRelation>>(crate::backend::RELATION_POLICIES_SERVICE) {
            let mut named: Vec<(&String, &crate::backend::BackendRelation)> = relations.iter().filter(|(_, r)| r.matching.is_some()).collect();
            named.sort_by_key(|(n, _)| n.as_str());
            for (name, r) in named {
                let m = r.matching.as_ref().unwrap();
                for (end, is_from) in [(&r.def.from, true), (&r.def.to, false)] {
                    if end != &self.entity {
                        continue;
                    }
                    let said = catalog
                        .link_by_match(name, &r.def.from, &r.def.to, &m.from, &m.to, &ingested, is_from)
                        .map_err(|e| format!("IngestEntitiesNode: the links of {name}: {e}"))?;
                    links.insert(name.clone(), said);
                }
            }
        }
        ctx.set_output("report", super::port::PortValue::new(serde_json::json!({ "entity": self.entity, "processed": result.processed, "links": links })));
        ctx.trigger("done");
        Ok(())
    }
}

pub struct IngestEntitiesNodeFactory;
impl NodeFactory for IngestEntitiesNodeFactory {
    // It writes records.
    fn dry_run(&self, _config: &serde_json::Value) -> crate::dataflow::node_registry::DryRun {
        crate::dataflow::node_registry::DryRun::Effect("write")
    }
    fn node_type(&self) -> &str {
        "IngestEntitiesNode"
    }
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let entity = config["entity"]
            .as_str()
            .ok_or("IngestEntitiesNode: entity missing")?;
        crate::schema::validate_identifier(entity, "entity").map_err(|e| e.to_string())?;
        // Absent when the records come by the `records` input; the run says it when neither is given.
        let records_json = match config.get("records_json").filter(|v| !v.is_null()) {
            Some(v) => Some(v.as_str().ok_or("IngestEntitiesNode: records_json must be a string")?),
            None => None,
        };
        let records: Vec<BTreeMap<String, CypherValue>> = match records_json {
            Some(text) => serde_json::from_str(text).map_err(|e| e.to_string())?,
            None => Vec::new(),
        };
        if let Some(text) = records_json {
            if serde_json::to_value(&records).map_err(|e| e.to_string())?.to_string() != text {
                return Err("IngestEntitiesNode: records_json must be canonical, complete JSON".into());
            }
        }
        let last_wins = match config.get("on_duplicate").and_then(|v| v.as_str()).unwrap_or("refuse") {
            "refuse" => false,
            "last" => true,
            other => return Err(format!("IngestEntitiesNode: on_duplicate is refuse or last, not « {other} »")),
        };
        let keep_unknown = match config.get("on_unknown_value").and_then(|v| v.as_str()).unwrap_or("refuse") {
            "refuse" => false,
            "keep" => true,
            other => return Err(format!("IngestEntitiesNode: on_unknown_value is refuse or keep, not « {other} »")),
        };
        Ok(Box::new(IngestEntitiesNode {
            name: name.into(),
            entity: entity.into(),
            records_json: records_json.map(str::to_string),
            records,
            last_wins,
            keep_unknown,
        }))
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "IngestEntitiesNode".into(),
            description: "Ingest complete records through the catalog's declared derivation and index pipeline".into(),
            inputs: vec![
                PortDef::value("trigger", PortType::Empty, false),
                // The records by a port: a JSON array of record objects, standing for records_json when wired.
                PortDef::value("records", PortType::Any, false),
            ],
            outputs: vec![
                PortDef::value("done", PortType::Empty, false),
                // What was written, and the links a relation's matching key made (brick 7f).
                PortDef::value("report", PortType::Map, false),
            ],
            config_params: [
                ("entity", "Declared source entity", true),
                ("records_json", "Complete array of record objects, persisted with the graph; absent when the records input is wired", false),
            ].into_iter().map(|(name, description, required)| ConfigParam {
                name:name.into(), description:description.into(), param_type:ConfigParamType::String,
                required, default:None, choices:None, json_schema:None,
            }).chain(std::iter::once(ConfigParam {
                name: "on_duplicate".into(),
                description: "two records of one identity: refuse (the default, saying them) or last (the last one wins)".into(),
                param_type: ConfigParamType::String,
                required: false,
                default: Some(serde_json::json!("refuse")),
                choices: None,
                json_schema: None,
            })).chain(std::iter::once(ConfigParam {
                name: "on_unknown_value".into(),
                description: "a value outside a field's closed vocabulary: refuse (the default, saying it) or keep (written as it is)".into(),
                param_type: ConfigParamType::String,
                required: false,
                default: Some(serde_json::json!("refuse")),
                choices: None,
                json_schema: None,
            })).collect(),
        }
    }
}
