//! **A content copied in several places takes one place in a list of results** (ticket « les dix premiers de
//! search_code rendent plusieurs copies d'un même contenu », 14 November 2026). Results that carry the same value of a
//! declared field (`_content_hash` for the code) are one result: the first by rank keeps its place, the others leave
//! the list and go under it, in `copies`, each with its `uuid` and the fields of `copy_fields`. Placed before the
//! page, the page counts distinct contents.
//!
//! The field is read from the base, by the same enrichment as `ResolveParentNode`, because a result before the page
//! carries its uuid and its score, not its fields. A result without the field (or with an empty one) is never folded.
//! Generic: it knows neither the code nor the field; `field=''` lets the list pass, as `CallersHopNode(from=0)`.

use std::collections::{BTreeMap, HashMap};

use crate::connection::CypherValue;
use crate::search::SearchResult;
use crate::search_strategy::UnifiedResult;

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{take_or_clone, PortDef, PortType, PortValue, QueryPayload};
use super::services::ConnService;

pub struct CollapseCopiesNode {
    node_name: String,
    field: String,
    copy_fields: Vec<String>,
}

impl CollapseCopiesNode {
    pub fn new(name: &str, field: &str, copy_fields: Vec<String>) -> Self {
        Self { node_name: name.to_string(), field: field.to_string(), copy_fields }
    }
}

/// `results` folded by the value of `field` read in `read` (the same rows, in the same order): the first of each value
/// keeps its place, the others go under it in `copies`, with `copy_fields`.
pub fn collapse_copies(results: Vec<UnifiedResult>, read: &[SearchResult], field: &str, copy_fields: &[String]) -> Vec<UnifiedResult> {
    let mut first: HashMap<String, usize> = HashMap::new();
    let mut kept: Vec<UnifiedResult> = Vec::with_capacity(results.len());
    for (r, row) in results.into_iter().zip(read) {
        let key = row.data.as_ref().and_then(|d| d.get(field)).and_then(|v| match v {
            CypherValue::String(s) if !s.is_empty() => Some(s.clone()),
            _ => None,
        });
        match key.as_ref().and_then(|k| first.get(k)).copied() {
            Some(i) => {
                let mut copy = BTreeMap::new();
                copy.insert("uuid".to_string(), CypherValue::String(r.uuid.clone()));
                for f in copy_fields {
                    if let Some(v) = row.data.as_ref().and_then(|d| d.get(f)) {
                        copy.insert(f.clone(), v.clone());
                    }
                }
                kept[i].copies.push(copy);
                kept[i].copies.extend(r.copies);
            }
            None => {
                if let Some(k) = key {
                    first.insert(k, kept.len());
                }
                kept.push(r);
            }
        }
    }
    kept
}

impl Node for CollapseCopiesNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "CollapseCopiesNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({ "field": self.field, "copy_fields": self.copy_fields.join("|") })))
    }
    fn inputs(&self) -> Vec<PortDef> {
        CollapseCopiesNodeFactory.schema().inputs
    }
    fn outputs(&self) -> Vec<PortDef> {
        CollapseCopiesNodeFactory.schema().outputs
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let results = ctx
            .take_input("results")
            .and_then(|pv| take_or_clone::<Vec<UnifiedResult>>(pv))
            .ok_or("CollapseCopiesNode: missing 'results' input")?;
        let qp = ctx
            .take_input("query")
            .and_then(|pv| take_or_clone::<QueryPayload>(pv))
            .ok_or("CollapseCopiesNode: missing 'query' input")?;
        ctx.metric("avant", results.len() as f64);
        // Nothing to fold: an empty field, fewer than two results, or no resolved target (the scan mode, whose
        // results do not come this way).
        let target = match qp.target {
            Some(t) if !self.field.is_empty() && results.len() > 1 => t,
            _ => {
                ctx.metric("apres", results.len() as f64);
                ctx.set_output("results", PortValue::new(results));
                return Ok(());
            }
        };
        let conn = ctx.service::<ConnService>("conn").ok_or("CollapseCopiesNode: 'conn' service not found")?.0.clone();
        let entity = match &target.occurrence_projection {
            Some(p) => p.entity.clone(),
            None => target.parent_table.clone(),
        };
        let mut fields = vec![self.field.clone()];
        fields.extend(self.copy_fields.iter().filter(|f| **f != self.field).cloned());
        let mut read: Vec<SearchResult> = results.iter().cloned().map(SearchResult::from).collect();
        let backend = super::generic_search_nodes::moteur_de_recherche(ctx, &conn);
        crate::search::enrich_results_with_data_via_backend(backend.as_ref(), &entity, &fields, &mut read)
            .map_err(|e| format!("CollapseCopiesNode: reading {} failed: {e}", self.field))?;
        let kept = collapse_copies(results, &read, &self.field, &self.copy_fields);
        ctx.metric("apres", kept.len() as f64);
        ctx.set_output("results", PortValue::new(kept));
        Ok(())
    }
}

