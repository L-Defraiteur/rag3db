use super::*;
use crate::llm::{GenOptions, StringSink, Turn};
use crate::usage_ledger::delegation::{Limits, Scope};
use crate::usage_ledger::{Caller, Prices};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

fn day() -> String {
    crate::usage_ledger::utc_day(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64,
    )
}
fn opening() -> Opening {
    Opening {
        day: day(),
        upper_spent: 2.0,
        upper_held: 1.0,
        exclusive: true,
    }
}
fn source() -> ModelSource {
    serde_json::from_value(json!({"access":"compatible","provider":"vertex","name":"demo-deepseek-analyste","model":MODEL,"params":{"project":"lr-hub-472010","location":"global"},"reasoning":"medium","reasoning_param":"reasoning_effort","request_extras":[],"context_tokens":32768})).unwrap()
}
fn prices(cap: f64) -> Value {
    json!({"currency":"USD","monthly_cap":10,"daily_cap":cap,"free_private_hosts":false,"prices":{MODEL:[{"from":"2026-01-01","input":0.3,"cache_write":0.3,"cache_read":0.03,"output":1.2}]}})
}
fn fixture(cap: f64, opening: Option<Opening>) -> (tempfile::TempDir, Campaign) {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("prices.json"), prices(cap).to_string()).unwrap();
    let c = Campaign::new(d.path(), opening);
    (d, c)
}
fn server() -> super::super::fake_sse::FakeServer {
    use super::super::fake_sse::{FakeServer, Reply};
    FakeServer::start_sequence(vec![Reply::Sse {frames:vec![
        json!({"choices":[{"index":0,"delta":{"content":"A17"},"finish_reason":null}]}).to_string(),
        json!({"choices":[{"index":0,"delta":{},"finish_reason":"stop"}]}).to_string(),
        json!({"choices":[],"usage":{"prompt_tokens":100,"completion_tokens":10,"prompt_tokens_details":{"cached_tokens":20}}}).to_string()
    ]}])
}
fn connector(url: String, count: Arc<AtomicUsize>) -> Vertex {
    Arc::new(move |_source, project, location, model| {
        assert_eq!(
            (project, location, model),
            ("lr-hub-472010", "global", MODEL)
        );
        count.fetch_add(1, Ordering::SeqCst);
        Ok(OpenAiLlm::new(url.clone(), model))
    })
}
fn root() -> Scope {
    Scope::root(
        Caller {
            agent: "demo-parent".into(),
            session: "demo-campaign-test".into(),
            run: "campaign-parent".into(),
            human: false,
        },
        Limits {
            max_depth: 1,
            max_usd: 0.1,
            timeout: Duration::from_secs(30),
        },
    )
    .unwrap()
}
fn call(m: &dyn Llm) -> Result<(), String> {
    m.generate(
        &[Turn::user("Which order is ready?")],
        &GenOptions {
            max_tokens: 512,
            ..Default::default()
        },
        &mut StringSink::default(),
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}
#[test]
fn unknown_inventory_refuses_before_constructing_the_vertex_client() {
    let (_d, c) = fixture(7.0, None);
    let s = server();
    let n = Arc::new(AtomicUsize::new(0));
    let m = c
        .model(&source(), connector(s.url.clone(), n.clone()))
        .unwrap();
    let scope = root();
    let _entered = scope.enter();
    let result = call(m.as_ref());
    super::super::write_refusal(
        "campaign-unknown",
        json!({"error":result.as_ref().err(),"constructors":n.load(Ordering::SeqCst),"http_connections":s.connections.load(Ordering::SeqCst)}),
    );
    assert!(result.is_err(), "UNKNOWN is not an empty opening balance");
    assert_eq!(n.load(Ordering::SeqCst), 0);
    assert_eq!(s.connections.load(Ordering::SeqCst), 0);
}
#[test]
fn a_full_ten_dollar_prospective_cap_cannot_erase_the_known_opening() {
    let (_d, c) = fixture(10.0, Some(opening()));
    let s = server();
    let n = Arc::new(AtomicUsize::new(0));
    let m = c
        .model(&source(), connector(s.url.clone(), n.clone()))
        .unwrap();
    let scope = root();
    let _entered = scope.enter();
    let result = call(m.as_ref());
    super::super::write_refusal(
        "campaign-opening-cap",
        json!({"error":result.as_ref().err(),"constructors":n.load(Ordering::SeqCst),"http_connections":s.connections.load(Ordering::SeqCst),"opening_upper_spent":2,"opening_upper_held":1}),
    );
    assert!(
        result.is_err(),
        "prospective allowance must be 7, not a new 10"
    );
    assert_eq!(n.load(Ordering::SeqCst), 0);
    assert_eq!(s.connections.load(Ordering::SeqCst), 0);
}
#[test]
fn explicit_campaign_meter_prices_the_local_vertex_double_and_ancestry_once() {
    let (_d, c) = fixture(7.0, Some(opening()));
    let s = server();
    let n = Arc::new(AtomicUsize::new(0));
    let m = c
        .model(&source(), connector(s.url.clone(), n.clone()))
        .unwrap();
    let parent = root();
    let child = parent
        .child("analyste", "campaign-child", parent.limits().clone())
        .unwrap();
    {
        let _entered = child.enter();
        call(m.as_ref()).unwrap();
    }
    let ledger = c.ledger();
    let p = Prices::load(&ledger.prices_path).unwrap();
    let (lines, bad) = ledger.lines(&day()[..7]);
    assert!(bad.is_empty());
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].id, lines[1].id);
    assert_eq!(lines[0].caller.agent, "analyste");
    assert_eq!(lines[0].ancestor_runs, vec!["campaign-parent"]);
    let cost = ledger.spent_on_day(&p, &day());
    assert!(
        (cost - 0.0000366).abs() < 1e-12,
        "actual cached/input/output tariff: {cost}"
    );
    assert!((parent.spending(&ledger).unwrap() - cost).abs() < 1e-12);
    assert_eq!(n.load(Ordering::SeqCst), 1);
    assert_eq!(s.connections.load(Ordering::SeqCst), 1);
    super::super::write_refusal(
        "campaign-tariff",
        json!({"local_only":true,"constructors":1,"http_connections":1,"cost":cost,"lines":lines,"prospective_cap":7}),
    );
}
#[test]
fn prospective_real_path_is_explicit_and_never_initialized_by_lookup() {
    let c = Campaign::real_pending();
    let l = c.ledger();
    assert_eq!(l.dir, std::path::Path::new(REAL_BASE).join("usage"));
    assert_eq!(
        l.prices_path,
        std::path::Path::new(REAL_BASE).join("prices.json")
    );
}

