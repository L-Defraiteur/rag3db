//! Built-in node factories for the NodeRegistry.
//!
//! - Macro-generated factories for simple/named nodes
//! - Manual factories for nodes with config params
//! - `register_builtins()` populates a registry with all 28 node types

use crate::named_factory;

use super::node_registry::{
    Choices,
    ConfigParam, ConfigParamType, NodeFactory, NodeRegistry, NodeSchema,
};
use super::port::{PortDef, PortType};
use super::search_nodes::{
    ComposeNode, FetchRelatedNode, GroupFrameNode, KBQuerySourceNode,
};
use super::generic_search_nodes::{
    SearchSourceNode, VectorSearchNode, BM25SearchNode,
    SparseSearchNode, FuseResultsNode, RerankNode, ResolveParentNode, PaginateNode,
};
use super::record_nodes::{
    ChunkRecordNode, DeleteRecordNode, EmbedNode, FlushNode, SparseCommitNode, InsertRecordNode,
    LinkRecordNode, MarquerDecoupeNode, RechunkDeleteNode, UpdateRecordNode,
};
use super::migration_nodes::{CypherNodeFactory, ValidateNodeFactory};

use crate::search_strategy::ExpansionDirection;

// ─── Macro-generated factories (simple_factory!) ────────────────────────────

named_factory!(
    ComposeNodeFactory,
    ComposeNode,
    "ComposeNode",
    "Attaches fetched children to root results",
    &[
        PortDef::value("results", PortType::Results, true),
        PortDef::value("children", PortType::Children, false),
        // Le parent de chaque résultat, pour la vue par parent (`GroupFrameNode`).
        PortDef::value("frames", PortType::Children, false),
    ],
    &[PortDef::value("results", PortType::Results, false)],
    lecture,
);

named_factory!(
    GroupFrameNodeFactory,
    GroupFrameNode,
    "GroupFrameNode",
    "Le parent de chaque résultat, selon le group_by déclaré par son entité — pour l'encadrer au rendu",
    &[PortDef::value("results", PortType::Results, true)],
    &[PortDef::value("frames", PortType::Children, false)],
    lecture,
);

// ─── Macro-generated factories (named_factory!) ─────────────────────────────

/// Factory for FieldWeightNode (config: field, weights, default, default_weights).
pub struct FieldWeightNodeFactory;

impl NodeFactory for FieldWeightNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(
        &self,
        name: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        let mut node = super::field_weight::FieldWeightNode::new(name);
        let field = config.get("field").and_then(|v| v.as_str());
        let default = match config.get("default") {
            Some(v) => v.as_f64().ok_or("FieldWeightNode: 'default' must be a number")?,
            None => 1.0,
        };
        // Une table de poids : objet JSON {"valeur": w} ou chaîne "valeur:w,…",
        // les mêmes deux formes que les poids de fusion.
        let table = |v: &serde_json::Value, key: &str| -> Result<std::collections::BTreeMap<String, f64>, String> {
            let mut m = std::collections::BTreeMap::new();
            match v {
                serde_json::Value::Object(o) => {
                    for (k, w) in o {
                        m.insert(
                            k.clone(),
                            w.as_f64().ok_or_else(|| format!("FieldWeightNode: weight of '{k}' must be a number"))?,
                        );
                    }
                }
                serde_json::Value::String(s) => {
                    for part in s.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                        let (k, w) = part
                            .split_once(':')
                            .ok_or_else(|| format!("FieldWeightNode: {key} entry '{part}' must be 'value:weight'"))?;
                        m.insert(
                            k.trim().to_string(),
                            w.trim().parse().map_err(|_| format!("FieldWeightNode: weight of '{k}' must be a number"))?,
                        );
                    }
                }
                _ => return Err(format!("FieldWeightNode: '{key}' must be an object or 'value:weight,…'")),
            }
            Ok(m)
        };
        if let Some(w) = config.get("weights") {
            let field = field.ok_or("FieldWeightNode: 'weights' requires 'field'")?;
            node = node.with_choice(crate::search::FieldWeight {
                field: field.to_string(),
                weights: table(w, "weights")?,
                default,
            });
        }
        if let Some(w) = config.get("default_weights") {
            let field = field.ok_or("FieldWeightNode: 'default_weights' requires 'field'")?;
            node = node.with_fallback(crate::search::FieldWeight {
                field: field.to_string(),
                weights: table(w, "default_weights")?,
                default,
            });
        }
        Ok(Box::new(node))
    }

    fn node_type(&self) -> &'static str {
        "FieldWeightNode"
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "FieldWeightNode".into(),
            description: "Reweighs results by a field's value (a weight, never a filter); \
                          'weights' is a graph CHOICE (beats the entity), 'default_weights' \
                          a template DEFAULT (only when nobody declares)".into(),
            inputs: vec![
                PortDef::value("results", PortType::Results, true),
                PortDef::value("query", PortType::Query, false),
            ],
            outputs: vec![
                PortDef::value("results", PortType::Results, false),
                PortDef::value("meta", PortType::Meta, false),
            ],
            config_params: vec![
                ConfigParam {
                    name: "field".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: None,
                    description: "The result-data field whose value picks the weight".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "weights".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: None,
                    description: "Graph CHOICE: 'value:weight,…' (beats the entity's declaration)".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "default_weights".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: None,
                    description: "Template DEFAULT: 'value:weight,…' (applies only when nobody declares)".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "default".into(),
                    param_type: ConfigParamType::Float,
                    required: false,
                    default: Some(serde_json::json!(1.0)),
                    description: "Weight of a value missing from the table (1.0 = neutral)".into(),
                    choices: None,
                    json_schema: None,
                },
            ],
        }
    }
}

named_factory!(
    InsertRecordNodeFactory,
    InsertRecordNode,
    "InsertRecordNode",
    "UNWIND MERGE on _uuid from Vec<EntityRecord>",
    &[
        PortDef::value("entities", PortType::Entities, true),
        PortDef::value("trigger", PortType::Empty, false),
    ],
    &[
        PortDef::value("done", PortType::Empty, false),
        PortDef::value("inserted", PortType::Entities, false),
    ],
);

named_factory!(
    DeriveNodeFactory,
    super::derive_nodes::DeriveNode,
    "DeriveNode",
    "Rend les lignes d'une entité dérivée depuis sa racine et ses voisines, par gabarit",
    &[
        PortDef::value("derivations", PortType::Derivations, true),
        PortDef::value("trigger", PortType::Empty, false),
    ],
    &[
        PortDef::value("done", PortType::Empty, false),
        PortDef::value("entities", PortType::Entities, false),
        PortDef::value("relations", PortType::Relations, false),
    ],
);

named_factory!(
    LinkRecordNodeFactory,
    LinkRecordNode,
    "LinkRecordNode",
    "UNWIND MATCH+MERGE from Vec<RelationRecord>",
    &[
        PortDef::value("relations", PortType::Relations, true),
        PortDef::value("trigger", PortType::Empty, false),
    ],
    &[PortDef::value("done", PortType::Empty, false)],
);

named_factory!(
    ChunkRecordNodeFactory,
    ChunkRecordNode,
    "ChunkRecordNode",
    "Parallel chunking for simple entities, outputs chunk entities + links",
    &[
        PortDef::value("entities", PortType::Entities, true),
        PortDef::value("trigger", PortType::Empty, false),
    ],
    &[
        PortDef::value("done", PortType::Empty, false),
        PortDef::value("chunks", PortType::Entities, false),
        PortDef::value("chunk_links", PortType::Relations, false),
        // Les parents, pour `MarquerDecoupeNode`.
        PortDef::value("parents", PortType::Entities, false),
    ],
);

named_factory!(
    MarquerDecoupeNodeFactory,
    MarquerDecoupeNode,
    "MarquerDecoupeNode",
    "Pose _chunked_hash = _content_hash sur les parents dont les chunks viennent d'être posés",
    &[
        PortDef::value("entities", PortType::Entities, true),
        PortDef::value("trigger", PortType::Empty, false),
    ],
    &[
        PortDef::value("done", PortType::Empty, false),
    ],
);

named_factory!(
    DeleteRecordNodeFactory,
    DeleteRecordNode,
    "DeleteRecordNode",
    "Batch cascade-delete entities + chunks from Vec<DeleteRecord>",
    &[
        PortDef::value("deletes", PortType::Deletes, true),
        PortDef::value("trigger", PortType::Empty, false),
    ],
    &[
        PortDef::value("done", PortType::Empty, false),
    ],
);

named_factory!(
    UpdateRecordNodeFactory,
    UpdateRecordNode,
    "UpdateRecordNode",
    "Batch field update + change detection from Vec<UpdateRecord>",
    &[
        PortDef::value("updates", PortType::Updates, true),
        PortDef::value("trigger", PortType::Empty, false),
    ],
    &[
        PortDef::value("done", PortType::Empty, false),
        PortDef::value("rechunk_entities", PortType::Entities, false),
    ],
);

named_factory!(
    RechunkDeleteNodeFactory,
    RechunkDeleteNode,
    "RechunkDeleteNode",
    "Delete old chunks before re-chunking",
    &[
        PortDef::value("entities", PortType::Entities, true),
    ],
    &[
        PortDef::value("entities", PortType::Entities, false),
    ],
);

/// Factory for FlushNode (config: table or tables).
pub struct FlushNodeFactory;

impl NodeFactory for FlushNodeFactory {
    fn create(
        &self,
        name: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        let tables = if let Some(arr) = config.get("tables").and_then(|v| v.as_array()) {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        } else if let Some(t) = config.get("table").and_then(|v| v.as_str()) {
            vec![t.to_string()]
        } else {
            return Err("FlushNode: missing 'table' or 'tables' config".to_string());
        };
        Ok(Box::new(FlushNode::new(name, tables)))
    }

    fn node_type(&self) -> &'static str {
        "FlushNode"
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "FlushNode".into(),
            description: "Flush Lucivy FTS indexes for configured tables".into(),
            config_params: vec![
                ConfigParam {
                    name: "table".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: None,
                    description: "Single table name to flush".into(),
                    choices: None,
                    json_schema: None,
                },
            ],
            inputs: vec![PortDef::value("trigger", PortType::Empty, false)],
            outputs: vec![PortDef::value("done", PortType::Empty, false)],
        }
    }
}

