//! **A graph's question reaches the task's mailbox, and its answer comes back to the graph** (the catalogue's review
//! pause, 29 November 2026). A backend tool `AskNode` → `ListenNode`, called by a teammate: the question is a line of
//! the graph's own — said as such, never like a teammate's request for a yes —, an answer outside its choices is refused
//! with the choices, a checked answer is the tool's result, and a yes to it grants nothing. A module of its own.
use super::super::chat::ChatModel;
use super::super::chat_qui_code::{depot_inscrit, hote};
use crate::llm::{CallbackLlm, Llm};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const ASK_REVIEW: &str = "%% tool: ask_review\n%% description: asks whether a field is a number\n%% result: l.q\ngraph LR\n    q[\"AskNode(question='Le champ Prix est-il un nombre ?', choices=[\"oui\", \"non\"], default='oui', timeout_s=60)\"]\n    l[\"ListenNode(mode='all', timeout_s=60)\"]\n    q -->|run:channels| l\n";

#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn a_graphs_question_reaches_the_tasks_mailbox_and_its_checked_answer_returns_to_the_graph() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    // An absolute path: the task's view of the backend reads its manifest from elsewhere.
    let sheet = d.path().join("ask_review.mmd");
    std::fs::write(&sheet, ASK_REVIEW).unwrap();
    // The declarations are a repository: a task's view is a worktree of it, so the tool is committed there.
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(&manifeste).unwrap()).unwrap();
    m["tools"]["ask_review"] = json!({ "graph": sheet.display().to_string() });
    std::fs::write(&manifeste, serde_json::to_string_pretty(&m).unwrap()).unwrap();
    let declarations = manifeste.parent().unwrap();
    let committed = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.org", "commit", "-qam", "the ask_review tool"])
        .current_dir(declarations)
        .status()
        .unwrap();
    assert!(committed.success(), "the tool committed in the declarations' repository");
    let results = Arc::new(Mutex::new(Vec::<String>::new()));
    let model: ChatModel = {
        let results = results.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let results = results.clone();
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 8192, move |turns, opts, sink| {
                let seen = super::tool_results(turns);
                if seen.is_empty() {
                    return super::answer(turns, opts, sink, "", super::calls(&[("ask_review", json!({}))]));
                }
                *results.lock().unwrap() = seen;
                super::answer(turns, opts, sink, "La réponse est revenue.", super::calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "relu", "remaining": "" }))]))
            })))
        })
    };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the backend opens");
    host.post_to_teammate(&h.id, "doc", "lucie", "request", None, "Relis le schéma.", &Value::Null).expect("the request");
    let files = host.teammate_files(&h.id, "doc").unwrap();
    let end = Instant::now() + Duration::from_secs(60);
    let question = loop {
        if let Some(l) = files.mailbox().into_iter().find(|l| l["from"] == "graph" && l["kind"] == "question") {
            break l;
        }
        let ended = files.mailbox().iter().any(|l| l["kind"] == "ended");
        assert!(Instant::now() < end && !ended, "no question of the graph (the tool gave {:?}): {:#?}", results.lock().unwrap(), files.mailbox());
        std::thread::sleep(Duration::from_millis(50));
    };
    let text = question["text"].as_str().unwrap_or_default();
    assert!(text.contains("question du graphe « ask_review »") && text.contains("Le champ Prix est-il un nombre ?"), "said as the graph's: {question}");
    assert_eq!(question["choices"], json!(["oui", "non"]), "{question}");
    assert!(question["handle"].as_str().is_some_and(|h| !h.is_empty()), "{question}");
    let human = |text: &str| json!({ "reply_to": question["id"], "approved": true, "by": { "kind": "human", "client": "tty" }, "value": text });
    let e = host.post_to_teammate(&h.id, "doc", "lucie", "answer", None, "peut-être", &human("peut-être")).expect_err("outside the choices");
    assert!(e.contains("oui") && e.contains("non"), "refused with the choices: {e}");
    host.post_to_teammate(&h.id, "doc", "lucie", "answer", None, "non", &human("non")).expect("a checked answer");
    while !results.lock().unwrap().iter().any(|r| r.contains("non")) {
        assert!(Instant::now() < end, "the answer did not come back as the tool's result: {:?}", results.lock().unwrap());
        std::thread::sleep(Duration::from_millis(50));
    }
    let handle = question["handle"].as_str().unwrap_or_default();
    let end = host.background.end_of(handle).expect("the question's end is kept");
    assert_eq!(end["by"], json!({ "kind": "human", "client": "tty" }), "a person's answer by the mailbox keeps its author: {end}");
    let answer = files.mailbox().into_iter().find(|l| l["kind"] == "answer" && l["reply_to"] == question["id"]).expect("the answer line");
    assert!(answer.get("granted").is_none_or(Value::is_null), "a yes to a graph's question grants nothing: {answer}");
}

