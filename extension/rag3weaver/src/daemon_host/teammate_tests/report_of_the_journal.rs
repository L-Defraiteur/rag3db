//! **The report since the last visit** (D6 of the demos' IDE, 30 Nov 2026, `POST /ide/rapport`): the host composes the
//! journal, plays the declared graph `templates/ide/report.mmd` on the role `large`, and gives four sections in their
//! fixed order and their sources, each linked to a line of the journal; a source the journal does not hold is set
//! aside, counted. Signed by the graph's author, with the model that wrote it. On a fake model of the role `large`. By
//! the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", feature = "openai-llm", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::hote;
use super::*;

#[path = "../../../tests/common/fake_sse.rs"]
mod fake_sse;

fn writes_the_report() -> fake_sse::Reply {
    let report = json!({
        "title": "Depuis ta dernière visite : une dépense",
        "sections": [
            { "title": "Ce qui avance", "items": ["Rien de neuf."] },
            { "title": "Ce qui bloque", "items": [] },
            { "title": "Les décisions à prendre", "items": [] },
            { "title": "Les chiffres", "items": ["1 USD de modèle."] }
        ],
        "sources": [ { "text": "la dépense", "line": 0 }, { "text": "une ligne inventée", "line": 7 } ]
    });
    fake_sse::Reply::Sse {
        frames: vec![
            json!({ "choices": [{ "index": 0, "delta": { "role": "assistant", "content": report.to_string() }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": {}, "finish_reason": "stop" }] }).to_string(),
            json!({ "choices": [], "usage": { "prompt_tokens": 100, "completion_tokens": 50, "total_tokens": 150 } }).to_string(),
        ],
    }
}

#[test]
fn the_report_has_its_four_sections_and_sources_linked_to_the_journal() {
    let d = tempfile::tempdir().unwrap();
    let x = fake_sse::FakeServer::start_sequence(vec![writes_the_report()]);
    let models = d.path().join("code-roots/config/templates/models");
    std::fs::create_dir_all(&models).unwrap();
    std::fs::write(models.join("roles.json"), json!({ "roles": { "large": ["x"] } }).to_string()).unwrap();
    std::fs::write(models.join("catalog.json"), json!({ "models": [{ "name": "x", "access": "compatible", "provider": "openai", "model": "faux-x", "address": x.url }] }).to_string()).unwrap();
    let host = Arc::new(hote(d.path(), Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Err("the role serves".into()) })));
    std::fs::write(d.path().join("prices.json"), r#"{"currency":"USD","monthly_cap":100,"prices":{"paid":[{"from":"2026-01-01","input":1,"output":1}]}}"#).unwrap();
    let ledger = crate::usage_ledger::Ledger::new(d.path().join("usage"), d.path().join("prices.json"));
    ledger.record("paid", "vertex", false, crate::usage_ledger::Tokens { input: 1_000_000, ..Default::default() }, &crate::usage_ledger::Caller::default(), false).unwrap();

    let r = host.report(Some(0), "lucie", &ledger).expect("the report is written");
    let titles: Vec<&str> = r["sections"].as_array().into_iter().flatten().filter_map(|s| s["title"].as_str()).collect();
    assert_eq!(titles, vec!["Ce qui avance", "Ce qui bloque", "Les décisions à prendre", "Les chiffres"], "four sections, in their order: {r:#}");
    assert_eq!((r["author"].clone(), r["model"].clone()), (json!("@rapporteur"), json!("x")), "signed, with its model: {r:#}");
    let sources = r["sources"].as_array().cloned().unwrap_or_default();
    assert_eq!(sources.len(), 1, "only the journal's own lines: {r:#}");
    assert_eq!(sources[0]["kind"], "dépense", "linked to its line: {r:#}");
    assert_eq!(r["discarded_sources"], json!(1), "the invented one set aside, counted: {r:#}");
    assert!(r["written"].as_u64().is_some_and(|w| w > 0) && r["since"] == json!(0), "{r:#}");
}
