//! **A graph's question returns the call, and its answer resumes it** (the MCP path of a graph's questions, Lucie's
//! « voie 1 », 1 December 2026). A tool `AskNode` → `ListenNode` called by `/call` gives the hand back at once with the
//! question, its choices and a handle, instead of blocking until its delay; `POST /questions/answer {handle, answer}`
//! refuses an answer outside the choices with the list, gives a checked answer to the waiting run, and returns the
//! tool's result. An unknown handle is refused. The witnesses in their own file, by a real host.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::chat_qui_code::{depot_inscrit, hote};

const ASK: &str = "%% tool: ask_price\n%% description: asks how a price is written\n%% result: l.q\ngraph LR\n    q[\"AskNode(question='Le prix est-il TTC ou HT ?', choices=[\"TTC\", \"HT\"], default='TTC', timeout_s=5)\"]\n    l[\"ListenNode(mode='all', timeout_s=30)\"]\n    q -->|run:channels| l\n";

/// A host serving the `tools` (name, graph), its manifest and an MCP session.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
fn asking_host(d: &std::path::Path, tools: &[(&str, &str)]) -> (Arc<super::DaemonHost>, std::path::PathBuf, String) {
    let (_depot, manifeste) = depot_inscrit(d, true);
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(&manifeste).unwrap()).unwrap();
    for (name, graph) in tools {
        let sheet = d.join(format!("{name}.mmd"));
        std::fs::write(&sheet, graph).unwrap();
        m["tools"][*name] = json!({ "graph": sheet.display().to_string() });
    }
    std::fs::write(&manifeste, serde_json::to_string_pretty(&m).unwrap()).unwrap();
    let model: super::chat::ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| Err("no model in this witness".to_string()));
    let host = Arc::new(hote(d, model).with_runs_root(d.join("runs")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the backend opens");
    let (_, s) = host.handle("POST", "/session", None, json!({"client": "mcp"}).to_string().as_bytes());
    let s = s["session"].as_str().unwrap().to_string();
    (host, manifeste, s)
}

#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn a_graphs_question_returns_the_call_and_its_answer_resumes_it() {
    let d = tempfile::tempdir().unwrap();
    let (host, manifeste, s) = asking_host(d.path(), &[("ask_price", ASK)]);

    let started = Instant::now();
    let (_, asked) = host.handle("POST", "/call", Some(&s), json!({"manifest": manifeste, "name": "ask_price", "arguments": {}}).to_string().as_bytes());
    assert!(started.elapsed() < Duration::from_secs(3), "the call gives the hand back at once, not at the delay: {asked}");
    let q = &asked["result"];
    assert_eq!((q["status"].clone(), q["choices"].clone()), (json!("question"), json!(["TTC", "HT"])), "{asked}");
    let handle = q["handle"].as_str().unwrap_or_else(|| panic!("a handle: {asked}")).to_string();

    let answer = |h: &str, a: &str| host.handle("POST", "/questions/answer", Some(&s), json!({"handle": h, "answer": a}).to_string().as_bytes()).1;
    let refused = answer(&handle, "peut-être");
    assert!(refused["error"].as_str().is_some_and(|e| e.contains("TTC") && e.contains("HT")), "the choices are said: {refused}");
    let done = answer(&handle, "HT");
    assert_eq!(done["ok"], json!(true), "{done}");
    assert!(done.to_string().contains("HT"), "the tool's result carries the answer: {done}");
    let unknown = answer("#nothing-such", "HT");
    assert!(unknown["error"].as_str().is_some_and(|e| e.contains("#nothing-such")), "{unknown}");
}

