//! A real AgentTurnNode crosses graph threads; its identity comes from the controller, never its ports.
use super::*;
use crate::llm::{CallbackLlm, Finish, Usage};
use crate::usage_ledger::delegation::{Limits, Scope};
use crate::usage_ledger::{Caller, Ledger, MeteredLlm};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

fn run(
    cap: f64,
    depth: usize,
    node_limits: &str,
) -> (
    Value,
    usize,
    Vec<crate::usage_ledger::Line>,
    Scope,
    Arc<Ledger>,
    tempfile::TempDir,
) {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().join("memory");
    std::fs::create_dir_all(&dir).unwrap();
    let template =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/memory");
    let manifest = crate::gabarits::jouable::manifeste_jouable(&template, &dir).unwrap();
    let graph = manifest.parent().unwrap().join("probe.mmd");
    std::fs::write(&graph,format!("%% tool: probe\n%% description: bounded analyst\n%% result: turn.turn\ngraph LR\n turn[\"AgentTurnNode(agent='analyste', prompt='Hello', session='forged-session', limits={node_limits})\"]\n")).unwrap();
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    m["tools"]["probe"] = json!({"graph":"probe.mmd","policy":{"call_models":true}});
    std::fs::write(&manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let config = d.path().join("code-roots/config/templates");
    for sub in ["models", "dataflow"] {
        std::fs::create_dir_all(config.join(sub)).unwrap();
    }
    std::fs::write(
        config.join("models/roles.json"),
        json!({"roles":{"small":["fixture"]}}).to_string(),
    )
    .unwrap();
    std::fs::write(config.join("models/catalog.json"),json!({"models":[{"name":"fixture","access":"compatible","model":"paid","address":"http://127.0.0.1:1"}]}).to_string()).unwrap();
    std::fs::write(config.join("dataflow/agents.json"),json!({"agents":{"analyste":{"adapter":"teammate","role":"small","tools":[],"reports_usage":true}}}).to_string()).unwrap();
    let prices = d.path().join("prices.json");
    std::fs::write(&prices,json!({"currency":"USD","monthly_cap":1000,"prices":{"paid":[{"from":"2020-01-01","input":0,"output":1}]}}).to_string()).unwrap();
    let ledger = Arc::new(Ledger::new(d.path().join("usage"), prices));
    let count = Arc::new(AtomicUsize::new(0));
    let seen = count.clone();
    let model = Arc::new(MeteredLlm::new(
        Arc::new(CallbackLlm::new(
            "paid",
            8192,
            move |_: &[crate::llm::Turn],
                  _: &crate::llm::GenOptions,
                  _: &mut dyn crate::llm::TokenSink| {
                seen.fetch_add(1, Ordering::SeqCst);
                Ok((
                    Finish::eos(),
                    Usage {
                        completion_tokens: 10,
                        ..Default::default()
                    },
                ))
            },
        )),
        ledger.clone(),
        "paid",
        "fixture",
        false,
    ));
    let host = Arc::new(
        hote(d.path(), no_model()).with_modele_nomme(Arc::new(move |_| Ok(model.clone()))),
    );
    let h = host.hosted(&manifest).unwrap();
    let scope = Scope::root(
        Caller {
            agent: "controller".into(),
            session: "host-session".into(),
            run: "parent-run".into(),
            human: false,
        },
        Limits {
            max_depth: depth,
            max_usd: cap,
            timeout: Duration::from_secs(60),
        },
    )
    .unwrap();
    let adapters = {
        let _authority = scope.enter();
        host.agent_adapters(&h.id)
    };
    // The factory, not thread-local state left on this test's thread, must carry the authority.
    let out = crate::backend::with_agent_adapters(Some(adapters), || {
        host.with_backend(&h, |b| b.call("probe", json!({})))
    })
    .and_then(|r| r)
    .unwrap();
    let month = &crate::host_log::now_iso()[..7];
    let lines = ledger.lines(month).0;
    (
        the_turn(&out),
        count.load(Ordering::SeqCst),
        lines,
        scope,
        ledger,
        d,
    )
}
#[test]
fn a_real_agent_turn_inherits_identity_and_reports_its_cost_to_its_parent() {
    let (out, count, lines, parent, l, _d) = run(1.0, 1, r#"{"max_usd":1, "timeout_s":30}"#);
    assert_eq!(count, 1, "{out}");
    assert_eq!(lines.len(), 2, "one reserve, one settle");
    assert_eq!(lines[0].ancestor_runs, ["parent-run"]);
    assert_eq!(
        lines[0].caller.session, "host-session",
        "the graph cannot forge its controller session"
    );
    assert_eq!(lines[0].caller.agent, "analyste");
    assert_ne!(lines[0].caller.run, "parent-run");
    assert_eq!(out["usage"]["run"], lines[0].caller.run);
    assert!((parent.spending(&l).unwrap() - 0.00001).abs() < 1e-12);
}
#[test]
fn a_real_agent_turn_is_refused_before_model_when_its_parent_cap_is_empty() {
    let (out, count, lines, _, _, _d) = run(0.0, 1, "{}");
    assert_eq!(count, 0, "{out}");
    assert!(lines.is_empty());
    assert_ne!(out["status"]["state"], "finished");
}
#[test]
fn a_real_agent_turn_cannot_widen_depth_or_money() {
    for (depth, limits) in [(0, "{}"), (1, r#"{"max_usd":2}"#), (1, r#"{"max_depth":2}"#)] {
        let (out, count, lines, _, _, _d) = run(1.0, depth, limits);
        assert_eq!(count, 0, "{out}");
        assert!(lines.is_empty());
    }
}