#[test]
fn expired_or_nonexclusive_inventory_and_changed_tariffs_refuse_before_connection() {
    for case in ["expired", "not-exclusive", "tariff"] {
        let mut o = opening();
        if case == "expired" {
            o.day = "2000-01-01".into();
        }
        if case == "not-exclusive" {
            o.exclusive = false;
        }
        let (d, c) = fixture(7.0, Some(o));
        if case == "tariff" {
            let mut p = prices(7.0);
            p["prices"][MODEL][0]["output"] = json!(0);
            std::fs::write(d.path().join("prices.json"), p.to_string()).unwrap();
        }
        let s = server();
        let n = Arc::new(AtomicUsize::new(0));
        let m = c
            .model(&source(), connector(s.url.clone(), n.clone()))
            .unwrap();
        let root = root();
        let _scope = root.enter();
        assert!(call(m.as_ref()).is_err(), "{case}");
        assert_eq!(n.load(Ordering::SeqCst), 0);
        assert_eq!(s.connections.load(Ordering::SeqCst), 0);
    }
}

#[test]
fn a_bound_larger_than_the_prospective_remainder_never_reaches_http() {
    use crate::usage_ledger::Tokens;
    let (_d, c) = fixture(7.0, Some(opening()));
    let ledger = c.ledger();
    let actor = Caller {
        agent: "previous-demo".into(),
        session: "previous-attempt".into(),
        run: "previous-run".into(),
        human: false,
    };
    ledger
        .record(
            MODEL,
            "vertex-local-fixture",
            false,
            Tokens {
                output: 5_833_333,
                ..Default::default()
            },
            &actor,
            false,
        )
        .unwrap();
    let before = c.state().unwrap();
    assert!(before["remaining"].as_f64().unwrap() < 0.000001);
    let s = server();
    let n = Arc::new(AtomicUsize::new(0));
    let m = c.model(&source(), connector(s.url.clone(), n)).unwrap();
    let root = root();
    let _scope = root.enter();
    let err = call(m.as_ref()).unwrap_err();
    assert_eq!(s.connections.load(Ordering::SeqCst), 0);
    let (lines, bad) = ledger.lines(&day()[..7]);
    assert!(bad.is_empty());
    assert_eq!(lines.len(), 2, "refusal adds no reservation");
    super::super::write_refusal(
        "campaign-atomic-cap",
        json!({"before":before,"error":err,"http_connections":0,"new_lines":0}),
    );
}

