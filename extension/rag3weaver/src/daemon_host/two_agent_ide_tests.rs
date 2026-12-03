//! The first two-agent IDE task: the orchestrator asks the declared read-only analyst,
//! then writes the returned answer and concludes in the page. Local scripted models only.
//! No assertion makes the reference call count an oracle for a real agent.
#![cfg(all(
    feature = "rag3db-native",
    feature = "openai-llm",
    feature = "code",
    target_os = "linux"
))]

use crate::daemon_host::atelier_fichiers::tests::{
    atelier_avec_hote, attendre_l_index, petit_depot,
};
use crate::daemon_host::chat::ChatModel;
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

#[path = "../../tests/common/fake_sse.rs"]
mod fake_sse;

#[path = "team_model_factories.rs"]
mod factories;
use crate::daemon_host::navigateur::film::{CaptureGate, Film};
use crate::model_source::{Capability, ModelSource};
use factories::Factories;
#[path = "scripted_live_capture.rs"]
mod live_capture;
use std::collections::BTreeMap;

fn root_source() -> ModelSource {
    serde_json::from_value(json!({"access":"compatible","provider":"openai","name":"scripted-orchestrator","model":"scripted-orchestrator","address":"http://127.0.0.1:1","default":true,"context_tokens":32768})).unwrap()
}

fn analyst_source(address: &str) -> ModelSource {
    serde_json::from_value(json!({"name":"scripted-analyst","access":"compatible","provider":"openai","model":"scripted-analyst","address":address})).unwrap()
}

fn auxiliary_source() -> ModelSource {
    serde_json::from_value(json!({"name":"scripted-auxiliary","access":"compatible","provider":"openai","model":"scripted-auxiliary","address":"http://127.0.0.1:1"})).unwrap()
}

fn policy(gate: CaptureGate, address: &str) -> Factories {
    Factories::new(
        gate,
        BTreeMap::from([
            ("orchestrator".into(), root_source()),
            ("analyste".into(), analyst_source(address)),
            ("auxiliary".into(), auxiliary_source()),
        ]),
    )
}

