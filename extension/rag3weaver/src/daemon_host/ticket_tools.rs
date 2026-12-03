//! Read the same ticket sources as the board, bounded by the backend's captured workspace.
use crate::llm::{ToolCall, Turn};
use crate::tools::ToolDef;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;

#[path = "ticket_search.rs"]
mod search;

#[path = "ticket_filters.rs"]
mod filters;

pub(super) struct TicketTools<'a> {
    root: PathBuf,
    namespace: String,
    board: Option<Box<dyn Fn() -> Value + Send + Sync + 'a>>,
    searcher: Option<Arc<dyn crate::tool_outputs::OutputSearch>>,
}

impl<'a> TicketTools<'a> {
    pub(super) fn capture(root: Option<PathBuf>) -> Option<Self> {
        let root = root?.canonicalize().ok()?;
        let namespace = blake3::hash(root.as_os_str().as_encoded_bytes()).to_hex().to_string();
        Some(Self { root, namespace, board: None, searcher: None })
    }

    pub(super) fn with_host(mut self, host: &'a super::DaemonHost) -> Self {
        self.board = Some(Box::new(move || host.board()));
        self
    }
    pub(super) fn with_searcher(mut self, searcher: Option<Arc<dyn crate::tool_outputs::OutputSearch>>) -> Self {
        self.searcher = searcher;
        self
    }

    pub(super) fn defs(&self) -> Vec<ToolDef> {
        let mut defs = vec![
            ToolDef { name: "list_tickets".into(), description: "List this project's ticket sources. query is a metadata substring, not hybrid search; use search_tickets for body passages. state is open (default), closed or all. Returns scoped IDs for read_ticket and raw header fields. A closed ticket does not prove deployment. filters is an AND of qualified creation periods from the declared Ouvert le header; bounds are inclusive ISO days. Unknown dates are returned separately, never inferred from prose, filename, Git or mtime. Actor/comment/mention/assignment history filters are not yet available. No project or path override.".into(), parameters: json!({"type":"object","properties":{"state":{"type":"string","enum":["open","closed","all"]},"query":{"type":"string"},"filters":{"type":"array","items":{"type":"object","properties":{"kind":{"type":"string","enum":["creation"]},"from":{"type":"string","description":"Inclusive ISO day YYYY-MM-DD"},"to":{"type":"string","description":"Inclusive ISO day YYYY-MM-DD"}},"required":["kind"],"anyOf":[{"required":["from"]},{"required":["to"]}],"additionalProperties":false}}},"additionalProperties":false}) },
            ToolDef { name: "read_ticket".into(), description: "Read the exact current Markdown of a ticket by its project-scoped ID returned by list_tickets, including explicitly requested closed tickets. Reads the source again on each call; no deployment verdict is inferred.".into(), parameters: json!({"type":"object","properties":{"id":{"type":"string"}},"required":["id"],"additionalProperties":false}) },
        ];
        if !cfg!(feature = "code") {
            defs[0].parameters["properties"].as_object_mut().expect("tool schema").remove("filters");
            defs[0].description = "List this project's ticket sources. query is a metadata substring, not hybrid search; use search_tickets for body passages. state is open (default), closed or all. Returns scoped IDs for read_ticket and raw header fields. Creation-date filters require the code feature and are unavailable in this build. No project or path override.".into();
        }
        if self.board.is_some() {
            defs[0].parameters["properties"]["column"] = json!({"type":["string","null"],"description":"An exact column id discovered in board.columns; null selects tickets absent from the effective IDE board. Independent of open/closed state."});
            defs[0].description.push_str(" board.columns gives the effective IDE ids and titles, with arbitrary names/order/count. Each ticket's column is its actual membership, null when absent; state is independent.");
        }
        if self.searcher.is_some() {
            let mut parameters = defs[0].parameters.clone();
            parameters["properties"]["query"] = json!({"type":"string","description":"Question or exact term searched in full current ticket bodies by the common BM25/sparse engine, after eligibility filters."});
            parameters["properties"]["limit"] = json!({"type":"integer","minimum":1,"maximum":50,"description":"Maximum passages, not distinct tickets."});
            parameters["properties"]["offset"] = json!({"type":"integer","minimum":0});
            parameters["properties"]["deadline_ms"] = json!({"type":"integer","minimum":100,"maximum":60000});
            parameters["properties"]["cache_s"] = json!({"type":"integer","minimum":0});
            parameters["required"] = json!(["query"]);
            defs.push(ToolDef {name:"search_tickets".into(),description:"Search full current ticket sources with the common BM25/sparse engine. Project authority, state, actual IDE column and supported occurrence filters are applied BEFORE passage ranking and limit. Returns source id, original lines/text and content hash; read_ticket rereads the current version. Sparse coverage/degradation is explicit. Unknown-filter tickets are not ranked. limit/offset paginate passages, not distinct tickets. Actor history filters remain unavailable until canonical facts exist.".into(),parameters});
        }
        defs
    }