#[test]
fn abandoned_or_corrupt_prospective_usage_stays_unknown_before_any_connection() {
    use crate::usage_ledger::Tokens;
    for case in ["abandoned", "corrupt"] {
        let (_d, c) = fixture(7.0, Some(opening()));
        let ledger = c.ledger();
        let actor = Caller {
            agent: "previous-demo".into(),
            session: "previous-attempt".into(),
            run: "previous-run".into(),
            human: false,
        };
        let reservation = ledger
            .reserve(
                MODEL,
                "vertex-local-fixture",
                false,
                Tokens {
                    output: 10,
                    ..Default::default()
                },
                &actor,
                false,
            )
            .unwrap();
        let file = ledger.month_path(&day()[..7]);
        let original = std::fs::read_to_string(&file).unwrap();
        if case == "abandoned" {
            let mut line: Value = serde_json::from_str(original.trim()).unwrap();
            line["pid"] = json!(u32::MAX);
            line["started"] = json!(0);
            std::fs::write(&file, format!("{line}\n")).unwrap();
        } else {
            std::fs::write(&file, format!("{original}not-json\n")).unwrap();
        }
        let s = server();
        let n = Arc::new(AtomicUsize::new(0));
        let m = c
            .model(&source(), connector(s.url.clone(), n.clone()))
            .unwrap();
        let root = root();
        let _scope = root.enter();
        let error = call(m.as_ref()).unwrap_err();
        assert!(error.contains("UNKNOWN"), "{error}");
        assert_eq!(n.load(Ordering::SeqCst), 0);
        assert_eq!(s.connections.load(Ordering::SeqCst), 0);
        super::super::write_refusal(
            &format!("campaign-{case}"),
            json!({"original":original,"error":error,"constructors":0,"http_connections":0,"reservation_created":reservation.line.id}),
        );
    }
}

#[test]
fn no_controller_scope_and_wrong_vertex_identity_refuse_before_network() {
    let (_d, c) = fixture(7.0, Some(opening()));
    let s = server();
    let n = Arc::new(AtomicUsize::new(0));
    let m = c
        .model(&source(), connector(s.url.clone(), n.clone()))
        .unwrap();
    assert!(call(m.as_ref()).unwrap_err().contains("B2 scope"));
    assert_eq!(n.load(Ordering::SeqCst), 0);
    let mut wrong = source();
    wrong.params.insert("location".into(), "us-east5".into());
    assert!(c
        .model(&wrong, connector(s.url.clone(), n.clone()))
        .is_err());
    let wrong_client: Vertex =
        Arc::new(|_, _, _, _| Ok(OpenAiLlm::new("http://127.0.0.1:1", "wrong-model")));
    let m = c.model(&source(), wrong_client).unwrap();
    let root = root();
    let _scope = root.enter();
    assert!(call(m.as_ref()).unwrap_err().contains("identity"));
    assert_eq!(s.connections.load(Ordering::SeqCst), 0);
    assert!(c.ledger().lines(&day()[..7]).0.is_empty());
}

