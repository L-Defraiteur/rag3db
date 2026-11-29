//! **Ports deduced from the wiring, at validation** (the listening node, 29 November 2026): a node whose ports depend
//! on what is wired to it (`ListenNode`: one output per source, of the type of its result) is given them here, from the
//! graph's definition, before the graph is checked and built. Today every other node fixes its own.

use super::checkpoint::GraphDefinition;
use super::node_registry::{NodeRegistry, NodeSchema};

/// The schema of `node` in `def`, with the ports its wiring gives it.
pub fn wired_schema(def: &GraphDefinition, node: &str, registry: &NodeRegistry) -> Option<NodeSchema> {
    let n = def.nodes.iter().find(|n| n.name == node)?;
    registry.schema_for(&n.node_type, &n.config)
}
