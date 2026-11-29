//! The witness of `ReadTableNode`: a declared graph gives a shipped table to a script, then the user's copy in its
//! place, without recompiling; a path is refused.

use std::sync::Arc;

use serde_json::{json, Value};

use super::USER_CONFIG_SERVICE;
use crate::dataflow::graph_tool::{execute_definition, GraphTool, NodeTypePolicy};
use crate::dataflow::{NodeRegistry, ServiceRegistry};

fn run(table: &str, config: &std::path::Path) -> Result<Value, String> {
    let mut r = NodeRegistry::new();
    crate::dataflow::node_factories::register_builtins(&mut r);
    let mmd = format!(
        "%% tool: t\n%% description: a witness\n%% result: read.result\ngraph LR\n    t[\"ReadTableNode(name='{table}')\"]\n    read[\"RhaiNode(script='input.roles.small')\"]\n    t -->|table:value| read\n"
    );
    let tool = GraphTool::from_mermaid(&mmd).and_then(|t| t.bind(&r)).map_err(|e| e.to_string())?;
    let def = tool.instantiate(&json!({})).map_err(|e| e.to_string())?;
    let mut services = ServiceRegistry::new();
    services.register(USER_CONFIG_SERVICE, config.to_path_buf());
    let out = execute_definition(&def, &r, Arc::new(services), &NodeTypePolicy::All, tool.result()).map_err(|e| e.to_string())?;
    serde_json::from_str(&out).map_err(|e| e.to_string())
}

/// **A script reads a declared table by its name**: the shipped one, then the user's copy in its place.
#[test]
fn a_script_reads_a_declared_table_by_its_name_and_the_users_copy_takes_its_place() {
    let d = tempfile::tempdir().unwrap();
    let name = "models/roles.json";
    assert_eq!(run(name, d.path()).expect("the graph runs"), json!(["gemini-3.1-flash-lite"]), "the shipped table");
    let copy = d.path().join("templates").join(name);
    std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
    std::fs::write(&copy, r#"{ "roles": { "small": ["my-small-model"] } }"#).unwrap();
    assert_eq!(run(name, d.path()).expect("the graph runs"), json!(["my-small-model"]), "the user's copy, without recompiling");
    for path in ["../secrets.json", "/etc/passwd.json", "models/roles.md"] {
        let e = run(path, d.path()).expect_err(path);
        assert!(e.contains(path) && e.contains("name"), "{e}");
    }
}

/// **The backend's own table comes first** (versioned with the backend, 29 November 2026): `<backend>/tables/<name>`
/// takes the place of the user's copy and of the shipped one.
#[test]
fn the_backends_own_table_comes_before_the_users_copy_and_the_shipped_one() {
    let d = tempfile::tempdir().unwrap();
    let name = "models/roles.json";
    let user = d.path().join("config/templates").join(name);
    std::fs::create_dir_all(user.parent().unwrap()).unwrap();
    std::fs::write(&user, r#"{ "roles": { "small": ["the-users"] } }"#).unwrap();
    let backend = d.path().join("backend");
    let own = backend.join("tables").join(name);
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::write(&own, r#"{ "roles": { "small": ["the-backends"] } }"#).unwrap();
    let (table, whence) = super::read_table_in(name, Some(&backend), Some(&d.path().join("config"))).expect("read");
    assert_eq!((table["roles"]["small"].clone(), whence), (json!(["the-backends"]), "backend"));
    std::fs::remove_file(&own).unwrap();
    let (table, whence) = super::read_table_in(name, Some(&backend), Some(&d.path().join("config"))).expect("read");
    assert_eq!((table["roles"]["small"].clone(), whence), (json!(["the-users"]), "user"));
}
