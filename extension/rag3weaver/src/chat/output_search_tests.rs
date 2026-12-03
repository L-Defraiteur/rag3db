//! Output searches must use the whole scoped output, never its displayed cut.
use crate::agent::{ToolBox, ToolOutputLimit};
use crate::llm::{ToolCall, Turn};
use crate::tools::ToolDef;
use crate::tool_outputs::OutputKeep;
use serde_json::json;
use std::sync::Mutex;

struct Large { seen: Mutex<Vec<serde_json::Value>> }
impl ToolBox for Large {
    fn tool_defs(&self) -> Vec<ToolDef> {
        vec![ToolDef { name: "dump".into(), description: "A large result".into(), parameters: json!({"type":"object","properties":{},"additionalProperties":false}) }]
    }
    fn call(&self, call: &ToolCall) -> Turn {
        self.seen.lock().unwrap().push(serde_json::from_str(&call.arguments).unwrap());
        let text = (1..=10_000).map(|i| if i == 5000 { "needle_zircon the queue pauses on a full disk\n".to_string() } else { format!("filler {i}\n") }).collect::<String>();
        Turn::tool_result(&call.id, &call.name, text)
    }
}
fn handle(cut: &str) -> String {
    cut.split("handle=\"").nth(1).unwrap().split('"').next().unwrap().to_string()
}

#[test]
fn output_search_recovers_a_hidden_passage_from_a_scoped_handle() {
    let d = tempfile::tempdir().unwrap();
    let keep = OutputKeep::new(d.path(), "chat/search-test");
    let inner = Large { seen: Mutex::new(Vec::new()) };
    let search = crate::tool_outputs::HybridOutputSearch::default();
    let tools = ToolOutputLimit { search: Some(&search), inner: &inner, max_bytes: 4096, spill: None, keep: Some(&keep) };
    let cut = tools.call_in(&ToolCall::new("dump", "dump", "{}"), "run").content;
    assert!(!cut.contains("needle_zircon"));
    let h = handle(&cut);
    let found = tools.call_in(&ToolCall::new("find", "search_in_files", &json!({"paths":[h],"query":"needle_zircon","limit":1}).to_string()), "run");
    assert!(found.content.contains("needle_zircon") && found.content.contains("5000"), "search must recover the hidden passage, with its source lines: {}", found.content);
    assert_eq!(found.tool_call_id.as_deref(), Some("find"));
}

#[test]
fn search_option_is_exposed_and_not_forwarded_to_the_underlying_tool() {
    let d = tempfile::tempdir().unwrap();
    let keep = OutputKeep::new(d.path(), "chat/search-option");
    let inner = Large { seen: Mutex::new(Vec::new()) };
    let search = crate::tool_outputs::HybridOutputSearch::default();
    let tools = ToolOutputLimit { search: Some(&search), inner: &inner, max_bytes: 4096, spill: None, keep: Some(&keep) };
    let defs = tools.tool_defs();
    assert_eq!(defs.iter().find(|d| d.name == "dump").unwrap().parameters["properties"]["search"]["type"], "string", "search must be advertised by the actual wrapper");
    let found = tools.call_in(&ToolCall::new("dump", "dump", r#"{"search":"needle_zircon"}"#), "run");
    assert!(inner.seen.lock().unwrap()[0].get("search").is_none(), "the wrapper must consume search, not change the original tool's arguments");
    assert!(found.content.contains("needle_zircon"), "the whole result, not its cut, is searched: {}", found.content);
}

#[test]
fn an_expired_output_is_refused_even_before_another_output_is_kept() {
    let d = tempfile::tempdir().unwrap();
    let keep = OutputKeep::new(d.path(), "chat/expiry");
    let (h, p) = keep.keep("run", "dump", "expired", "needle_zircon").unwrap();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(crate::bounded_results::limits().output_ttl_s + 60);
    std::fs::File::options().write(true).open(p).unwrap().set_times(std::fs::FileTimes::new().set_modified(old)).unwrap();
    assert!(keep.read(&h, 0, 1).is_err(), "read/search must not resurrect an expired output before the next sweep");
}
