//! A real declared agent reads, while its second local answer is held: the task must show its actor and path now.
use super::*;
use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::{json, Value};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

#[derive(Default)]
struct Held {
    state: Mutex<(bool, bool, Value)>,
    changed: Condvar,
}
impl Held {
    fn release(&self) {
        self.state.lock().unwrap().1 = true;
        self.changed.notify_all();
    }
    fn wait(&self) {
        let state = self.state.lock().unwrap();
        let (state, _) = self
            .changed
            .wait_timeout_while(state, Duration::from_secs(30), |s| !s.0)
            .unwrap();
        assert!(
            state.0,
            "the child did not reach its second call after the real read"
        );
    }
}
struct Cleanup {
    held: Arc<Held>,
    host: Arc<DaemonHost>,
    base: String,
    server: Option<std::thread::JoinHandle<()>>,
}
impl Drop for Cleanup {
    fn drop(&mut self) {
        self.held.release();
        let _ = super::tests::demander("POST", &format!("{}/arret", self.base), Some("j"));
        if let Some(t) = self.server.take() {
            let _ = t.join();
        }
        self.host.shutdown();
    }
}
fn source(model: &str) -> Value {
    json!({"access":"compatible","provider":"openai","name":model,"model":model,"address":"http://127.0.0.1:1","context_tokens":32768})
}

fn fixture(refuse: bool, streams: bool) {
    fixture_with_initial_reads(refuse, streams, false);
}

