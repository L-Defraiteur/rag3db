//! Independent daily demo budget; no provider and no B2 lineage claimed here.
use super::*;
use crate::usage_ledger::{Caller, Prices, Tokens};
use std::path::Path;

fn day() -> String {
    crate::usage_ledger::utc_day(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64,
    )
}

fn empty_model() -> ChatModel {
    Arc::new(|_| Err("this persistence witness never asks for a model".into()))
}

#[test]
fn a_demo_ledger_survives_disposable_host_recreation() {
    let d = tempfile::tempdir().unwrap();
    let first = d.path().join("host-a");
    let demo = DemoRegistry::open(&d.path().join("demo-registry")).unwrap();
    std::fs::create_dir_all(&first).unwrap();
    let host =
        crate::daemon_host::chat_qui_code::hote(&first, empty_model()).with_ledger(demo.ledger());
    let caller = Caller {
        agent: "demo-agent-a".into(),
        session: "attempt-a".into(),
        run: "run-a".into(),
        human: false,
    };
    host.ledger()
        .record(
            "scripted-orchestrator",
            "synthetic-bench",
            true,
            Tokens {
                output: 3,
                ..Default::default()
            },
            &caller,
            false,
        )
        .unwrap();
    let before = host.ledger().report(&day()[..7], &day());
    drop(host);
    std::fs::remove_dir_all(&first).unwrap();
    assert!(!first.exists());
    let second = d.path().join("host-b");
    let host =
        crate::daemon_host::chat_qui_code::hote(&second, empty_model()).with_ledger(demo.ledger());
    let p = Prices::load(&demo.ledger().prices_path).unwrap();
    let resumed = host.ledger().spent_on_day(&p, &day());
    write_refusal(
        "daily-host-reset",
        json!({"first_report":before,"resumed_spent":resumed,"expected":1.5,"model_calls":0}),
    );
    assert_eq!(
        resumed, 1.5,
        "a fresh disposable host must keep the demo day's spending"
    );
}

#[path = "daily_demo_registry.rs"]
mod registry;
use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
use crate::llm::{Finish, GenOptions, StringSink, Turn, Usage};
use registry::DemoRegistry;
use std::sync::atomic::{AtomicUsize, Ordering};

fn proof_root(name: &str, fallback: &Path) -> std::path::PathBuf {
    let root = std::env::var_os("RAG3WEAVER_TEAM_PROOF")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| fallback.to_path_buf())
        .join(name);
    std::fs::create_dir_all(&root).unwrap();
    root
}
fn save(path: &Path, value: &Value) {
    let f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .unwrap();
    serde_json::to_writer_pretty(f, value).unwrap();
}
fn actor(attempt: &str, role: &str) -> Caller {
    Caller {
        agent: format!("demo:{attempt}:{role}"),
        session: format!("demo-attempt:{attempt}"),
        run: format!("demo-run:{attempt}:{role}"),
        human: false,
    }
}
fn local_model(source: &ModelSource, calls: Arc<AtomicUsize>) -> Arc<dyn Llm> {
    Arc::new(CallbackLlm::new(
        source.model.clone(),
        32768,
        move |_turns, opts, sink| {
            calls.fetch_add(1, Ordering::SeqCst);
            sink.on_token("local synthetic result");
            sink.on_finish(&Finish::eos());
            Ok((
                Finish::eos(),
                Usage {
                    completion_tokens: opts.max_tokens.min(3),
                    ..Default::default()
                },
            ))
        },
    ))
}
fn role_for(source: &ModelSource) -> &'static str {
    match source.model.as_str() {
        "scripted-orchestrator" => "orchestrator",
        "scripted-analyst" => "analyste",
        "scripted-auxiliary" => "auxiliary",
        _ => panic!("fixture model unknown"),
    }
}

