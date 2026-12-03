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
    let found = tools.call_in(&ToolCall::new("find", "search_in_files", &json!({"paths":[h],"query":"needle_zircon","limit":1,"format":"json"}).to_string()), "run");
    let value: serde_json::Value = serde_json::from_str(&found.content).unwrap();
    let p = &value["passages"][0];
    assert!(p["text"].as_str().is_some_and(|s| s.contains("needle_zircon")) && p["start_line"].as_u64().unwrap_or(u64::MAX) <= 5000 && p["end_line"].as_u64().unwrap_or(0) >= 5000, "search must recover the hidden passage with its encompassing source range: {value}");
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

#[test]
fn output_search_refuses_foreign_scope_missing_and_mixed_sources_without_dispatch() {
    let d = tempfile::tempdir().unwrap();
    let keep = OutputKeep::new(d.path().join("ours"), "task/ours");
    let foreign = OutputKeep::new(d.path().join("theirs"), "task/theirs");
    let (ours, _) = keep.keep("run", "dump", "c", "private needle").unwrap();
    let (theirs, _) = foreign.keep("run", "dump", "c", "foreign secret").unwrap();
    let inner = Large { seen: Mutex::new(Vec::new()) };
    let search = crate::tool_outputs::HybridOutputSearch::default();
    let tools = ToolOutputLimit { inner: &inner, max_bytes: 4096, spill: None, keep: Some(&keep), search: Some(&search) };
    for paths in [json!([theirs]), json!(["output:task/ours/run/missing"]), json!([ours, "outside.txt"]), json!(["output:task/ours/../theirs/dump-c"])] {
        let answer = tools.call(&ToolCall::new("bad", "search_in_files", &json!({"paths": paths, "query":"needle"}).to_string()));
        let value: serde_json::Value = serde_json::from_str(&answer.content).unwrap();
        assert_eq!(value["ok"], false, "{value}");
        assert!(!answer.content.contains("foreign secret"));
    }
    assert!(inner.seen.lock().unwrap().is_empty(), "a refused output capability never falls through to the underlying tool");
}

#[cfg(unix)]
#[test]
fn a_handle_cannot_follow_a_symlink_outside_its_keep() {
    let d = tempfile::tempdir().unwrap();
    let keep = OutputKeep::new(d.path().join("ours"), "chat/symlink");
    let (h, p) = keep.keep("run", "dump", "c", "original").unwrap();
    let outside = d.path().join("outside.txt");
    std::fs::write(&outside, "outside secret").unwrap();
    std::fs::remove_file(&p).unwrap();
    std::os::unix::fs::symlink(outside, p).unwrap();
    assert!(keep.read(&h, 0, 1).is_err());
}

#[test]
fn an_output_search_uses_the_supplied_sparse_model_and_reuses_its_cache() {
    use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let sparse = crate::embedder::CallbackSparseEmbedder::new(move |texts: &[String]| {
        count.fetch_add(texts.len(), Ordering::SeqCst);
        Ok(texts.iter().map(|_| crate::sparse_index::SparseVector { indices: vec![42], values: vec![1.0] }).collect())
    });
    let search = crate::tool_outputs::HybridOutputSearch { sparse: Some(Arc::new(sparse)) };
    let d = tempfile::tempdir().unwrap();
    let keep = OutputKeep::new(d.path(), "chat/cache");
    let (h, _) = keep.keep("run", "dump", "c", "cache output zirconneedle").unwrap();
    let inner = Large { seen: Mutex::new(Vec::new()) };
    let tools = ToolOutputLimit { inner: &inner, max_bytes: 4096, spill: None, keep: Some(&keep), search: Some(&search) };
    let call = ToolCall::new("find", "search_in_files", &json!({"paths":[h],"query":"zirconneedle","format":"json"}).to_string());
    let first: serde_json::Value = serde_json::from_str(&tools.call(&call).content).unwrap();
    assert_eq!(first["sparse"], true, "{first}");
    let before = calls.load(Ordering::SeqCst);
    assert!(before > 0);
    let second: serde_json::Value = serde_json::from_str(&tools.call(&call).content).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), before, "the shared engine reuses the same model/text cache");
    assert_eq!(second["from_cache"], true, "{second}");
}

#[test]
fn cutting_search_passages_never_overwrites_the_original_tool_output() {
    struct Long(String);
    impl ToolBox for Long {
        fn tool_defs(&self) -> Vec<ToolDef> {
            vec![ToolDef { name:"dump".into(), description:"long lines".into(), parameters:json!({"type":"object","properties":{}}) }]
        }
        fn call(&self, call: &ToolCall) -> Turn { Turn::tool_result(&call.id, &call.name, self.0.clone()) }
    }
    let original = (1..=10000).map(|i| if i == 5000 { format!("needle_long {}\n", "x".repeat(10_000)) } else { format!("filler {i}\n") }).collect::<String>();
    let d = tempfile::tempdir().unwrap();
    let keep = OutputKeep::new(d.path(), "chat/double-cut");
    let search = crate::tool_outputs::HybridOutputSearch::default();
    let inner = Long(original.clone());
    let tools = ToolOutputLimit { inner:&inner, max_bytes:4096, spill:None, keep:Some(&keep), search:Some(&search) };
    let answer = tools.call_in(&ToolCall::new("c", "dump", r#"{"search":"needle_long"}"#), "run");
    assert!(answer.content.len() <= 4096, "the ranked passages are bounded too");
    let texts: Vec<_> = std::fs::read_dir(d.path().join("run")).unwrap().map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap()).collect();
    assert!(texts.iter().any(|text| text == &original), "a second cut must never replace the whole original output with its ranked view");
}