/// Factory for SparseCommitNode (config: table or tables).
pub struct SparseCommitNodeFactory;

impl NodeFactory for SparseCommitNodeFactory {
    fn create(
        &self,
        name: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        let tables = if let Some(arr) = config.get("tables").and_then(|v| v.as_array()) {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        } else if let Some(t) = config.get("table").and_then(|v| v.as_str()) {
            vec![t.to_string()]
        } else {
            return Err("SparseCommitNode: missing 'table' or 'tables' config".to_string());
        };
        Ok(Box::new(SparseCommitNode::new(name, tables)))
    }

    fn node_type(&self) -> &'static str {
        "SparseCommitNode"
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "SparseCommitNode".into(),
            description: "Commit dirty sparse vector indexes for configured tables".into(),
            config_params: vec![
                ConfigParam {
                    name: "table".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: None,
                    description: "Single table name to commit".into(),
                    choices: None,
                    json_schema: None,
                },
            ],
            inputs: vec![PortDef::value("trigger", PortType::Empty, false)],
            outputs: vec![PortDef::value("done", PortType::Empty, false)],
        }
    }
}

// ─── Manual factories ───────────────────────────────────────────────────────

/// Factory for KBQuerySourceNode (config: kb_name, query, options).
///
/// Note: KBQuerySourceNode is typically created directly by catalog code,
/// not from registry config. This factory exists for completeness/introspection.
pub struct KBQuerySourceNodeFactory;

impl NodeFactory for KBQuerySourceNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(
        &self,
        name: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        let kb_name = config
            .get("kb_name")
            .and_then(|v| v.as_str())
            .ok_or("KBQuerySourceNode: missing 'kb_name' config")?;
        let query = config
            .get("query")
            .and_then(|v| v.as_str())
            .ok_or("KBQuerySourceNode: missing 'query' config")?;
        let options: crate::search::SearchOptions = if let Some(opts) = config.get("options") {
            serde_json::from_value(opts.clone())
                .map_err(|e| format!("KBQuerySourceNode: invalid 'options': {e}"))?
        } else {
            crate::search::SearchOptions::default()
        };
        Ok(Box::new(KBQuerySourceNode::named(name, kb_name, query, &options)))
    }

    fn node_type(&self) -> &'static str {
        "KBQuerySourceNode"
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "KBQuerySourceNode".into(),
            description: "Emits search query + options".into(),
            inputs: vec![],
            outputs: vec![PortDef::value("query", PortType::Query, false)],
            config_params: vec![
                ConfigParam {
                    name: "kb_name".into(),
                    param_type: ConfigParamType::String,
                    required: true,
                    default: None,
                    description: "Knowledge base name".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "query".into(),
                    param_type: ConfigParamType::String,
                    required: true,
                    default: None,
                    description: "Search query text".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "options".into(),
                    param_type: ConfigParamType::Json,
                    required: false,
                    default: None,
                    description: "SearchOptions as JSON".into(),
                    choices: None,
                    json_schema: None,
                },
            ],
        }
    }
}

/// Factory for FetchRelatedNode (config: relation, direction, limit, source_entity).
pub struct FetchRelatedNodeFactory;

impl NodeFactory for FetchRelatedNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(
        &self,
        name: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        let relation = config
            .get("relation")
            .and_then(|v| v.as_str())
            .ok_or("FetchRelatedNode: missing 'relation' config")?
            .to_string();
        let direction = match config
            .get("direction")
            .and_then(|v| v.as_str())
            .unwrap_or("Outgoing")
        {
            "Incoming" => ExpansionDirection::Incoming,
            "Outgoing" => ExpansionDirection::Outgoing,
            other => return Err(format!("FetchRelatedNode: unknown direction '{other}' (Outgoing | Incoming)")),
        };
        let limit = config
            .get("limit")
            .and_then(|v| v.as_u64())
            .unwrap_or(10) as usize;
        let source_entity = config
            .get("source_entity")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        Ok(Box::new(FetchRelatedNode::new(
            name,
            relation,
            direction,
            limit,
            source_entity,
        )))
    }

    fn node_type(&self) -> &'static str {
        "FetchRelatedNode"
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "FetchRelatedNode".into(),
            description: "Cypher graph traversal from parent results".into(),
            inputs: vec![PortDef::value("results", PortType::Results, true)],
            outputs: vec![PortDef::value("children", PortType::Children, false)],
            config_params: vec![
                ConfigParam {
                    name: "relation".into(),
                    param_type: ConfigParamType::String,
                    required: true,
                    default: None,
                    description: "Relationship type (e.g. HAS_FILE)".into(),
                    choices: Some(Choices::relations_read()),
                    json_schema: None,
                },
                ConfigParam {
                    name: "direction".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("Outgoing")),
                    description: "Outgoing or Incoming".into(),
                    choices: Some(Choices::fixed(["Outgoing", "Incoming"])),
                    json_schema: None,
                },
                ConfigParam {
                    name: "limit".into(),
                    param_type: ConfigParamType::Int,
                    required: false,
                    default: Some(serde_json::json!(10)),
                    description: "Max children per parent (0 = unlimited)".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "source_entity".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: None,
                    description: "Filter results by source entity type".into(),
                    choices: None,
                    json_schema: None,
                },
            ],
        }
    }
}

/// Factory for EmbedNode (config: gpu_batch_size, text_field, embedding_col, sparse_col).
pub struct EmbedNodeFactory;

impl NodeFactory for EmbedNodeFactory {
    fn create(
        &self,
        name: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        let gpu_batch_size = config
            .get("gpu_batch_size")
            .and_then(|v| v.as_u64())
            .unwrap_or(64) as usize;

        let signals: crate::search::SearchSignals = config
            .get("signals")
            .map(|v| serde_json::from_value(v.clone()).unwrap_or(crate::search::SearchSignals::HYBRID))
            .unwrap_or(crate::search::SearchSignals::HYBRID);

        let mut node = EmbedNode::new(name, signals, gpu_batch_size);

        let text_field = config.get("text_field").and_then(|v| v.as_str()).unwrap_or("_text");
        let embedding_col = config.get("embedding_col").and_then(|v| v.as_str()).unwrap_or("embedding");
        let sparse_col = config.get("sparse_col").and_then(|v| v.as_str()).unwrap_or("sparse");
        node = node.with_columns(text_field, embedding_col, sparse_col);

        Ok(Box::new(node))
    }

    fn node_type(&self) -> &'static str {
        "EmbedNode"
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "EmbedNode".into(),
            description: "Embedding for simple entities (configurable columns)".into(),
            inputs: vec![
                PortDef::value("entities", PortType::Entities, true),
                PortDef::value("trigger", PortType::Empty, false),
            ],
            outputs: vec![
                PortDef::value("done", PortType::Empty, false),
                PortDef::value("embedded", PortType::Entities, false),
            ],
            config_params: vec![
                ConfigParam {
                    name: "gpu_batch_size".into(),
                    param_type: ConfigParamType::Int,
                    required: false,
                    default: Some(serde_json::json!(64)),
                    description: "GPU batch size for embedding calls".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "signals".into(),
                    param_type: ConfigParamType::Json,
                    required: false,
                    default: Some(serde_json::json!(["bm25", "vector"])),
                    description: "Search signals array (bm25, vector, sparse)".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "text_field".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("_text")),
                    description: "Field name containing text to embed".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "embedding_col".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("embedding")),
                    description: "Column name for dense embeddings".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "sparse_col".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("sparse")),
                    description: "Prefix for sparse columns ({prefix}_indices, {prefix}_weights)".into(),
                    choices: None,
                    json_schema: None,
                },
            ],
        }
    }
}

// ─── Generic search node factories ──────────────────────────────────────────

/// Factory for SearchSourceNode (config: target_name, query, options).
/// The help of `exclude`, `must`, `phrase` and `exact`, the same in the three search tools.
pub const EXCLUDE_HELP: &str = "Écarter les résultats dont le texte contient l'un de ces mots (liste, [\"test\"]) ; sans tenir compte de la casse, sauf exact. Avant la limite, pour chaque signal.";
pub const MUST_HELP: &str = "Ne garder que les résultats dont le texte contient chacun de ces mots (liste) ; sans tenir compte de la casse, sauf exact.";
pub const PHRASE_HELP: &str = "Ne garder que les résultats dont le texte contient chacune de ces phrases, telles quelles (liste) ; sans tenir compte de la casse, sauf exact.";
pub const EXACT_HELP: &str = "true : exclude, must et phrase tiennent compte de la casse.";

pub struct SearchSourceNodeFactory;