fn role_source(role: &str) -> ModelSource {
    let mut s = source();
    s.name = Some(format!("demo-deepseek-{role}"));
    s.default = role == "orchestrator";
    s
}
fn gates(gate: crate::daemon_host::navigateur::film::CaptureGate) -> super::super::Factories {
    super::super::Factories::new(
        gate,
        ["orchestrator", "analyste", "auxiliary"]
            .into_iter()
            .map(|r| (r.to_string(), role_source(r)))
            .collect(),
    )
}

#[test]
fn pending_real_host_assembly_only_binds_the_canonical_ledger_and_lazy_factories() {
    let d = tempfile::tempdir().unwrap();
    let empty: crate::daemon_host::chat::ChatModel = Arc::new(|_| Err("not connected".into()));
    let host = crate::daemon_host::chat_qui_code::hote(d.path(), empty);
    let host =
        gates(crate::daemon_host::navigateur::film::CaptureGate::default()).pending_real_host(host);
    assert_eq!(
        host.ledger().dir,
        std::path::Path::new(REAL_BASE).join("usage")
    );
    assert_eq!(
        host.ledger().prices_path,
        std::path::Path::new(REAL_BASE).join("prices.json")
    );
    // Merely constructing the named service never loads ADC. No generation/provider is invoked here.
    let model = (host.modele_nomme)(&role_source("analyste")).unwrap();
    assert_eq!(model.name(), MODEL);
}