fn named_double() -> crate::daemon_host::chat::ModeleNomme {
    Arc::new(|source| {
        if source.model == "scripted-auxiliary" {
            return Ok(Arc::new(CallbackLlm::new(
                "scripted-auxiliary",
                4096,
                // Match teammate/graphs/at_turn_start_scout.mmd; this CSV task needs no code search.
                |turns, opts, sink| {
                    MockLlm::new(r#"{"knows":1,"queries":[],"usages":""}"#)
                        .generate(turns, opts, sink)
                },
            )));
        }
        // Identity/source validation outside this factory ensures it cannot connect to another address.
        Ok(Arc::new(crate::openai_llm::OpenAiLlm::new(
            &source.address.0[0],
            source.model.clone(),
        )))
    })
}

// Observed inside the unique meter: an admission refused by the ledger never increments this.
fn observe_model(model: Arc<dyn Llm>, calls: Arc<Mutex<Vec<String>>>, held: Option<Arc<live_capture::ReadHold>>) -> Arc<dyn Llm> {
    Arc::new(CallbackLlm::new(
        model.name().to_string(),
        model.context_len(),
        move |turns, opts, sink| {
            calls.lock().unwrap().push(model.name().to_string());
            if model.name() == "scripted-analyst" {
                if let Some(h) = &held { h.after_source(turns)?; }
            }
            // Reading time belongs to local doubles, never to the real provider path.
            if readable_take() { std::thread::sleep(std::time::Duration::from_secs(4)); }
            model.generate(turns, opts, sink)
        },
    ))
}

fn write_refusal(name: &str, evidence: Value) {
    eprintln!("[team-refusal] {evidence}");
    if let Some(root) = std::env::var_os("RAG3WEAVER_TEAM_PROOF") {
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(std::path::Path::new(&root).join(format!("{name}.json")))
            .unwrap();
        serde_json::to_writer_pretty(file, &evidence).unwrap();
    }
}

fn verify_role_bindings(
    workshop: &crate::daemon_host::atelier_fichiers::tests::Atelier,
    manifest: &std::path::Path,
    gates: &Factories,
) -> Result<Vec<Value>, String> {
    let hosted = workshop.host.hosted(manifest)?;
    workshop.host.with_backend(&hosted, |b| -> Result<Vec<Value>, String> {
        let p = b.prepared();
        let large = workshop.host.large_model(&p);
        let root = large.as_ref().or_else(|| p.manifest.models.get(&Capability::Llm)).ok_or("root model absent")?;
        gates.verify("orchestrator", root)?;
        let mut out = vec![json!({"role":"orchestrator","resolution":if large.is_some() {"large / named factory"} else {"declared default / ChatModel"},"source":root})];
        for (role, expected) in [("delivery-analyst","analyste"),("small","auxiliary"),("vision","auxiliary")] {
            let selected = workshop.host.resolve_model(&p.manifest.models, &p.manifest.roles, &[role.to_string()]);
            if selected.said.is_some() { return Err(format!("unexpected role fallback: {role}")); }
            let source = selected.source.ok_or_else(|| format!("role {role} unresolved"))?;
            gates.verify(expected, &source)?;
            out.push(json!({"role":role,"policy_role":expected,"source":source}));
        }
        Ok(out)
    })?
}

const CSV: &str = include_str!("../../tests/fixtures/team-dispatch/deliveries.csv");
const REQUEST: &str = "Which deliveries are ready on Wednesday? Ask the analyst to check the source, write reports/dispatch.md and conclude with the result.";
const ANALYST: &str = "You are the delivery analyst. Read the actual source with read_file. You cannot write. Return only orders ready on Wednesday, and cite the source path.";

fn path() -> Value {
    serde_json::from_str(include_str!(
        "../../tests/agent-paths/two_agents_finish_a_delivery_summary_in_the_ide.json"
    ))
    .unwrap()
}

fn report_in(v: &Value) -> Option<String> {
    if v["status"]["state"] == "finished" {
        return v["report"].as_str().map(str::to_string);
    }
    v.as_object().and_then(|m| m.values().find_map(report_in))
}

fn orchestrator(seen: Arc<Mutex<Vec<Value>>>) -> ChatModel {
    Arc::new(move |_| -> Result<Arc<dyn Llm>, String> {
        let seen = seen.clone();
        Ok(Arc::new(CallbackLlm::new(
            "scripted-orchestrator",
            32768,
            move |turns, opts, sink| {
                if !opts.tools.iter().any(|t| t.name == "step_done") {
                    return MockLlm::new("").generate(turns, opts, sink);
                }
                let results: Vec<_> = turns.iter().filter(|t| t.role == "tool").collect();
                let n = results.len();
                seen.lock().unwrap().push(json!({
                    "agent": "orchestrator", "call": n + 1,
                    "last_result": results.last().map(|t| t.content.clone()),
                }));
                let ideal = path();
                let args = ideal["steps"][1]["args"].to_string();
                let returned = results
                    .first()
                    .and_then(|t| serde_json::from_str::<Value>(&t.content).ok())
                    .and_then(|v| report_in(&v));
                let reply = match n {
                    0 => MockLlm::new(
                        "Je demande à l'analyste de vérifier les livraisons de mercredi.",
                    )
                    .with_tool_calls(vec![("ask_delivery_analyst", args.as_str())]),
                    1 if returned.is_some() => {
                        let content = format!(
                            "# Wednesday deliveries\n\n{}\n",
                            returned.as_deref().unwrap()
                        );
                        let edit =
                            json!({"path": "reports/dispatch.md", "content": content}).to_string();
                        return MockLlm::new("")
                            .with_tool_calls(vec![("edit_file", edit.as_str())])
                            .with_context_len(32768)
                            .generate(turns, opts, sink);
                    }
                    _ => {
                        let answer = match returned.as_deref() {
                        Some(r) => format!("### Livraisons de mercredi\n\n{r}\n\nRapport : `reports/dispatch.md`, vérifié par l'analyste."),
                        None => "Le retour de l'analyste a échoué ; aucun résultat n'est qualifié.".to_string(),
                    };
                        let done =
                            json!({"item": "", "succeeded": true, "done": answer, "remaining": ""})
                                .to_string();
                        return MockLlm::new(&answer)
                            .with_tool_calls(vec![("step_done", done.as_str())])
                            .with_context_len(32768)
                            .generate(turns, opts, sink);
                    }
                };
                reply.with_context_len(32768).generate(turns, opts, sink)
            },
        )))
    })
}

fn analyst_replies() -> Vec<fake_sse::Reply> {
    let read = json!({"path": "notes/deliveries.csv"}).to_string();
    let calls = json!([{"index": 0, "id": "analyst-read", "type": "function", "function": {"name": "read_file", "arguments": read}}]);
    vec![
        fake_sse::Reply::Sse { frames: vec![
            json!({"choices": [{"index": 0, "delta": {"tool_calls": calls}, "finish_reason": null}]}).to_string(),
            json!({"choices": [{"index": 0, "delta": {}, "finish_reason": "tool_calls"}]}).to_string(),
            json!({"choices": [], "usage": {"prompt_tokens": 100, "completion_tokens": 10}}).to_string(),
        ]},
        fake_sse::Reply::Sse { frames: vec![
            json!({"choices": [{"index": 0, "delta": {"content": "A17 — ready on Wednesday. Source: notes/deliveries.csv."}, "finish_reason": null}]}).to_string(),
            json!({"choices": [{"index": 0, "delta": {}, "finish_reason": "stop"}]}).to_string(),
            json!({"choices": [], "usage": {"prompt_tokens": 100, "completion_tokens": 10}}).to_string(),
        ]},
    ]
}

#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "browser witness: --features navigateur is required, a skip is not green"
)]
fn two_agents_finish_a_delivery_summary_in_the_ide() {
    run_delivery_summary(false);
}

#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "browser witness: --features navigateur is required, a skip is not green"
)]
fn a_child_budget_refusal_is_visible_in_the_guarded_ide_without_a_child_call() {
    run_delivery_summary(true);
}

fn verify_hd_file(path: &std::path::Path, proof: &std::path::Path) {
    let out = std::process::Command::new("timeout")
        .args(["10", "ffprobe", "-v", "error", "-show_entries", "stream=width,height", "-show_entries", "format=duration", "-of", "json"])
        .arg(path).output().expect("bounded export/image probe available");
    assert!(out.status.success(), "ffprobe refused: {}", String::from_utf8_lossy(&out.stderr));
    let info: Value = serde_json::from_slice(&out.stdout).unwrap();
    std::fs::write(proof, &out.stdout).unwrap();
    assert_eq!((info["streams"][0]["width"].clone(),info["streams"][0]["height"].clone()),(json!(1920),json!(1080)), "native HD image/export required: {}",path.display());
}

fn readable_take() -> bool { std::env::var_os("RAG3WEAVER_TEAM_READABLE").is_some() }

