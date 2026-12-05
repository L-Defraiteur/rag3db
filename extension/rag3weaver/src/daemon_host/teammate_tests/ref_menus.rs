//! **A teammate opens the menu of its background command, and acts on it** (5 December 2026, `show_menu` and `act`,
//! the catalogue's rule): by a real host and a fake model. The menu says what the command allows in its state, with
//! the schema of each action's remaining arguments; `act` plays the tool itself, its errors included.
use super::super::chat::ChatModel;
use super::super::chat_qui_code::{depot_inscrit, hote};
use crate::llm::{CallbackLlm, Llm};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// What the fake teammate saw, in order.
#[derive(Default)]
struct Seen {
    handle: Option<String>,
    first_menu: Option<Value>,
    missing_pattern: Option<String>,
    waited: Option<String>,
    ended_menu: Option<Value>,
    asked_menu: bool,
    tries: usize,
    done: bool,
}

fn handle_in(text: &str) -> Option<String> {
    let start = text.find("`#")? + 1;
    let end = text[start..].find('`')? + start;
    Some(text[start..end].to_string())
}

#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn a_teammate_opens_its_commands_menu_and_acts_on_it() {
    let d = tempfile::tempdir().unwrap();
    let (depot, manifeste) = depot_inscrit(d.path(), true);
    super::en_approbation(&manifeste);
    std::fs::write(depot.join("lent.sh"), "echo pret-a-servir\nsleep 2\necho fin-du-service\n").unwrap();
    for args in [&["add", "lent.sh"][..], &["commit", "-q", "-m", "lent"]] {
        assert!(std::process::Command::new("git").args(args).current_dir(&depot).status().unwrap().success(), "git {args:?}");
    }
    let seen = Arc::new(Mutex::new(Seen::default()));
    let model: ChatModel = {
        let seen = seen.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let seen = seen.clone();
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
                let results = super::tool_results(turns);
                let last = results.last().cloned().unwrap_or_default();
                let parsed = |t: &str| serde_json::from_str::<Value>(t).unwrap_or_else(|_| json!({ "raw": t }));
                let mut s = seen.lock().unwrap();
                let step_done = || super::calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "menu lu", "remaining": "" }))]);
                if s.done {
                    return super::answer(turns, opts, sink, "", step_done());
                }
                if s.handle.is_none() {
                    // The command's handle, wherever its launch is said (a tool result, or the replay after the gate's yes).
                    s.handle = turns.iter().filter(|t| t.content.contains("**En fond**")).find_map(|t| handle_in(&t.content));
                }
                let Some(handle) = s.handle.clone() else {
                    let asked = turns.iter().any(|t| t.role == "assistant" && t.tool_calls.iter().any(|c| c.name == "run_command"));
                    if !asked {
                        return super::answer(turns, opts, sink, "", super::calls(&[("run_command", json!({ "command": "sh lent.sh", "background": true }))]));
                    }
                    // Launched or awaiting the gate's yes: this step ends.
                    return super::answer(turns, opts, sink, "", step_done());
                };
                s.tries += 1;
                let next = if !s.asked_menu {
                    s.asked_menu = true;
                    ("show_menu", json!({ "ref": handle }))
                } else if s.first_menu.is_none() {
                    s.first_menu = Some(parsed(&last));
                    ("act", json!({ "ref": handle, "action": "wait_output", "args": { "timeout_s": 20 } }))
                } else if s.missing_pattern.is_none() {
                    s.missing_pattern = Some(last.clone());
                    ("act", json!({ "ref": handle, "action": "wait_output", "args": { "pattern": "pret-a-servir", "timeout_s": 20 } }))
                } else if s.waited.is_none() {
                    s.waited = Some(last.clone());
                    ("act", json!({ "ref": handle, "action": "wait_output", "args": { "pattern": "fin-du-service", "timeout_s": 20 } }))
                } else {
                    // Asked until the command is seen ended (its exit may follow its last line by a moment), 40 times at most.
                    let m = parsed(&last);
                    if m["state"].as_array().is_some_and(|a| a.contains(&json!("ended"))) || s.tries > 40 {
                        s.ended_menu = Some(m);
                        s.done = true;
                        return super::answer(turns, opts, sink, "", step_done());
                    }
                    std::thread::sleep(Duration::from_millis(200));
                    ("show_menu", json!({ "ref": handle }))
                };
                super::answer(turns, opts, sink, "", super::calls(&[next]))
            })))
        })
    };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("le principal s'ouvre");
    host.post_to_teammate(&h.id, "doc", "c7", "request", None, "Lance lent.sh en fond, et regarde ce que tu peux en faire.", &Value::Null).expect("la request");
    let files = host.teammate_files(&h.id, "doc").unwrap();
    let end = Instant::now() + Duration::from_secs(120);
    let mut answered = std::collections::HashSet::new();
    while !seen.lock().unwrap().done {
        for l in files.mailbox() {
            if l["kind"] == "approval" && answered.insert(l["id"].as_str().unwrap_or_default().to_string()) {
                host.post_to_teammate(&h.id, "doc", "c7", "answer", None, "oui", &json!({ "reply_to": l["id"], "approved": true, "by": { "kind": "human", "client": "tty" } })).expect("le oui");
            }
        }
        if Instant::now() > end {
            let s = seen.lock().unwrap();
            panic!(
                "in 120 s the teammate did not go through its command's menu; handle {:?}, first menu {:?}, missing pattern {:?}, waited {:?}\nmailbox: {:#?}",
                s.handle, s.first_menu, s.missing_pattern, s.waited, files.mailbox()
            );
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let s = seen.lock().unwrap();
    let names = |m: &Value| -> Vec<String> { m["actions"].as_array().map(|a| a.iter().filter_map(|x| x["name"].as_str().map(String::from)).collect()).unwrap_or_default() };

    let first = s.first_menu.clone().unwrap_or_default();
    assert_eq!(first["genre"], "command", "{first}");
    assert!(first["state"].as_array().is_some_and(|a| a.contains(&json!("running"))), "running when first opened: {first}");
    assert_eq!(names(&first), ["tail", "wait_output"], "{first}");
    let wait = first["actions"].as_array().unwrap().iter().find(|a| a["name"] == "wait_output").cloned().unwrap();
    assert!(wait["arguments"]["properties"].get("journal").is_none(), "the journal is the reference's, not asked for: {wait}");
    assert_eq!(wait["arguments"]["required"], json!(["pattern"]), "{wait}");

    let missing = s.missing_pattern.clone().unwrap_or_default();
    assert!(missing.contains("\"action\":\"wait_output\"") && missing.contains("pattern") && missing.contains("required"), "the tool's own error, naming the action: {missing}");
    let waited = s.waited.clone().unwrap_or_default();
    assert!(waited.contains("pret-a-servir"), "act played wait_output on the command's journal: {waited}");

    let ended = s.ended_menu.clone().unwrap_or_default();
    assert_eq!(names(&ended), ["tail"], "an ended command is not waited on: {ended}");
}
