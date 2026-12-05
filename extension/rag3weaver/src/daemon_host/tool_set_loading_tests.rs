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
}

/// The person's copy of the table: a set `questions` holding answer_question, and `more` when asked.
fn questions_table(d: &std::path::Path, shared: bool) {
    let mut sets = json!({ "questions": { "description": "answering a graph's questions", "tools": [ANSWER_QUESTION] } });
    if shared {
        sets["more"] = json!({ "description": "the same tool, in a second set", "tools": [ANSWER_QUESTION] });
    }
    copy(d, "teammate/tool_sets.json", json!({ "sets": sets }));
}

fn host_lines(files: &TeammateFiles) -> String {
    files.mailbox().iter().filter(|l| l["from"] == "host").map(|l| l["text"].as_str().unwrap_or_default().to_string()).collect::<Vec<_>>().join("\n")
}

#[test]
fn a_tool_in_two_sets_is_offered_once_either_is_loaded() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let _close = CloseHost(a.host.clone());
    questions_table(d.path(), true);
    let files = TeammateFiles::new(d.path().join("task"), "parent/task");
    assert!(!defs_of(&a.host, &files, vec![answer_question_tool_def()]).contains(&ANSWER_QUESTION.to_string()));
    let tools = etanche(&a.host, a.h.clone(), files.clone(), Vec::new());
    tools.call_with(&ToolCall::new("l", LOAD_TOOLS, json!({"set": "questions"}).to_string()), "run", &invocation());
    assert!(defs_of(&a.host, &files, vec![answer_question_tool_def()]).contains(&ANSWER_QUESTION.to_string()), "loaded by one of its sets");
    let call = ToolCall::new("q", ANSWER_QUESTION, json!({"handle": "h", "answer": "x"}).to_string());
    assert!(a.host.call_tool_set(&files, &call).is_none(), "its call goes on to its one implementation");
}

#[test]
fn a_servers_table_in_error_leaves_the_tables_sets_closed_and_says_it() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let _close = CloseHost(a.host.clone());
    questions_table(d.path(), false);
    copy(d.path(), "mcp/servers.json", json!({ "servers": { "slack": { "transport": "http", "command": "x" } } }));
    let files = TeammateFiles::new(d.path().join("task"), "parent/task");
    let offered = defs_of(&a.host, &files, vec![answer_question_tool_def()]);
    assert_eq!(offered, [LOAD_TOOLS], "the table's set stays closed: {offered:?}");
    assert!(host_lines(&files).contains("« slack »"), "the servers' error is said: {}", host_lines(&files));
    let tools = etanche(&a.host, a.h.clone(), files.clone(), Vec::new());
    let refused = result(&tools.call_with(&ToolCall::new("q", ANSWER_QUESTION, json!({"handle": "h", "answer": "x"}).to_string()), "run", &invocation()));
    assert!(refused["error"].as_str().unwrap().contains("« questions »"), "{refused}");
    let loaded = result(&tools.call_with(&ToolCall::new("l", LOAD_TOOLS, json!({"set": "questions"}).to_string()), "run", &invocation()));
    assert_eq!(loaded["ok"], json!(true), "the table's sets still load: {loaded}");
}

#[test]
fn a_server_named_as_a_set_never_opens_that_set() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let _close = CloseHost(a.host.clone());
    questions_table(d.path(), false);
    let mut clash = servers_table(&[], 30);
    clash["servers"]["questions"] = clash["servers"]["fake"].clone();
    copy(d.path(), "mcp/servers.json", clash);
    let files = TeammateFiles::new(d.path().join("task"), "parent/task");
    let offered = defs_of(&a.host, &files, vec![answer_question_tool_def()]);
    assert!(!offered.contains(&ANSWER_QUESTION.to_string()), "one name, one set: the clash closes, never opens: {offered:?}");
    assert!(host_lines(&files).contains("« questions » is both"), "{}", host_lines(&files));
    let refused = a.host.call_tool_set(&files, &ToolCall::new("q", ANSWER_QUESTION, "{}")).expect("refused, not let through");
    assert_eq!(result(&refused)["ok"], json!(false));
}

#[test]
fn an_unreadable_table_of_sets_is_said_and_loads_nothing() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let _close = CloseHost(a.host.clone());
    copy(d.path(), "teammate/tool_sets.json", json!({ "sets": 3 }));
    let files = TeammateFiles::new(d.path().join("task"), "parent/task");
    defs_of(&a.host, &files, Vec::new());
    assert!(host_lines(&files).contains("`sets` is not an object"), "{}", host_lines(&files));
    let refused = a.host.call_tool_set(&files, &ToolCall::new("l", LOAD_TOOLS, json!({"set": "questions"}).to_string()));
    let refused = result(&refused.expect("load_tools is the host's"));
    assert!(refused["ok"] == json!(false) && refused["error"].as_str().unwrap().contains("`sets` is not an object"), "{refused}");
}

/// **An http server's tools reach a task the same way** (lot M2): declared with a bearer secret's handle, loaded, and
/// called through `call_with`; its token read from the host's store, never in the table.
#[cfg(feature = "daemon")]
#[test]
fn an_http_servers_tools_reach_a_task_the_same_way() {
    let (base, _seen) = crate::mcp_http::tests::throwaway(crate::mcp_http::tests::Seen { static_token: Some("static-token-7f3a".into()), ..Default::default() });
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let _close = CloseHost(a.host.clone());
    copy(d.path(), "mcp/servers.json", json!({ "servers": { "board": { "transport": "http", "url": format!("{base}/mcp"),
        "auth": { "bearer": "secret://vault/mcp/board/token" } } } }));
    let store = crate::secret_handles::Resolver::of(&d.path().join("config"));
    store.put(&crate::secret_handles::Handle::parse("secret://vault/mcp/board/token").unwrap(), &crate::secret_handles::Secret::new("static-token-7f3a")).unwrap();
    let files = TeammateFiles::new(d.path().join("task"), "parent/task");
    let tools = etanche(&a.host, a.h.clone(), files.clone(), Vec::new());
    let loaded = result(&tools.call_with(&ToolCall::new("l", LOAD_TOOLS, json!({"set": "board"}).to_string()), "run", &invocation()));
    assert_eq!(loaded["tools"], json!(["board__items"]), "{loaded}");
    assert!(loaded["not_offered"].to_string().contains("create_item"), "{loaded}");
    let read = tools.call_with(&ToolCall::new("r", "board__items", json!({"board": "roadmap"}).to_string()), "run", &invocation());
    assert_eq!(read.content, "items of roadmap");
    assert!(!files.mailbox().iter().any(|l| l.to_string().contains("static-token")), "the token is never in the mailbox");
}