    pub(super) fn call(&self, call: &ToolCall) -> Option<Turn> {
        if !matches!(call.name.as_str(), "list_tickets" | "read_ticket" | "search_tickets") { return None; }
        let result = serde_json::from_str::<Value>(&call.arguments).map_err(|e| format!("ticket arguments: {e}")).and_then(|args| self.read(&call.name, &args));
        let result = result.unwrap_or_else(|e| json!({"ok":false,"error":e}));
        Some(Turn::tool_result(&call.id, &call.name, result.to_string()))
    }

    fn sources(&self) -> Result<Value, String> {
        if self.root.canonicalize().ok().as_ref() != Some(&self.root) { return Err("ticket project authority changed".into()); }
        let table = crate::tickets::TicketTable::shipped()?;
        let mut read = crate::tickets::all_tickets(&self.root, &table);
        let board = self.board.as_ref().map(|load| super::board::ticket_projection(&load(), &self.root)).transpose()?;
        for row in read["tickets"].as_array_mut().ok_or("ticket reader did not return tickets")? {
            let path = row["path"].as_str().ok_or("ticket has no source path")?.to_string();
            row["id"] = json!(format!("{}:{path}",self.namespace));
            if let Some(board) = &board { row["column"] = board.column(&path); }
        }
        if let Some(board) = board { read["board"] = board.info; }
        Ok(read)
    }

    fn select(&self, args: &Value, hybrid: bool) -> Result<Value, String> {
        let read = self.sources()?;
        let state = match args.get("state") { None => "open", Some(Value::String(s)) => s, _ => return Err("state must be open, closed or all".into()) };
        if !matches!(state, "open" | "closed" | "all") { return Err("state must be open, closed or all".into()); }
        let query = match args.get("query") { None => String::new(), Some(Value::String(s)) => s.to_lowercase(), _ => return Err("query must be text".into()) };
        let column = args.get("column");
        if let Some(column) = column {
            let columns = read["board"]["columns"].as_array().ok_or("effective board context is unavailable; cannot infer column membership")?;
            if !column.is_null() && !column.is_string() { return Err("column must be an effective board id or null for outside the board".into()); }
            if !column.is_null() && !columns.iter().any(|c| c["id"] == *column) { return Err("unknown effective board column id; discover board.columns again".into()); }
        }
        let filters = match filters::Filters::parse(args.get("filters")) { Ok(f) => f, Err(e) => return Ok(e) };
        let rows = read["tickets"].as_array().expect("sources validated").iter()
            .filter(|t| state == "all" || (state == "closed") == (t["closed"] == true))
            .filter(|t| column.is_none_or(|c| if c.is_null() { t.get("column").is_some_and(Value::is_null) } else { t["column"]["id"] == *c }))
            .filter(|t| { if hybrid || query.is_empty() { return true; } let mut metadata = (*t).clone(); metadata.as_object_mut().expect("ticket row").remove("source_hash"); metadata.to_string().to_lowercase().contains(&query) })
            .cloned().collect();
        let mut out = filters.apply(rows, &read["misfiled"]);
        if let Some(board) = read.get("board") { out["board"] = board.clone(); }
        Ok(out)
    }

    fn read(&self, name: &str, args: &Value) -> Result<Value, String> {
        let object = args.as_object().ok_or("ticket arguments must be an object")?;
        let allowed: &[&str] = match name {
            "list_tickets" => &["state","query","filters","column"],
            "search_tickets" => &["state","query","filters","column","limit","offset","deadline_ms","cache_s"],
            _ => &["id"],
        };
        if object.keys().any(|k| !allowed.contains(&k.as_str())) { return Err("ticket tools do not accept project, path or other overrides".into()); }
        if name == "list_tickets" { return self.select(args, false); }
        if name == "search_tickets" { return self.search(args); }
        let read = self.sources()?;
        let id = args["id"].as_str().ok_or("read_ticket requires a scoped id from list_tickets")?;
        let ticket = read["tickets"].as_array().expect("sources validated").iter().find(|t| t["id"] == id).ok_or("ticket id is not a ticket of this project")?;
        let path = ticket["path"].as_str().ok_or("ticket has no source")?;
        let content = std::fs::read_to_string(crate::tickets::ticket_source(&self.root, path)?).map_err(|e| format!("ticket read: {e}"))?;
        let hash = crate::hash::content_hash(&content);
        if ticket["source_hash"] != hash { return Err("ticket source changed during this read; read the current ticket again".into()); }
        Ok(json!({"id":id,"path":path,"content":content,"source_hash":hash,"ticket":ticket}))
    }
}

#[cfg(test)]
#[path = "ticket_tools_tests.rs"]
mod tests;
