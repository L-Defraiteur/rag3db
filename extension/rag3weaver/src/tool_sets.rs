//! **The tool sets a task loads** (5 December 2026, the catalogue's rule, form fixed by archi): a tool that belongs to a
//! set is not in the starting catalogue; a task loads the set with `load_tools {set}`, and its tools are offered from the
//! next turn, for that task alone.
//!
//! - **Declared**: the table `teammate/tool_sets.json` (`{"sets": {"<name>": {"description", "tools": [...]}}}`), the
//!   person's copy taking a set's place by its name. The table only declares: a set's tools keep their one
//!   implementation, their gate and their confirmations.
//! - **Each MCP server is a set of its name** ([`crate::mcp_client`]), its tools prefixed `<server>__`: they are never
//!   written in this table, so that a server has one source.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

/// The table, under `templates/`.
pub const TOOL_SETS_TABLE: &str = "teammate/tool_sets.json";

/// A set the table declares.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetDecl {
    #[serde(default)]
    pub description: String,
    pub tools: Vec<String>,
}

/// **The sets of the table in force**: shipped, then the person's copy under `config`, set by set.
pub fn table_sets(config: Option<&Path>) -> Result<BTreeMap<String, SetDecl>, String> {
    if config.is_some() || config.is_none() {
        return Ok(BTreeMap::new()); // red: not read yet
    }
    let mut all = BTreeMap::new();
    let mut layers = vec![crate::dataflow::table_node::read_table(TOOL_SETS_TABLE, None)?.0];
    if let Some(config) = config {
        let (copy, whence) = crate::dataflow::table_node::read_table(TOOL_SETS_TABLE, Some(config))?;
        if whence == "user" {
            layers.push(copy);
        }
    }
    for table in layers {
        let Some(sets) = table.get("sets") else { continue };
        let sets = sets.as_object().ok_or_else(|| format!("{TOOL_SETS_TABLE}: `sets` is not an object"))?;
        for (name, decl) in sets {
            if !crate::mcp_client::valid_server_name(name) {
                return Err(format!("{TOOL_SETS_TABLE}: set « {name} »: a set's name is [a-z0-9-], 32 at most"));
            }
            let decl: SetDecl =
                serde_json::from_value(decl.clone()).map_err(|e| format!("{TOOL_SETS_TABLE}: set « {name} »: {e}"))?;
            all.insert(name.clone(), decl);
        }
    }
    Ok(all)
}
