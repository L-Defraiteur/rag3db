//! **A task loads a tool set** (5 December 2026, lot M1 of the MCP client; the form is archi's): `load_tools {set}` is in
//! the starting catalogue; the set it names is kept in the task's folder (`loaded_sets.json`), and its tools are offered
//! from the task's next turn — never in the middle of a turn, never to another task. The mailbox says it, from the host.
//!
//! - A set of the table `teammate/tool_sets.json` hides its tools from the starting catalogue until it is loaded; a call
//!   to one of them before is refused, naming the set. A tool in several sets is offered once any of them is loaded.
//! - **Closed on an error, never opened** (archi's review, 5 December 2026): the table and the servers are two sources;
//!   an error in one leaves the other as it is, and is said once in the mailbox. A table that cannot be read hides at
//!   least the shipped sets' tools and refuses their calls saying why; a server named like a set is set aside.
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
use crate::mcp_client::{self, McpConnection, McpTool, ServerDecl};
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

/// **The sets in force, from their two sources**: the table (or why it cannot be read), the servers that could be
/// read and do not clash with a set, and what is to be said about the rest.
pub(crate) struct SetsInForce {
    pub table: Result<BTreeMap<String, SetDecl>, String>,
    pub servers: BTreeMap<String, ServerDecl>,
    pub problems: Vec<String>,
}

impl SetsInForce {
    /// Every set that can be loaded, by name.
    pub(crate) fn all(&self) -> BTreeMap<String, ToolSet> {
        let mut all: BTreeMap<String, ToolSet> =
            self.table.iter().flatten().map(|(n, d)| (n.clone(), ToolSet::Table(d.clone()))).collect();
        all.extend(self.servers.iter().map(|(n, d)| (n.clone(), ToolSet::Mcp(d.clone()))));
        all
    }

    /// The tools kept out of the catalogue for a task that loaded `loaded`, and why one of them is: those of the
    /// table's sets none of which is loaded; when the table cannot be read, at least the shipped sets' tools.
    fn hidden(&self, loaded: &[String]) -> BTreeMap<String, String> {
        let mut hidden = BTreeMap::new();
        match &self.table {
            Ok(sets) => {
                let open: HashSet<&str> =
                    sets.iter().filter(|(n, _)| loaded.contains(n)).flat_map(|(_, d)| d.tools.iter().map(String::as_str)).collect();
                for (name, d) in sets.iter().filter(|(n, _)| !loaded.contains(n)) {
                    for t in d.tools.iter().filter(|t| !open.contains(t.as_str())) {
                        hidden.entry(t.clone()).or_insert_with(|| {
                            format!("« {t} » belongs to the set « {name} »: load_tools {{\"set\": \"{name}\"}} offers it from your next turn")
                        });
                    }
                }
            }
            Err(e) => {
                for d in tool_sets::table_sets(None).unwrap_or_default().values() {
                    for t in &d.tools {
                        hidden.insert(t.clone(), format!("« {t} » is not offered: the tool sets cannot be read ({e})"));
                    }
                }
            }
        }
        hidden
    }
}

/// A line of the host in the task's mailbox, once: the same text already said is not said again.
fn say_once(files: &TeammateFiles, text: &str) {
    let said = files.mailbox().iter().any(|l| l["from"] == "host" && l["text"] == text);
    if !said {
        let _ = files.append("host", "report", None, text);
    }
}