#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "browser required; a skip is not green"
)]
fn two_disposable_hosts_keep_one_campaign_ledger_for_all_guarded_role_factories() {
    use super::super::fake_sse::{FakeServer, Reply};
    use crate::daemon_host::navigateur::film::Film;
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let temporary = tempfile::tempdir().unwrap();
    let out = std::env::var_os("RAG3WEAVER_TEAM_PROOF")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| temporary.path().to_path_buf())
        .join("campaign-two-hosts");
    std::fs::create_dir_all(&out).unwrap();
    let base = out.join("fixture-campaign");
    std::fs::create_dir_all(&base).unwrap();
    std::fs::write(base.join("prices.json"), prices(7.0).to_string()).unwrap();
    let campaign = Campaign::new(&base, Some(opening()));
    let replies=(0..6).map(|_|Reply::Sse{frames:vec![json!({"choices":[{"index":0,"delta":{"content":"A17"},"finish_reason":null}]}).to_string(),json!({"choices":[{"index":0,"delta":{},"finish_reason":"stop"}]}).to_string(),json!({"choices":[],"usage":{"prompt_tokens":100,"completion_tokens":10,"prompt_tokens_details":{"cached_tokens":20}}}).to_string()]}).collect();
    let server = FakeServer::start_sequence(replies);
    let constructors = Arc::new(AtomicUsize::new(0));
    let vertex = connector(server.url.clone(), constructors.clone());
    let film = Film::new(
        &out.join("film"),
        "Explicit prospective ledger across disposable hosts (local Vertex double)",
    );
    let policy = gates(film.gate());
    let binary = navigateur_ou_saut("campaign registry").expect("browser required");
    let mut browser = Navigateur::lancer(&binary);
    let _ = browser.end_the_film();
    browser.start_filming(film);
    browser.aller("data:text/html,<body><h1>Campaign fixture, not real spending</h1><pre id=state>Before any provider</pre></body>","!!document.getElementById('state')");
    browser.prepare_model_capture(Path::new("ffmpeg")).unwrap();
    let mut states = Vec::new();
    for attempt in ["host-a", "host-b", "unknown-opening", "capture-not-ready"] {
        let home = tempfile::tempdir_in(temporary.path()).unwrap();
        let host_path = home.path().to_path_buf();
        let refused = matches!(attempt, "unknown-opening" | "capture-not-ready");
        let p = if attempt == "capture-not-ready" {
            gates(crate::daemon_host::navigateur::film::CaptureGate::default())
        } else {
            policy.clone()
        };
        let c = if attempt == "unknown-opening" {
            Campaign::new(&base, None)
        } else {
            campaign.clone()
        };
        let v = vertex.clone();
        let root_source = role_source("orchestrator");
        let empty: crate::daemon_host::chat::ChatModel = Arc::new(|_| Err("not connected".into()));
        let workshop = super::super::atelier_avec_hote(
            home.path(),
            empty,
            |m| {
                // A raw backend models.llm is eagerly connected by Backend::open, outside host factories.
                // This profile resolves its parent through large; graph LLM services remain undeclared.
                m["models"] = json!({});
                m["roles"]["large"] = json!([root_source.name.clone().unwrap()]);
            },
            move |h| {
                let config = h.racines_de_code().unwrap().config.join("templates/models");
                std::fs::create_dir_all(&config).unwrap();
                std::fs::write(config.join("catalog.json"),json!({"models":[role_source("orchestrator"),role_source("analyste"),role_source("auxiliary")]}).to_string()).unwrap();
                p.campaign_host(h, c, v)
            },
        );
        assert_eq!(workshop.host.ledger().dir, campaign.ledger().dir);
        assert_eq!(
            workshop.host.ledger().prices_path,
            campaign.ledger().prices_path
        );
        let parent = Scope::root(
            Caller {
                agent: format!("parent-{attempt}"),
                session: format!("session-{attempt}"),
                run: format!("run-{attempt}"),
                human: false,
            },
            Limits {
                max_depth: 1,
                max_usd: 0.1,
                timeout: Duration::from_secs(30),
            },
        )
        .unwrap();
        let before = campaign.state().unwrap();
        let connections_before = server.connections.load(Ordering::SeqCst);
        let constructors_before = constructors.load(Ordering::SeqCst);
        let lines_before = campaign.ledger().lines(&day()[..7]).0.len();
        let mut outcomes = Vec::new();
        workshop
            .host
            .with_backend(&workshop.h, |b| {
                assert!(b
                    .prepared()
                    .manifest
                    .models
                    .get(&crate::model_source::Capability::Llm)
                    .is_none());
                let resolved = workshop.host.large_model(&b.prepared()).unwrap();
                policy.verify("orchestrator", &resolved).unwrap();
            })
            .unwrap();
        // Separately exercise the guarded ChatModel contract without opening a raw Vertex backend.
        let prepared_chat = if attempt == "host-a" {
            let mut manifest: Value =
                serde_json::from_slice(&std::fs::read(&workshop.h.manifest).unwrap()).unwrap();
            manifest["models"]["llm"] = serde_json::to_value(&root_source).unwrap();
            let path = workshop
                .h
                .manifest
                .parent()
                .unwrap()
                .join("guarded-chat-source.json");
            std::fs::write(&path, manifest.to_string()).unwrap();
            Some(crate::backend::PreparedBackend::load(&path).unwrap())
        } else {
            None
        };
        for role in ["orchestrator", "analyste", "auxiliary"] {
            let model = if role == "orchestrator" && prepared_chat.is_some() {
                (workshop.host.chat_model)(prepared_chat.as_ref().unwrap()).unwrap()
            } else if role == "orchestrator" {
                workshop
                    .host
                    .with_backend(&workshop.h, |b| {
                        workshop
                            .host
                            .llm_du_chat(&workshop.h.manifest, &b.prepared())
                    })
                    .unwrap()
                    .unwrap()
            } else {
                (workshop.host.modele_nomme)(&role_source(role)).unwrap()
            };
            let child = parent
                .child(
                    "analyste",
                    &format!("child-{attempt}"),
                    parent.limits().clone(),
                )
                .unwrap();
            let _ambient = crate::usage_ledger::attribute(Caller {
                agent: "ambient-human".into(),
                session: "ambient".into(),
                run: "ambient".into(),
                human: true,
            });
            let _scope = if role == "analyste" {
                child.enter()
            } else {
                parent.enter()
            };
            let result = call(model.as_ref());
            if refused {
                assert!(result.is_err(), "{attempt}/{role} must refuse");
            } else {
                assert!(result.is_ok(), "{attempt}/{role}: {result:?}");
            }
            outcomes.push(json!({"role":role,"ok":result.is_ok(),"error":result.err()}));
        }
        if refused {
            assert_eq!(
                server.connections.load(Ordering::SeqCst),
                connections_before
            );
            assert_eq!(constructors.load(Ordering::SeqCst), constructors_before);
            assert_eq!(campaign.ledger().lines(&day()[..7]).0.len(), lines_before);
        }
        let after = campaign.state().unwrap();
        states.push(json!({"attempt":attempt,"before":before,"after":after,"outcomes":outcomes,"backend_declares_no_raw_llm":true,"root_from_large_named_role":attempt!="host-a"}));
        assert!(workshop.host.shutdown().is_empty());
        drop(workshop);
        drop(home);
        assert!(!host_path.exists());
    }
    let l = campaign.ledger();
    let (lines, bad) = l.lines(&day()[..7]);
    assert!(bad.is_empty());
    assert_eq!(lines.len(), 12);
    assert_eq!(constructors.load(Ordering::SeqCst), 6);
    assert_eq!(server.connections.load(Ordering::SeqCst), 6);
    assert!(
        (states[1]["before"]["prospective_spent_and_held"]
            .as_f64()
            .unwrap()
            - 0.0001098)
            .abs()
            < 1e-12
    );
    assert!(
        (campaign.state().unwrap()["prospective_spent_and_held"]
            .as_f64()
            .unwrap()
            - 0.0002196)
            .abs()
            < 1e-12
    );
    for line in &lines {
        assert!(!line.caller.human && !line.free);
        if line.caller.agent == "analyste" {
            assert_eq!(line.ancestor_runs.len(), 1);
        } else {
            assert!(line.ancestor_runs.is_empty());
        }
    }
    assert_eq!(
        policy
            .events
            .lock()
            .unwrap()
            .iter()
            .filter(|e| e["phase"] == "connected_identity_before_generate" && e["ok"] == true)
            .count(),
        6
    );
    let text=format!("Opening upper spent=2 USD, held=1 USD\nProspective allowance=7 USD\nLocal calls=6, reserve/settle lines=12\nProspective spent={:.7} USD\nHomes removed; common ledger retained",campaign.state().unwrap()["prospective_spent_and_held"].as_f64().unwrap());
    browser.evaluer(&format!(
        "document.getElementById('state').textContent={};true",
        serde_json::to_string(&text).unwrap()
    ));
    browser.film_checkpoint().unwrap();
    let movie = browser.end_the_film().unwrap().unwrap();
    super::super::write_refusal(
        "campaign-host-factories",
        json!({"local_only":true,"opening":{"upper_spent":2,"upper_held":1},"states":states,"constructors":6,"http_connections":6,"lines":lines,"factory_events":policy.events.lock().unwrap().clone(),"film":movie,"historical_ledgers_modified":false}),
    );
}

