//! **A task stops at its spending cap during its turn, not after** (the base measure of 28 Nov 2026 went to 2.71 $
//! for a cap of 2 $, checked only between two runs: one long turn spent past what was left). The cap is the table
//! `templates/teammate/graphs/task_spend_cap.json` (`max_usd`, the user's own file of that name taking its place); the
//! host signs the teammate's model calls with its task in the ledger, and each work tool reads what the task spent:
//! past the cap, the work is refused until step_done, and the turn ends there, said. By the host's own path, with a
//! ledger and prices of the witness's own. A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use crate::usage_ledger::{Ledger, MeteredLlm};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_task_stops_at_its_cap_during_its_turn() {
    let d = tempfile::tempdir().unwrap();
    // 10 $ per million input tokens: each call of the fake model, 10 000 tokens (under the step's context bound),
    // costs 0.10 $.
    std::fs::write(d.path().join("prices.json"), r#"{"currency":"USD","monthly_cap":100,"prices":{"paid":[{"from":"2026-01-01","input":10,"output":10}]}}"#).unwrap();
    let ledger = Arc::new(Ledger::new(d.path().join("usage"), d.path().join("prices.json")));
    let calls_made = Arc::new(Mutex::new(Vec::<String>::new()));
    let model: ChatModel = {
        let (ledger, calls_made) = (ledger.clone(), calls_made.clone());
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let calls_made = calls_made.clone();
            let inner = Arc::new(CallbackLlm::new("paid", 200_000, move |turns, opts, sink| {
                let results = tool_results(turns);
                calls_made.lock().unwrap().push(results.last().cloned().unwrap_or_default());
                let stop = results.last().is_some_and(|r| r.contains("declare step_done now")) || results.len() >= 15;
                let mut out = if stop {
                    answer(turns, opts, sink, "J'arrête : le plafond de la tâche est atteint.", calls(&[("step_done", json!({ "item": "", "succeeded": false, "done": "lu", "remaining": "tout" }))]))
                } else {
                    answer(turns, opts, sink, "", calls(&[("read_file", json!({ "path": "src/lib.rs" }))]))
                };
                if let Ok((_, usage)) = &mut out {
                    usage.prompt_tokens = 10_000;
                }
                out
            }));
            Ok(Arc::new(MeteredLlm::new(inner, ledger.clone(), "paid", "vertex", false)))
        })
    };
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let graphes = d.path().join("code-roots/config/templates/teammate/graphs");
    std::fs::create_dir_all(&graphes).unwrap();
    std::fs::write(graphes.join("task_spend_cap.json"), json!({ "on": true, "max_usd": 0.25 }).to_string()).unwrap();
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")).with_ledger(ledger.clone()));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Lis tout le dépôt.", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(120);
    while !ended(&files.mailbox()) && Instant::now() < fin {
        std::thread::sleep(Duration::from_millis(100));
    }
    let calls_made = calls_made.lock().unwrap().clone();
    let boite = files.mailbox();
    assert!(calls_made.iter().any(|r| r.contains("declare step_done now") && r.contains("task_spend_cap")), "past the cap, the work is refused, the cap named: {calls_made:#?}");
    assert!(calls_made.len() <= 5, "the turn stops at its cap, not after: {} model calls", calls_made.len());
    assert!(boite.iter().any(|l| l["from"] == "host" && l["kind"] == "spend_cap"), "the stop is said: {boite:#?}");
}