impl NodeFactory for SearchSourceNodeFactory {
    // L6 : ne fait que lire, filtre compris (8 novembre 2026). Du 25 octobre au 8 novembre, un
    // `scope`, un `language` ou un `filter_condition` sortait l'appel de l'instantané : la branche
    // dense passe par une projection de graphe (`PROJECT_GRAPH_CYPHER`), que le moteur refusait
    // sous READ ONLY, et le DROP qui la précède condamnait la transaction faute d'honorer
    // `skip_if_not_exists`. La lib dadbf0041 (le lot du cœur « projection-lecture-seule » et
    // l'instruction en échec qui ne condamne plus une transaction en lecture) permet les deux : une
    // recherche filtrée lit, comme les autres, dans l'instantané de son appel.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(
        &self,
        name: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        let target_name = config
            .get("target_name")
            .and_then(|v| v.as_str())
            .ok_or("SearchSourceNode: missing 'target_name' config")?;
        let query = config
            .get("query")
            .and_then(|v| v.as_str())
            .ok_or("SearchSourceNode: missing 'query' config")?;
        let mut options: crate::search::SearchOptions = if let Some(opts) = config.get("options") {
            serde_json::from_value(opts.clone())
                .map_err(|e| format!("SearchSourceNode: invalid 'options': {e}"))?
        } else {
            crate::search::SearchOptions::default()
        };
        // **Le filtre par défaut d'un outil** (15 novembre 2026, `recall_apports` qui écarte les apports
        // recopiés) : posé par la liaison du manifeste, il ne vaut que si l'appelant ne donne pas de
        // `filter_condition` ; un `filter_condition` explicite, même `{}`, le remplace.
        let appelant_filtre = config.get("options").and_then(|o| o.get("filter_condition")).is_some();
        if !appelant_filtre {
            if let Some(defaut) = config.get("default_filter").filter(|v| v.as_object().is_some_and(|o| !o.is_empty())) {
                options.filter_condition = Some(
                    serde_json::from_value(defaut.clone())
                        .map_err(|e| format!("SearchSourceNode: invalid 'default_filter': {e}"))?,
                );
            }
        }
        // `consistency` à part de `options` : un gabarit substitue des valeurs
        // scalaires, pas des morceaux de JSON. Un nom inconnu est refusé —
        // retomber en silence sur le défaut ferait croire à une attente qui
        // n'aurait jamais lieu, et c'est précisément le défaut qu'on répare.
        if let Some(c) = config.get("consistency").and_then(|v| v.as_str()) {
            if !c.is_empty() {
                options.consistency = match c.to_ascii_lowercase().as_str() {
                    "immediate" => crate::search::Consistency::Immediate,
                    "eventual" => crate::search::Consistency::Eventual,
                    "strict" => crate::search::Consistency::Strict,
                    autre => {
                        return Err(format!(
                            "SearchSourceNode: 'consistency' inconnu {autre:?} — \
                             attendu immediate, eventual ou strict"
                        ))
                    }
                };
            }
        }
        if let Some(t) = config.get("timeout_ms").and_then(|v| v.as_u64()) {
            options.timeout_ms = t;
        }
        // La page et le pool du rerank voyagent avec la requête : c'est ce
        // que `PaginateNode`, `RerankNode` et le budget des signaux lisent.
        if let Some(l) = config.get("limit").and_then(|v| v.as_u64()) {
            options.limit = l as usize;
        }
        if let Some(o) = config.get("offset").and_then(|v| v.as_u64()) {
            options.offset = o as usize;
        }
        if let Some(n) = config.get("rerank").and_then(|v| v.as_u64()) {
            options.rerank = if n == 0 {
                None
            } else {
                Some(crate::search::RerankOptions { candidates: n as usize })
            };
        }
        // La portée de la question, la même forme que dans usages, impact et
        // callees.
        let texte = |k: &str| config.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        options.portee = crate::work_domain::QueryScope::parse(&texte("scope"), &texte("language"));
        // The words to exclude, to require, and the phrases (22 November 2026).
        let words = |k: &str| crate::work_domain::TextConstraints::words(k, config.get(k)).map_err(|e| format!("SearchSourceNode: {e}"));
        options.text = crate::work_domain::TextConstraints {
            exclude: words("exclude")?,
            must: words("must")?,
            phrase: words("phrase")?,
            exact: match config.get("exact") {
                Some(serde_json::Value::Bool(b)) => *b,
                Some(serde_json::Value::String(s)) => s == "true",
                _ => false,
            },
        };
        let mut node = SearchSourceNode::new(name, target_name, query, options);
        if let Some(a) = config.get("author").and_then(|v| v.as_str()) {
            node = node.with_author(a);
        }
        // `swarm` (23 November 2026): accepted before the swarms exist, it filters nothing yet; a value that is not a
        // string is refused by name.
        if let Some(sw) = config.get("swarm").filter(|v| !v.is_null() && !v.is_string()) {
            return Err(format!("SearchSourceNode: swarm is a string (mine, a name, or *), not {sw}"));
        }
        if let Some(m) = config.get("mode").and_then(|v| v.as_str()).filter(|m| !m.is_empty()) {
            node = node.with_mode(
                crate::dataflow::generic_search_nodes::SearchMode::parse(m)
                    .map_err(|e| format!("SearchSourceNode: {e}"))?,
            );
        }
        Ok(Box::new(node))
    }

    fn node_type(&self) -> &'static str {
        "SearchSourceNode"
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "SearchSourceNode".into(),
            description: "Resolves SearchTarget and emits query; an optional \
                          'query' input (QueryPayload) overrides the config".into(),
            inputs: vec![PortDef::value("query", PortType::Query, false)],
            outputs: vec![
                PortDef::value("query", PortType::Query, false),
                // Ce que la consigne de cohérence a trouvé : le reste en file,
                // `partial`, et l'avertissement qui le dit à l'agent.
                PortDef::value("meta", PortType::Meta, false),
            ],
            config_params: vec![
                ConfigParam {
                    name: "author".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("")),
                    description: "Only what this author wrote: « me » (the agent the call is made for, given by the host), an agent key; empty or « * »: every author. Added to the caller's filter".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "swarm".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("")),
                    description: "Only this swarm: « mine », a name, or « * » / empty. Accepted before the swarms exist: it filters nothing yet".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "default_filter".into(),
                    param_type: ConfigParamType::Json,
                    required: false,
                    default: Some(serde_json::json!({})),
                    description: "Un filtre (FilterCondition) qui ne vaut que si les options de l'appel n'ont pas de filter_condition ; un filter_condition explicite, même {}, le remplace".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "consistency".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("eventual")),
                    description: "Ce qui doit être prêt avant de chercher : immediate (n'attendre rien), eventual (poser les entités en file), strict (tout vider et attendre les écritures des autres processus)".into(),
                    // Liste close : un « strickt » mal tapé devient une erreur
                    // `bad_choice` nommée, et non une attente qui n'a pas lieu.
                    choices: Some(Choices::Fixed(vec![
                        "immediate".to_string(),
                        "eventual".to_string(),
                        "strict".to_string(),
                    ])),
                    json_schema: None,
                },
                ConfigParam {
                    name: "timeout_ms".into(),
                    param_type: ConfigParamType::Int,
                    required: false,
                    default: Some(serde_json::json!(5000)),
                    description: "Délai maximum d'attente des écritures des autres processus, en strict".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "scope".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("")),
                    description: crate::dataflow::usage_nodes::SCOPE_HELP.into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "language".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("")),
                    description: crate::dataflow::usage_nodes::LANGUAGE_HELP.into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "exclude".into(),
                    param_type: ConfigParamType::Json,
                    required: false,
                    default: Some(serde_json::json!([])),
                    description: EXCLUDE_HELP.into(),
                    choices: None,
                    json_schema: Some(serde_json::json!({"type": "array", "items": {"type": "string"}})),
                },
                ConfigParam {
                    name: "must".into(),
                    param_type: ConfigParamType::Json,
                    required: false,
                    default: Some(serde_json::json!([])),
                    description: MUST_HELP.into(),
                    choices: None,
                    json_schema: Some(serde_json::json!({"type": "array", "items": {"type": "string"}})),
                },
                ConfigParam {
                    name: "phrase".into(),
                    param_type: ConfigParamType::Json,
                    required: false,
                    default: Some(serde_json::json!([])),
                    description: PHRASE_HELP.into(),
                    choices: None,
                    json_schema: Some(serde_json::json!({"type": "array", "items": {"type": "string"}})),
                },
                ConfigParam {
                    name: "exact".into(),
                    param_type: ConfigParamType::Bool,
                    required: false,
                    default: Some(serde_json::json!(false)),
                    description: EXACT_HELP.into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "mode".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("auto")),
                    description: "Comment choisir entre l'index et les fichiers : auto (l'état de l'index décide — balayage si rien n'est indexé), indexed (toujours l'index), scan (toujours le balayage)".into(),
                    choices: Some(Choices::Fixed(vec![
                        "auto".to_string(),
                        "indexed".to_string(),
                        "scan".to_string(),
                    ])),
                    json_schema: None,
                },
                ConfigParam {
                    name: "target_name".into(),
                    param_type: ConfigParamType::String,
                    required: true,
                    default: None,
                    description: "Target name (KB or entity)".into(),
                    choices: Some(Choices::Targets),
                    json_schema: None,
                },
                ConfigParam {
                    name: "query".into(),
                    param_type: ConfigParamType::String,
                    required: true,
                    default: None,
                    description: "Search query text".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "options".into(),
                    param_type: ConfigParamType::Json,
                    required: false,
                    default: None,
                    description: "SearchOptions as JSON".into(),
                    choices: None,
                    json_schema: None,
                },
            ],
        }
    }
}

// ─── Paramètres communs aux nœuds de signal ─────────────────────────────────

fn parse_result_mode(config: &serde_json::Value, node: &str) -> Result<Option<crate::search::ResultMode>, String> {
    use crate::search::ResultMode;
    Ok(match config.get("result_mode").and_then(|v| v.as_str()) {
        // La forme serde, et elle seule : c'est celle que les nœuds réémettent
        // et celle que l'`enum` de la fiche annonce. Les alias PascalCase
        // d'autrefois n'avaient plus aucun appelant.
        //
        // Absent = hériter du `result_mode` de la requête (B10) — c'est ce qui
        // fait vivre `SearchOptions { result_mode: Detailed }` par `rechercher`.
        None => None,
        Some("aggregated") => Some(ResultMode::Aggregated),
        Some("detailed") => Some(ResultMode::Detailed),
        Some("source_resolved") => Some(ResultMode::SourceResolved),
        Some(other) => return Err(format!("{node}: unknown result_mode '{other}' (aggregated | detailed | source_resolved)")),
    })
}

/// Liste de chaînes, soit un tableau JSON, soit `"a,b,c"`.
pub(super) fn parse_str_list(v: &serde_json::Value, node: &str, key: &str) -> Result<Vec<String>, String> {
    match v {
        serde_json::Value::Array(a) => a
            .iter()
            .map(|x| x.as_str().map(String::from).ok_or_else(|| format!("{node}: '{key}' items must be strings")))
            .collect(),
        serde_json::Value::String(s) => Ok(s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()),
        _ => Err(format!("{node}: '{key}' must be a JSON array or a comma-separated string")),
    }
}

fn signal_param() -> ConfigParam {
    ConfigParam {
        name: "signal".into(),
        param_type: ConfigParamType::String,
        required: false,
        default: None,
        description: "Étiquette des résultats (défaut : nom du nœud) ; sert à la fusion par le port 'signals'".into(),
        choices: None,
        json_schema: None,
    }
}

fn result_mode_param() -> ConfigParam {
    ConfigParam {
        name: "result_mode".into(),
        param_type: ConfigParamType::String,
        required: false,
        default: Some(serde_json::json!("aggregated")),
        description: "aggregated | detailed | source_resolved (KB → entité source, pour fusionner plusieurs KB)".into(),
        choices: Some(Choices::fixed(["aggregated", "detailed", "source_resolved"])),
        json_schema: None,
    }
}

