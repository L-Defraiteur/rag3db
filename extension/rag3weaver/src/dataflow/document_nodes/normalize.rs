//! `NormalizeTableNode` (2 December 2026): not built yet.

use serde_json::Value;

use crate::dataflow::node::Node;
use crate::dataflow::node_registry::{DryRun, NodeFactory, NodeSchema};

pub struct NormalizeTableNodeFactory;

impl NodeFactory for NormalizeTableNodeFactory {
    fn dry_run(&self, _config: &Value) -> DryRun {
        DryRun::Undeclared
    }
    fn create(&self, _name: &str, _config: &Value) -> Result<Box<dyn Node>, String> {
        Err("NormalizeTableNode: not built yet".into())
    }
    fn node_type(&self) -> &str {
        "NormalizeTableNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema { node_type: "NormalizeTableNode".into(), description: "not built yet".into(), inputs: vec![], outputs: vec![], config_params: vec![] }
    }
}

#[cfg(test)]
#[path = "normalize_tests.rs"]
mod tests;