fn certificate(base: &Path) -> Value {
    json!({"schema_version":1,"day_utc":day(),"currency":"USD","campaign_cap_usd":10,"verdict":"KNOWN",
        "coverage":{"status":"complete","all_paid_launches_enumerated":true,"all_writer_routes_attested":true,"real_files":1},
        "observed_window":{"common_cutover":true},"cutover":{"status":"READY","prospective_root":base,"at_utc":format!("{}T00:00:00Z",day())},
        "opening_spent_usd":2,"opening_held_usd":1,"spent":{"upper_usd":2},"held":{"upper_usd":1},"prospective_daily_cap_usd":7,
        "real_ledger_provenance":[{"path":"synthetic-only-ledger","sha256":"a".repeat(64)}]})
}
fn inventory_bytes(v: &Value) -> (Vec<u8>, String) {
    use sha2::Digest;
    let b = serde_json::to_vec(v).unwrap();
    let s = format!("{:x}", sha2::Sha256::digest(&b));
    (b, s)
}
#[test]
fn inventory_nulls_and_incomplete_cutover_are_never_an_opening_zero() {
    let (d, _) = fixture(7.0, Some(opening()));
    let v = certificate(d.path());
    let (bytes, sha) = inventory_bytes(&v);
    let c = Campaign::from_inventory(d.path(), &bytes, &sha).unwrap();
    assert_eq!(c.state().unwrap()["prospective_allowance"], 7.0);
    for key in [
        "opening_spent_usd",
        "opening_held_usd",
        "prospective_daily_cap_usd",
    ] {
        let mut bad = v.clone();
        bad[key] = Value::Null;
        let (b, h) = inventory_bytes(&bad);
        assert!(Campaign::from_inventory(d.path(), &b, &h).is_err(), "{key}");
    }
    let mut bad = v.clone();
    bad["coverage"]["status"] = json!("incomplete");
    let (b, h) = inventory_bytes(&bad);
    assert!(Campaign::from_inventory(d.path(), &b, &h).is_err());
    assert!(Campaign::from_inventory(d.path(), &bytes, &"0".repeat(64)).is_err());
    let mut bad = v;
    bad["cutover"]["status"] = json!("BLOCKED");
    let (b, h) = inventory_bytes(&bad);
    assert!(Campaign::from_inventory(d.path(), &b, &h).is_err());
}
#[test]
fn the_real_path_refuses_a_noncertified_opening_and_the_current_g_inventory() {
    let c = Campaign::new(Path::new(REAL_BASE), Some(opening()));
    assert!(c.state().unwrap_err().contains("verified inventory"));
    let provided = std::env::var_os("RAG3WEAVER_CAMPAIGN_INVENTORY_PROOF");
    let bytes = if let Some(path) = &provided {
        std::fs::read(path).unwrap()
    } else {
        serde_json::to_vec(&json!({"schema_version":1,"day_utc":day(),"verdict":"UNKNOWN","opening_spent_usd":null,"opening_held_usd":null,"cutover":{"status":"BLOCKED"}})).unwrap()
    };
    use sha2::Digest;
    let sha = format!("{:x}", sha2::Sha256::digest(&bytes));
    if provided.is_some() {
        assert_eq!(
            sha,
            "c6a7f4c13009c9dbad98cb7526e6cac95ac97df394b73bab34b1d9f9665d2887"
        );
    }
    let v: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v["verdict"], "UNKNOWN");
    let error = Campaign::real_from_inventory(&bytes, &sha)
        .err()
        .expect("no real opening admitted");
    super::super::write_refusal(
        "campaign-G-inventory",
        json!({"source_G_proof":provided.is_some(),"sha256":sha,"verdict":"UNKNOWN","error":error,"models_constructed":0,"auth_calls":0,"real_registry_modified":false}),
    );
}