/// The connected MCP servers (stdio or http), by configuration folder and name, shared by the tasks of the process.
type Running = Mutex<HashMap<(PathBuf, String), Arc<Mutex<Box<dyn McpConnection>>>>>;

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

    /// **The sets in force**: the table's and the servers', each source on its own; a server named like a set of the
    /// table is set aside, and said.
    pub(crate) fn tool_sets(&self) -> SetsInForce {
        let config = self.tool_sets_config();
        let table = tool_sets::table_sets(config.as_deref());
        let mut problems = Vec::new();
        if let Err(e) = &table {
            problems.push(format!("The tool sets cannot be read: {e}"));
        }
        let servers = match mcp_client::servers(config.as_deref()) {
            Ok(servers) => servers,
            Err(e) => {
                problems.push(format!("No MCP server is offered: {e}"));
                BTreeMap::new()
            }
        };
        let servers = servers
            .into_iter()
            .filter(|(name, _)| {
                let clash = table.as_ref().is_ok_and(|sets| sets.contains_key(name));
                if clash {
                    problems.push(format!(
                        "« {name} » is both a set of {} and a server of {}: one name, one set; the server is set aside",
                        tool_sets::TOOL_SETS_TABLE,
                        mcp_client::SERVERS_TABLE
                    ));
                }
                !clash
            })
            .collect();
        SetsInForce { table, servers, problems }
    }

    /// Plays `f` on the server `name`, connected if it is not, or no longer is.
    fn with_mcp_server<T>(&self, name: &str, decl: &ServerDecl, f: impl FnOnce(&mut Box<dyn McpConnection>) -> Result<T, String>) -> Result<T, String> {
        let config = self.tool_sets_config().unwrap_or_default();
        let key = (config.clone(), name.to_string());
        let server = {
            let mut map = running().lock().unwrap_or_else(|p| p.into_inner());
            // A server busy with another call is alive: its lock is never waited for under the map's.
            let alive = map.get(&key).is_some_and(|s| s.try_lock().map(|mut s| s.alive()).unwrap_or(true));
            if !alive {
                map.insert(key.clone(), Arc::new(Mutex::new(mcp_client::connect(name, decl, &config)?)));
            }
            map[&key].clone()
        };
        let mut server = server.lock().unwrap_or_else(|p| p.into_inner());
        f(&mut server)
    }

    /// The server's tools offered, by their full name, and those left out: `(tool, why)`.
    fn mcp_tools(&self, name: &str, decl: &ServerDecl) -> Result<(Vec<(String, McpTool)>, Vec<(String, String)>), String> {
        let tools = self.with_mcp_server(name, decl, |s| s.list_tools())?;
        let mut offered = Vec::new();
        let mut left_out = Vec::new();
        for t in tools {
            match mcp_client::prefixed(name, &t.name) {
                Err(why) => left_out.push((t.name.clone(), why)),
                Ok(_) if !t.read_only => left_out.push((
                    t.name.clone(),
                    format!("« {} » of server « {name} » is not offered: it may write, and needs a person's confirmation the host does not give a task yet", t.name),
                )),
                Ok(full) => offered.push((full, t)),
            }
        }
        Ok((offered, left_out))
    }

    /// **The tools a step sees, with its loaded sets**: `load_tools` when sets exist; the table's tools of no loaded set
    /// hidden; the loaded MCP servers' tools added. What cannot be read or does not answer is said once in the mailbox.
    pub(crate) fn defs_with_tool_sets(&self, files: &TeammateFiles, defs: &mut Vec<ToolDef>) {
        let in_force = self.tool_sets();
        for p in &in_force.problems {
            say_once(files, p);
        }
        let loaded = loaded_sets(files);
        let hidden = in_force.hidden(&loaded);
        defs.retain(|d| !hidden.contains_key(&d.name));
        let sets = in_force.all();
        if sets.is_empty() {
            return;
        }
        if !defs.iter().any(|d| d.name == LOAD_TOOLS) {
            defs.push(load_tools_tool_def(&sets));
        }
        for name in &loaded {
            let Some(decl) = in_force.servers.get(name) else { continue };
            match self.mcp_tools(name, decl) {
                Ok((offered, _)) => {
                    for (full, t) in offered {
                        if !defs.iter().any(|d| d.name == full) {
                            defs.push(ToolDef { name: full, description: format!("[{name}] {}", t.description), parameters: t.input_schema });
                        }
                    }
                }
                Err(e) => say_once(files, &format!("The tools of « {name} » are not offered: {e}")),
            }
        }
    }

    /// **A call of a set**: `load_tools`, a hidden tool (refused, saying why), or `<server>__<tool>` of a loaded MCP
    /// server (played there). `None` for any other call.
    pub(crate) fn call_tool_set(&self, files: &TeammateFiles, call: &ToolCall) -> Option<Turn> {
        if call.name == LOAD_TOOLS {
            return Some(self.load_tools(files, call));
        }
        let in_force = self.tool_sets();
        let loaded = loaded_sets(files);
        if let Some(why) = in_force.hidden(&loaded).remove(&call.name) {
            return Some(refusal(call, why));
        }
        let (server, tool) = mcp_client::split(&call.name)?;
        let Some(decl) = in_force.servers.get(server) else {
            // A server this task loaded that is no longer served: refused with what is wrong, never passed on.
            if loaded.iter().any(|l| l == server) {
                let why = if in_force.problems.is_empty() { format!("the server « {server} » is no longer declared") } else { in_force.problems.join("; ") };
                return Some(refusal(call, why));
            }
            return None;
        };
        if !loaded.iter().any(|l| l == server) {
            return Some(refusal(call, format!("the server « {server} » is not loaded for this task: load_tools {{\"set\": \"{server}\"}} offers its tools from your next turn")));
        }
        let offered = match self.mcp_tools(server, decl) {
            Ok((offered, left_out)) => {
                if let Some((_, why)) = left_out.into_iter().find(|(t, _)| t == tool) {
                    return Some(refusal(call, why));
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
        let in_force = self.tool_sets();
        let sets = in_force.all();
        let Some(found) = sets.get(set) else {
            if let Err(e) = &in_force.table {
                return refusal(call, format!("no tool set « {set} » can be loaded: the tool sets cannot be read ({e})"));
            }
            let names: Vec<&str> = sets.keys().map(String::as_str).collect();
            let mut why = format!("no tool set « {set} »; the sets: {}", if names.is_empty() { "none".into() } else { names.join(", ") });
            if !in_force.problems.is_empty() {
                why.push_str(&format!(" ({})", in_force.problems.join("; ")));
            }
            return refusal(call, why);
        };
        let (tools, left_out) = match found {
            ToolSet::Table(d) => (d.tools.clone(), Vec::new()),
            ToolSet::Mcp(decl) => match self.mcp_tools(set, decl) {
                Ok((offered, left_out)) => (offered.into_iter().map(|(n, _)| n).collect(), left_out.into_iter().map(|(_, why)| why).collect()),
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
        let left_out: Vec<String> = left_out;
        if !left_out.is_empty() {
            r["not_offered"] = json!(left_out);
        }
        Turn::tool_result(&call.id, &call.name, r.to_string())
    }
}
