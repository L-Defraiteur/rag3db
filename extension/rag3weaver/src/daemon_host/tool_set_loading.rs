//! **A task loads a tool set** (5 December 2026, lot M1 of the MCP client; the form is archi's): `load_tools {set}` is in
//! the starting catalogue; the set it names is kept in the task's folder (`loaded_sets.json`), and its tools are offered
//! from the task's next turn — never in the middle of a turn, never to another task. The mailbox says it, from the host.
//!
//! - A set of the table `teammate/tool_sets.json` hides its tools from the starting catalogue until it is loaded; a call
//!   to one of them before is refused, naming the set.
//! - A set that is an MCP server ([`crate::mcp_client`]) offers the server's tools as `<server>__<tool>`; the server is
//!   started on the first turn that needs it, kept for the next ones, and started again if it died. A tool that writes
//!   (neither `readOnlyHint` nor declared `read_only`) is not offered: it needs a person's confirmation, which the host
//!   does not give a task yet; the load says which tools are left out, and why.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::{json, Value};

use super::teammate::TeammateFiles;
use super::DaemonHost;
use crate::llm::{ToolCall, Turn};
use crate::mcp_client::{self, McpTool, ServerDecl, StdioServer};
use crate::tool_sets::{self, SetDecl};
use crate::tools::ToolDef;

/// The tool that loads a set.
pub(crate) const LOAD_TOOLS: &str = "load_tools";
/// The task's loaded sets, in its folder.
const LOADED_FILE: &str = "loaded_sets.json";

/// A set: declared in the table, or an MCP server.
pub(crate) enum ToolSet {
    Table(SetDecl),
    Mcp(ServerDecl),
}

/// The running MCP servers, by configuration folder and name, shared by the tasks of the process.
type Running = Mutex<HashMap<(PathBuf, String), Arc<Mutex<StdioServer>>>>;

fn running() -> &'static Running {
    static RUNNING: OnceLock<Running> = OnceLock::new();
    RUNNING.get_or_init(Default::default)
}

