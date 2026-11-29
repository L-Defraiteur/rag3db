//! **Ports deduced from the wiring, at validation** (the listening node, 29 November 2026): a node whose ports depend
//! on what is wired to it (`ListenNode`: one output per source, of the type of its result) is given them here, from the
//! graph's definition, before the graph is checked (`check_port_types`) and built (`DataflowGraph::from_definition`).
//! Every other node fixes its own.
//!
//! Each edge into the input `channels` of such a node becomes a source, named after its node (a second edge from the
//! same node is numbered); the edge is led to an input of that name, so that the node knows which end comes from
//! which source, and the sources are written in its configuration under [`WIRED_KEY`], with their types.

use serde_json::{json, Value};

use super::checkpoint::GraphDefinition;
use super::node_registry::{NodeRegistry, NodeSchema};
use super::port::PortType;

/// The key of a wired node's configuration that holds its sources: `[{name, type}]`.
pub const WIRED_KEY: &str = "wired_sources";

/// The input a wired node takes its sources on, as the author writes it.
pub const CHANNELS: &str = "channels";

/// **`def` with the ports its wiring gives**: each wired node's sources written in its configuration, the edges into
/// its `channels` led to the input of their source. A node already wired is left as it is.
pub fn wire(def: &GraphDefinition, registry: &NodeRegistry) -> GraphDefinition {
    let mut out = def.clone();
    for i in 0..out.nodes.len() {
        let (name, node_type) = (out.nodes[i].name.clone(), out.nodes[i].node_type.clone());
        if !registry.wired(&node_type) || out.nodes[i].config.get(WIRED_KEY).is_some() {
            continue;
        }
        let mut sources: Vec<Value> = Vec::new();
        for e in out.edges.iter_mut().filter(|e| e.to_node == name && e.to_port == CHANNELS) {
            let source = def.nodes.iter().find(|n| n.name == e.from_node);
            let port_type = source
                .and_then(|s| {
                    registry.result_type(&s.node_type, &s.config).or_else(|| {
                        let schema = registry.schema_for(&s.node_type, &s.config)?;
                        schema.outputs.iter().find(|p| p.name == e.from_port).map(|p| p.port_type)
                    })
                })
                .unwrap_or(PortType::Any);
            let mut port = e.from_node.clone();
            let mut n = 2;
            while sources.iter().any(|s| s["name"] == port.as_str()) {
                port = format!("{}_{n}", e.from_node);
                n += 1;
            }
            e.to_port = port.clone();
            sources.push(json!({ "name": port, "type": port_type }));
        }
        let config = &mut out.nodes[i].config;
        if !config.is_object() {
            *config = json!({});
        }
        config[WIRED_KEY] = Value::Array(sources);
    }
    out
}

/// The sources a wired node's configuration holds: `(name, type)`.
pub fn sources(config: &Value) -> Vec<(String, PortType)> {
    config[WIRED_KEY]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| Some((s["name"].as_str()?.to_string(), serde_json::from_value(s["type"].clone()).unwrap_or(PortType::Any))))
        .collect()
}

/// The schema of `node` in `def`, with the ports its wiring gives it.
pub fn wired_schema(def: &GraphDefinition, node: &str, registry: &NodeRegistry) -> Option<NodeSchema> {
    let wired = wire(def, registry);
    let n = wired.nodes.iter().find(|n| n.name == node)?;
    registry.schema_for(&n.node_type, &n.config)
}