fn hold_frame(n: &mut crate::daemon_host::navigateur::Navigateur, seconds: u64) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(seconds);
    while std::time::Instant::now() < until {
        n.film_checkpoint().expect("reading frame persisted");
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

fn run_delivery_summary(refuse_child: bool) {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let binary = navigateur_ou_saut("two_agents_finish_a_delivery_summary_in_the_ide")
        .expect("a browser is required; absence is not a successful attempt");
    let d = tempfile::tempdir().unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let proof_dir = std::env::var_os("RAG3WEAVER_TEAM_PROOF")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| d.path().join("proof"));
    let proof_dir = if refuse_child {
        proof_dir.join("child-budget-refusal")
    } else {
        proof_dir
    };
    std::fs::create_dir_all(&proof_dir).unwrap();
    let film = Film::new(
        &proof_dir.join("guarded-film"),
        "IDE two agents with guarded model factories",
    );
    let gate = film.gate();
    let held = Arc::new(live_capture::ReadHold::default());
    let analyst = fake_sse::FakeServer::start_sequence(analyst_replies());
    let gates = policy(gate, &analyst.url);
    let host_gates = gates.clone();
    // Dedicated B2 tariff: the independent daily-cap witness keeps its own 0.5 USD/token.
    let ledger_root = proof_dir.join("b2-ledger");
    std::fs::create_dir_all(&ledger_root).unwrap();
    let prices = ledger_root.join("prices.json");
    std::fs::write(
        &prices,
        json!({"currency":"USD","monthly_cap":100,"daily_cap":10,
        "free_private_hosts":false,"about":"B2 local doubles only: 1 USD/million output tokens",
        "prices": {
            "scripted-orchestrator":[{"from":"2026-01-01","input":0,"output":1}],
            "scripted-analyst":[{"from":"2026-01-01","input":0,"output":1}],
            "scripted-auxiliary":[{"from":"2026-01-01","input":0,"output":1}]
        }})
        .to_string(),
    )
    .unwrap();
    let ledger = Arc::new(crate::usage_ledger::Ledger::new(
        ledger_root.join("usage"),
        prices,
    ));
    let generated = Arc::new(Mutex::new(Vec::new()));
    let chat_generated = generated.clone();
    let named_generated = generated.clone();
    let raw_chat = orchestrator(seen.clone());
    let chat_ledger = ledger.clone();
    let metered_chat: ChatModel = Arc::new(move |source| {
        Ok(Arc::new(crate::usage_ledger::MeteredLlm::new(
            observe_model(raw_chat(source)?, chat_generated.clone(), None),
            chat_ledger.clone(),
            "scripted-orchestrator",
            "synthetic-b2",
            true,
        )))
    });
    let raw_named = named_double();
    let named_ledger = ledger.clone();
    let named_hold = held.clone();
    let metered_named: crate::daemon_host::chat::ModeleNomme = Arc::new(move |source| {
        Ok(Arc::new(crate::usage_ledger::MeteredLlm::new(
            observe_model(raw_named(source)?, named_generated.clone(), if readable_take() {Some(named_hold.clone())} else {None}),
            named_ledger.clone(),
            &source.model,
            "synthetic-b2",
            true,
        )))
    });
    let host_ledger = ledger.clone();
    let workshop = atelier_avec_hote(
        d.path(),
        gates.chat(metered_chat),
        |m| {
            m["models"]["llm"] = serde_json::to_value(root_source()).unwrap();
        },
        move |host| {
            host.with_ledger((*host_ledger).clone())
                .with_modele_nomme(host_gates.named(metered_named))
        },
    );
    let repository = petit_depot(&d.path().join("project"));
    std::fs::create_dir_all(repository.join("notes")).unwrap();
    std::fs::write(repository.join("notes/deliveries.csv"), CSV).unwrap();
    for args in [
        vec!["add", "notes/deliveries.csv"],
        vec!["commit", "-qm", "add synthetic deliveries"],
    ] {
        assert!(std::process::Command::new("git")
            .arg("-C")
            .arg(&repository)
            .args(args)
            .status()
            .unwrap()
            .success());
    }
    workshop
        .appeler("attach_worktree", json!({"path": repository}))
        .unwrap();
    attendre_l_index(&workshop, &repository);
    // Declare the team's tool on the owned test backend, then reopen it. The IDE
    // must use its ordinary declared-tool route, not an unoffered meta-tool.
    let roots = workshop.host.racines_de_code().unwrap();
    let name = crate::code_tree::name_of_tree(&repository.canonicalize().unwrap()).unwrap();
    let manifest = roots.manifest(&name).canonicalize().unwrap();
    let session = workshop.host.ide_session();
    let closed = workshop.host.close(Some(&session), &manifest);
    assert_eq!(closed["ok"], json!(true), "private backend close: {closed}");
    let mut declared: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    declared["models"]["llm"] = serde_json::to_value(root_source()).unwrap();
    declared["teammate"]["delegation"] = json!({"max_depth":1,"max_usd":0.1,"timeout_s":120});
    declared["tools"]["ask_delivery_analyst"] = json!({
        "graph": "ask_delivery_analyst.mmd", "description": "Ask the read-only delivery analyst to check Wednesday's source.",
        "policy": {"call_models": true, "read_files": true}
    });
    std::fs::write(
        manifest.parent().unwrap().join("ask_delivery_analyst.mmd"),
        include_str!("../../tests/fixtures/team-dispatch/ask_delivery_analyst.mmd").replace(
            "\"max_usd\": 0.05",
            if refuse_child {
                "\"max_usd\": 0"
            } else {
                "\"max_usd\": 0.05"
            },
        ),
    )
    .unwrap();
    std::fs::write(&manifest, serde_json::to_vec_pretty(&declared).unwrap()).unwrap();
    // code_tree registers its declarations as a Git repository. The task starts
    // from its committed state, so this fixture must be part of that state.
    for args in [
        vec!["add", "backend.json", "ask_delivery_analyst.mmd"],
        vec![
            "-c",
            "user.name=Personne Test",
            "-c",
            "user.email=personne@example.org",
            "commit",
            "-qm",
            "declare the synthetic delivery analyst",
        ],
    ] {
        assert!(std::process::Command::new("git")
            .arg("-C")
            .arg(manifest.parent().unwrap())
            .args(args)
            .status()
            .unwrap()
            .success());
    }
    let config = workshop
        .host
        .racines_de_code()
        .unwrap()
        .config
        .join("templates");
    std::fs::create_dir_all(config.join("models")).unwrap();
    std::fs::create_dir_all(config.join("dataflow")).unwrap();
    std::fs::write(
        config.join("models/roles.json"),
        json!({"roles": {"large": [], "delivery-analyst": ["scripted-analyst"], "small":["scripted-auxiliary"], "vision":["scripted-auxiliary"]}}).to_string(),
    )
    .unwrap();
    std::fs::write(
        config.join("models/catalog.json"),
        json!({"models": [analyst_source(&analyst.url), auxiliary_source()]}).to_string(),
    )
    .unwrap();
    let mut agents: Value =
        serde_json::from_str(include_str!("../../templates/dataflow/agents.json")).unwrap();
    agents["agents"]["analyste"] = json!({"adapter": "teammate", "role": "delivery-analyst", "instruction": ANALYST,
        "tools": ["read_file"], "reports_usage": true, "resume_session": false, "streams_events": true, "delegates_writes": false});
    std::fs::write(config.join("dataflow/agents.json"), agents.to_string()).unwrap();

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || {
        crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".to_string()))
    });
    let mut n = Navigateur::lancer(&binary);
    let _ = n.end_the_film();
    n.set_capture_viewport(1920,1080);
    assert_eq!(n.evaluer("[innerWidth, innerHeight, devicePixelRatio]"), json!([1920,1080,1]), "demo viewport must be native HD before filming");
    n.start_filming(film);
    let _release_on_failure = live_capture::ReleaseOnDrop(held.clone());
    let set = |n: &mut Navigateur, selector: &str, value: &str| {
        n.evaluer(&format!("(() => {{ const e = document.querySelector({}); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(e, {}); e.dispatchEvent(new Event('input', {{bubbles:true}})); return true; }})()", serde_json::to_string(selector).unwrap(), serde_json::to_string(value).unwrap()));
    };
    n.aller(
        &format!("{base}/ide/entrer?jeton=j"),
        "!!document.querySelector('[data-new-project]')",
    );
    n.cliquer("[data-new-project]");
    n.attendre(
        "!!document.querySelector('[data-new-project-dialog] input')",
        "project dialog",
    );
    set(&mut n, "[data-new-project-dialog] input", "Delivery team");
    n.cliquer("[data-new-project-dialog] [data-create-project]");
    n.attendre(
        "!!document.querySelector('[data-project=\"Delivery team\"] [data-add-repo]')",
        "created project",
    );
    n.cliquer("[data-project=\"Delivery team\"] [data-add-repo]");
    n.attendre(
        "!!document.querySelector('[data-add-repo-dialog] [data-plug]')",
        "repository choice",
    );
    n.cliquer("[data-add-repo-dialog] [data-plug]");
    n.attendre(
        "!!document.querySelector('[data-project=\"Delivery team\"] [data-repo]')",
        "attached repository",
    );
    n.cliquer("[data-project=\"Delivery team\"] > button");
    n.attendre(
        "(document.querySelector('[data-board-scope]')?.innerText ?? '').includes('Delivery team')",
        "project scope",
    );
    // Reopening the declared backend can schedule vector-debt indexing. A task
    // snapshot must wait for that owned index to become quiescent.
    attendre_l_index(&workshop, &repository);
    let resolved = verify_role_bindings(&workshop, &manifest, &gates).unwrap();
    let binding_paths = [
        manifest.clone(),
        config.join("models/roles.json"),
        config.join("models/catalog.json"),
        config.join("dataflow/agents.json"),
    ];
    let bindings_before: Vec<_> = binding_paths
        .iter()
        .map(|p| {
            blake3::hash(&std::fs::read(p).unwrap())
                .to_hex()
                .to_string()
        })
        .collect();
    n.prepare_model_capture(std::path::Path::new("ffmpeg"))
        .expect("capture ready before launching any agent");
    let capture_dir = std::fs::read_dir(proof_dir.join("guarded-film"))
        .unwrap()
        .flatten()
        .find(|e| e.path().is_dir())
        .unwrap()
        .path();
    let capture_ready: Value =
        serde_json::from_slice(&std::fs::read(capture_dir.join("capture-ready.json")).unwrap())
            .unwrap();
    verify_hd_file(&capture_dir.join("000000.jpg"), &proof_dir.join("first-image-probe.json"));
    set(&mut n, "[data-ask]", REQUEST);
    if readable_take() { live_capture::stage(&mut n,&proof_dir,&capture_dir,"demande",4); }
    n.cliquer("[data-launch]");
    let card = "[...document.querySelectorAll('#board [data-card-kind=\"task\"]')].find(c => (c.querySelector('[data-card-title]')?.textContent ?? '').includes('Which deliveries'))";
    n.attendre(
        &format!("!!({card})?.querySelector('[data-thread-link]')"),
        "task thread link",
    );
    n.evaluer(&format!(
        "({card}).querySelector('[data-thread-link]').setAttribute('data-team-thread','');true"
    ));
    n.cliquer("[data-team-thread]");
    if readable_take() {
        n.attendre("!!document.querySelector('[data-verbosity-choice=verbose]')", "thread verbosity");
        n.cliquer("[data-verbosity-choice=verbose]");
        if !refuse_child {
            let wait_until = std::time::Instant::now()+std::time::Duration::from_secs(18);
            let row = loop {
                let value=n.evaluer("(() => {const e=document.querySelector('[data-task-thread] [data-actor=analyste][data-tool=read_file]');if(!e)return null;e.scrollIntoView({block:'center'});const b=e.getBoundingClientRect();return {text:e.innerText,actor:e.dataset.actor,run:e.dataset.run,call_id:e.dataset.callId,outcome:e.dataset.outcome,visible:b.width>0&&b.height>0&&b.top>=0&&b.bottom<=innerHeight};})()");
                if held.held() && value["visible"]==true {break value;}
                if std::time::Instant::now()>=wait_until {break value;}
                n.film_checkpoint().unwrap();std::thread::sleep(std::time::Duration::from_millis(100));
            };
            let path=n.evaluer("location.pathname").as_str().unwrap().to_string();let parts:Vec<_>=path.split('/').filter(|p|!p.is_empty()).collect();let at=parts.iter().position(|p|*p=="taches").unwrap();
            let response=crate::daemon_host::tests::demander("GET",&format!("{base}/ide/teammate/thread?backend={}&task={}&verbosity=verbose",parts[at-1],parts[at+1]),Some("j"));
            let api=response.1;
            let conclusion=n.evaluer("!!document.querySelector('[data-task-thread] [data-conclusion]')");
            let before=json!({"dom":row,"api":api,"held_after_actual_read":held.held(),"child_http_requests_before_release":analyst.connections.load(std::sync::atomic::Ordering::SeqCst),"parent_conclusion":conclusion});
            std::fs::write(proof_dir.join("live-before-return.json"),serde_json::to_vec_pretty(&before).unwrap()).unwrap();
            assert!(held.held() && row["visible"]==true && row["actor"]=="analyste" && row["text"].as_str().is_some_and(|s|s.contains("notes/deliveries.csv")),"native analyst/read_file/path must be visible BEFORE its return: {before}");
            assert_eq!(conclusion,json!(false));
            assert_eq!(analyst.connections.load(std::sync::atomic::Ordering::SeqCst),1,"second local HTTP answer not entered before reading pause");
            assert!(api["result"]["items"].as_array().unwrap().iter().any(|i|i["actor"]=="analyste" && i["tool"]=="read_file" && i["run"]==row["run"] && i["call_id"]==row["call_id"]),"same native action in DOM/API");
            live_capture::stage(&mut n,&proof_dir,&capture_dir,"analyste_lit_avant_retour",8);
            assert!(held.held());held.release();
        }
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(90);
        loop {
            n.evaluer("(() => { const e=document.querySelector('[data-tool=ask_delivery_analyst]'); if(e) {e.open=true; e.scrollIntoView({block:'center'});} return true; })()");
            n.film_checkpoint().unwrap();
            if n.evaluer("!!document.querySelector('[data-task-thread] [data-conclusion]')") == json!(true) { break; }
            assert!(std::time::Instant::now()<deadline, "readable task did not conclude");
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        // Fold native technical details after the response, keeping actor/action summaries and conclusion readable.
        n.evaluer("(() => {document.querySelectorAll('[data-task-thread] details').forEach(e => e.open=false); const e=document.querySelector('[data-task-thread] [data-conclusion]'); if(e)e.scrollIntoView({block:'center'}); return true;})()");
        live_capture::stage(&mut n,&proof_dir,&capture_dir,"retour",6);
    } else {
        n.attendre("!!document.querySelector('[data-task-thread] [data-conclusion]')", "task conclusion");
    }
    let visible = n.evaluer(
        "({path:location.pathname, text:document.querySelector('[data-task-thread]').innerText})",
    );
    let uri = visible["path"].as_str().unwrap();
    let parts: Vec<_> = uri.split('/').filter(|p| !p.is_empty()).collect();
    let at = parts.iter().position(|p| *p == "taches").unwrap();
    let task = workshop
        .host
        .tache(parts[at - 1], parts[at + 1])
        .expect("the IDE task exists");
    let root = task
        .workspace
        .as_ref()
        .map(|w| w.racine.clone())
        .unwrap_or(task.arbre.clone());
    let output = std::fs::read_to_string(root.join("reports/dispatch.md")).unwrap_or_default();
    let requests: Vec<Value> = analyst
        .request
        .try_iter()
        .map(|s| serde_json::from_str(&s).unwrap())
        .collect();
    let journal_deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let journals: Vec<Value> = loop {
        let values: Vec<_> = workshop
            .host
            .journal_des_runs()
            .runs_de(&task.id)
            .iter()
            .filter_map(|run| workshop.host.journal_des_runs().lire(&task.id, run))
            .collect();
        if values.iter().any(|j| {
            j["evenements"].as_array().is_some_and(|events| {
                events
                    .iter()
                    .any(|e| e["kind"] == "ToolCallFinished" && e["tool"] == "step_done")
            })
        }) {
            break values;
        }
        if std::time::Instant::now() >= journal_deadline {
            break values;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let bindings_after: Vec<_> = binding_paths
        .iter()
        .map(|p| {
            blake3::hash(&std::fs::read(p).unwrap())
                .to_hex()
                .to_string()
        })
        .collect();
    let utc_day = crate::usage_ledger::utc_day(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64,
    );
    // Keep every private journal partition when a task's expected run is absent.
    let mut journal_inventory = Vec::new();
    for entry in std::fs::read_dir(workshop.host.journal_des_runs().racine())
        .into_iter()
        .flatten()
        .flatten()
    {
        if !entry.path().is_dir() {
            continue;
        }
        let backend = entry.file_name().to_string_lossy().into_owned();
        for run in workshop.host.journal_des_runs().runs_de(&backend) {
            journal_inventory.push(json!({"backend":backend,"run":run,"value":workshop.host.journal_des_runs().lire(&backend,&run)}));
        }
    }
    let event_bus_scopes = workshop
        .host
        .with_backend_id(&task.id, |b| {
            let catalog = b.catalog.lock().unwrap().event_bus();
            let publication = b.bus_de_publication();
            json!({"catalog":catalog.scope(),"publication":publication.scope()})
        })
        .unwrap();
    let journal_pending = workshop
        .host
        .journal_des_runs()
        .resumes_en_attente(&task.id);
    let (billing_lines, billing_bad) = ledger.lines(&utc_day[..7]);
    let billing_report = ledger.report(&utc_day[..7], &utc_day);
    let actual_generations = generated.lock().unwrap().clone();
    let evidence = json!({"actual_local_generations":actual_generations,"event_bus_scopes":event_bus_scopes,"journal_pending":journal_pending,"journal_inventory":journal_inventory,"task_backend_id":task.id,"task_url":uri,"billing":{"lines":billing_lines,"unreadable":billing_bad,"report":billing_report},"scenario":"team-dispatch", "model_kind":"scripted", "actual_model_calls":false, "journals": journals,
        "ui":visible, "output":output, "orchestrator":seen.lock().unwrap().clone(), "analyst_requests":requests,
        "resolved_roles":resolved,"factory_events":gates.events.lock().unwrap().clone(),"capture_ready":capture_ready,
        "model_admissions":std::fs::read_to_string(capture_dir.join("model-admissions.jsonl")).unwrap(),
        "role_bindings":{"before":bindings_before,"after":bindings_after,"unchanged":bindings_before == bindings_after}});
    eprintln!("[team-proof] {evidence}");
    if std::env::var_os("RAG3WEAVER_TEAM_PROOF").is_some() {
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(proof_dir.join("trace.json"))
            .unwrap();
        serde_json::to_writer_pretty(file, &evidence).unwrap();
    }
    assert!(
        billing_bad.is_empty(),
        "all ledger lines readable: {evidence}"
    );
    let reservations: Vec<_> = billing_lines
        .iter()
        .filter(|l| l.kind == "reserve")
        .collect();
    let settlements: Vec<_> = billing_lines
        .iter()
        .filter(|l| l.kind == "settle")
        .collect();
    assert_eq!(
        reservations.len(),
        actual_generations.len(),
        "one reservation per actual scripted generation: {evidence}"
    );
    assert_eq!(
        settlements.len(),
        reservations.len(),
        "every reservation settled: {evidence}"
    );
    for slug in [
        "scripted-orchestrator",
        "scripted-analyst",
        "scripted-auxiliary",
    ] {
        assert_eq!(
            reservations.iter().filter(|l| l.slug == slug).count(),
            actual_generations
                .iter()
                .filter(|s| s.as_str() == slug)
                .count(),
            "actual calls and reservations match per model: {evidence}"
        );
    }
    for r in &reservations {
        let matches: Vec<_> = settlements.iter().filter(|l| l.id == r.id).collect();
        assert_eq!(matches.len(), 1, "unique settlement: {evidence}");
        assert_eq!(matches[0].caller, r.caller, "identity survives settlement");
        assert_eq!(
            matches[0].ancestor_runs, r.ancestor_runs,
            "ancestry survives settlement"
        );
        assert!(
            !r.caller.human && !r.free && !r.caller.agent.is_empty(),
            "no free/human exemption: {evidence}"
        );
    }
    let roots: Vec<_> = reservations
        .iter()
        .filter(|l| l.slug == "scripted-orchestrator")
        .collect();
    assert_eq!(
        roots.len(),
        if refuse_child { 2 } else { 3 },
        "scripted parent calls"
    );
    let parent = &roots[0].caller;
    assert!(
        parent.run.starts_with("team"),
        "controller-issued run: {evidence}"
    );
    assert!(
        parent.session.starts_with("teammate:"),
        "controller-issued session: {evidence}"
    );
    assert!(
        parent.session == format!("teammate:{}/{}", parts[at - 1], parts[at + 1]),
        "actual task identity: {evidence}"
    );
    assert!(
        roots
            .iter()
            .all(|l| &l.caller == parent && l.ancestor_runs.is_empty()),
        "one root across steps: {evidence}"
    );
    let children: Vec<_> = reservations
        .iter()
        .filter(|l| l.slug == "scripted-analyst")
        .collect();
    assert_eq!(
        children.len(),
        if refuse_child { 0 } else { 2 },
        "scripted child calls"
    );
    for child in &children {
        assert_eq!(child.caller.agent, "analyste");
        assert_eq!(child.caller.session, parent.session);
        assert_ne!(child.caller.run, parent.run);
        assert_eq!(
            child.ancestor_runs,
            vec![parent.run.clone()],
            "child cost attributable to parent: {evidence}"
        );
        assert_eq!(
            child.caller, children[0].caller,
            "same child across tool loop"
        );
    }
    let auxiliaries: Vec<_> = reservations
        .iter()
        .filter(|l| l.slug == "scripted-auxiliary")
        .collect();
    for auxiliary in auxiliaries {
        assert_eq!(
            &auxiliary.caller, parent,
            "every actual scout keeps exact controller across threads: {evidence}"
        );
        assert!(auxiliary.ancestor_runs.is_empty());
    }
    assert!(
        journals
            .iter()
            .any(|j| j["evenements"].as_array().is_some_and(|events| events
                .iter()
                .any(|e| e["kind"] == "ToolCallFinished" && e["tool"] == "step_done"))),
        "task conclusion journal: {evidence}"
    );
    if refuse_child {
        assert!(
            requests.is_empty(),
            "child cap refuses before HTTP: {evidence}"
        );
        assert!(
            output.is_empty(),
            "no fabricated success report: {evidence}"
        );
        assert!(
            visible["text"]
                .as_str()
                .is_some_and(|s| s.contains("aucun résultat n'est qualifié")),
            "visible failure return: {evidence}"
        );
        assert!(
            seen.lock().unwrap().iter().any(|v| v["last_result"]
                .as_str()
                .is_some_and(|s| s.contains("delegation max_usd reached"))),
            "explicit budget reason returned: {evidence}"
        );
    } else {
        assert!(
            output.contains("A17") && output.contains("notes/deliveries.csv"),
            "returned result persisted: {evidence}"
        );
        assert!(
            !output.contains("B04") && !output.contains("C21"),
            "traps excluded: {evidence}"
        );
        assert!(
            visible["text"].as_str().is_some_and(|s| s.contains("A17")
                && s.contains("reports/dispatch.md")
                && s.contains("analyste")),
            "visible result and delegation: {evidence}"
        );
        assert_eq!(
            std::fs::read_to_string(root.join("notes/deliveries.csv")).unwrap(),
            CSV
        );
        assert_eq!(
            requests.len(),
            2,
            "scripted analyst actually ran: {evidence}"
        );
        let tools: Vec<_> = requests[0]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|t| t["function"]["name"].as_str())
            .collect();
        assert_eq!(
            tools,
            vec!["read_file"],
            "read-only declared role: {evidence}"
        );
        assert!(
            requests[0].to_string().contains(ANALYST),
            "role instruction used"
        );
        assert!(
            ["A17", "B04", "C21"]
                .iter()
                .all(|v| requests[1].to_string().contains(v)),
            "the analyst read the source: {evidence}"
        );
    }
    assert_eq!(
        bindings_before, bindings_after,
        "role binding configuration changed during the proof"
    );
    let factory_events = gates.events.lock().unwrap().clone();
    assert!(
        factory_events.iter().all(|e| e["ok"] == true),
        "unexpected role/client identity: {factory_events:?}"
    );
    for role in ["orchestrator", "analyste"] {
        assert!(factory_events
            .iter()
            .any(|e| e["role"] == role && e["phase"] == "identity_before_generate"));
    }
    let before = capture_ready["ready_at_ns"]
        .as_str()
        .unwrap()
        .parse::<u128>()
        .unwrap();
    let admissions = std::fs::read_to_string(capture_dir.join("model-admissions.jsonl")).unwrap();
    let calls: Vec<Value> = admissions
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert!(calls.iter().all(|e| e["before_provider_ns"]
        .as_str()
        .unwrap()
        .parse::<u128>()
        .unwrap()
        > before));
    let child_admissions = calls
        .iter()
        .filter(|e| e["model"] == "scripted-analyst")
        .count();
    if refuse_child {
        assert!(
            child_admissions > 0,
            "capture was ready before budget refusal"
        );
    } else {
        assert_eq!(child_admissions, requests.len());
    }
    assert!(n.erreurs.is_empty(), "IDE errors: {:?}", n.erreurs);
    if readable_take() && !refuse_child {
        n.evaluer("document.querySelector('[data-conclusion]').scrollIntoView({block:'center'}); true");
        live_capture::stage(&mut n,&proof_dir,&capture_dir,"resultat",5);
        // A completed in-place task has already committed its file: the review diff is empty.
        // Read actual repository files through the IDE file view, never inject a report into the DOM.
        for (file, expected, seconds) in [("notes/deliveries.csv","A17",5), ("reports/dispatch.md","A17",8)] {
            n.aller(&format!("{base}/ide/code/{}/fichier/{file}",parts[at-1]), "!!document.querySelector('#L1')");
            assert!(n.evaluer("document.body.innerText").as_str().unwrap().contains(expected), "{file} must be readable in the actual file view");
            live_capture::stage(&mut n,&proof_dir,&capture_dir,file,seconds);
        }
    }
    n.film_checkpoint()
        .expect("final rendered A17 result is persisted in the film");
    let movie = n.end_the_film().unwrap().unwrap();
    verify_hd_file(&movie, &proof_dir.join("export-probe.json"));
    eprintln!("[guarded-film] {}", movie.display());
    drop(n);
    assert_eq!(
        crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j")).0,
        200
    );
    thread.join().unwrap();
}

#[test]
fn a_chat_factory_with_an_unexpected_model_never_generates() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let d = tempfile::tempdir().unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let factory: ChatModel = Arc::new(move |_| {
        let count = count.clone();
        Ok(Arc::new(CallbackLlm::new(
            "unexpected-scripted-model",
            4096,
            move |turns, opts, sink| {
                count.fetch_add(1, Ordering::SeqCst);
                MockLlm::new("must never be generated").generate(turns, opts, sink)
            },
        )))
    });
    let workshop = crate::daemon_host::atelier_fichiers::tests::atelier_avec_configuration(
        d.path(),
        policy(CaptureGate::default(), "http://127.0.0.1:1").chat(factory),
        |m| {
            m["models"]["llm"] = serde_json::to_value(root_source()).unwrap();
        },
    );
    let llm = workshop
        .host
        .with_backend(&workshop.h, |b| {
            workshop
                .host
                .llm_du_chat(&workshop.h.manifest, &b.prepared())
        })
        .unwrap()
        .unwrap();
    let result = llm.generate(
        &[crate::llm::Turn::user("identity refusal witness")],
        &crate::llm::GenOptions::default(),
        &mut crate::llm::StringSink::default(),
    );
    let error = result
        .err()
        .expect("model identity must be refused")
        .to_string();
    assert!(
        error.contains("model identity refused"),
        "not a capture-only refusal: {error}"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    write_refusal(
        "chat-identity-refusal",
        json!({"error":error,"callbacks":0}),
    );
}

#[test]
fn changed_named_sources_are_refused_before_any_connection() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let gate = policy(CaptureGate::default(), "http://127.0.0.1:1");
    let connections = Arc::new(AtomicUsize::new(0));
    let count = connections.clone();
    let inner: crate::daemon_host::chat::ModeleNomme = Arc::new(move |_| {
        count.fetch_add(1, Ordering::SeqCst);
        Ok(Arc::new(MockLlm::new("unreachable")))
    });
    let factory = gate.named(inner);
    let original = serde_json::to_value(analyst_source("http://127.0.0.1:1")).unwrap();
    let mut refusals = Vec::new();
    for (field, value) in [
        ("model", json!("other-model")),
        ("provider", json!("vertex")),
        ("address", json!("http://127.0.0.1:2")),
        ("name", json!("other-role")),
    ] {
        let mut entry = original.clone();
        entry[field] = value;
        let source: ModelSource = serde_json::from_value(entry).unwrap();
        let error = factory(&source)
            .err()
            .expect("changed identity cannot reach connection factory");
        refusals.push(json!({"changed":field,"error":error}));
    }
    assert_eq!(connections.load(Ordering::SeqCst), 0);
    write_refusal(
        "resolved-source-refusals",
        json!({"connections":0,"cases":refusals,"events":gate.events.lock().unwrap().clone()}),
    );
}

