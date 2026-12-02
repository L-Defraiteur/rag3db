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

#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn a_graphs_question_returns_the_call_and_its_answer_resumes_it() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let sheet = d.path().join("ask_price.mmd");
    std::fs::write(&sheet, ASK).unwrap();
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(&manifeste).unwrap()).unwrap();
    m["tools"]["ask_price"] = json!({ "graph": sheet.display().to_string() });
    std::fs::write(&manifeste, serde_json::to_string_pretty(&m).unwrap()).unwrap();
    let model: super::chat::ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| Err("no model in this witness".to_string()));
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the backend opens");
    let (_, s) = host.handle("POST", "/session", None, json!({"client": "mcp"}).to_string().as_bytes());
    let s = s["session"].as_str().unwrap().to_string();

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