/// Real private host and both bench factories; trusted actors are supplied by this synthetic controller,
/// not by AgentTurnNode (the B2 propagation remains unqualified).
fn attempt(
    root: &Path,
    demo: &DemoRegistry,
    name: &str,
    roles: &[&str],
    max_tokens: usize,
) -> Value {
    let out = root.join("attempts").join(name);
    std::fs::create_dir_all(&out).unwrap();
    let homes = root.join("disposable-homes");
    std::fs::create_dir_all(&homes).unwrap();
    let home = tempfile::Builder::new()
        .prefix(name)
        .tempdir_in(homes)
        .unwrap();
    let home_path = home.path().to_path_buf();
    let film = Film::new(&out.join("film"), &format!("daily demo {name}"));
    let gates = policy(film.gate(), "http://127.0.0.1:1");
    let calls = Arc::new(AtomicUsize::new(0));
    let (registry_root, root_count, attempt_name) = (demo.clone(), calls.clone(), name.to_string());
    let chat: ChatModel = Arc::new(move |_| {
        registry_root.meter(
            &root_source(),
            actor(&attempt_name, "orchestrator"),
            local_model(&root_source(), root_count.clone()),
        )
    });
    let (registry_named, named_count, attempt_name) =
        (demo.clone(), calls.clone(), name.to_string());
    let named: crate::daemon_host::chat::ModeleNomme = Arc::new(move |source| {
        registry_named.meter(
            source,
            actor(&attempt_name, role_for(source)),
            local_model(source, named_count.clone()),
        )
    });
    let (host_gates, host_registry) = (gates.clone(), demo.clone());
    let workshop = atelier_avec_hote(
        home.path(),
        gates.chat(chat),
        |m| m["models"]["llm"] = serde_json::to_value(root_source()).unwrap(),
        move |h| {
            h.with_ledger(host_registry.ledger())
                .with_modele_nomme(host_gates.named(named))
        },
    );
    assert_eq!(workshop.host.ledger().dir, demo.ledger().dir);
    let binary =
        navigateur_ou_saut("daily_demo_budget").expect("browser required, never a skipped green");
    let mut browser = Navigateur::lancer(&binary);
    let _ = browser.end_the_film();
    browser.start_filming(film);
    browser.aller("data:text/html,<body><h1>Daily demo budget (synthetic)</h1><pre id=state>no model called</pre></body>","!!document.getElementById('state')");
    browser.prepare_model_capture(Path::new("ffmpeg")).unwrap();
    let before = demo.state().unwrap();
    let lines_before = demo.ledger().lines(&day()[..7]).0.len();
    let mut outcomes = Vec::new();
    for role in roles {
        let llm = match *role {
            "orchestrator" => workshop
                .host
                .with_backend(&workshop.h, |b| {
                    workshop
                        .host
                        .llm_du_chat(&workshop.h.manifest, &b.prepared())
                })
                .unwrap()
                .unwrap(),
            "analyste" => {
                (workshop.host.modele_nomme)(&analyst_source("http://127.0.0.1:1")).unwrap()
            }
            "auxiliary" => (workshop.host.modele_nomme)(&auxiliary_source()).unwrap(),
            _ => panic!("unknown synthetic actor"),
        };
        // Ambient human context must not exempt the controller's actual agent from its cap.
        let _ambient = crate::usage_ledger::attribute(Caller {
            agent: "ambient-human".into(),
            session: "ambient".into(),
            run: "ambient".into(),
            human: true,
        });
        let result = llm.generate(
            &[Turn::user("daily synthetic proof")],
            &GenOptions {
                max_tokens,
                ..Default::default()
            },
            &mut StringSink::default(),
        );
        outcomes.push(json!({"role":role,"actor":actor(name,role),"ok":result.is_ok(),"error":result.err().map(|e|e.to_string())}));
    }
    let after = demo.state().unwrap();
    let report = workshop.host.ledger().report(&day()[..7], &day());
    let display = format!(
        "Attempt {name}\nSpent: {:.2} USD\nRemaining: {:.2} USD\nProvider callbacks: {}\n{}",
        after["spent"].as_f64().unwrap(),
        after["remaining"].as_f64().unwrap(),
        calls.load(Ordering::SeqCst),
        outcomes
            .iter()
            .map(|o| format!(
                "{}: {} {}",
                o["role"].as_str().unwrap(),
                if o["ok"] == true {
                    "admitted"
                } else {
                    "refused"
                },
                o["error"].as_str().unwrap_or("")
            ))
            .collect::<Vec<_>>()
            .join("\n")
    );
    browser.evaluer(&format!(
        "document.getElementById('state').style.whiteSpace='pre-wrap';document.getElementById('state').style.overflowWrap='anywhere';document.getElementById('state').textContent={};true",
        serde_json::to_string(&display).unwrap()
    ));
    assert_eq!(
        browser
            .evaluer("document.getElementById('state').textContent")
            .as_str(),
        Some(display.as_str())
    );
    browser.film_checkpoint().unwrap();
    let film = browser.end_the_film().unwrap().unwrap();
    drop(browser);
    assert!(workshop.host.shutdown().is_empty());
    drop(workshop);
    drop(home);
    assert!(
        !home_path.exists(),
        "disposable host files survive unexpectedly"
    );
    let value = json!({"attempt":name,"pid":std::process::id(),"home_removed":true,"home":home_path,"before":before,"after":after,"outcomes":outcomes,"callbacks":calls.load(Ordering::SeqCst),"new_lines":demo.ledger().lines(&day()[..7]).0.len()-lines_before,"report":report,"film":film,"factory_events":gates.events.lock().unwrap().clone()});
    save(&out.join("outcome.json"), &value);
    value
}

