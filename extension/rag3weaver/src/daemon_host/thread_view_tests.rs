//! The witnesses of a task's thread composed by the host (D3b, 30 November 2026, Lucie: one conversation, the tool calls
//! at their place in time, what she does not care about hidden unless asked): the mailbox and the task's chat merged in
//! the order of their real times, by the shared table `teammate/thread.json`.
use serde_json::{json, Value};

use super::*;

fn table() -> Value {
    serde_json::from_slice(crate::builtin_templates::get("teammate/thread.json").unwrap()).unwrap()
}

/// An assistant turn at `at`, its calls at `at + 1…`, and their results.
fn turn_with_calls(at: u64, text: &str, tools: &[&str]) -> Vec<Value> {
    let calls: Vec<Value> = tools.iter().enumerate().map(|(i, t)| json!({ "id": format!("c{at}-{i}"), "name": t, "arguments": json!({ "path": format!("docs/t{i}.md") }).to_string(), "at_ms": at + 1 + i as u64 })).collect();
    let mut v = vec![json!({ "role": "assistant", "content": text, "tool_calls": calls, "at_ms": at })];
    for (i, _) in tools.iter().enumerate() {
        v.push(json!({ "role": "tool", "tool_call_id": format!("c{at}-{i}"), "content": "{\"ok\":true}", "at_ms": at + 2 + i as u64 }));
    }
    v
}

fn kinds(items: &[Value]) -> Vec<String> {
    items.iter().map(|i| match i["kind"].as_str().unwrap() {
        "tools" => format!("tools:{}", i["count"]),
        k => k.to_string(),
    }).collect()
}

fn interleaved() -> (Vec<Value>, Vec<Value>) {
    let lines = vec![
        json!({ "id": "t:0", "from": "supervisor", "kind": "request", "text": "Résume les tickets.", "at": 100, "by": { "kind": "human", "client": "ide" } }),
        json!({ "id": "t:1", "from": "host", "kind": "report", "text": "tâche ouverte", "at": 101 }),
        json!({ "id": "t:2", "from": "teammate", "kind": "step_done", "text": "fait : Résumé en une phrase. — reste : rien", "at": 400 }),
        json!({ "id": "t:3", "from": "teammate", "kind": "report", "text": "### Le résumé\n\n- un", "at": 401 }),
        json!({ "id": "t:4", "from": "host", "kind": "ended", "text": "fait sans plan", "at": 402 }),
    ];
    let mut turns = vec![json!({ "role": "user", "content": "[Pas 1]\n\nBoîte aux lettres", "at_ms": 102, "metadata": { "origin": "host_instruction" } })];
    turns.extend(turn_with_calls(110, "Je regarde les tickets.", &["read_file", "read_file", "list_files"]));
    turns.extend(turn_with_calls(200, "Puis je lis les cinq derniers.", &["read_file", "read_file", "read_file", "read_file", "read_file"]));
    turns.extend(turn_with_calls(300, "", &["step_done"]));
    (lines, turns)
}

/// **An interleaved turn reads in its order**: the request, the phrase, « 3 appels d'outils », the phrase, « 5 appels
/// d'outils », then the conclusion and the host's terminal receipt; the control tools (step_done) are never calls; nothing the person does not care about.
#[test]
fn an_interleaved_turn_reads_in_its_order() {
    let (lines, turns) = interleaved();
    let v = compose(&table(), &lines, &turns, "conversation");
    let items = v["items"].as_array().unwrap();
    assert_eq!(kinds(items), vec!["message", "text", "tools:3", "text", "tools:5", "conclusion", "terminal"], "{v:#}");
    assert_eq!(items[0]["who"], json!("toi"), "the person by the table's name");
    assert_eq!(items[1]["who"], json!("équipier"));
    assert_eq!(items[5]["head"], json!("Résumé en une phrase."));
    assert_eq!(items[5]["body"], json!("### Le résumé\n\n- un"));
    assert_eq!(items[6]["id"], json!("t:4"));
    assert_eq!(items[6]["text"], json!("fait sans plan"));
    assert_eq!(v["terminal"]["id"], json!("t:4"));
    assert_eq!(items[2]["calls"].as_array().unwrap().len(), 3, "the group unfolds into its calls");
    assert_eq!(items[2]["calls"][0]["target"], json!("docs/t0.md"));
}

/// **One or two consecutive calls are shown one after another**, each on its line.
#[test]
fn two_calls_are_shown_one_by_one() {
    let lines = vec![json!({ "id": "t:0", "from": "supervisor", "kind": "request", "text": "Lis.", "at": 100 })];
    let turns = turn_with_calls(110, "Je lis.", &["read_file", "outline"]);
    let v = compose(&table(), &lines, &turns, "conversation");
    assert_eq!(kinds(v["items"].as_array().unwrap()), vec!["message", "text", "tool", "tool"], "{v:#}");
    assert_eq!(v["items"][2]["outcome"], json!("ok"));
    assert_eq!(v["items"][2]["ms"], json!(1), "the call's duration, from its real times");
}

/// Technical details remain opt-in; the host's terminal receipt stays visible in both modes.
/// step_done and the host's instruction retain their chronological places in verbose.
#[test]
fn the_details_come_only_when_asked_at_their_place() {
    let (lines, turns) = interleaved();
    let quiet = compose(&table(), &lines, &turns, "conversation");
    assert!(quiet["items"].as_array().unwrap().iter().all(|i| i["kind"] != "detail"), "{quiet:#}");
    let all = compose(&table(), &lines, &turns, "verbose");
    let items = all["items"].as_array().unwrap();
    let detail = |k: &str| items.iter().position(|i| i["kind"] == "detail" && i["line_kind"] == k);
    let at = |k: &str| items.iter().position(|i| i["kind"] == k).unwrap();
    assert!(detail("host_instruction").unwrap() < at("text"), "the host's instruction before the teammate's first phrase: {all:#}");
    assert!(detail("step_done").is_some() && at("terminal") > at("conclusion"), "each detail and terminal receipt at its place: {all:#}");
    assert!(detail("ended").is_none(), "the terminal reason is not duplicated as hidden technical detail");
    assert_eq!(all["verbosity"], json!("verbose"));
}
