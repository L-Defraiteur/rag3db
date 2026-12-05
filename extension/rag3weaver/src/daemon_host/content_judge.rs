//! Content eligibility is a pure declared graph; the question uses the common prompt loader.
//! No model, tool, storage or network service is provided to this decision graph.
use std::sync::Arc;
use serde_json::{json, Value};
use crate::dataflow::graph_tool::{execute_definition, GraphTool, NodeTypePolicy};
use crate::dataflow::ServiceRegistry;
use super::DaemonHost;

const GRAPH: &str = include_str!("../../templates/teammate/graphs/content_judge.mmd");
const QUESTION: &str = include_str!("../../templates/teammate/prompts/content_judge.md");

impl DaemonHost {
    pub(crate) fn content_judge_eligible(&self, facts: &Value) -> Result<bool, String> {
        let path = self.racines_de_code()?.config.join("templates/teammate/graphs/content_judge.mmd");
        let source = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => GRAPH.to_string(),
            Err(e) => return Err(format!("content judge policy {}: {e}", path.display())),
        };
        let nodes = super::step_graphs::node_registry();
        let graph = GraphTool::from_mermaid(&source).and_then(|g| g.bind(nodes)).map_err(|e| e.to_string())?;
        let definition = graph.instantiate(&json!({"step":facts})).map_err(|e| e.to_string())?;
        let raw = execute_definition(&definition, nodes, Arc::new(ServiceRegistry::new()), &NodeTypePolicy::only(["RhaiNode", "ValueNode"]), graph.result()).map_err(|e| e.to_string())?;
        let result: Value = serde_json::from_str(&raw).map_err(|e| format!("content judge policy result: {e}"))?;
        match result["verdict"].as_str() {
            Some("ask") => Ok(true),
            Some("skip") => Ok(false),
            _ => Err(format!("content judge policy must return ask or skip: {result}")),
        }
    }

    pub(crate) fn content_judge_question(&self, request: &str, reports: &str) -> String {
        let source = self.user_prompt("content_judge").unwrap_or_else(|| QUESTION.trim_end().to_string());
        super::prompts::fill(&source, &[("request", request), ("reports", reports)])
    }
}