#[test]
fn a_named_factory_with_an_unexpected_client_never_generates() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let gate = policy(CaptureGate::default(), "http://127.0.0.1:1");
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let factory = gate.named(Arc::new(move |_| {
        let count = count.clone();
        Ok(Arc::new(CallbackLlm::new(
            "wrong-client",
            4096,
            move |turns, opts, sink| {
                count.fetch_add(1, Ordering::SeqCst);
                MockLlm::new("unreachable").generate(turns, opts, sink)
            },
        )))
    }));
    let llm = factory(&analyst_source("http://127.0.0.1:1")).unwrap();
    let error = llm
        .generate(
            &[crate::llm::Turn::user("must not run")],
            &crate::llm::GenOptions::default(),
            &mut crate::llm::StringSink::default(),
        )
        .err()
        .unwrap()
        .to_string();
    assert!(error.contains("model identity refused"), "{error}");
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    write_refusal(
        "named-client-refusal",
        json!({"callbacks":0,"error":error,"events":gate.events.lock().unwrap().clone()}),
    );
}

#[test]
fn both_host_factories_refuse_generation_without_ready_capture() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let d = tempfile::tempdir().unwrap();
    let analyst = fake_sse::FakeServer::start_sequence(analyst_replies());
    let gates = policy(CaptureGate::default(), &analyst.url);
    let count = Arc::new(AtomicUsize::new(0));
    let called = count.clone();
    let root: ChatModel = Arc::new(move |_| {
        let called = called.clone();
        Ok(Arc::new(CallbackLlm::new(
            "scripted-orchestrator",
            32768,
            move |turns, opts, sink| {
                called.fetch_add(1, Ordering::SeqCst);
                MockLlm::new("unreachable").generate(turns, opts, sink)
            },
        )))
    });
    let config = gates.clone();
    let workshop = atelier_avec_hote(
        d.path(),
        gates.chat(root),
        |m| m["models"]["llm"] = serde_json::to_value(root_source()).unwrap(),
        move |h| h.with_modele_nomme(config.named(named_double())),
    );
    let root = workshop
        .host
        .with_backend(&workshop.h, |b| {
            workshop
                .host
                .llm_du_chat(&workshop.h.manifest, &b.prepared())
        })
        .unwrap()
        .unwrap();
    let child = (workshop.host.modele_nomme)(&analyst_source(&analyst.url)).unwrap();
    let mut errors = Vec::new();
    for llm in [root, child] {
        let error = llm
            .generate(
                &[crate::llm::Turn::user("no capture")],
                &crate::llm::GenOptions::default(),
                &mut crate::llm::StringSink::default(),
            )
            .err()
            .unwrap()
            .to_string();
        assert!(error.contains("capture not ready"), "{error}");
        errors.push(error);
    }
    assert_eq!(count.load(Ordering::SeqCst), 0);
    assert!(analyst.request.try_iter().next().is_none());
    write_refusal(
        "both-factories-without-capture",
        json!({"chat_callbacks":0,"analyst_requests":0,"errors":errors,"events":gates.events.lock().unwrap().clone()}),
    );
}

