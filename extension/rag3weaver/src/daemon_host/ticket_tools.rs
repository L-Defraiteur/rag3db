//! Read the same ticket sources as the board, bounded by the backend's captured workspace.
use crate::llm::{ToolCall, Turn};
use crate::tools::ToolDef;
use serde_json::{json, Value};
use std::path::PathBuf;

#[path = "ticket_filters.rs"]
mod filters;

pub(super) struct TicketTools {
    root: PathBuf,
    namespace: String,
}

impl TicketTools {
    pub(super) fn capture(root: Option<PathBuf>) -> Option<Self> {
        let root = root?.canonicalize().ok()?;
        let namespace = blake3::hash(root.as_os_str().as_encoded_bytes()).to_hex().to_string();
        Some(Self { root, namespace })
    }

    pub(super) fn defs(&self) -> Vec<ToolDef> {
        let mut defs = vec![
            ToolDef { name: "list_tickets".into(), description: "List or search this project's ticket sources. state is open (default), closed or all. Returns scoped IDs for read_ticket and raw header fields. A closed ticket does not prove deployment. filters is an AND of qualified creation periods from the declared Ouvert le header; bounds are inclusive ISO days. Unknown dates are returned separately, never inferred from prose, filename, Git or mtime. Actor/comment/mention/assignment history filters are not yet available. No project or path override.".into(), parameters: json!({"type":"object","properties":{"state":{"type":"string","enum":["open","closed","all"]},"query":{"type":"string"},"filters":{"type":"array","items":{"type":"object","properties":{"kind":{"type":"string","enum":["creation"]},"from":{"type":"string","description":"Inclusive ISO day YYYY-MM-DD"},"to":{"type":"string","description":"Inclusive ISO day YYYY-MM-DD"}},"required":["kind"],"anyOf":[{"required":["from"]},{"required":["to"]}],"additionalProperties":false}}},"additionalProperties":false}) },
            ToolDef { name: "read_ticket".into(), description: "Read the exact current Markdown of a ticket by its project-scoped ID returned by list_tickets, including explicitly requested closed tickets. Reads the source again on each call; no deployment verdict is inferred.".into(), parameters: json!({"type":"object","properties":{"id":{"type":"string"}},"required":["id"],"additionalProperties":false}) },
        ];
        if !cfg!(feature = "code") {
            defs[0].parameters["properties"].as_object_mut().expect("tool schema").remove("filters");
            defs[0].description = "List or search this project's ticket sources. state is open (default), closed or all. Returns scoped IDs for read_ticket and raw header fields. Creation-date filters require the code feature and are unavailable in this build. No project or path override.".into();
        }
        defs
    }

    pub(super) fn call(&self, call: &ToolCall) -> Option<Turn> {
        if !matches!(call.name.as_str(), "list_tickets" | "read_ticket") { return None; }
        let result = serde_json::from_str::<Value>(&call.arguments).map_err(|e| format!("ticket arguments: {e}")).and_then(|args| self.read(&call.name, &args));
        let result = result.unwrap_or_else(|e| json!({"ok":false,"error":e}));
        Some(Turn::tool_result(&call.id, &call.name, result.to_string()))
    }

    fn read(&self, name: &str, args: &Value) -> Result<Value, String> {
        if self.root.canonicalize().ok().as_ref() != Some(&self.root) { return Err("ticket project authority changed".into()); }
        let object = args.as_object().ok_or("ticket arguments must be an object")?;
        let allowed: &[&str] = if name == "list_tickets" { &["state", "query", "filters"] } else { &["id"] };
        if object.keys().any(|k| !allowed.contains(&k.as_str())) { return Err("ticket tools do not accept project, path or other overrides".into()); }
        let table = crate::tickets::TicketTable::shipped()?;
        let read = crate::tickets::all_tickets(&self.root, &table);
        let tickets = read["tickets"].as_array().ok_or("ticket reader did not return tickets")?;
        let id_of = |t: &Value| format!("{}:{}", self.namespace, t["path"].as_str().unwrap_or_default());
        if name == "list_tickets" {
            let state = match object.get("state") { None => "open", Some(Value::String(s)) => s, _ => return Err("state must be open, closed or all".into()) };
            if !matches!(state, "open" | "closed" | "all") { return Err("state must be open, closed or all".into()); }
            let query = match object.get("query") { None => String::new(), Some(Value::String(s)) => s.to_lowercase(), _ => return Err("query must be text".into()) };
            let filters = match filters::Filters::parse(args.get("filters")) { Ok(f) => f, Err(e) => return Ok(e) };
            let rows: Vec<Value> = tickets.iter().filter(|t| state == "all" || (state == "closed") == (t["closed"] == true))
                .filter(|t| query.is_empty() || t.to_string().to_lowercase().contains(&query))
                .map(|t| { let mut row = t.clone(); row["id"] = json!(id_of(t)); row }).collect();
            return Ok(filters.apply(rows, &read["misfiled"]));
        }
        let id = args["id"].as_str().ok_or("read_ticket requires a scoped id from list_tickets")?;
        let ticket = tickets.iter().find(|t| id_of(t) == id).ok_or("ticket id is not a ticket of this project")?;
        let path = ticket["path"].as_str().ok_or("ticket has no source")?;
        let source = crate::tickets::ticket_source(&self.root, path)?;
        let content = std::fs::read_to_string(source).map_err(|e| format!("ticket read: {e}"))?;
        Ok(json!({"id":id,"path":path,"content":content,"ticket":ticket}))
    }
}

#[cfg(test)]
#[path = "ticket_tools_tests.rs"]
mod tests;
