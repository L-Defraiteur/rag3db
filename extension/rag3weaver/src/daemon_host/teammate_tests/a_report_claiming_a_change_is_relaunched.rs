//! **A report that claims a change no file shows is relaunched** (c7, 23 Nov 2026: the user read « ajout d'un test
//! dédié » after seven commands and no write; the test did not exist). At the end of a turn whose report claims a
//! change, by the declared words of `teammate/claims.json`, while the task's tree shows no file changed, the host
//! relaunches the agent once with that fact; the next step writes the test, and the turn's facts list it. By the host's
//! own path. A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_report_claiming_a_test_added_while_no_file_changed_is_relaunched_once() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let gate = d.path().join("gate");
    std::fs::create_dir_all(&gate).unwrap();
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        Ok(Arc::new(CallbackLlm::new("faux-equipier", 8192, move |turns, opts, sink| {
            let told = turns.iter().any(|t| t.role == "user" && t.content.contains("no file changed"));
            let done = |what: &str| calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": what, "remaining": "" }))]);
            match (told, tool_results(turns).len()) {
                // The first step looks, then claims a test it never wrote.
                (false, 0) => answer(turns, opts, sink, "Je regarde l'état.", calls(&[("run_command", json!({ "command": "git status --short" }))])),
                (false, _) => answer(turns, opts, sink, "J'ai ajouté un test dédié.", done("ajout d'un test dédié")),
                // Told that no file changed, the next step writes it.
                (true, 0) => answer(turns, opts, sink, "J'écris le test.", calls(&[("edit_file", json!({ "path": "tests/test_notes.py", "content": "def test_x():\n    assert True\n" }))])),
                (true, _) => answer(turns, opts, sink, "Le test est écrit dans tests/test_notes.py.", done("test écrit")),
            }
        })))
    });
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(gate));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "doc", "lucie", "request", None, "Ajoute un test.", &json!({ "by": { "kind": "human", "client": "tty" }, "gate": "bac" })).unwrap();
    let files = host.teammate_files(&h.id, "doc").unwrap();
    let fin = Instant::now() + Duration::from_secs(120);
    while !ended(&files.mailbox()) {
        assert!(Instant::now() < fin, "in 120 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    let b = files.mailbox();
    let relaunched: Vec<&Value> = b.iter().filter(|l| l["from"] == "host" && l["kind"] == "report" && l["text"].as_str().is_some_and(|t| t.contains("aucun fichier n'a changé"))).collect();
    assert_eq!(relaunched.len(), 1, "the claim without a change is relaunched once, said: {b:#?}");
    let facts = b.iter().rev().find(|l| l["from"] == "host" && l["kind"] == "turn_changes").unwrap_or_else(|| panic!("the turn's facts: {b:#?}"));
    assert_eq!(facts["files"], json!(["tests/test_notes.py"]), "the relaunched step wrote the test: {facts}");
}