fn limit_param() -> ConfigParam {
    ConfigParam {
        name: "limit".into(),
        param_type: ConfigParamType::Int,
        required: false,
        default: None,
        description: "Combien ce signal va chercher ; absent = (limit + offset) × 2 de la requête, relevé au pool du rerank".into(),
        choices: None,
        json_schema: None,
    }
}

fn query_in() -> PortDef {
    PortDef::value("query", PortType::Query, true)
}

/// **Le canal des avertissements d'un nœud de signal.**
///
/// À déclarer partout où le nœud l'émet : le schéma est ce que lit la
/// composition de graphes, et un port absent du schéma est invisible depuis
/// l'extérieur — même quand le nœud le remplit fidèlement.
fn meta_out() -> PortDef {
    PortDef::value("meta", PortType::Meta, false)
}

fn results_out() -> PortDef {
    PortDef::value("results", PortType::Results, false)
}

/// **Le statut d'une branche de signal** (repli par branche, 5 octobre
/// 2026) : émis TOUJOURS — « disponible » compris — pour que l'exécution se
/// lise nœud par nœud ; la fusion le prend en fan-in et refuse quand toutes
/// les branches actives sont tombées. Non câblé, le repli reste DIT (les
/// warnings), mais un « tout tombé » rend vide sans erreur — la vérification
/// du gabarit l'avertit au chargement.
fn status_out() -> PortDef {
    PortDef::value("status", PortType::Meta, false)
}

/// Factory for VectorSearchNode (config: limit, result_mode, signal).
pub struct VectorSearchNodeFactory;

impl NodeFactory for VectorSearchNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(
        &self,
        name: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        // Sans `limit`, le budget vient de la requête — le sur-fetch du
        // monolithe. Avec, le gabarit décide.
        let mut node = match config.get("limit").and_then(|v| v.as_u64()) {
            Some(l) => VectorSearchNode::new(name, l as usize),
            None => VectorSearchNode::depuis_la_requete(name),
        }
            .with_result_mode_opt(parse_result_mode(config, "VectorSearchNode")?);
        if let Some(sig) = config.get("signal").and_then(|v| v.as_str()) {
            node = node.with_signal(sig);
        }
        Ok(Box::new(node))
    }

    fn node_type(&self) -> &'static str {
        "VectorSearchNode"
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "VectorSearchNode".into(),
            description: "Vector similarity search on chunk embeddings".into(),
            inputs: vec![query_in()],
            outputs: vec![results_out(), meta_out(), status_out()],
            config_params: vec![limit_param(), result_mode_param(), signal_param()],
        }
    }
}

/// Factory for BM25SearchNode (config: limit, fuzzy_distance, result_mode, mode, fields, signal).
pub struct BM25SearchNodeFactory;

impl NodeFactory for BM25SearchNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(
        &self,
        name: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        // Sans `limit`, le budget vient de la requête — le sur-fetch du
        // monolithe. Avec, le gabarit décide. Même règle pour `fuzzy_distance`
        // et `mode` : absents, ce sont ceux de la requête.
        let mut node = match config.get("limit").and_then(|v| v.as_u64()) {
            Some(l) => BM25SearchNode::new(name, l as usize),
            None => BM25SearchNode::depuis_la_requete(name),
        }
            .with_result_mode_opt(parse_result_mode(config, "BM25SearchNode")?);
        if let Some(f) = config.get("fuzzy_distance").and_then(|v| v.as_u64()) {
            node = node.with_fuzzy(f as u8);
        }
        if let Some(mode) = config.get("mode") {
            let mode: crate::search::BM25Mode = serde_json::from_value(mode.clone())
                .map_err(|e| format!("BM25SearchNode: invalid 'mode': {e}"))?;
            node = node.with_mode(mode);
        }
        if let Some(fields) = config.get("fields") {
            let fields = parse_str_list(fields, "BM25SearchNode", "fields")?;
            if fields.is_empty() {
                return Err("BM25SearchNode: 'fields' must name at least one field".into());
            }
            node = node.with_fields(fields);
        }
        if let Some(sig) = config.get("signal").and_then(|v| v.as_str()) {
            node = node.with_signal(sig);
        }
        Ok(Box::new(node))
    }

    fn node_type(&self) -> &'static str {
        "BM25SearchNode"
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "BM25SearchNode".into(),
            description: "BM25 full-text search with highlight→chunk resolution".into(),
            inputs: vec![query_in()],
            // `exact` : les résultats de la requête entière seule (le mode par
            // défaut sur lucivy), étiquetés `<signal>_exact`, qu'une fusion peut
            // déclarer dominants ; facultatif, `results` les porte aussi, devant.
            outputs: vec![results_out(), meta_out(), status_out(), PortDef::value("exact", PortType::Results, false)],
            config_params: vec![
                limit_param(),
                ConfigParam {
                    name: "fuzzy_distance".into(),
                    param_type: ConfigParamType::Int,
                    required: false,
                    default: Some(serde_json::json!(0)),
                    description: "Levenshtein distance for fuzzy matching (0 = exact)".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "mode".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("auto")),
                    description: "auto (une phrase se pèse en BM25, un identifiant se cherche contigu) | contains | contains_split | regex | parse | symbol (exact, séparateurs compris)".into(),
                    choices: Some(Choices::fixed(["auto", "contains", "contains_split", "regex", "words", "symbol"])),
                    json_schema: None,
                },
                ConfigParam {
                    name: "fields".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: None,
                    description: "Champs indexés à interroger, 'a,b' (défaut : tous ceux de la cible) — une branche par champ pour les peser à la fusion".into(),
                    choices: None,
                    json_schema: None,
                },
                result_mode_param(),
                signal_param(),
            ],
        }
    }
}

/// Factory for SparseSearchNode (config: limit, result_mode, signal).
pub struct SparseSearchNodeFactory;

impl NodeFactory for SparseSearchNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(
        &self,
        name: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        // Sans `limit`, le budget vient de la requête — le sur-fetch du
        // monolithe. Avec, le gabarit décide.
        let mut node = match config.get("limit").and_then(|v| v.as_u64()) {
            Some(l) => SparseSearchNode::new(name, l as usize),
            None => SparseSearchNode::depuis_la_requete(name),
        }
            .with_result_mode_opt(parse_result_mode(config, "SparseSearchNode")?);
        if let Some(sig) = config.get("signal").and_then(|v| v.as_str()) {
            node = node.with_signal(sig);
        }
        Ok(Box::new(node))
    }

    fn node_type(&self) -> &'static str {
        "SparseSearchNode"
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "SparseSearchNode".into(),
            description: "Sparse vector search (SPLADE/BGE-M3)".into(),
            inputs: vec![query_in()],
            // `meta` depuis le 6 septembre 2026 : c'est le seul canal qui
            // remonte jusqu'à la fiche rendue à un agent. Sans lui, un zéro
            // sparse sur des chunks non embarqués ne pouvait pas dire qu'il
            // était une dette et non une absence — le vecteur le disait, le
            // sparse non : le demi-portage que `Catalog::search` n'avait pas.
            outputs: vec![results_out(), meta_out(), status_out()],
            config_params: vec![limit_param(), result_mode_param(), signal_param()],
        }
    }
}

/// Factory for FuseResultsNode (config: strategy, rrf_k, weights, boost, top_k, signal).
pub struct FuseResultsNodeFactory;

