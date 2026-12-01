//! **The report on a fresh install** (ED, playing the demo, 1 Dec 2026): the shipped role `large` is empty, so a host
//! whose only model is a repository's manifest had no report; and the report's answer was cut at 4 096 tokens on a
//! journal of thirty lines. Without a role `large`, the report takes an open repository's model, and says so; its
//! answer is bounded at 16 384 tokens, and it reads the journal's last lines only, the earlier ones counted. By the
//! host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", feature = "openai-llm", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::*;

#[path = "../../../tests/common/fake_sse.rs"]
mod fake_sse;

const REPORT: &str = r#"{"title": "Depuis ta visite", "sections": [{"title": "Ce qui avance", "items": []}, {"title": "Ce qui bloque", "items": []}, {"title": "Les décisions à prendre", "items": []}, {"title": "Les chiffres", "items": []}], "sources": []}"#;

#[test]
fn a_host_without_a_large_role_reports_with_its_repositorys_model() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    // Only the repository's model: no roles.json, no catalog under the configuration.
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        Ok(Arc::new(CallbackLlm::new("modele-du-depot", 16384, |turns, opts, sink| answer(turns, opts, sink, REPORT, Vec::new()))))
    });
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")));
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    let r = host.report(Some(0), "lucie", &host.ledger());
    assert!(r.is_ok(), "a fresh install has a report, by its repository's model: {r:?}");
    let r = r.unwrap();
    assert!(r["model_said"].as_str().is_some_and(|s| s.contains("large")), "it says the role large is not declared, and whose model it took: {r:#}");
}

#[test]
fn the_report_answers_long_and_reads_a_bounded_journal() {
    let d = tempfile::tempdir().unwrap();
    let x = fake_sse::FakeServer::start_sequence(vec![fake_sse::Reply::Sse {
        frames: vec![
            json!({ "choices": [{ "index": 0, "delta": { "role": "assistant", "content": REPORT }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": {}, "finish_reason": "stop" }] }).to_string(),
        ],
    }]);
    let models = d.path().join("code-roots/config/templates/models");
    std::fs::create_dir_all(&models).unwrap();
    std::fs::write(models.join("roles.json"), json!({ "roles": { "large": ["x"] } }).to_string()).unwrap();
    std::fs::write(models.join("catalog.json"), json!({ "models": [{ "name": "x", "access": "compatible", "provider": "openai", "model": "faux-x", "address": x.url }] }).to_string()).unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Err("the role large serves".into()) });
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")));
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.ouvrir_une_tache(&h.id, "long").expect("the task opens");
    let files = host.teammate_files(&h.id, "long").unwrap();
    // A long day: 250 of the person's requests in the journal.
    for n in 0..250 {
        files.append_with("lucie", "request", None, &format!("demande {n}"), &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    }
    host.report(Some(0), "lucie", &host.ledger()).unwrap_or_else(|e| panic!("the report is written: {e}"));
    let sent: Value = serde_json::from_str(&x.request.recv_timeout(std::time::Duration::from_secs(5)).expect("the model was asked")).unwrap();
    let asked = sent["max_tokens"].as_u64().or_else(|| sent["max_completion_tokens"].as_u64()).unwrap_or(0);
    assert!(asked >= 16384, "the report's answer is bounded at 16 384 tokens at least, not 4 096: {asked}");
    let body = sent.to_string();
    // A line reads « demande : demande N »: each counted once, by its number.
    let given = regex::Regex::new(r"demande \d+").unwrap().find_iter(&body).count();
    assert!(given <= 200 && body.contains("earlier"), "the journal's last 200 lines at most, the earlier ones counted: {given} lines given");
}
