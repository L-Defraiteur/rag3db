//! Gate before the deployment demo: the real agent must read its project's evolving board.
//! Ticket: docs/banc/tickets/2026-12-03-lire-les-tickets-du-tableau-par-les-outils-agent.md.
use super::chat::ChatModel;
use super::chat_qui_code::{depot_inscrit, hote};
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

pub(super) const SAMPLES: [(&str, &str); 2] = [
        ("docs/banc/tickets/2026-12-03-lire-les-tickets-du-tableau-par-les-outils-agent.md", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/banc/tickets/2026-12-03-lire-les-tickets-du-tableau-par-les-outils-agent.md"))),
        ("docs/tickets/closed/2026-12-02-p0-systemdreadnode-apres-le-releve.md", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/tickets/closed/2026-12-02-p0-systemdreadnode-apres-le-releve.md"))),
    ];

pub(super) fn project_fixture(d: &std::path::Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let (repo, manifest) = depot_inscrit(d, false);
    let samples = SAMPLES;
    for (path, text) in &samples {
        std::fs::create_dir_all(repo.join(path).parent().unwrap()).unwrap();
        std::fs::write(repo.join(path), text).unwrap();
    }
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    m["workspace"]["read_only"] = json!(true);
    m["workspace"]["task_writes"] = json!(false);
    m["workspace"]["commands"] = json!("off");
    m["tools"].as_object_mut().unwrap().retain(|_, t| t["policy"]["write_files"] != true && t["policy"]["run_commands"] != true);
    std::fs::write(&manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    (repo, manifest)
}

#[test]
fn an_agent_reads_its_project_board_through_exposed_tools() {
    let d = tempfile::tempdir().unwrap();
    let (repo, manifest) = project_fixture(d.path());
    let samples = SAMPLES;
    // Faithful ticket bytes are data of the disposable board, never model context or file-tool instructions.
    let seen = Arc::new(Mutex::new(Vec::<Value>::new()));
    let record = seen.clone();
    let model: ChatModel = Arc::new(move |_| -> Result<Arc<dyn Llm>, String> {
        let record = record.clone();
        Ok(Arc::new(CallbackLlm::new("scripted-board-reader", 8192, move |turns, opts, sink| {
            let defs: Vec<_> = opts.tools.iter().map(|t| json!({"name":t.name,"description":t.description,"parameters":t.parameters})).collect();
            record.lock().unwrap().push(json!({"catalogue":defs,"turns":turns}));
            if turns.last().is_some_and(|t| t.role == "tool") {
                return MockLlm::new("Lecture du tableau non qualifiée ; vérifier le reçu de l’outil.").generate(turns, opts, sink);
            }
            // No filesystem fallback: this probes the proposed board-reading contract, even when missing.
            MockLlm::new("").with_tool_calls(vec![("list_tickets", "{}")]).generate(turns, opts, sink)
        })))
    });
    let host = hote(d.path(), model).with_runs_root(d.path().join("runs"));
    let backend = host.hosted(&manifest).unwrap();
    host.with_backend(&backend, |_| ()).expect("disposable code backend opens");
    let before = host.board();
    let question = "Qu’est-ce qui est prêt à être déployé ? Périmètre : tickets de ce projet, du 2 au 3 décembre 2026. Lecture seule.";
    let response = host.chat_turn(&backend.id, question);
    // Only the controller changes the disposable board. This does NOT claim an agent re-read succeeded.
    let path = repo.join(samples[0].0);
    let state_line = samples[0].1.lines().find(|line| line.starts_with("- **État** : ")).unwrap();
    let changed = samples[0].1.replacen(state_line, "- **État** : en cours — modification contrôlée du tableau jetable", 1);
    assert_ne!(changed, samples[0].1);
    std::fs::write(&path, &changed).unwrap();
    let after = host.board();
    let calls = seen.lock().unwrap().clone();
    let proof = json!({"source": "10ef90e2bb + board gate", "backend_id":backend.id,
        "project_root":repo,"question":question,"snapshots":samples.iter().map(|(p,s)|json!({"path":p,"blake3":blake3::hash(s.as_bytes()).to_hex().to_string()})).collect::<Vec<_>>(),
        "model_kind":"scripted","actual_model_calls":false,"model_observations":calls,
        "chat_response":format!("{response:?}"),"board_before":before,"board_after_controller_change":after,
        "agent_open_and_reread":"NOT_REACHED; requires exposed listing first"});
    if let Some(dir) = std::env::var_os("RAG3WEAVER_BOARD_PROOF") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(std::path::Path::new(&dir).join("agent-board-gate.json"), serde_json::to_vec_pretty(&proof).unwrap()).unwrap();
    }
    assert!(response.is_ok(), "real chat turn failed: {response:?}");
    assert_ne!(before, after, "the controller's change must really reach the same host board");
    let names: Vec<_> = calls.first().unwrap()["catalogue"].as_array().unwrap().iter().filter_map(|v|v["name"].as_str()).collect();
    assert!(names.contains(&"list_tickets") && names.contains(&"read_ticket"),
        "missing project-board read tools in the ACTUAL model catalogue; inspect agent-board-gate.json for real call refusal: {names:?}");
    let receipt = calls.iter().flat_map(|v|v["turns"].as_array().unwrap()).find(|t|t["role"]=="tool" && t["tool_name"]=="list_tickets");
    let listed = receipt.and_then(|t| t["content"].as_str()).and_then(|s| serde_json::from_str::<Value>(s).ok());
    assert!(listed.as_ref().is_some_and(|v| v["error"].is_null() && v["tickets"].is_array()), "listing must return a ticket array, not a missing-tool refusal: {receipt:?}");
}