/// **A question's delay is by whoever answers it, and said** (Qc, 2 December 2026): without `within`, the delay is the
/// declared table's for the recipient — an MCP caller is an agent, 15 min (`dataflow/questions.json`) —; a `within`
/// on the node is its own; and the question says it (`within_s`), so the caller knows when the default is taken.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn a_questions_delay_is_by_its_recipient_and_said() {
    let plain = ASK.replace(", timeout_s=5", "").replace("ask_price", "ask_plain");
    let within = ASK.replace("timeout_s=5", "within='2h'").replace("ask_price", "ask_within");
    let d = tempfile::tempdir().unwrap();
    let (host, manifeste, s) = asking_host(d.path(), &[("ask_plain", &plain), ("ask_within", &within)]);
    let mut said = Vec::new();
    for tool in ["ask_plain", "ask_within"] {
        let (_, asked) = host.handle("POST", "/call", Some(&s), json!({"manifest": manifeste, "name": tool, "arguments": {}}).to_string().as_bytes());
        let q = &asked["result"];
        said.push((tool, q["within_s"].clone()));
        if let Some(h) = q["handle"].as_str() {
            host.handle("POST", "/questions/answer", Some(&s), json!({"handle": h, "answer": "TTC"}).to_string().as_bytes());
        }
    }
    assert_eq!(said, vec![("ask_plain", json!(900)), ("ask_within", json!(7200))], "an agent's delay from the table, a node's own `within`");
}

/// **A question is answered by the tool `answer_question`** (Qc, 2 December 2026): offered to a teammate and served to an
/// MCP caller as a host tool; its arguments `{handle, answer}` resume the call as the route does, and a missing handle
/// is refused naming the argument.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn a_question_is_answered_by_the_tool_answer_question() {
    let d = tempfile::tempdir().unwrap();
    let (host, manifeste, s) = asking_host(d.path(), &[("ask_price", ASK)]);
    assert_eq!(crate::daemon_host::teammate_tools::answer_question_tool_def().name, "answer_question", "offered to a teammate");
    let mcp: Vec<Value> = crate::daemon_client::outils_des_vues().iter().map(|t| t["name"].clone()).collect();
    assert!(mcp.contains(&json!("answer_question")), "served to MCP as a host tool: {mcp:?}");
    let (_, asked) = host.handle("POST", "/call", Some(&s), json!({"manifest": manifeste, "name": "ask_price", "arguments": {}}).to_string().as_bytes());
    let handle = asked["result"]["handle"].as_str().unwrap_or_else(|| panic!("a handle: {asked}")).to_string();
    let done = host.answer_question_call(&json!({"handle": handle, "answer": "HT"}));
    assert!(done["ok"] == json!(true) && done.to_string().contains("HT"), "the call resumes with the answer: {done}");
    let end = host.background.end_of(&handle).expect("the question's end is kept");
    assert_eq!(end["by"]["kind"], "agent", "an answer by the tool is never a person's: {end}");
    let missing = host.answer_question_call(&json!({"answer": "HT"}));
    assert!(missing["error"].as_str().is_some_and(|e| e.contains("handle")), "{missing}");
}

/// **A host's question lives in the host's own registry: another host's stop leaves it alone** (2 December 2026, the
/// pusher's mixed witness « output l.q absent »): a host plays its graphs with its registry, so a host that stops
/// (`shutdown`, which cancels everything in its registry) — here one on the process's registry, as every host built
/// without its own — cancels nothing of another's; the question still waits, and its answer resumes the call.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn another_hosts_stop_leaves_a_hosts_question_waiting() {
    let d = tempfile::tempdir().unwrap();
    let (host, manifeste, s) = asking_host(d.path(), &[("ask_price", ASK)]);
    let (_, asked) = host.handle("POST", "/call", Some(&s), json!({"manifest": manifeste, "name": "ask_price", "arguments": {}}).to_string().as_bytes());
    let handle = asked["result"]["handle"].as_str().unwrap_or_else(|| panic!("a handle: {asked}")).to_string();
    let other = super::DaemonHost::new();
    let _ = other.shutdown();
    let done = host.answer_question_call(&json!({"handle": handle, "answer": "HT"}));
    assert!(done["ok"] == json!(true) && done.to_string().contains("HT"), "the call resumes with the answer, another host's stop notwithstanding: {done}");
}
