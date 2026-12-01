//! **A negation of a change is not a claim** (banc, 1 Dec 2026, PR 986: « Rien n'a été modifié » holds « modifié », and
//! the host relaunched the step of an agent that said, rightly, that it wrote nothing — a reading task says it often).
//! A claim is judged with the negation of its own clause, by the words of `teammate/claims.json`: « Rien n'a été
//! modifié » with no file changed is no relaunch; « J'ai modifié search.rs » with no file changed is relaunched once. By
//! the host's own path. A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

/// A turn whose step looks, then ends saying `said` and `done`; the reports of a relaunch on a claim, counted.
fn relaunches(said: &'static str, done: &'static str) -> (usize, Vec<Value>) {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let gate = d.path().join("gate");
    std::fs::create_dir_all(&gate).unwrap();
    let model: ChatModel = Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        Ok(Arc::new(CallbackLlm::new("faux-equipier", 8192, move |turns, opts, sink| {
            if tool_results(turns).is_empty() {
                return answer(turns, opts, sink, "Je regarde l'état.", calls(&[("run_command", json!({ "command": "git status --short" }))]));
            }
            answer(turns, opts, sink, said, calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": done, "remaining": "" }))]))
        })))
    });
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(gate));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "doc", "lucie", "request", None, "Lis src/lib.rs et dis ce qu'il fait.", &json!({ "by": { "kind": "human", "client": "tty" }, "gate": "bac" })).unwrap();
    let files = host.teammate_files(&h.id, "doc").unwrap();
    let fin = Instant::now() + Duration::from_secs(120);
    while !ended(&files.mailbox()) {
        assert!(Instant::now() < fin, "in 120 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    let b = files.mailbox();
    let n = b.iter().filter(|l| l["from"] == "host" && l["kind"] == "report" && l["text"].as_str().is_some_and(|t| t.contains("aucun fichier n'a changé"))).count();
    (n, b)
}

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_negation_of_a_change_is_no_relaunch_and_a_claim_still_is() {
    let (n, b) = relaunches("Le fichier définit une constante. Rien n'a été modifié.", "lecture faite, aucun fichier modifié");
    assert_eq!(n, 0, "« rien n'a été modifié » agrees with no file changed: no relaunch: {b:#?}");
    let (n, b) = relaunches("J'ai modifié search.rs.", "search.rs modifié");
    assert_eq!(n, 1, "« j'ai modifié search.rs » with no file changed is relaunched once: {b:#?}");
}
