//! Native binding witness: declared source, no SDK/credentials, guarded factory and one private ledger.
use super::*;
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::json;
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
};

#[test]
fn backend_and_chat_metadata_do_not_construct_a_model_before_admission() {
    let d = tempfile::tempdir().unwrap();
    let (_, manifest) = super::chat_qui_code::depot_inscrit(d.path(), false);
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    // Loopback only even on the red implementation. No ADC source and no external endpoint.
    m["models"]["llm"] = json!({"access":"compatible","provider":"openai","name":"bound-offline","model":"bound-offline","address":"http://127.0.0.1:1","context_tokens":8192});
    m["roles"]["large"] = json!(["bound-offline"]);
    m["tools"]["bound_probe"] = json!({"graph":"bound_probe.mmd","policy":{"call_models":true}});
    std::fs::write(&manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    std::fs::write(manifest.parent().unwrap().join("bound_probe.mmd"), "%% tool: bound_probe\n%% description: model binding probe\n%% param: schema json = {\"type\": \"object\"} -- The required response shape\n%% result: m.text\ngraph LR\n v[\"ValueNode(type='Any', value={\"prompt\":\"say bound\"})\"]\n m[\"LlmNode(response_schema=$schema, max_tokens=8)\"]\n v -->|value:value| m\n").unwrap();
    let price = d.path().join("prices.json");
    std::fs::write(&price, json!({"currency":"USD","monthly_cap":100,"daily_cap":10,"free_private_hosts":false,"prices":{"bound-offline":[{"from":"2020-01-01","input":0,"output":1}]}}).to_string()).unwrap();
    let ledger = Arc::new(crate::usage_ledger::Ledger::new(
        d.path().join("ledger"),
        price,
    ));
    let _private = crate::usage_ledger::use_ledger(ledger.clone());
    let admitted = Arc::new(AtomicBool::new(false));
    let factory_calls = Arc::new(AtomicUsize::new(0));
    let constructors = Arc::new(AtomicUsize::new(0));
    let callbacks = Arc::new(AtomicUsize::new(0));
    let named: super::chat::ModeleNomme = {
        let admitted = admitted.clone();
        let calls = factory_calls.clone();
        let ctors = constructors.clone();
        let cb = callbacks.clone();
        let ledger = ledger.clone();
        Arc::new(move |source| {
            calls.fetch_add(1, Ordering::SeqCst);
            if !admitted.load(Ordering::SeqCst) {
                return Err("capture closed before constructor".into());
            }
            assert!(
                Arc::ptr_eq(&crate::usage_ledger::user_ledger(), &ledger),
                "the provider factory must inherit THIS host's ledger across the graph thread"
            );
            assert_eq!(source.model, "bound-offline");
            ctors.fetch_add(1, Ordering::SeqCst);
            let cb = cb.clone();
            let raw: Arc<dyn Llm> = Arc::new(CallbackLlm::new(
                "bound-offline",
                8192,
                move |turns, opts, sink| {
                    cb.fetch_add(1, Ordering::SeqCst);
                    MockLlm::new(r#"{"answer":"bound"}"#).generate(turns, opts, sink)
                },
            ));
            Ok(Arc::new(crate::usage_ledger::MeteredLlm::new(
                raw,
                ledger.clone(),
                "bound-offline",
                "fixture",
                false,
            )))
        })
    };
    let chat = {
        let named = named.clone();
        Arc::new(move |p: &crate::backend::PreparedBackend| {
            named(
                p.manifest
                    .models
                    .get(&crate::model_source::Capability::Llm)
                    .unwrap(),
            )
        }) as super::chat::ChatModel
    };
    let mut owned = super::chat_qui_code::hote(d.path(), chat).with_modele_nomme(named);
    owned.ledger = Some(ledger.clone());
    let host = Arc::new(owned);
    host.se_connaitre();
    let h = host.hosted(&manifest).unwrap();
    host.with_backend(&h, |_| ()).unwrap();
    let session = host.open_session("model-binding-witness", None, vec![], None);
    let closed = host.close(Some(&session), &manifest);
    assert_eq!(closed["ok"], true, "{closed}");
    host.with_backend(&h, |_| ()).unwrap();
    let state = host.chat_state(&h.id).unwrap();
    eprintln!("[model-binding-before] {state}");
    assert_eq!(
        factory_calls.load(Ordering::SeqCst),
        0,
        "opening and metadata must not enter the provider factory"
    );
    assert_eq!(constructors.load(Ordering::SeqCst), 0);
    let refused = host
        .with_backend(&h, |b| b.call("bound_probe", json!({})))
        .unwrap()
        .unwrap_err();
    assert!(
        refused.contains("capture closed before constructor"),
        "graph must use the SAME guarded factory: {refused}"
    );
    assert_eq!(constructors.load(Ordering::SeqCst), 0);
    assert_eq!(callbacks.load(Ordering::SeqCst), 0);
    assert!(ledger.lines(&crate::host_log::now_iso()[..7]).0.is_empty());
    admitted.store(true, Ordering::SeqCst);
    for (agent, run) in [("actor-one", "run-one"), ("actor-two", "run-two")] {
        let scope = crate::usage_ledger::delegation::Scope::root(
            crate::usage_ledger::Caller {
                agent: agent.into(),
                session: "binding-session".into(),
                run: run.into(),
                human: false,
            },
            crate::usage_ledger::delegation::Limits {
                max_depth: 1,
                max_usd: 0.1,
                timeout: std::time::Duration::from_secs(30),
            },
        )
        .unwrap();
        let _scope = scope.enter();
        let answer = host
            .with_backend(&h, |b| b.call("bound_probe", json!({})))
            .unwrap()
            .unwrap();
        assert!(answer.to_string().contains("bound"), "{answer}");
    }
    let lines = ledger.lines(&crate::host_log::now_iso()[..7]).0;
    eprintln!(
        "[model-binding-ledger] {}",
        serde_json::to_string(&lines).unwrap()
    );
    assert_eq!(constructors.load(Ordering::SeqCst), 2);
    assert_eq!(callbacks.load(Ordering::SeqCst), 2);
    assert_eq!(lines.len(), 4, "one reserve/settle pair per generation");
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.caller.agent == "actor-one")
            .count(),
        2
    );
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.caller.agent == "actor-two")
            .count(),
        2
    );
    host.shutdown();
}

#[test]
fn chat_state_without_declared_metadata_does_not_probe_its_factory() {
    let d = tempfile::tempdir().unwrap();
    let (_, manifest) = super::chat_qui_code::depot_inscrit(d.path(), false);
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    m["models"].as_object_mut().unwrap().remove("llm");
    std::fs::write(&manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let factory: super::chat::ChatModel = Arc::new(move |_| {
        counted.fetch_add(1, Ordering::SeqCst);
        Err("constructor forbidden during metadata read".into())
    });
    let host = super::chat_qui_code::hote(d.path(), factory);
    let h = host.hosted(&manifest).unwrap();
    let state = host.chat_state(&h.id).unwrap();
    assert_eq!(
        calls.load(Ordering::SeqCst),
        0,
        "missing metadata does not authorize constructing a provider: {state}"
    );
    assert!(
        state["model"].is_null(),
        "no invented model identity: {state}"
    );
    assert!(
        state["context"]["max"].is_null(),
        "no invented context size: {state}"
    );
    host.shutdown();
}