#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "requires browser; a skip is not green"
)]
fn daily_process_worker() {
    if let Some(spec) = std::env::var_os("RAG3WEAVER_DEMO_WORKER_SPEC") {
        let spec: Value = serde_json::from_slice(&std::fs::read(spec).unwrap()).unwrap();
        let demo = DemoRegistry::open(Path::new(spec["registry"].as_str().unwrap())).unwrap();
        let v = attempt(
            Path::new(spec["proof"].as_str().unwrap()),
            &demo,
            "B",
            &["orchestrator", "analyste", "auxiliary"],
            3,
        );
        save(Path::new(spec["output"].as_str().unwrap()), &v);
    } else {
        // This ordinary test also does work; the worker is never a skipped or empty pass.
        let d = tempfile::tempdir().unwrap();
        let root = proof_root("daily-worker-standalone", d.path());
        let demo = DemoRegistry::open(&root.join("demo-registry")).unwrap();
        let v = attempt(&root, &demo, "standalone", &["orchestrator"], 3);
        assert_eq!(v["callbacks"], 1);
        assert_eq!(v["after"]["spent"], 1.5);
    }
}

#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "requires browser; a skip is not green"
)]
fn demo_daily_cap_is_shared_between_attempts_hosts_and_processes() {
    let d = tempfile::tempdir().unwrap();
    let root = proof_root("daily-shared-cumulative", d.path());
    let demo = DemoRegistry::open(&root.join("demo-registry")).unwrap();
    let today = day();
    let a = attempt(
        &root,
        &demo,
        "A",
        &["orchestrator", "analyste", "auxiliary"],
        3,
    );
    assert_eq!(a["after"]["spent"], 4.5);
    assert_eq!(a["after"]["remaining"], 5.5);
    let spec = json!({"registry":root.join("demo-registry"),"proof":root,"output":root.join("process-B.json")});
    save(&root.join("worker-spec.json"), &spec);
    let log = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join("worker-process.log"))
        .unwrap();
    let mut child=std::process::Command::new(std::env::current_exe().unwrap())
        .args(["daemon_host::hive_demo_path_tests::two_agent_ide_tests::daily_budget::daily_process_worker","--exact","--nocapture","--test-threads=1"])
        .env("RAG3WEAVER_DEMO_WORKER_SPEC",root.join("worker-spec.json"))
        .stdout(log.try_clone().unwrap()).stderr(log).spawn().unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(status.success(), "worker failed: {status}");
            break;
        }
        if std::time::Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("synthetic host process timed out");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let b: Value =
        serde_json::from_slice(&std::fs::read(root.join("process-B.json")).unwrap()).unwrap();
    assert_ne!(b["pid"], a["pid"]);
    assert_eq!(b["before"]["spent"], 4.5);
    assert_eq!(b["after"]["spent"], 9.0);
    let c = attempt(&root, &demo, "C-refused", &["orchestrator"], 3);
    assert_eq!(c["callbacks"], 0);
    assert_eq!(c["new_lines"], 0);
    assert_eq!(c["after"]["spent"], 9.0);
    assert_eq!(c["after"]["remaining"], 1.0);
    assert!(c["outcomes"][0]["error"]
        .as_str()
        .unwrap()
        .contains("daily cap"));
    let small = attempt(&root, &demo, "D-exact-rest", &["orchestrator"], 2);
    assert_eq!(small["callbacks"], 1);
    assert_eq!(small["after"]["spent"], 10.0);
    assert_eq!(small["after"]["remaining"], 0.0);
    let end = attempt(&root, &demo, "E-empty", &["orchestrator"], 1);
    assert_eq!(end["callbacks"], 0);
    assert_eq!(end["new_lines"], 0);
    assert_eq!(day(), today, "UTC day changed during this bounded proof");
    let ledger = demo.ledger();
    let (lines, bad) = ledger.lines(&today[..7]);
    assert!(bad.is_empty());
    assert_eq!(lines.len(), 14);
    let mut pairs = std::collections::BTreeMap::<String, Vec<_>>::new();
    for line in &lines {
        assert!(!line.caller.human);
        assert!(line.caller.agent.starts_with("demo:"));
        assert!(!line.caller.session.is_empty() && !line.caller.run.is_empty());
        assert!(!line.free);
        pairs.entry(line.id.clone()).or_default().push(line);
    }
    assert_eq!(pairs.len(), 7);
    for pair in pairs.values() {
        assert_eq!(pair.len(), 2);
        assert_eq!(pair[0].kind, "reserve");
        assert_eq!(pair[1].kind, "settle");
        assert_eq!(pair[0].caller, pair[1].caller);
        assert_eq!(
            pair[0].tokens.unwrap().output,
            pair[1].tokens.unwrap().output
        );
        assert!(pair[1].tokens.unwrap().input <= pair[0].tokens.unwrap().input);
    }
    let report = ledger.report(&today[..7], &today);
    assert!(
        report["by_caller"].get("human").is_none()
            && report["by_caller"].get("unattributed").is_none()
    );
    assert_eq!(report["open_reservations"], 0);
    save(
        &root.join("proof.json"),
        &json!({"source":"local doubles only","utc_day":today,"attempts":[a,b,c,small,end],"lines":lines,"report":report,"remaining":demo.state().unwrap()["remaining"],"b2_lineage_qualified":false}),
    );
}