#[test]
fn lucie_opening_and_our_closed_launches_admit_without_global_inventory() {
    use sha2::Digest;
    let (d, _) = fixture(10.0, None);
    let declaration = json!({"schema":"banc-day-opening-v1","authority":"Lucie","day_utc":day(),"currency":"USD","initial_usd":10,"only_banc_spends":true,"our_launches_complete":true,"our_prior_spent_usd":0,"our_prior_held_usd":0,"our_launches":[{"id":"scripted-proof","paid":false,"spent_usd":0,"held_usd":0}],"decision":"direct user instruction 3 December"});
    let bytes=serde_json::to_vec(&declaration).unwrap();
    let sha=format!("{:x}",sha2::Sha256::digest(&bytes));
    let campaign=Campaign::from_banc_declaration(d.path(),&bytes,&sha).expect("explicit user opening replaces the global audit requirement");
    assert_eq!(campaign.state().unwrap()["remaining"],10.0);
    for key in ["only_banc_spends","our_launches_complete"] {
        let mut bad=declaration.clone();bad[key]=json!(false);let bytes=serde_json::to_vec(&bad).unwrap();let sha=format!("{:x}",sha2::Sha256::digest(&bytes));
        assert!(Campaign::from_banc_declaration(d.path(),&bytes,&sha).is_err());
    }
    let mut bad=declaration;bad["our_prior_held_usd"]=json!(0.01);let bytes=serde_json::to_vec(&bad).unwrap();let sha=format!("{:x}",sha2::Sha256::digest(&bytes));
    assert!(Campaign::from_banc_declaration(d.path(),&bytes,&sha).is_err(),"own launch totals must match the opening");
}
