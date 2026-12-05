//! **A task loads a tool set, and an MCP server's tools reach it** (5 December 2026, lot M1): by a real host, the
//! throwaway MCP server of `mcp_client::tests` declared in the person's copy of `mcp/servers.json`, and the calls made
//! through the teammate's own entry, `Etanche::call_with`.
use super::*;
use crate::agent::RunScope;
use crate::daemon_host::atelier_fichiers::tests::atelier;
use crate::daemon_host::tool_set_loading::{loaded_sets, LOAD_TOOLS};
use crate::mcp_client::tests::{servers_table, TOO_LONG};

struct CloseHost(Arc<DaemonHost>);

impl Drop for CloseHost {
    fn drop(&mut self) {
        for error in self.0.shutdown() {
            eprintln!("tool-set witness cleanup: {error}");
        }
    }
}

/// The person's copy of a table, under the host's configuration folder.
fn copy(d: &std::path::Path, name: &str, table: Value) {
    let path = d.join("config/templates").join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, table.to_string()).unwrap();
}

/// The step's tools, as a turn composes them.
fn defs_of(host: &DaemonHost, files: &TeammateFiles, starting: Vec<ToolDef>) -> Vec<String> {
    let mut defs = starting;
    host.defs_with_tool_sets(files, &mut defs);
    defs.into_iter().map(|d| d.name).collect()
}

fn etanche<'a>(host: &'a DaemonHost, hosted: Arc<Hosted>, files: TeammateFiles, defs: Vec<ToolDef>) -> Etanche<'a> {
    Etanche {
        host, hosted, defs, files: None, hors_ligne: None, notice: Duration::from_secs(60), boite: files,
        repli: Mutex::new(Vec::new()), empreinte: (Arc::new(Mutex::new(Default::default())), 0), bus: None, run: "run".into(),
    }
}

fn invocation() -> ToolInvocation {
    ToolInvocation { handle: "#t-1".into(), bus: None, inbox: "parent/task".into(), scope: Arc::new(RunScope::default()), directory: None }
}

fn result(turn: &Turn) -> Value {
    serde_json::from_str(&turn.content).unwrap_or_else(|_| json!({ "text": turn.content }))
}

#[test]
fn a_loaded_servers_tools_come_at_the_next_turn_for_that_task_alone() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let _close = CloseHost(a.host.clone());
    copy(d.path(), "mcp/servers.json", servers_table(&[], 30));
    let files = TeammateFiles::new(d.path().join("task"), "parent/task");
    let other = TeammateFiles::new(d.path().join("other"), "parent/other");

    // The starting catalogue: load_tools, and none of the server's tools.
    let first = defs_of(&a.host, &files, Vec::new());
    assert!(first.contains(&LOAD_TOOLS.to_string()), "{first:?}");
    assert!(!first.iter().any(|n| n.starts_with("fake__")), "never offered before it is loaded: {first:?}");

    // Loaded in this turn: said, kept for the task, its tools named — and this turn's list is not touched.
    let tools = etanche(&a.host, a.h.clone(), files.clone(), Vec::new());
    let loaded = result(&tools.call_with(&ToolCall::new("l1", LOAD_TOOLS, json!({"set": "fake"}).to_string()), "run", &invocation()));
    assert_eq!((loaded["ok"].clone(), loaded["from_next_turn"].clone()), (json!(true), json!(true)), "{loaded}");
    let named: Vec<&str> = loaded["tools"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(named.contains(&"fake__echo") && !named.contains(&"fake__post"), "{loaded}");
    let left_out = loaded["not_offered"].to_string();
    assert!(left_out.contains("post") && left_out.contains("confirmation"), "a tool that may write is left out, saying why: {left_out}");
    assert!(left_out.contains(TOO_LONG) && left_out.contains("64"), "a name too long is said: {left_out}");
    assert!(tools.tool_defs().is_empty(), "the turn under way keeps its list");
    assert_eq!(loaded_sets(&files), ["fake"]);
    assert!(
        files.mailbox().iter().any(|l| l["from"] == "host" && l["text"].as_str().is_some_and(|t| t.contains("Tool set loaded: fake"))),
        "the mailbox says it"
    );

    // The next turn offers them; another task does not see them.
    let next = defs_of(&a.host, &files, Vec::new());
    assert!(next.contains(&"fake__echo".to_string()) && !next.contains(&"fake__post".to_string()), "{next:?}");
    assert!(!defs_of(&a.host, &other, Vec::new()).iter().any(|n| n.starts_with("fake__")), "another task does not see them");
    let theirs = etanche(&a.host, a.h.clone(), other, Vec::new());
    let refused = result(&theirs.call_with(&ToolCall::new("o1", "fake__echo", json!({"text": "x"}).to_string()), "run", &invocation()));
    assert!(refused["ok"] == json!(false) && refused["error"].as_str().unwrap().contains("not loaded"), "{refused}");
}