pub(super) fn fixture_with_initial_reads(refuse: bool, streams: bool, delayed_initial: bool) {
    use super::navigateur::{navigateur_ou_saut, Navigateur};
    let binary = navigateur_ou_saut("a_delegated_read_is_visible_before_the_child_returns")
        .expect("browser required");
    let d = tempfile::tempdir().unwrap();
    let (repo, manifest) = depot_inscrit(d.path(), true);
    std::fs::create_dir_all(repo.join("notes")).unwrap();
    std::fs::write(
        repo.join("notes/deliveries.csv"),
        "id,state,day\nA17,ready,Wednesday\nB04,cancelled,Wednesday\nC21,ready,Thursday\n",
    )
    .unwrap();
    for args in [
        vec!["add", "notes/deliveries.csv"],
        vec!["commit", "-qm", "add local delivery fixture"],
    ] {
        assert!(std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(args)
            .status()
            .unwrap()
            .success());
    }
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    m["models"]["llm"] = source("live-parent");
    m["teammate"]["delegation"] = json!({"max_depth":1,"max_usd":0.1,"timeout_s":120});
    m["tools"]["ask_delivery_analyst"] =
        json!({"graph":"live_analyst.mmd","policy":{"call_models":true,"read_files":true}});
    std::fs::write(&manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    std::fs::write(manifest.parent().unwrap().join("live_analyst.mmd"), format!("%% tool: ask_delivery_analyst\n%% description: ask the analyst\n%% result: analyst.turn\ngraph LR\n analyst[\"AgentTurnNode(agent='analyste', prompt='Read notes/deliveries.csv', tools=[\"read_file\"], limits={{\"max_steps\": 3, \"max_usd\": {}, \"timeout_s\": 60}})\"]\n", if refuse {0.0} else {0.05})).unwrap();
    for args in [
        vec!["add", "backend.json", "live_analyst.mmd"],
        vec![
            "-c",
            "user.name=Personne Test",
            "-c",
            "user.email=personne@example.org",
            "commit",
            "-qm",
            "declare local live analyst",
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
    let config = d.path().join("code-roots/config/templates");
    for sub in ["models", "dataflow"] {
        std::fs::create_dir_all(config.join(sub)).unwrap();
    }
    std::fs::write(
        config.join("models/catalog.json"),
        json!({"models":[source("live-child"),source("live-aux")]}).to_string(),
    )
    .unwrap();
    std::fs::write(config.join("models/roles.json"),json!({"roles":{"large":[],"analysis":["live-child"],"small":["live-aux"],"vision":["live-aux"]}}).to_string()).unwrap();
    // Explicit capability: this is the promised live contract to prove, not a way to manufacture events.
    std::fs::write(config.join("dataflow/agents.json"),json!({"agents":{"analyste":{"adapter":"teammate","role":"analysis","tools":["read_file"],"reports_usage":true,"streams_events":streams,"resume_session":false,"delegates_writes":false}}}).to_string()).unwrap();
    let prices = d.path().join("prices.json");
    std::fs::write(&prices,json!({"currency":"USD","monthly_cap":100,"daily_cap":10,"free_private_hosts":false,"prices":{
        "live-parent":[{"from":"2020-01-01","input":0,"output":1}],"live-child":[{"from":"2020-01-01","input":0,"output":1}],"live-aux":[{"from":"2020-01-01","input":0,"output":1}]
    }}).to_string()).unwrap();
    let ledger = Arc::new(crate::usage_ledger::Ledger::new(
        d.path().join("usage"),
        prices,
    ));
    let parent_ledger = ledger.clone();
    let model: super::chat::ChatModel = Arc::new(move |_| {
        let raw: Arc<dyn Llm> = Arc::new(CallbackLlm::new(
            "live-parent",
            32768,
            move |turns, opts, sink| {
                if !opts.tools.iter().any(|t| t.name == "step_done") {
                    return MockLlm::new("").generate(turns, opts, sink);
                }
                if !turns.iter().any(|t| t.role == "tool") {
                    MockLlm::new("Je délègue à l'analyste.")
                        .with_tool_calls(vec![("ask_delivery_analyst", "{}")])
                        .generate(turns, opts, sink)
                } else {
                    let ok = turns
                        .iter()
                        .filter(|t| t.role == "tool")
                        .last()
                        .is_some_and(|t| {
                            t.content.contains("A17") && !t.content.contains("\"state\":\"failed\"")
                        });
                    let text = if ok {
                        "A17 vérifié dans notes/deliveries.csv"
                    } else {
                        "Délégation refusée (max_usd), aucune lecture enfant qualifiée."
                    };
                    let done =
                        json!({"item":"","succeeded":ok,"done":text,"remaining":""}).to_string();
                    MockLlm::new(text)
                        .with_tool_calls(vec![("step_done", done.as_str())])
                        .generate(turns, opts, sink)
                }
            },
        ));
        Ok(Arc::new(crate::usage_ledger::MeteredLlm::new(
            raw,
            parent_ledger.clone(),
            "live-parent",
            "fixture",
            false,
        )))
    });
    let held = Arc::new(Held::default());
    let child_hold = held.clone();
    let child_ledger = ledger.clone();
    let host = Arc::new(
        hote(d.path(), model)
            .with_runs_root(d.path().join("runs"))
            .with_user_token("j".into())
            .with_modele_nomme(Arc::new(move |source| {
                let held = child_hold.clone();
                let raw: Arc<dyn Llm> = if source.model == "live-aux" {
                    Arc::new(MockLlm::new(r#"{"knows":1,"queries":[],"usages":""}"#))
                } else {
                    Arc::new(CallbackLlm::new(
                        "live-child",
                        32768,
                        move |turns, opts, sink| {
                            if let Some(read) = turns.iter().find(|t| {
                                t.role == "tool" && t.tool_name.as_deref() == Some("read_file")
                            }) {
                                assert!(
                                    read.content.contains("A17") && read.content.contains("B04"),
                                    "real read_file result: {}",
                                    read.content
                                );
                                let mut state = held.state.lock().unwrap();
                                state.0 = true;
                                state.2 = json!({"read":read.content,"turns":turns});
                                held.changed.notify_all();
                                let (state, _) = held
                                    .changed
                                    .wait_timeout_while(state, Duration::from_secs(45), |s| !s.1)
                                    .unwrap();
                                if !state.1 {
                                    return Err(crate::llm::LlmError::Model(
                                        "test barrier timed out".into(),
                                    ));
                                }
                                MockLlm::new("A17 — notes/deliveries.csv")
                                    .generate(turns, opts, sink)
                            } else {
                                MockLlm::new("")
                                    .with_tool_calls(vec![(
                                        "read_file",
                                        r#"{"path":"notes/deliveries.csv"}"#,
                                    )])
                                    .generate(turns, opts, sink)
                            }
                        },
                    ))
                };
                Ok(Arc::new(crate::usage_ledger::MeteredLlm::new(
                    raw,
                    child_ledger.clone(),
                    &source.model,
                    "fixture",
                    false,
                )))
            })),
    );
    host.se_connaitre();
    let h = host.hosted(&manifest).unwrap();
    host.with_backend(&h, |_| ()).unwrap();
    let task = host.ouvrir_une_tache(&h.id, "live").unwrap();
    let task_host = host.hote_par_id(&task.id).unwrap();
    let mut events = host
        .with_backend(&task_host, |b| {
            b.bus_de_publication()
                .subscribe(crate::events::topic::AGENT)
        })
        .unwrap();
    let mut graphs = host
        .with_backend(&task_host, |b| {
            b.bus_de_publication()
                .subscribe(crate::events::topic::DATAFLOW)
        })
        .unwrap();
    let files = host.teammate_files(&h.id, "live").unwrap();
    if !delayed_initial {
        files
            .append_with(
                "supervisor",
                "request",
                None,
                "Lis avec l'analyste.",
                &json!({"expects":"none"}),
            )
            .unwrap();
    }
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let hs = host.clone();
    let server =
        std::thread::spawn(move || super::DaemonServer::new(server, 2).serve(hs, Some("j".into())));
    let cleanup = Cleanup {
        held: held.clone(),
        host: host.clone(),
        base: base.clone(),
        server: Some(server),
    };
    let mut n = Navigateur::lancer(&binary);
    n.aller(
        &format!("{base}/ide/entrer?jeton=j"),
        "location.pathname.startsWith('/ide/')",
    );
    if delayed_initial {
        n.commande("Page.addScriptToEvaluateOnNewDocument", json!({"source": r#"
            (() => {
              const armed = !sessionStorage.getItem("initial-thread-gate-used");
              sessionStorage.setItem("initial-thread-gate-used", "yes");
              const original = window.fetch.bind(window);
              window.initialThreadReads = [];
              window.releaseInitialThreadReads = () => window.initialThreadReads.forEach(x => x.release());
              window.fetch = async (...args) => {
                const response = await original(...args);
                const url = new URL(String(args[0]), location.href);
                if (armed && url.pathname === '/ide/teammate/thread' && window.initialThreadReads.length < 2) {
                  const body = await response.clone().json();
                  let release;
                  const gate = new Promise(resolve => { release = resolve; });
                  window.initialThreadReads.push({url: url.href, body, release});
                  await gate;
                }
                return response;
              };
            })();
        "#}));
    }
    n.aller(
        &format!("{base}/ide/code/{}/taches/live", h.id),
        "!!document.querySelector('[data-task-thread]')",
    );
    if delayed_initial {
        n.attendre(
            "window.initialThreadReads?.length === 2",
            "two real empty initial thread responses retained",
        );
        let initial = n.evaluer("window.initialThreadReads.map(x => ({url:x.url,body:x.body}))");
        assert!(
            initial
                .as_array()
                .unwrap()
                .iter()
                .all(|x| x["body"]["ok"] == true
                    && !x["body"]["result"]["items"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|i| i["actor"] == "analyste")),
            "initial responses must precede the child: {initial}"
        );
        files
            .append_with(
                "supervisor",
                "request",
                None,
                "Lis avec l'analyste.",
                &json!({"expects":"none"}),
            )
            .unwrap();
    }
    let _ = host.start_teammate(&h.id, "live"); // Opening the IDE may already have resumed this pending request.
    if !refuse {
        held.wait();
    }
    let until = Instant::now() + Duration::from_secs(8);
    let (dom, api) = loop {
        let dom=n.evaluer("({text:document.querySelector('[data-task-thread]')?.innerText,child:[...document.querySelectorAll('[data-task-thread] [data-actor=analyste][data-tool=read_file]')].map(e=>({text:e.innerText,visible:e.getBoundingClientRect().width>0&&e.getBoundingClientRect().height>0,run:e.dataset.run,call:e.dataset.callId}))})");
        let api=n.evaluer(&format!("(async()=>await (await fetch('/ide/teammate/thread?backend={}&task=live&verbosity=verbose')).json())()",h.id));
        if refuse
            || !streams
            || dom["child"].as_array().is_some_and(|a| !a.is_empty())
            || Instant::now() > until
        {
            break (dom, api);
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let mut ev = Vec::new();
    while let Ok(e) = events.try_recv() {
        ev.push(e.to_json());
    }
    while let Ok(e) = graphs.try_recv() {
        ev.push(e.to_json());
    }
    let delayed = if delayed_initial {
        let initial = n.evaluer("window.initialThreadReads.map(x => ({url:x.url,body:x.body}))");
        n.evaluer("window.releaseInitialThreadReads(); true");
        // Both actual HTTP responses have already arrived; allow their promise continuations to render.
        std::thread::sleep(Duration::from_millis(700));
        let after = n.evaluer("[...document.querySelectorAll('[data-task-thread] [data-actor=analyste][data-tool=read_file]')].map(e=>({text:e.innerText,run:e.dataset.run,call:e.dataset.callId}))");
        json!({"initial":initial,"after_old_responses":after})
    } else {
        Value::Null
    };
    let before = files.mailbox();
    let read = held.state.lock().unwrap().2.clone();
    held.release();
    let until = Instant::now() + Duration::from_secs(30);
    while !files.mailbox().iter().any(|l| l["kind"] == "ended") && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    let final_mailbox = files.mailbox();
    let after=n.evaluer(&format!("(async()=>await (await fetch('/ide/teammate/thread?backend={}&task=live&verbosity=verbose')).json())()",h.id));
    if !refuse && streams {
        n.aller(&format!("{base}/ide/code/{}/taches/live",h.id), "!!document.querySelector('[data-task-thread] [data-actor=analyste][data-tool=read_file]')");
    }
    let remount=n.evaluer("[...document.querySelectorAll('[data-task-thread] [data-actor=analyste][data-tool=read_file]')].map(e=>e.innerText)");
    let lines = ledger.lines(&crate::host_log::now_iso()[..7]).0;
    let proof = json!({"delayed_initial":delayed,"before_dom":dom,"before_api":api,"events":ev,"before_mailbox":before,"read":read,"after":after,"remount":remount,"final_mailbox":final_mailbox,"lines":lines});
    eprintln!("[delegation-live] {proof}");
    if let Some(root) = std::env::var_os("RAG3WEAVER_LIVE_PROOF") {
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            std::path::Path::new(&root).join(if refuse {
                "refusal.json"
            } else if !streams {
                "no-stream.json"
            } else {
                "live.json"
            }),
            serde_json::to_vec_pretty(&proof).unwrap(),
        )
        .unwrap();
    }
    drop(n);
    drop(cleanup);
    if refuse {
        assert!(
            !held.state.lock().unwrap().0,
            "no child callback on zero budget"
        );
        assert!(proof["lines"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l["caller"]["agent"] != "analyste"));
        assert!(proof["before_dom"]["child"].as_array().unwrap().is_empty());
        assert!(
            final_mailbox
                .iter()
                .any(|l| l["text"].as_str().unwrap_or_default().contains("max_usd")),
            "the parent reports the real refusal"
        );
        assert!(
            !proof["after"]["result"]["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["actor"] == "analyste" && i["tool"] == "read_file"),
            "no invented read after refusal"
        );
    } else if !streams {
        assert!(proof["before_dom"]["child"].as_array().unwrap().is_empty());
        assert!(
            !ev.iter()
                .any(|e| e["kind"] == "RunStarted" && e["name"] == "analyste"),
            "an absent capability does not publish child events"
        );
        assert!(
            proof["after"]
                .to_string()
                .contains("does not stream its events"),
            "the returned missing capability remains explicit"
        );
    } else {
        if delayed_initial {
            assert_eq!(proof["delayed_initial"]["after_old_responses"].as_array().unwrap().len(), 1,
                "older empty HTTP reads must not erase the actual live child before return: {proof}");
        }
        assert!(
            !before.iter().any(|l| l["kind"] == "step_done"),
            "parent not returned before barrier"
        );
        assert!(
            proof["before_dom"]["child"]
                .as_array()
                .is_some_and(|a| a.iter().any(|e| e["visible"] == true
                    && e["text"].as_str().unwrap_or("").contains("analyste")
                    && e["text"]
                        .as_str()
                        .unwrap_or("")
                        .contains("notes/deliveries.csv"))),
            "actor and path in real DOM BEFORE child returns: {proof}"
        );
        assert!(
            proof["before_api"].to_string().contains("analyste")
                && proof["before_api"].to_string().contains("read_file")
        );
        let child = ev
            .iter()
            .find(|e| e["kind"] == "RunStarted" && e["name"] == "analyste")
            .expect("child starts on real bus");
        let graph = ev
            .iter()
            .find(|e| e["kind"] == "RunStarted" && e["run"] == child["parent"])
            .expect("real graph parent published");
        let root = ev
            .iter()
            .find(|e| e["kind"] == "RunStarted" && e["run"] == graph["parent"])
            .expect("real task root published");
        assert_eq!(root["step"]["task"], "live");
        assert_eq!(
            proof["remount"].as_array().unwrap().len(),
            1,
            "one real read after remount"
        );
        let projected = proof["before_api"]["result"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["actor"] == "analyste" && i["tool"] == "read_file")
            .unwrap();
        let event = ev
            .iter()
            .find(|e| e["kind"] == "ToolCallStarted" && e["run"] == child["run"])
            .unwrap();
        assert_eq!(projected["run"], event["run"]);
        assert_eq!(projected["call_id"], event["call_id"]);
        assert_eq!(proof["before_dom"]["child"][0]["run"], projected["run"]);
        assert!(ev.iter().any(|e| e["kind"] == "ToolCallFinished"
            && e["run"] == child["run"]
            && e["tool"] == "read_file"));
        assert!(final_mailbox.iter().any(|l| l["kind"] == "step_done"));
    }
}
#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "témoin navigateur : étape séparée"
)]
fn a_delegated_read_is_visible_before_the_child_returns() {
    fixture(false, true);
}
#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "témoin navigateur : étape séparée"
)]
fn a_refused_child_does_not_invent_live_reading() {
    fixture(true, true);
}

#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "témoin navigateur : étape séparée"
)]
fn a_role_without_live_capability_keeps_it_explicitly_absent() {
    fixture(false, false);
}