impl NodeFactory for FuseResultsNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(
        &self,
        name: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        let mut node = FuseResultsNode::new(name);
        if let Some(value) = config.get("duplicates") {
            node = node.with_duplicates(serde_json::from_value(value.clone())
                .map_err(|e| format!("FuseResultsNode: invalid duplicates: {e}"))?);
        }
        if let Some(strategy) = config.get("strategy") {
            let strategy: crate::search::FusionStrategy = serde_json::from_value(strategy.clone())
                .map_err(|e| format!("FuseResultsNode: invalid 'strategy': {e}"))?;
            node = node.with_strategy(strategy);
        }
        if let Some(k) = config.get("rrf_k") {
            let k = k.as_f64().ok_or("FuseResultsNode: 'rrf_k' must be a number")?;
            if k <= 0.0 {
                return Err("FuseResultsNode: 'rrf_k' must be positive".into());
            }
            node = node.with_rrf_k(k);
        }
        // `weights` : objet JSON {"label": w} ou chaîne "label:w,label:w".
        if let Some(w) = config.get("weights") {
            match w {
                serde_json::Value::Object(m) => {
                    for (label, v) in m {
                        let v = v.as_f64().ok_or_else(|| format!("FuseResultsNode: weight of '{label}' must be a number"))?;
                        node = node.with_weight(label.clone(), v);
                    }
                }
                serde_json::Value::String(s) => {
                    for part in s.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                        let (label, v) = part
                            .split_once(':')
                            .ok_or_else(|| format!("FuseResultsNode: weights entry '{part}' must be 'label:weight'"))?;
                        let v: f64 = v.trim().parse()
                            .map_err(|_| format!("FuseResultsNode: weight of '{label}' must be a number"))?;
                        node = node.with_weight(label.trim(), v);
                    }
                }
                _ => return Err("FuseResultsNode: 'weights' must be an object or 'label:weight,…'".into()),
            }
        }
        // `default_weights` : mêmes formes que `weights`, mais c'est un
        // **défaut** — il ne pèse que si personne ne déclare (pas C).
        if let Some(w) = config.get("default_weights") {
            match w {
                serde_json::Value::Object(m) => {
                    for (label, v) in m {
                        let v = v.as_f64().ok_or_else(|| format!("FuseResultsNode: default weight of '{label}' must be a number"))?;
                        node = node.with_default_weight(label.clone(), v);
                    }
                }
                serde_json::Value::String(s) => {
                    for part in s.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                        let (label, v) = part
                            .split_once(':')
                            .ok_or_else(|| format!("FuseResultsNode: default_weights entry '{part}' must be 'label:weight'"))?;
                        let v: f64 = v.trim().parse()
                            .map_err(|_| format!("FuseResultsNode: default weight of '{label}' must be a number"))?;
                        node = node.with_default_weight(label.trim(), v);
                    }
                }
                _ => return Err("FuseResultsNode: 'default_weights' must be an object or 'label:weight,…'".into()),
            }
        }
        if let Some(b) = config.get("boost") {
            for label in parse_str_list(b, "FuseResultsNode", "boost")? {
                node = node.with_boost(label);
            }
        }
        if let Some(d) = config.get("dominant") {
            for label in parse_str_list(d, "FuseResultsNode", "dominant")? {
                node = node.with_dominant(label);
            }
        }
        if let Some(f) = config.get("exact_name").and_then(|v| v.as_str()).filter(|f| !f.is_empty()) {
            node = node.with_exact_name(f);
        }
        if let Some(f) = config.get("exact_name_leaf").and_then(|v| v.as_str()).filter(|f| !f.is_empty()) {
            node = node.with_exact_name_leaf(f);
        }
        if let Some(k) = config.get("top_k") {
            let k = k.as_u64().ok_or("FuseResultsNode: 'top_k' must be an integer")? as usize;
            node = node.with_top_k(k);
        }
        if let Some(sig) = config.get("signal").and_then(|v| v.as_str()) {
            node = node.with_signal(sig);
        }
        Ok(Box::new(node))
    }

    fn node_type(&self) -> &'static str {
        "FuseResultsNode"
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "FuseResultsNode".into(),
            description: "Fusion N-aire de signaux étiquetés (RRF ou pondérée) ; ports nommés + port 'signals' en fan-in".into(),
            inputs: vec![
                PortDef::value("vector", PortType::Results, false),
                PortDef::value("bm25", PortType::Results, false),
                PortDef::value("sparse", PortType::Results, false),
                PortDef::value("signals", PortType::Results, false),
                PortDef::value("status", PortType::Meta, false),
                // La requête, pour savoir d'où viennent les poids (appelant,
                // base de connaissances, gabarit). Facultatif : sans elle, le
                // gabarit décide.
                PortDef::value("query", PortType::Query, false),
            ],
            outputs: vec![results_out()],
            config_params: vec![
                ConfigParam {
                    name: "duplicates".into(), param_type: ConfigParamType::String, required: false,
                    default: Some(serde_json::json!("merge")),
                    description: "merge: one result per (entity, uuid); keep: original occurrences with their object's fused score".into(),
                    choices: Some(Choices::fixed(["merge", "keep"])), json_schema: None,
                },
                ConfigParam {
                    name: "strategy".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("rrf")),
                    description: "rrf | weighted".into(),
                    choices: Some(Choices::fixed(["rrf", "weighted"])),
                    json_schema: None,
                },
                ConfigParam {
                    name: "rrf_k".into(),
                    param_type: ConfigParamType::Float,
                    required: false,
                    default: Some(serde_json::json!(crate::search::DEFAULT_RRF_K)),
                    description: "Constante RRF".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "weights".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: None,
                    description: "Poids par étiquette, 'label:w,label:w' (défauts : vector 0.7, bm25 0.3, sparse 0.2, autres 1.0)".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "boost".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: None,
                    description: "Étiquettes en rôle boost, 'a,b' : elles modulent le score fusionné au lieu d'y entrer".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "dominant".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: None,
                    description: "Étiquettes dominantes, 'a,b' dans l'ordre : un résultat qu'elles ont trouvé passe devant, par étiquette puis par rang ; le reste suit l'ordre de la fusion".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "exact_name".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: None,
                    description: "Le champ du nom d'un résultat : un résultat dont ce champ est la requête, à la casse près, passe devant tous les autres".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "exact_name_leaf".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: None,
                    description: "Le champ qui dit qu'un résultat replie des enfants : un tel résultat ne passe pas devant par son nom exact".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "top_k".into(),
                    param_type: ConfigParamType::Int,
                    required: false,
                    default: None,
                    description: "Troncature de chaque liste avant fusion".into(),
                    choices: None,
                    json_schema: None,
                },
                signal_param(),
            ],
        }
    }
}

/// Factory for HighlightNode (sans config : l'option vient de la requête).
pub struct HighlightNodeFactory;

impl NodeFactory for HighlightNodeFactory {
    // L6 : ne fait que lire (le service creux est hors de la base).
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(&self, name: &str, _config: &serde_json::Value) -> Result<Box<dyn super::node::Node>, String> {
        Ok(Box::new(super::highlight_nodes::HighlightNode::new(name)))
    }
    fn node_type(&self) -> &'static str {
        "HighlightNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "HighlightNode".into(),
            description: "Surligne les morceaux de la page que lucivy n'a pas surlignés (le creux de bge-m3, sinon les mots de la requête), sur demande (`options.highlights = \"sparse\"`)".into(),
            inputs: vec![PortDef::value("results", PortType::Results, true), query_in()],
            outputs: vec![results_out(), meta_out()],
            config_params: Vec::new(),
        }
    }
}

/// Factory for RerankNode (config: candidates, service, signal).
pub struct RerankNodeFactory;

impl NodeFactory for RerankNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(
        &self,
        name: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        let mut node = RerankNode::new(name);
        if let Some(n) = config.get("candidates") {
            // **`0` est légal, et veut dire « passe ».** Il était refusé, ce
            // qui obligeait un graphe à choisir une fois pour toutes s'il
            // portait un cross-encoder. Un graphe-outil n'a pas de
            // conditionnelle : c'est le zéro qui la remplace, et il permet à
            // l'appelant d'allumer le tri par phrase au coup par coup.
            let n = n.as_u64().ok_or("RerankNode: 'candidates' must be an integer")? as usize;
            node = node.with_candidates(n);
        }
        if let Some(svc) = config.get("service").and_then(|v| v.as_str()) {
            node = node.with_service(svc);
        }
        if let Some(sig) = config.get("signal").and_then(|v| v.as_str()) {
            node = node.with_signal(sig);
        }
        if let Some(k) = config.get("keep_signal").and_then(|v| v.as_bool()) {
            node = node.with_keep_signal(k);
        }
        Ok(Box::new(node))
    }

    fn node_type(&self) -> &'static str {
        "RerankNode"
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "RerankNode".into(),
            description: "Cross-encoder sur la tête des résultats ; la queue passe inchangée. Sans `candidates`, le pool vient de la requête".into(),
            inputs: vec![
                PortDef::value("results", PortType::Results, true),
                query_in(),
            ],
            outputs: vec![results_out(), meta_out()],
            config_params: vec![
                ConfigParam {
                    name: "candidates".into(),
                    param_type: ConfigParamType::Int,
                    required: false,
                    default: None,
                    description: "Taille du pool re-scoré ; 0 = passe-plat exact (ni service consulté, ni étiquette touchée)".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "keep_signal".into(),
                    param_type: ConfigParamType::Bool,
                    required: false,
                    default: Some(serde_json::json!(false)),
                    description: "Garder l'étiquette d'origine des résultats (leur provenance) au lieu de la remplacer par le nom de ce nœud".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "service".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("reranker")),
                    description: "Clé du service Arc<dyn Reranker> (plusieurs cross-encoders possibles dans un graphe)".into(),
                    choices: None,
                    json_schema: None,
                },
                signal_param(),
            ],
        }
    }
}

/// Factory for ResolveParentNode (config: return_fields).
pub struct ResolveParentNodeFactory;

/// Factory for PaginateNode (aucune config : la page voyage avec la requête).
pub struct ExactNameNodeFactory;

impl NodeFactory for ExactNameNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn super::node::Node>, String> {
        let mut node = super::generic_search_nodes::ExactNameNode::new(name);
        if let Some(f) = config.get("field").and_then(|v| v.as_str()) {
            node = node.with_field(f);
        }
        if let Some(f) = config.get("leaf").and_then(|v| v.as_str()).filter(|f| !f.is_empty()) {
            node = node.with_leaf(f);
        }
        if let Some(l) = config.get("limit").and_then(|v| v.as_u64()) {
            node = node.with_limit(l as usize);
        }
        if let Some(s) = config.get("signal").and_then(|v| v.as_str()) {
            node = node.with_signal(s);
        }
        Ok(Box::new(node))
    }
    fn node_type(&self) -> &'static str {
        "ExactNameNode"
    }
    fn schema(&self) -> NodeSchema {
        let param = |name: &'static str, param_type: ConfigParamType, description: &'static str| ConfigParam {
            name: name.into(),
            param_type,
            required: false,
            default: None,
            description: description.into(),
            choices: None,
            json_schema: None,
        };
        NodeSchema {
            node_type: "ExactNameNode".into(),
            description: "Les lignes dont le nom est la requête entière, lues par le nom (bornées, sous le filtre et la génération visible), pour que la fusion les promeuve".into(),
            inputs: vec![query_in()],
            outputs: vec![results_out()],
            config_params: vec![
                param("field", ConfigParamType::String, "Le champ du nom (name par défaut)"),
                param("leaf", ConfigParamType::String, "Le champ des enfants repliés : une ligne qui en replie n'est pas lue par son nom"),
                param("limit", ConfigParamType::Int, "Combien de lignes au plus (20 par défaut)"),
                param("signal", ConfigParamType::String, "L'étiquette du signal (name_exact par défaut)"),
            ],
        }
    }
}

pub struct PaginateNodeFactory;

impl NodeFactory for PaginateNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(
        &self,
        name: &str,
        _config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        Ok(Box::new(PaginateNode::new(name)))
    }

    fn node_type(&self) -> &'static str {
        "PaginateNode"
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "PaginateNode".into(),
            description: "La page demandée (offset, limit de la requête), et rien de plus".into(),
            inputs: vec![
                PortDef::value("results", PortType::Results, true),
                PortDef::value("query", PortType::Query, true),
            ],
            outputs: vec![results_out()],
            config_params: vec![],
        }
    }
}

