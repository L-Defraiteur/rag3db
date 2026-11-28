//! **The agent tells the user at once when an action she asked for is done** (Lucie, 24 November 2026: the agent
//! started a server and went on without giving its link). `notify_user(message, link?)` writes a mailbox line for her,
//! `{from: teammate, kind: notice, text, link}`, published at once, before the next call to the model; the turn goes on.
//! A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::*;
use std::time::{Duration, Instant};

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn notify_user_tells_the_user_before_the_next_model_call() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    // When the model is called again after notify_user's result: the notice must be in the mailbox by then.
    let next_call_at: Arc<Mutex<Option<u64>>> = Arc::new(Mutex::new(None));
    let model: ChatModel = {
        let next_call_at = next_call_at.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let next_call_at = next_call_at.clone();
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 8192, move |turns, opts, sink| {
                if turns.iter().any(|t| t.role == "tool" && t.tool_name.as_deref() == Some("notify_user")) {
                    next_call_at.lock().unwrap().get_or_insert(now_ms());
                    return answer(turns, opts, sink, "Le serveur tourne, le lien est au-dessus.", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "lancé", "remaining": "" }))]));
                }
                answer(turns, opts, sink, "", calls(&[("notify_user", json!({ "message": "le serveur répond", "link": "http://localhost:5173/" }))]))
            })))
        })
    };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "doc", "lucie", "request", None, "Lance le projet et donne-moi le lien.", &json!({ "by": { "kind": "human", "client": "tty" }, "gate": "bac" })).unwrap();
    let files = host.teammate_files(&h.id, "doc").unwrap();
    let end = Instant::now() + Duration::from_secs(120);
    while !files.mailbox().iter().any(|l| l["kind"] == "ended") {
        assert!(Instant::now() < end, "in 120 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    let b = files.mailbox();
    let notice = b.iter().find(|l| l["kind"] == "notice").unwrap_or_else(|| panic!("a notice line for the user: {b:#?}"));
    assert_eq!((notice["from"].as_str(), notice["text"].as_str(), notice["link"].as_str()), (Some("teammate"), Some("le serveur répond"), Some("http://localhost:5173/")));
    let called = next_call_at.lock().unwrap().expect("the model is called after notify_user");
    assert!(notice["at"].as_u64().is_some_and(|at| at <= called), "the notice is written before the next model call: {notice} vs {called}");
}
