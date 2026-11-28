//! The witnesses of the lot `value-node` (28 November 2026).
use super::*;
use std::sync::Arc;

use serde_json::json;

use crate::dataflow::graph_tool::{execute_definition, GraphTool, NodeTypePolicy};
use crate::dataflow::{NodeRegistry, ServiceRegistry};

fn registry() -> NodeRegistry {
    let mut r = NodeRegistry::new();
    crate::dataflow::node_factories::register_builtins(&mut r);
    r
}

/// **A value node gives its value to the node it is wired to**: a graph runs with a `ValueNode` wired into a script,
/// and the script receives the value; its schema declares its output with the type of its configuration.
#[test]
fn a_value_node_gives_its_value_to_the_node_it_is_wired_to() {
    let r = registry();
    let mmd = "%% tool: t\n%% description: a witness\n%% result: read.result\ngraph LR\n    n[\"ValueNode(type='Map', value={\"candidates\": 5})\"]\n    read[\"RhaiNode(script='input')\"]\n    n -->|value:value| read\n";
    let tool = GraphTool::from_mermaid(mmd).and_then(|t| t.bind(&r)).expect("the graph binds");
    let def = tool.instantiate(&json!({})).expect("no params");
    let out = execute_definition(&def, &r, Arc::new(ServiceRegistry::new()), &NodeTypePolicy::All, tool.result()).expect("the graph runs");
    let out: Value = serde_json::from_str(&out).expect("JSON");
    assert_eq!(out, json!({ "candidates": 5 }), "the script read the value");
    let schema = r.schema_for("ValueNode", &json!({ "type": "Any", "value": 1 })).unwrap();
    assert_eq!((schema.outputs[0].name.as_ref(), schema.outputs[0].port_type), ("value", PortType::Any));
    assert!(schema.inputs.is_empty(), "no input");
}

/// **A type that does not carry JSON, or no value, is refused by name.**
#[test]
fn a_value_node_without_a_value_or_with_a_type_that_carries_no_json_is_refused() {
    let e = ValueNodeFactory.create("n", &json!({ "type": "Results", "value": 1 })).err().unwrap_or_default();
    assert!(e.contains("« Results »") && e.contains("Map"), "{e}");
    let e = ValueNodeFactory.create("n", &json!({ "type": "Map" })).err().unwrap_or_default();
    assert!(e.contains("`value`"), "{e}");
}