/// The sets the task of `files` loaded.
pub(crate) fn loaded_sets(files: &TeammateFiles) -> Vec<String> {
    std::fs::read(files.dir.join(LOADED_FILE)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn write_loaded_sets(files: &TeammateFiles, sets: &[String]) -> Result<(), String> {
    let path = files.dir.join(LOADED_FILE);
    std::fs::create_dir_all(&files.dir).map_err(|e| format!("{}: {e}", files.dir.display()))?;
    let new = path.with_extension("json.new");
    std::fs::write(&new, serde_json::to_vec_pretty(sets).unwrap_or_default())
        .and_then(|_| std::fs::rename(&new, &path))
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn refusal(call: &ToolCall, why: impl Into<String>) -> Turn {
    Turn::tool_result(&call.id, &call.name, json!({ "ok": false, "error": why.into() }).to_string())
}

/// `load_tools`, its `set` among the sets in force.
pub(crate) fn load_tools_tool_def(sets: &BTreeMap<String, ToolSet>) -> ToolDef {
    let names: Vec<&str> = sets.keys().map(String::as_str).collect();
    let listed: Vec<String> = sets
        .iter()
        .map(|(n, s)| {
            let what = match s {
                ToolSet::Table(d) => d.description.clone(),
                ToolSet::Mcp(d) => format!("the MCP server « {n} »{}", if d.description.is_empty() { String::new() } else { format!(": {}", d.description) }),
            };
            format!("{n} ({what})")
        })
        .collect();
    ToolDef {
        name: LOAD_TOOLS.into(),
        description: format!(
            "Load a tool set for this task: its tools are offered from your next turn, not in this one. Sets: {}.",
            listed.join("; ")
        ),
        parameters: json!({ "type": "object", "properties": {
            "set": { "type": "string", "enum": names, "description": "The set to load." } },
            "required": ["set"], "additionalProperties": false }),
    }
}

impl DaemonHost {
    fn tool_sets_config(&self) -> Option<PathBuf> {
        self.racines_de_code().ok().map(|r| r.config)
    }

    /// **The sets in force**: the table's, then one per MCP server; a name that is both is refused.
    pub(crate) fn tool_sets(&self) -> Result<BTreeMap<String, ToolSet>, String> {
        let config = self.tool_sets_config();
        let mut all: BTreeMap<String, ToolSet> =
            tool_sets::table_sets(config.as_deref())?.into_iter().map(|(n, d)| (n, ToolSet::Table(d))).collect();
        for (name, decl) in mcp_client::servers(config.as_deref())? {
            if all.contains_key(&name) {
                return Err(format!(
                    "« {name} » is both a set of {} and a server of {}: one name, one set",
                    tool_sets::TOOL_SETS_TABLE,
                    mcp_client::SERVERS_TABLE
                ));
            }
            all.insert(name, ToolSet::Mcp(decl));
        }
        Ok(all)
    }

    /// Plays `f` on the server `name`, started if it is not running or died.
    fn with_mcp_server<T>(&self, name: &str, decl: &ServerDecl, f: impl FnOnce(&mut StdioServer) -> Result<T, String>) -> Result<T, String> {
        let key = (self.tool_sets_config().unwrap_or_default(), name.to_string());
        let server = {
            let mut map = running().lock().unwrap_or_else(|p| p.into_inner());
            // A server busy with another call is alive: its lock is never waited for under the map's.
            let alive = map.get(&key).is_some_and(|s| s.try_lock().map(|mut s| s.alive()).unwrap_or(true));
            if !alive {
                map.insert(key.clone(), Arc::new(Mutex::new(StdioServer::start(name, decl)?)));
            }
            map[&key].clone()
        };
        let mut server = server.lock().unwrap_or_else(|p| p.into_inner());
        f(&mut server)
    }

    /// The server's tools, and those it lists that are not offered, with why.
    fn mcp_tools(&self, name: &str, decl: &ServerDecl) -> Result<(Vec<(String, McpTool)>, Vec<String>), String> {
        let tools = self.with_mcp_server(name, decl, |s| s.list_tools())?;
        let mut offered = Vec::new();
        let mut left_out = Vec::new();
        for t in tools {
            match mcp_client::prefixed(name, &t.name) {
                Err(why) => left_out.push(why),
                Ok(_) if !t.read_only => left_out.push(format!(
                    "« {} » of server « {name} » is not offered: it may write, and needs a person's confirmation the host does not give a task yet",
                    t.name
                )),
                Ok(full) => offered.push((full, t)),
            }
        }
        Ok((offered, left_out))
    }

    /// **The tools a step sees, with its loaded sets**: `load_tools` when sets exist; the table's sets not loaded hidden;
    /// the loaded MCP servers' tools added. A server that does not answer is said in the mailbox, and offers nothing.
    pub(crate) fn defs_with_tool_sets(&self, files: &TeammateFiles, defs: &mut Vec<ToolDef>) {
        if !defs.is_empty() || defs.is_empty() {
            return; // red: not composed yet
        }
        let sets = match self.tool_sets() {
            Ok(s) => s,
            Err(e) => {
                let _ = files.append("host", "report", None, &format!("No tool set is offered: {e}"));
                return;
            }
        };
        if sets.is_empty() {
            return;
        }
        let loaded = loaded_sets(files);
        let hidden: HashSet<&str> = sets
            .iter()
            .filter(|(n, _)| !loaded.contains(n))
            .filter_map(|(_, s)| match s {
                ToolSet::Table(d) => Some(d.tools.iter().map(String::as_str)),
                ToolSet::Mcp(_) => None,
            })
            .flatten()
            .collect();
        defs.retain(|d| !hidden.contains(d.name.as_str()));
        if !defs.iter().any(|d| d.name == LOAD_TOOLS) {
            defs.push(load_tools_tool_def(&sets));
        }
        for name in &loaded {
            let Some(ToolSet::Mcp(decl)) = sets.get(name) else { continue };
            match self.mcp_tools(name, decl) {
                Ok((offered, _)) => {
                    for (full, t) in offered {
                        if !defs.iter().any(|d| d.name == full) {
                            defs.push(ToolDef { name: full, description: format!("[{name}] {}", t.description), parameters: t.input_schema });
                        }
                    }
                }
                Err(e) => {
                    let _ = files.append("host", "report", None, &format!("The tools of « {name} » are not offered this turn: {e}"));
                }
            }
        }
    }

    /// **A call of a set**: `load_tools`, a tool of a table set not loaded (refused), or `<server>__<tool>` of a loaded
    /// MCP server (played there). `None` for any other call.
    pub(crate) fn call_tool_set(&self, files: &TeammateFiles, call: &ToolCall) -> Option<Turn> {
        if !call.name.is_empty() || call.name.is_empty() {
            return None; // red: not routed yet
        }
        if call.name == LOAD_TOOLS {
            return Some(self.load_tools(files, call));
        }
        let sets = self.tool_sets().ok()?;
        let loaded = loaded_sets(files);
        for (name, set) in &sets {
            if let ToolSet::Table(d) = set {
                if !loaded.contains(name) && d.tools.iter().any(|t| *t == call.name) {
                    return Some(refusal(call, format!("« {} » belongs to the set « {name} »: load_tools {{\"set\": \"{name}\"}} offers it from your next turn", call.name)));
                }
            }
        }
        let (server, tool) = mcp_client::split(&call.name)?;
        let Some(ToolSet::Mcp(decl)) = sets.get(server) else { return None };
        if !loaded.iter().any(|l| l == server) {
            return Some(refusal(call, format!("the server « {server} » is not loaded for this task: load_tools {{\"set\": \"{server}\"}} offers its tools from your next turn")));
        }
        let offered = match self.mcp_tools(server, decl) {
            Ok((offered, left_out)) => {
                if let Some(why) = left_out.iter().find(|w| w.starts_with(&format!("« {tool} »"))) {
                    return Some(refusal(call, why.clone()));
                }
                offered
            }
            Err(e) => return Some(refusal(call, e)),
        };
        if !offered.iter().any(|(_, t)| t.name == tool) {
            return Some(refusal(call, format!("the server « {server} » has no tool « {tool} »")));
        }
        let arguments: Value = serde_json::from_str(&call.arguments).unwrap_or_else(|_| json!({}));
        Some(match self.with_mcp_server(server, decl, |s| s.call_tool(tool, arguments)) {
            Ok((text, false)) => Turn::tool_result(&call.id, &call.name, text),
            Ok((text, true)) => refusal(call, text),
            Err(e) => refusal(call, e),
        })
    }

    /// `load_tools {set}`: kept for the task, said in its mailbox; its tools from the next turn.
    fn load_tools(&self, files: &TeammateFiles, call: &ToolCall) -> Turn {
        let args: Value = serde_json::from_str(&call.arguments).unwrap_or(Value::Null);
        let Some(set) = args["set"].as_str().filter(|s| !s.is_empty()) else {
            return refusal(call, "load_tools: « set » is expected");
        };
        let sets = match self.tool_sets() {
            Ok(s) => s,
            Err(e) => return refusal(call, e),
        };
        let Some(found) = sets.get(set) else {
            let names: Vec<&str> = sets.keys().map(String::as_str).collect();
            return refusal(call, format!("no tool set « {set} »; the sets: {}", if names.is_empty() { "none".into() } else { names.join(", ") }));
        };
        let (tools, left_out) = match found {
            ToolSet::Table(d) => (d.tools.clone(), Vec::new()),
            ToolSet::Mcp(decl) => match self.mcp_tools(set, decl) {
                Ok((offered, left_out)) => (offered.into_iter().map(|(n, _)| n).collect(), left_out),
                Err(e) => return refusal(call, e),
            },
        };
        let mut loaded = loaded_sets(files);
        let already = loaded.iter().any(|l| l == set);
        if !already {
            loaded.push(set.to_string());
            if let Err(e) = write_loaded_sets(files, &loaded) {
                return refusal(call, e);
            }
            let _ = files.append("host", "report", None, &format!("Tool set loaded: {set}. Its tools are offered from the next turn."));
        }
        let mut r = json!({ "ok": true, "set": set, "from_next_turn": true, "already_loaded": already, "tools": tools });
        if !left_out.is_empty() {
            r["not_offered"] = json!(left_out);
        }
        Turn::tool_result(&call.id, &call.name, r.to_string())
    }
}