#[test]
fn a_role_resolving_to_another_approved_role_is_refused_before_launch() {
    let d = tempfile::tempdir().unwrap();
    let gates = policy(CaptureGate::default(), "http://127.0.0.1:1");
    let factory_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = factory_calls.clone();
    let chat: ChatModel = Arc::new(move |_| {
        count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(Arc::new(MockLlm::new("unreachable")))
    });
    let workshop = crate::daemon_host::atelier_fichiers::tests::atelier_avec_configuration(
        d.path(),
        gates.chat(chat),
        |m| m["models"]["llm"] = serde_json::to_value(root_source()).unwrap(),
    );
    let config = workshop
        .host
        .racines_de_code()
        .unwrap()
        .config
        .join("templates/models");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::write(
        config.join("catalog.json"),
        json!({"models":[analyst_source("http://127.0.0.1:1"),auxiliary_source()]}).to_string(),
    )
    .unwrap();
    let mut cases = Vec::new();
    for (name, large, analyst) in [
        (
            "analyst-redirected",
            Vec::<&str>::new(),
            vec!["scripted-auxiliary"],
        ),
        (
            "root-redirected",
            vec!["scripted-auxiliary"],
            vec!["scripted-analyst"],
        ),
    ] {
        std::fs::write(config.join("roles.json"),json!({"roles":{"large":large,"delivery-analyst":analyst,"small":["scripted-auxiliary"],"vision":["scripted-auxiliary"]}}).to_string()).unwrap();
        let error = verify_role_bindings(&workshop, &workshop.h.manifest, &gates)
            .err()
            .expect("approved model under wrong role must be rejected");
        assert!(error.contains("model identity refused"), "{error}");
        cases.push(json!({"case":name,"error":error}));
    }
    assert_eq!(factory_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
    write_refusal(
        "role-binding-refusals",
        json!({"factory_calls":0,"cases":cases,"events":gates.events.lock().unwrap().clone()}),
    );
}

#[path = "daily_demo_budget_tests.rs"]
mod daily_budget;

#[path = "campaign_registry.rs"]
mod campaign;

#[path = "real_team_attempt.rs"]
mod real_attempt;
