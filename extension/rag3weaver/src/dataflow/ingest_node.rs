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
    records_json: String,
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
                let mut config = serde_json::json!({"entity":self.entity,"records_json":self.records_json});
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
        let mut catalog = catalog.lock().map_err(|e| e.to_string())?;
        // Two records of one identity are never merged in silence (30 November 2026).
        if !self.last_wins {
            let twice = catalog.duplicate_identities(&self.entity, &self.records).map_err(|e| e.to_string())?;
            if !twice.is_empty() {
                return Err(format!("IngestEntitiesNode: {}", crate::catalog::duplicates_refusal(&self.entity, &twice)));
            }
        }
        // Nor a value outside a closed vocabulary (30 November 2026).
        if !self.keep_unknown {
            let outside = catalog.values_outside_vocabulary(&self.entity, &self.records).map_err(|e| e.to_string())?;
            if !outside.is_empty() {
                return Err(format!("IngestEntitiesNode: {}", crate::catalog::vocabulary_refusal(&self.entity, &outside)));
            }
        }
        let result = catalog.ingest_entities(&self.entity, self.records.clone()).map_err(|e| e.to_string())?;
        if result.failed != 0 {
            return Err(format!(
                "IngestEntitiesNode: {} failed: {:?}",
                result.failed, result.warnings
            ));
        }
        ctx.metric("processed", result.processed as f64);
        ctx.trigger("done");
        Ok(())
    }
}

pub struct IngestEntitiesNodeFactory;
impl NodeFactory for IngestEntitiesNodeFactory {
    fn node_type(&self) -> &str {
        "IngestEntitiesNode"
    }
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let entity = config["entity"]
            .as_str()
            .ok_or("IngestEntitiesNode: entity missing")?;
        crate::schema::validate_identifier(entity, "entity").map_err(|e| e.to_string())?;
        let records_json = config["records_json"]
            .as_str()
            .ok_or("IngestEntitiesNode: records_json missing")?;
        let records: Vec<BTreeMap<String, CypherValue>> =
            serde_json::from_str(records_json).map_err(|e| e.to_string())?;
        if serde_json::to_value(&records)
            .map_err(|e| e.to_string())?
            .to_string()
            != records_json
        {
            return Err("IngestEntitiesNode: records_json must be canonical, complete JSON".into());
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
            records_json: records_json.into(),
            records,
            last_wins,
            keep_unknown,
        }))
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "IngestEntitiesNode".into(),
            description: "Ingest complete records through the catalog's declared derivation and index pipeline".into(),
            inputs: vec![PortDef::value("trigger", PortType::Empty, false)],
            outputs: vec![PortDef::value("done", PortType::Empty, false)],
            config_params: [
                ("entity", "Declared source entity"),
                ("records_json", "Complete array of record objects, persisted with the graph"),
            ].into_iter().map(|(name, description)| ConfigParam {
                name:name.into(), description:description.into(), param_type:ConfigParamType::String,
                required:true, default:None, choices:None, json_schema:None,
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