impl NodeFactory for ResolveParentNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(
        &self,
        name: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        let mut node = ResolveParentNode::new(name);
        if let Some(fields) = config.get("return_fields").and_then(|v| v.as_array()) {
            let field_strs: Vec<String> = fields
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect();
            node = node.with_return_fields(field_strs);
        }
        Ok(Box::new(node))
    }

    fn node_type(&self) -> &'static str {
        "ResolveParentNode"
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "ResolveParentNode".into(),
            description: "Resolve chunks to parent entities with data enrichment".into(),
            inputs: vec![
                PortDef::value("results", PortType::Results, true),
                PortDef::value("query", PortType::Query, false),
            ],
            outputs: vec![PortDef::value("results", PortType::Results, false)],
            config_params: vec![ConfigParam {
                name: "return_fields".into(),
                param_type: ConfigParamType::Json,
                required: false,
                default: None,
                description: "Fields to return from parent entity (JSON array of strings)".into(),
                choices: None,
                json_schema: None,
            }],
        }
    }
}

// ─── register_builtins ──────────────────────────────────────────────────────

/// Populate a NodeRegistry with all built-in node types (see [`BUILTIN_NODE_COUNT`]).
pub fn register_builtins(registry: &mut NodeRegistry) {
    // Search nodes (KB)
    super::composable_results::register(registry);
    registry.register(Box::new(ComposeNodeFactory));
    // The connectors' brick: one declared HTTPS call, under the `network` capability (5 December 2026).
    registry.register(Box::new(super::http_request_node::HttpRequestNodeFactory));
    registry.register(Box::new(super::auth_node::AuthNodeFactory));
    registry.register(Box::new(super::diff_node::DiffNodeFactory));
    registry.register(Box::new(super::accord_gate_node::AccordGateNodeFactory));
    // Le lancement en fond posé comme nœud (page 12-octobre-2026-recherche/03).
    registry.register(Box::new(super::spawn_nodes::SpawnNodeFactory));
    registry.register(Box::new(super::rhai_node::RhaiNodeFactory));
    registry.register(Box::new(super::collect_node::CollectNodeFactory));
    super::validation_nodes::register(registry);
    registry.register(Box::new(KBQuerySourceNodeFactory));
    registry.register(Box::new(FetchRelatedNodeFactory));
    registry.register(Box::new(super::react_nodes::ReactTransitionNodeFactory));
    registry.register(Box::new(super::ref_nodes::AddRefNodeFactory));
    registry.register(Box::new(super::ref_nodes::DefineRefNodeFactory));
    registry.register(Box::new(super::ref_nodes::CreateRefTypeNodeFactory));
    registry.register(Box::new(super::usage_nodes::UsagesNodeFactory));
    registry.register(Box::new(super::neighborhood_nodes::NeighborhoodNodeFactory));
    registry.register(Box::new(super::links_nodes::LinksNodeFactory));
    registry.register(Box::new(super::links_nodes::CohesionNodeFactory));
    registry.register(Box::new(super::links_nodes::CohesionBoostNodeFactory));
    registry.register(Box::new(FieldWeightNodeFactory));
    registry.register(Box::new(GroupFrameNodeFactory));
    // Trace : le consommateur du bus d'événements, en graphe.
    registry.register(Box::new(super::trace_nodes::EventSourceNodeFactory));
    registry.register(Box::new(super::trace_nodes::TraceSinkNodeFactory));
    registry.register(Box::new(super::trace_nodes::SendMessageNodeFactory));
    registry.register(Box::new(super::render_nodes::RenderResultsNodeFactory));
    registry.register(Box::new(super::schema_nodes::SchemaNodeFactory));
    // Search nodes (generic)
    registry.register(Box::new(SearchSourceNodeFactory));
    registry.register(Box::new(super::filter_results_node::FilterResultsNodeFactory));
    registry.register(Box::new(VectorSearchNodeFactory));
    registry.register(Box::new(BM25SearchNodeFactory));
    registry.register(Box::new(SparseSearchNodeFactory));
    registry.register(Box::new(FuseResultsNodeFactory));
    registry.register(Box::new(RerankNodeFactory));
    // Un saut d'appel autour des premiers rangs : les appelants, par les usages que le gabarit déclare.
    registry.register(Box::new(super::callers_hop_node::CallersHopNodeFactory));
    registry.register(Box::new(HighlightNodeFactory));
    registry.register(Box::new(ResolveParentNodeFactory));
    registry.register(Box::new(PaginateNodeFactory));
    registry.register(Box::new(ExactNameNodeFactory));
    registry.register(Box::new(MarquerDecoupeNodeFactory));
    // Record nodes
    registry.register(Box::new(InsertRecordNodeFactory));
    registry.register(Box::new(LinkRecordNodeFactory));
    registry.register(Box::new(DeriveNodeFactory));
    registry.register(Box::new(EmbedNodeFactory));
    registry.register(Box::new(ChunkRecordNodeFactory));
    registry.register(Box::new(DeleteRecordNodeFactory));
    registry.register(Box::new(UpdateRecordNodeFactory));
    registry.register(Box::new(RechunkDeleteNodeFactory));
    registry.register(Box::new(FlushNodeFactory));
    registry.register(Box::new(SparseCommitNodeFactory));
    // Migration nodes
    registry.register(Box::new(super::ingest_node::IngestEntitiesNodeFactory));
    registry.register(Box::new(CypherNodeFactory));
    registry.register(Box::new(ValidateNodeFactory));
    // Média
    registry.register(Box::new(super::ocr_nodes::OcrNodeFactory));
    // Génération
    registry.register(Box::new(super::llm_nodes::LlmNodeFactory));
    // Décider et aiguiller (les agents qui se parlent, lot 2).
    registry.register(Box::new(super::decide_nodes::DecideNodeFactory));
    registry.register(Box::new(super::decide_nodes::RouteNodeFactory));
    // The guard chain's primitives (23 November 2026): each one thing.
    registry.register(Box::new(super::guard_nodes::NotNodeFactory));
    registry.register(Box::new(super::guard_nodes::JoinNodeFactory { all: true }));
    registry.register(Box::new(super::guard_nodes::JoinNodeFactory { all: false }));
    registry.register(Box::new(super::guard_nodes::FirstMatchNodeFactory));
    // The end-of-step conditions, one question each.
    for c in super::step_conditions::conditions() {
        registry.register(Box::new(super::step_conditions::ConditionFactory(c)));
    }
    // A tool of a backend the host lends (the recall at the start of a turn).
    registry.register(Box::new(super::call_tool_node::CallToolNodeFactory));
    // A report keeps only the findings its diff quotes (24 November 2026, the lot judge).
    registry.register(Box::new(super::quote_nodes::KeepQuotedNodeFactory));
    // A value set in one place (28 November 2026, the workflow editor).
    registry.register(Box::new(super::value_node::ValueNodeFactory));
    // Waiting on asynchronous nodes, its ports deduced from the wiring (29 November 2026).
    registry.register(Box::new(super::listen_node::ListenNodeFactory));
    // A question in a graph, awaited by a ListenNode (29 November 2026, the catalogue's review pause).
    registry.register(Box::new(super::ask_node::AskNodeFactory));
    // One turn of an agent, whatever the agent (30 November 2026, L1 of « un gros modèle qui décide »).
    registry.register(Box::new(super::agent_turn_node::AgentTurnNodeFactory));
    // The first layer of an agent's report, written by the host (30 November 2026, L2).
    registry.register(Box::new(super::turn_trace_node::TurnTraceNodeFactory));
    // A declared table by its name, the user's copy in its place (29 November 2026, the vehicle catalogue).
    registry.register(Box::new(super::table_node::ReadTableNodeFactory));
    // A table a graph declares in its backend, at the end of its call (29 November 2026).
    registry.register(Box::new(super::table_node::WriteTableNodeFactory));
    // A spreadsheet read as it is (29 November 2026, the vehicle catalogue).
    #[cfg(all(feature = "documents", feature = "code"))]
    registry.register(Box::new(super::document_nodes::ReadDocumentNodeFactory));
    #[cfg(all(feature = "documents", feature = "code"))]
    registry.register(Box::new(super::document_nodes::ProfileColumnsNodeFactory));
    // A PDF written from a Typst template and JSON data (30 November 2026, the PDF brick).
    #[cfg(all(feature = "documents", feature = "code", feature = "pdf"))]
    registry.register(Box::new(super::document_nodes::RenderPdfNodeFactory));
    // A spreadsheet written from the intermediate format (1 December 2026).
    #[cfg(all(feature = "documents", feature = "code"))]
    registry.register(Box::new(super::document_nodes::WriteSpreadsheetNodeFactory));
    // A table cleaned by declared rules, its dirt counted (2 December 2026).
    #[cfg(all(feature = "documents", feature = "code"))]
    registry.register(Box::new(super::document_nodes::NormalizeTableNodeFactory));
    // Les sections d'un Markdown, pour l'archiviste (M4).
    registry.register(Box::new(super::split_sections::SplitSectionsNodeFactory));
    registry.register(Box::new(super::token_nodes::TokenEventsFactory));
    registry.register(Box::new(super::token_nodes::SpotFactory));
    // Code
    #[cfg(feature = "code")]
    {
        registry.register(Box::new(super::code_nodes::ParseCodeNodeFactory));
        registry.register(Box::new(super::code_nodes::CodeIngestNodeFactory));
        registry.register(Box::new(super::code_nodes::ReadFileNodeFactory));
        registry.register(Box::new(super::code_nodes::GrepNodeFactory));
        registry.register(Box::new(super::code_nodes::ListFilesNodeFactory));
        registry.register(Box::new(super::code_nodes::GlobNodeFactory));
        registry.register(Box::new(super::code_nodes::ChunkTextNodeFactory));
        registry.register(Box::new(super::code_nodes::SparseRankNodeFactory));
        registry.register(Box::new(super::symbol_navigation_node::SymbolNavigationNodeFactory));
        registry.register(Box::new(super::code_nodes::EditFileNodeFactory));
        // Réservé aux réactions : la montre de fichiers (W2).
        registry.register(Box::new(super::reindex_nodes::ReindexFileNodeFactory));
        registry.register(Box::new(super::index_nodes::EstimateNodeFactory));
        registry.register(Box::new(super::index_nodes::IndexNodeFactory));
        registry.register(Box::new(ScanFilesNodeFactory));
        registry.register(Box::new(super::template_nodes::PlaceTemplateNodeFactory));
        registry.register(Box::new(super::template_nodes::AdoptTemplateNodeFactory));
        registry.register(Box::new(super::run_nodes::RunCommandNodeFactory));
        registry.register(Box::new(crate::infra::systemd_node::SystemdReadNodeFactory));
        registry.register(Box::new(super::run_nodes::WaitOutputNodeFactory));
        registry.register(Box::new(super::run_nodes::TailNodeFactory));
        registry.register(Box::new(super::worktree_nodes::WorktreeNodeFactory));
        registry.register(Box::new(super::invocation_nodes::InvokeToolNodeFactory));
        registry.register(Box::new(super::fichier_nodes::LireFichierNodeFactory));
        registry.register(Box::new(super::fichier_nodes::EcrireFichierNodeFactory));
    }
}

