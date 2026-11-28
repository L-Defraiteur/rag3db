//! **A turn that cannot verify stops instead of looping** (the base measure of 28 Nov 2026: two tasks made 120 model
//! calls each, about 0.9 $, around a `cargo test` that could not run in the copy — killed, « commande introuvable » —,
//! while the output weighed nothing: the cost was the input read again). After `warn_after` failures of one kind in a
//! turn (not found, killed, timed out, as `command_impasse.json` declares them), the command's result tells the model
//! it cannot verify here; at `stop_after`, its work tools are refused until step_done, and the turn ends there, said.
//! By the host's own path. A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

/// A fake teammate that runs the same failing command until a result tells it to stop, then says step_done; the
/// results it read, in order.
#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
fn loops_on(command: &'static str, seen: Arc<Mutex<Vec<String>>>) -> ChatModel {
    Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        let seen = seen.clone();
        Ok(Arc::new(CallbackLlm::new("faux-equipier", 8192, move |turns, opts, sink| {
            let results = tool_results(turns);
            if let Some(r) = results.last() {
                seen.lock().unwrap().push(r.clone());
            }
            let stop = results.last().is_some_and(|r| r.contains("declare step_done now")) || results.len() >= 12;
            if stop {
                answer(turns, opts, sink, "Je n'ai pas pu lancer les tests ici ; il reste à les jouer.", calls(&[("step_done", json!({ "item": "", "succeeded": false, "done": "corrigé sans vérifier", "remaining": "jouer les tests" }))]))
            } else {
                answer(turns, opts, sink, "", calls(&[("run_command", json!({ "command": command }))]))
            }
        })))
    })
}

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
fn a_turn(command: &'static str) -> (Vec<String>, Vec<Value>) {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let host = Arc::new(hote(d.path(), loops_on(command, seen.clone())).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Corrige le test qui échoue.", &json!({ "by": { "kind": "human", "client": "tty" }, "gate": "bac" })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(120);
    while !ended(&files.mailbox()) && Instant::now() < fin {
        std::thread::sleep(Duration::from_millis(100));
    }
    let seen = seen.lock().unwrap().clone();
    (seen, files.mailbox())
}

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_command_that_cannot_run_is_said_then_stops_the_turn() {
    let (seen, boite) = a_turn("sh -c 'echo \"cargo: commande introuvable\" >&2; exit 127'");
    assert!(seen.get(1).is_some_and(|r| r.contains("tu ne peux pas vérifier ici")), "the second failure of one kind tells the model it cannot verify here: {seen:#?}");
    assert!(seen.iter().any(|r| r.contains("declare step_done now") && r.contains("not_found")), "at the fourth, its work tools are refused, the kind named: {seen:#?}");
    assert!(seen.len() <= 6, "the turn does not loop: {} results", seen.len());
    assert!(boite.iter().any(|l| l["from"] == "host" && l["kind"] == "impasse"), "the turn's end is said: {boite:#?}");
}

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_command_that_runs_tells_nothing() {
    let (seen, boite) = a_turn("sh -c 'echo ok'");
    assert!(!seen.iter().any(|r| r.contains("tu ne peux pas vérifier ici")), "a command that runs is no impasse: {seen:#?}");
    assert!(!boite.iter().any(|l| l["kind"] == "impasse"), "{boite:#?}");
}