pub struct CollapseCopiesNodeFactory;

fn split_fields(s: &str) -> Vec<String> {
    s.split('|').map(str::trim).filter(|f| !f.is_empty()).map(str::to_string).collect()
}

impl NodeFactory for CollapseCopiesNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let field = config.get("field").and_then(|v| v.as_str()).unwrap_or("");
        let copy_fields = split_fields(config.get("copy_fields").and_then(|v| v.as_str()).unwrap_or(""));
        if field.is_empty() && !copy_fields.is_empty() {
            return Err("CollapseCopiesNode: copy_fields without a field folds nothing".into());
        }
        Ok(Box::new(CollapseCopiesNode::new(name, field, copy_fields)))
    }
    fn node_type(&self) -> &'static str {
        "CollapseCopiesNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "CollapseCopiesNode".into(),
            description: "Results with the same value of a field are one result: the first keeps its place, the \
                          others go under it in `copies` — before the page, the page counts distinct contents."
                .into(),
            inputs: vec![
                PortDef::value("results", PortType::Results, true),
                PortDef::value("query", PortType::Query, true),
            ],
            outputs: vec![PortDef::value("results", PortType::Results, false)],
            config_params: vec![
                ConfigParam {
                    name: "field".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("")),
                    description: "The field whose equal values are one result (_content_hash); empty: nothing folded".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "copy_fields".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: None,
                    description: "The fields each copy keeps, separated by | (file_path|start_line)".into(),
                    choices: None,
                    json_schema: None,
                },
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bare(uuid: &str, score: f64) -> SearchResult {
        SearchResult { uuid: uuid.into(), score, entity: None, data: None, chunk: None, chunks: None, sans_vecteur: false }
    }

    fn r(uuid: &str, score: f64) -> UnifiedResult {
        UnifiedResult::from(bare(uuid, score))
    }

    fn row(uuid: &str, hash: Option<&str>, path: &str) -> SearchResult {
        let mut s = bare(uuid, 0.0);
        let mut d = BTreeMap::new();
        if let Some(h) = hash {
            d.insert("_content_hash".to_string(), CypherValue::String(h.into()));
        }
        d.insert("file_path".to_string(), CypherValue::String(path.into()));
        s.data = Some(d);
        s
    }

    /// **The first of a content keeps its place, its copies go under it with their declared fields; a result
    /// without the field is never folded; the order of the others is kept.**
    #[test]
    fn the_first_of_a_content_keeps_its_place_and_its_copies_go_under_it() {
        let results = vec![r("a", 0.9), r("x", 0.8), r("b", 0.7), r("n1", 0.6), r("n2", 0.5), r("c", 0.4)];
        let read = vec![
            row("a", Some("h1"), "a.rs"),
            row("x", Some("h2"), "x.rs"),
            row("b", Some("h1"), "b.rs"),
            row("n1", None, "n1.rs"),
            row("n2", Some(""), "n2.rs"),
            row("c", Some("h1"), "c.rs"),
        ];
        let kept = collapse_copies(results, &read, "_content_hash", &["file_path".to_string()]);
        let uuids: Vec<&str> = kept.iter().map(|k| k.uuid.as_str()).collect();
        assert_eq!(uuids, ["a", "x", "n1", "n2"]);
        let copies: Vec<(String, String)> = kept[0]
            .copies
            .iter()
            .map(|c| (c["uuid"].as_str().unwrap().to_string(), c["file_path"].as_str().unwrap().to_string()))
            .collect();
        assert_eq!(copies, [("b".to_string(), "b.rs".to_string()), ("c".to_string(), "c.rs".to_string())]);
        assert!(kept[1..].iter().all(|k| k.copies.is_empty()));
    }
}
