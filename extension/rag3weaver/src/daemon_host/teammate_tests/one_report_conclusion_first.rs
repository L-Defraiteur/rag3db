//! **A turn writes one report, and the agent is told to begin it with a conclusion for a human** (Lucie, 30 Nov 2026,
//! a real task on DeepSeek: the long answer written without step_done, copied as the report; the step relaunched for
//! its step_done, whose sentence « la synthèse est déjà écrite ci-dessus » was copied as a second report). The answer of
//! a step that ended without step_done is delivered once; the step relaunched to declare it adds no second report; and
//! the teammate's instructions ask for a conclusion of two or three plain sentences first. By the host's own path. A
//! module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

const ANSWER: &str = "J'ai lu src/lib.rs : la fonction bonjour rend « bonjour ». Rien n'est à faire de ton côté.\n\n## Détail\n\n- `src/lib.rs:1` : `pub fn bonjour()`";

#[test]
fn a_turn_writes_one_report_and_the_agent_is_told_to_begin_with_a_conclusion() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let calls_made = Arc::new(Mutex::new(0usize));
    let system = Arc::new(Mutex::new(String::new()));
    let model: ChatModel = {
        let (calls_made, system) = (calls_made.clone(), system.clone());
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let (calls_made, system) = (calls_made.clone(), system.clone());
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
                if let Some(s) = turns.iter().find(|t| t.role == "system") {
                    *system.lock().unwrap() = s.content.clone();
                }
                let n = { let mut c = calls_made.lock().unwrap(); *c += 1; *c };
                if n == 1 {
                    answer(turns, opts, sink, ANSWER, vec![])
                } else {
                    answer(turns, opts, sink, "La synthèse est déjà écrite ci-dessus.", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "lu", "remaining": "" }))]))
                }
            })))
        })
    };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Que rend bonjour ?", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    while !ended(&files.mailbox()) {
        assert!(Instant::now() < fin, "in 60 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    let reports: Vec<String> = files.mailbox().iter().filter(|l| l["from"] == "teammate" && l["kind"] == "report").filter_map(|l| l["text"].as_str().map(str::to_string)).collect();
    assert_eq!(reports, vec![ANSWER.to_string()], "one report, the answer; never a second that points to it");
    let system = system.lock().unwrap().clone();
    assert!(system.contains("End each turn with a short summary of what you did"), "the agent is told how to end its turn: {system}");
}