#[test]
fn a_call_reaches_the_server_by_call_with_and_a_tool_that_writes_never_runs() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let _close = CloseHost(a.host.clone());
    copy(d.path(), "mcp/servers.json", servers_table(&[], 30));
    let files = TeammateFiles::new(d.path().join("task"), "parent/task");
    let tools = etanche(&a.host, a.h.clone(), files.clone(), Vec::new());
    let call = |id: &str, name: &str, args: Value| tools.call_with(&ToolCall::new(id, name, args.to_string()), "run", &invocation());
    call("l", LOAD_TOOLS, json!({"set": "fake"}));

    let echoed = call("e", "fake__echo", json!({"text": "bonjour"}));
    assert_eq!(echoed.tool_call_id.as_deref(), Some("e"));
    assert_eq!(echoed.content, "echo: bonjour", "played on the server, through call_with");
    let failed = result(&call("f", "fake__fail", json!({})));
    assert!(failed["ok"] == json!(false) && failed["error"].as_str().unwrap().contains("fails on purpose"), "{failed}");
    let written = result(&call("p", "fake__post", json!({"text": "hello"})));
    assert!(written["ok"] == json!(false) && written["error"].as_str().unwrap().contains("confirmation"), "{written}");
    let unknown = result(&call("u", "fake__nothing", json!({})));
    assert!(unknown["error"].as_str().unwrap().contains("no tool « nothing »"), "{unknown}");
    // A call of no set goes on to the backend, as before.
    assert!(a.host.call_tool_set(&files, &ToolCall::new("r", "read_file", "{}")).is_none());
}

#[test]
fn a_set_of_the_table_hides_its_tools_until_it_is_loaded() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let _close = CloseHost(a.host.clone());
    let files = TeammateFiles::new(d.path().join("task"), "parent/task");
    // Without a set, nothing changes: no load_tools, the catalogue as it was.
    assert_eq!(defs_of(&a.host, &files, vec![answer_question_tool_def()]), [ANSWER_QUESTION]);

    copy(d.path(), "teammate/tool_sets.json", json!({ "sets": { "questions": { "description": "answering a graph's questions", "tools": [ANSWER_QUESTION] } } }));
    let first = defs_of(&a.host, &files, vec![answer_question_tool_def()]);
    assert_eq!(first, [LOAD_TOOLS], "the person's copy changes the offer");
    let tools = etanche(&a.host, a.h.clone(), files.clone(), Vec::new());
    let refused = result(&tools.call_with(&ToolCall::new("q", ANSWER_QUESTION, json!({"handle": "h", "answer": "x"}).to_string()), "run", &invocation()));
    assert!(refused["error"].as_str().unwrap().contains("« questions »"), "a hidden tool is refused, naming its set: {refused}");
    let loaded = result(&tools.call_with(&ToolCall::new("l", LOAD_TOOLS, json!({"set": "questions"}).to_string()), "run", &invocation()));
    assert_eq!(loaded["tools"], json!([ANSWER_QUESTION]), "{loaded}");
    assert!(defs_of(&a.host, &files, vec![answer_question_tool_def()]).contains(&ANSWER_QUESTION.to_string()));

    let unknown = result(&tools.call_with(&ToolCall::new("x", LOAD_TOOLS, json!({"set": "slack"}).to_string()), "run", &invocation()));
    assert!(unknown["error"].as_str().unwrap().contains("no tool set « slack »") && unknown["error"].as_str().unwrap().contains("questions"), "{unknown}");
    // One name, one set: a server of the same name is refused.
    let mut clash = servers_table(&[], 30);
    clash["servers"]["questions"] = clash["servers"]["fake"].clone();
    copy(d.path(), "mcp/servers.json", clash);
    assert!(a.host.tool_sets().err().unwrap().contains("« questions » is both"));
}