#[test]
fn demo_registry_rejects_human_and_missing_actor_identities() {
    let d = tempfile::tempdir().unwrap();
    let demo = DemoRegistry::open(&d.path().join("demo-registry")).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let source = root_source();
    for who in [
        Caller::default(),
        Caller {
            human: true,
            ..actor("bad", "orchestrator")
        },
    ] {
        assert!(demo
            .meter(&source, who, local_model(&source, calls.clone()))
            .is_err());
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn demo_registry_never_reports_corrupt_spending_as_zero_remaining_cost() {
    use std::io::Write;
    let d = tempfile::tempdir().unwrap();
    let root = proof_root("daily-corrupt-refusal", d.path());
    let demo = DemoRegistry::open(&root.join("demo-registry")).unwrap();
    demo.ledger()
        .record(
            "scripted-orchestrator",
            "synthetic-demo",
            true,
            Tokens {
                output: 3,
                ..Default::default()
            },
            &actor("known", "orchestrator"),
            false,
        )
        .unwrap();
    let path = demo.ledger().month_path(&day()[..7]);
    std::fs::copy(&path, root.join("ledger-before-corruption.jsonl")).unwrap();
    writeln!(
        std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap(),
        "broken synthetic ledger row"
    )
    .unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let source = root_source();
    let model = demo
        .meter(
            &source,
            actor("rejected", "orchestrator"),
            local_model(&source, calls.clone()),
        )
        .unwrap();
    let error = model
        .generate(
            &[Turn::user("must not run")],
            &GenOptions {
                max_tokens: 3,
                ..Default::default()
            },
            &mut StringSink::default(),
        )
        .err()
        .unwrap()
        .to_string();
    assert!(error.contains("UNKNOWN"), "{error}");
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    save(
        &root.join("refusal.json"),
        &json!({"error":error,"remaining":"UNKNOWN","callbacks":0}),
    );
}

#[test]
fn abandoned_host_reservations_never_restore_the_demo_budget_to_zero() {
    let d = tempfile::tempdir().unwrap();
    let root = proof_root("daily-abandoned-refusal", d.path());
    let demo = DemoRegistry::open(&root.join("demo-registry")).unwrap();
    let receipt = demo
        .ledger()
        .reserve(
            "scripted-orchestrator",
            "synthetic-demo",
            true,
            Tokens {
                output: 18,
                ..Default::default()
            },
            &actor("abandoned", "orchestrator"),
            false,
        )
        .unwrap();
    let path = demo.ledger().month_path(&day()[..7]);
    std::fs::copy(&path, root.join("before-simulated-host-exit.jsonl")).unwrap();
    // Synthetic dead PID only: no process is killed, and the original reservation is preserved above.
    let mut line = receipt.line;
    line.pid = Some(u32::MAX);
    line.started = Some(0);
    std::fs::write(
        &path,
        format!("{}\n", serde_json::to_string(&line).unwrap()),
    )
    .unwrap();
    let before = demo.state();
    let calls = Arc::new(AtomicUsize::new(0));
    let source = root_source();
    let model = demo
        .meter(
            &source,
            actor("new-attempt", "orchestrator"),
            local_model(&source, calls.clone()),
        )
        .unwrap();
    let result = model.generate(
        &[Turn::user("must not run after an unknown aborted attempt")],
        &GenOptions {
            max_tokens: 3,
            ..Default::default()
        },
        &mut StringSink::default(),
    );
    let error = result.err().map(|e| e.to_string());
    save(
        &root.join("refusal.json"),
        &json!({"before_state":before,"callbacks":calls.load(Ordering::SeqCst),"error":error,"synthetic_dead_pid":u32::MAX}),
    );
    assert!(
        error.as_deref().is_some_and(|e| e.contains("UNKNOWN")),
        "abandoned usage was treated as available budget; callbacks={}",
        calls.load(Ordering::SeqCst)
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}