/// Nombre de types de nœuds enregistrés par [`register_builtins`] — les tests
/// de comptage le lisent ici pour suivre les features.
pub const BUILTIN_NODE_COUNT: usize =
    88 + if cfg!(feature = "code") { 24 } else { 0 } + if cfg!(all(feature = "documents", feature = "code")) { DOCUMENT_NODE_COUNT } else { 0 };

/// The document nodes (`ReadDocumentNode`, `ProfileColumnsNode`), under `documents` and `code`.
const DOCUMENT_NODE_COUNT: usize = 4 + if cfg!(feature = "pdf") { 1 } else { 0 };

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// **Une recherche filtrée lit sous l'instantané** (8 novembre 2026). Du 25 octobre au
    /// 8 novembre, un filtre (scope, language, filter_condition) la sortait de l'instantané : sa
    /// branche dense passe par une projection de graphe, que le moteur refusait sous READ ONLY
    /// (et dont le DROP initial, sans `skip_if_not_exists` honoré, condamnait la transaction). La
    /// lib dadbf0041 permet la projection sous READ ONLY : toute recherche, filtrée ou non, lit
    /// dans l'instantané de son appel.
    #[test]
    fn une_recherche_filtree_lit_sous_l_instantane() {
        let f = SearchSourceNodeFactory;
        for config in [
            serde_json::json!({"scope": "", "language": "", "options": {"limit": 10}}),
            serde_json::json!({"scope": "$scope", "language": "$language", "options": "$options"}),
            serde_json::json!({"scope": "src/"}),
            serde_json::json!({"language": "rust"}),
            serde_json::json!({"options": {"filter_condition": {"field": "file_path", "op": "starts_with", "value": "src/"}}}),
            serde_json::json!({"options": "{\"filter_condition\": {\"field\": \"x\"}}"}),
        ] {
            assert!(f.snapshot_safe(&config), "sous l'instantané : {config}");
        }
    }

    #[test]
    fn enumerated_params_are_exact_lists_without_aliases() {
        let mut r = NodeRegistry::new();
        register_builtins(&mut r);
        let refused = |node_type: &str, config: serde_json::Value| -> String {
            r.create(node_type, "n", &config).err().map(|e| e.to_string()).unwrap_or_default()
        };
        // Les alias d'autrefois ne passent plus, et l'erreur dit la liste.
        let e = refused("BM25SearchNode", serde_json::json!({"result_mode": "Aggregated"}));
        assert!(e.contains("'Aggregated'") && e.contains("aggregated, detailed, source_resolved"), "{e}");
        let e = refused("BM25SearchNode", serde_json::json!({"mode": "containsSplit"}));
        assert!(e.contains("auto, contains, contains_split, regex, words, symbol"), "{e}");
        let e = refused("FuseResultsNode", serde_json::json!({"strategy": "RRF"}));
        assert!(e.contains("rrf, weighted"), "{e}");
        // Le parseur lui-même est strict aussi, pas seulement le registre.
        let e = FetchRelatedNodeFactory
            .create("f", &serde_json::json!({"relation": "R", "direction": "Sideways"}))
            .err()
            .unwrap_or_default();
        assert!(e.contains("unknown direction 'Sideways'"), "{e}");
        assert!(parse_result_mode(&serde_json::json!({"result_mode": "SourceResolved"}), "n").is_err());
        // Les schémas publient les listes.
        let modes = r.schema("BM25SearchNode").unwrap().config_params.into_iter().find(|p| p.name == "mode").unwrap();
        assert_eq!(
            modes.choices,
            Some(Choices::fixed(["auto", "contains", "contains_split", "regex", "words", "symbol"]))
        );
        // **Le défaut annoncé doit être le vrai.** Il disait « contains » alors
        // que `BM25Mode::default()` valait `auto` depuis le correctif de
        // l'issue 02 : une fiche qui ment sur son défaut envoie l'appelant
        // choisir explicitement ce qu'il avait déjà.
        assert_eq!(modes.default, Some(serde_json::json!("auto")));
    }


    fn builtin_registry() -> NodeRegistry {
        let mut registry = NodeRegistry::new();
        register_builtins(&mut registry);
        registry
    }

        /// **Un seul des deux par nœud** (chantier C) : tout nœud du registre
    /// marqué `is_async()` doit laisser `execute` au défaut — la preuve est
    /// l'erreur-défaut « ni execute ni execute_async » sur un contexte vide
    /// (sans effet : un nœud async n'a pas de corps synchrone à exécuter).
    /// Le mensonge inverse (execute_async implémenté sans le marqueur)
    /// n'est pas détectable sans exécuter le nœud ; le contrat du trait le
    /// dit, et ce test tient le sens détectable.
    #[test]
    fn un_noeud_marque_async_laisse_execute_au_defaut() {
        let mut registry = NodeRegistry::new();
        register_builtins(&mut registry);
        for ty in registry.types() {
            let node = registry.create(&ty, "temoin", &serde_json::json!({}));
            let Ok(mut node) = node else { continue }; // une config minimale peut être refusée
            if !node.is_async() {
                continue;
            }
            let mut ctx = crate::dataflow::node::NodeContext::new();
            let erreur = node.execute(&mut ctx).unwrap_err();
            assert!(
                erreur.contains("ni execute ni execute_async"),
                "{ty} se dit async mais implémente execute : {erreur}"
            );
        }
    }

    #[test]
    fn register_builtins_has_all_builtin_types() {
        let registry = builtin_registry();
        assert_eq!(registry.types().len(), BUILTIN_NODE_COUNT);
    }

    #[test]
    fn all_factories_have_schemas() {
        let registry = builtin_registry();
        for node_type in registry.types() {
            let schema = registry.schema(node_type);
            assert!(schema.is_some(), "missing schema for {node_type}");
            let schema = schema.unwrap();
            assert_eq!(schema.node_type, node_type);
            assert!(!schema.description.is_empty(), "empty description for {node_type}");
        }
    }

    #[test]
    fn simple_factory_creates_compose_node() {
        let registry = builtin_registry();
        let node = registry
            .create("ComposeNode", "my_compose", &serde_json::json!({}))
            .unwrap();
        assert_eq!(node.node_type(), "ComposeNode");
        assert_eq!(node.name(), "my_compose");
    }

    #[test]
    fn named_factory_creates_insert_record_node() {
        let registry = builtin_registry();
        let node = registry
            .create("InsertRecordNode", "insert_0", &serde_json::json!({}))
            .unwrap();
        assert_eq!(node.node_type(), "InsertRecordNode");
        assert_eq!(node.name(), "insert_0");
    }

    #[test]
    fn fetch_related_factory_with_config() {
        let registry = builtin_registry();
        let config = serde_json::json!({
            "relation": "HAS_FILE",
            "direction": "Outgoing",
            "limit": 5,
            "source_entity": "Directory",
        });
        let node = registry
            .create("FetchRelatedNode", "fetch_0", &config)
            .unwrap();
        assert_eq!(node.node_type(), "FetchRelatedNode");
        assert_eq!(node.name(), "fetch_0");
    }

    #[test]
    fn fetch_related_factory_defaults() {
        let registry = builtin_registry();
        let config = serde_json::json!({ "relation": "HAS_FILE" });
        let node = registry
            .create("FetchRelatedNode", "fetch_1", &config)
            .unwrap();
        assert_eq!(node.node_type(), "FetchRelatedNode");
    }

    #[test]
    fn fetch_related_factory_missing_relation_errors() {
        let registry = builtin_registry();
        let result = registry.create("FetchRelatedNode", "fetch_2", &serde_json::json!({}));
        match result {
            Err(e) => assert!(e.contains("missing 'relation'"), "got: {e}"),
            Ok(_) => panic!("expected error"),
        }
    }

    #[test]
    fn embed_record_factory_with_config() {
        let registry = builtin_registry();
        let config = serde_json::json!({ "gpu_batch_size": 128 });
        let node = registry
            .create("EmbedNode", "embed_0", &config)
            .unwrap();
        assert_eq!(node.node_type(), "EmbedNode");
        assert_eq!(node.name(), "embed_0");
    }

    #[test]
    fn embed_record_factory_default_batch_size() {
        let registry = builtin_registry();
        let node = registry
            .create("EmbedNode", "embed_1", &serde_json::json!({}))
            .unwrap();
        assert_eq!(node.node_type(), "EmbedNode");
    }

    #[test]
    fn query_source_factory_with_config() {
        let registry = builtin_registry();
        let config = serde_json::json!({
            "kb_name": "test_kb",
            "query": "hello world",
        });
        let node = registry
            .create("KBQuerySourceNode", "qs", &config)
            .unwrap();
        assert_eq!(node.node_type(), "KBQuerySourceNode");
    }

    #[test]
    fn query_source_factory_missing_kb_name_errors() {
        let registry = builtin_registry();
        let result = registry.create(
            "KBQuerySourceNode",
            "qs",
            &serde_json::json!({ "query": "hello" }),
        );
        match result {
            Err(e) => assert!(e.contains("missing 'kb_name'"), "got: {e}"),
            Ok(_) => panic!("expected error"),
        }
    }

    /// **Le schéma déclaré et le nœud réel doivent dire les mêmes ports.**
    ///
    /// Il y a deux sources de vérité : `NodeFactory::schema()`, que lisent la
    /// composition de graphes et la liste des outils, et `Node::inputs/outputs`,
    /// que lit le montage d'un graphe plat. Elles avaient dérivé sur
    /// `RenderResultsNode` : le port `meta` existait sur le nœud — les graphes
    /// plats le branchaient — et manquait au schéma. Conséquence, `search.mmd`
    /// qui **contient** `search_base` ne voyait pas `render.meta` et refusait de
    /// se construire.
    ///
    /// Une dérive de ce genre ne se voit qu'au moment où quelqu'un compose. Ce
    /// test la fait voir tout de suite, pour tous les nœuds constructibles sans
    /// configuration.
    #[test]
    fn le_schema_declare_les_memes_ports_que_le_noeud() {
        // **Aucun type ne doit sortir du filet.** Un nœud qui exige de la
        // configuration en reçoit ici le minimum ; un type neuf sans entrée
        // dans cette table fait échouer le test au lieu d'être sauté en
        // silence — c'est tout l'intérêt, un test qui se rétrécit tout seul ne
        // protège plus rien.
        let minimum = |node_type: &str| -> serde_json::Value {
            match node_type {
                "IngestEntitiesNode" => serde_json::json!({ "entity":"Product", "records_json":"[]" }),
                "CypherNode" => serde_json::json!({ "query": "MATCH (n) RETURN n" }),
                "ValidateNode" => serde_json::json!({
                    "query": "MATCH (n) RETURN count(n) AS n",
                    "assert": "n > 0",
                }),
                "SelectRecordsNode" => serde_json::json!({"entity":"Product","filter":{"field":{"key":"name","value":"x"}}}),
                "RelatedResultsNode" => serde_json::json!({"signal":"related"}),
                "FetchRelatedNode" => serde_json::json!({ "relation": "HAS_VARIANT" }),
                "ReactTransitionNode" => serde_json::json!({ "target": "Memory", "transition": "review", "relation": "ANCHORED_TO" }),
                "AddRefNode" => serde_json::json!({ "genre": "code_file", "valeur": "src/catalog.rs", "refs_entity": "Ref", "types_entity": "RefType", "from_entity": "Memory", "relation": "CITE" }),
                "DefineRefNode" => serde_json::json!({ "genre": "incident_type", "valeur": "v-7k2q", "definition": "a disk failure", "refs_entity": "Ref", "types_entity": "RefType" }),
                "CreateRefTypeNode" => serde_json::json!({ "name": "invoice", "description": "un numéro de facture", "types_entity": "RefType" }),
                "UsagesNode" => serde_json::json!({ "pivot": "Symbol", "key": "name", "name": "x" }),
                "CallersHopNode" => serde_json::json!({ "pivot": "Symbol", "key": "name" }),
                "NeighborhoodNode" => serde_json::json!({ "pivot": "Symbol", "key": "name", "relations": "CONSUMES", "name": "x" }),
                "LinksNode" => serde_json::json!({ "entity": "Scope", "relations": "CONSUMES" }),
                "CohesionNode" => serde_json::json!({ "entity": "Scope", "relations": "CONSUMES" }),
                "CohesionBoostNode" => serde_json::json!({}),
                "FlushNode" | "SparseCommitNode" => serde_json::json!({ "table": "Product" }),
                "KBQuerySourceNode" => serde_json::json!({ "kb_name": "kb", "query": "rust" }),
                "SearchSourceNode" => serde_json::json!({ "target_name": "Product", "query": "rust" }),
                "SendMessageNode" => serde_json::json!({ "to": "quelqu'un", "content": "bonjour" }),
                // Les verbes de l'agent, que la feature `code` enregistre. Ils
                // manquaient à cette table : elle avait été bâtie sous les
                // features par défaut, et le filet s'arrêtait donc au bord de
                // la compilation la plus courante. Ces arêtes ne coûtent rien
                // quand le type n'est pas enregistré — l'arme n'est jamais
                // atteinte.
                "ReadFileNode" => serde_json::json!({ "path": "README.md" }),
                "EditFileNode" => serde_json::json!({ "path": "README.md", "content": "texte" }),
                "GrepNode" => serde_json::json!({ "pattern": "motif" }),
                "RhaiNode" => serde_json::json!({"script":"input", "value":{}}),
                "ValidationRuleNode" => serde_json::json!({"script":"#{valid:true}","code":"test", "message":"failed", "value":{}}),
                "RunCommandNode" => serde_json::json!({ "command": "true" }),
                "SystemdReadNode" => serde_json::json!({ "host": "fixture.invalid", "units": ["demo.service"] }),
                "HttpRequestNode" => serde_json::json!({ "url": "https://api.toy-host.example/v1", "hosts": ["api.toy-host.example"] }),
                "AuthNode" => serde_json::json!({ "scheme": "none" }),
                "DiffNode" => serde_json::json!({ "identity": ["name"] }),
                "WaitOutputNode" => serde_json::json!({ "journal": "sortie.log", "pattern": "prêt" }),
                "WorktreeNode" => serde_json::json!({ "action": "list" }),
                "InvokeToolNode" => serde_json::json!({"operation":"schema","context":{"target":{"kind":"backend","id":"B"}},"arguments":{}}),
                "LireFichierNode" => serde_json::json!({ "action": "read", "path": "README.md" }),
                "EcrireFichierNode" => serde_json::json!({ "action": "replace_text", "path": "README.md", "old": "a", "new": "b" }),
                "TailNode" => serde_json::json!({ "handle": "#cmd-0" }),
                "SpawnNode" => serde_json::json!({ "node_type": "Echo" }),
                "PlaceTemplateNode" => serde_json::json!({ "template": "gabarit" }),
                "AdoptTemplateNode" => serde_json::json!({ "entity": "Product", "description": "un gabarit" }),
                "Decide" => serde_json::json!({ "labels": "a|b" }),
                "Route" => serde_json::json!({ "routes": "a|b" }),
                "FirstMatch" => serde_json::json!({ "rules": "a", "otherwise": "end" }),
                "ValueNode" => serde_json::json!({ "value": 5 }),
                "ReadDocumentNode" => serde_json::json!({ "path": "catalogue.xlsx" }),
                "ProfileColumnsNode" => serde_json::json!({}),
                "RenderPdfNode" => serde_json::json!({ "template": "builtin:pdf/book.typ", "output": "book.pdf" }),
                "WriteSpreadsheetNode" => serde_json::json!({ "output": "catalogue.xlsx" }),
                "NormalizeTableNode" => serde_json::json!({ "rules": { "columns": {} } }),
                "ReadTableNode" => serde_json::json!({ "name": "models/roles.json" }),
                "WriteTableNode" => serde_json::json!({ "name": "catalog/synonyms.json", "reason": "le témoin" }),
                "ListenNode" => serde_json::json!({}),
                "AskNode" => serde_json::json!({ "question": "?", "default": "oui" }),
                "CallTool" => serde_json::json!({ "tool": "recall_for_request" }),
                "Collect" => serde_json::json!({ "inputs": "a,b" }),
                "Spot" => serde_json::json!({ "patterns": { "a": "a" } }),
                "ReindexFileNode" => serde_json::json!({}),
                _ => serde_json::json!({}),
            }
        };

        let registry = builtin_registry();
        let mut derives: Vec<String> = Vec::new();
        let mut incomparables: Vec<String> = Vec::new();
        let mut vus = 0usize;

        for node_type in registry.types() {
            let node = match registry.create(node_type, "n", &minimum(node_type)) {
                Ok(n) => n,
                Err(e) => {
                    incomparables.push(format!("{node_type} : {e}"));
                    continue;
                }
            };
            vus += 1;
            // Le schéma **de cette configuration** : les sorties d'un `Route`
            // sont ses routes.
            let schema = registry.schema_for(node_type, &minimum(node_type)).expect("schéma du type créé");
            // **Le nom ne suffit pas.** Un port présent des deux côtés mais
            // `required` d'un côté seulement change le comportement du
            // runtime : il attend l'entrée, ou il ne l'attend pas. Comparer
            // les seuls noms laissait passer exactement ça — et ça a coûté
            // sept tests d'ingestion au moment d'unifier les deux sources.
            let noms = |ports: &[PortDef]| -> Vec<String> {
                let mut v: Vec<String> = ports
                    .iter()
                    .map(|p| {
                        format!(
                            "{} : {:?}{}",
                            p.name,
                            p.port_type,
                            if p.required { " (requis)" } else { "" }
                        )
                    })
                    .collect();
                v.sort();
                v
            };
            let (se, ne) = (noms(&schema.inputs), noms(&node.inputs()));
            if se != ne {
                derives.push(format!("{node_type} entrées : schéma {se:?} ≠ nœud {ne:?}"));
            }
            let (ss, ns) = (noms(&schema.outputs), noms(&node.outputs()));
            if ss != ns {
                derives.push(format!("{node_type} sorties : schéma {ss:?} ≠ nœud {ns:?}"));
            }
        }

        assert!(
            incomparables.is_empty(),
            "{} type(s) de nœud n'ont pas pu être construits — ajoutez leur \
             configuration minimale à la table ci-dessus plutôt que de les laisser \
             hors du filet :\n  {}",
            incomparables.len(),
            incomparables.join("\n  ")
        );
        assert_eq!(
            vus,
            registry.types().len(),
            "tous les types enregistrés doivent être comparés"
        );
        assert!(
            derives.is_empty(),
            "{} type(s) de nœud dérivent entre leur schéma et leur implémentation :\n  {}",
            derives.len(),
            derives.join("\n  ")
        );
    }
}

/// Fabrique de [`ScanFilesNode`](super::scan_nodes::ScanFilesNode).
#[cfg(feature = "code")]
pub struct ScanFilesNodeFactory;

#[cfg(feature = "code")]
impl NodeFactory for ScanFilesNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(
        &self,
        name: &str,
        _config: &serde_json::Value,
    ) -> Result<Box<dyn super::node::Node>, String> {
        Ok(Box::new(super::scan_nodes::ScanFilesNode::new(name)))
    }
    fn node_type(&self) -> &'static str {
        "ScanFilesNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "ScanFilesNode".into(),
            description: "Balaye les fichiers de la source quand la requête est en mode \
                          balayage (posé par SearchSourceNode) : mots exacts, classés par \
                          mots trouvés puis proximité, bornés au budget de rendu — la méta \
                          dit combien d'autres. Hors mode balayage, il se tait.".into(),
            inputs: vec![PortDef::value("query", PortType::Query, true)],
            outputs: vec![
                PortDef::value("results", PortType::Results, false),
                PortDef::value("meta", PortType::Meta, false),
            ],
            config_params: vec![],
        }
    }
}
