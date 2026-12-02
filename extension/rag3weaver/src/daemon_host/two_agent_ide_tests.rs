//! The first two-agent IDE task: the orchestrator asks the declared read-only analyst,
//! then writes the returned answer and concludes in the page. Local scripted models only.
//! No assertion makes the reference call count an oracle for a real agent.
#![cfg(all(
    feature = "rag3db-native",
    feature = "openai-llm",
    feature = "code",
    target_os = "linux"
))]

use crate::daemon_host::atelier_fichiers::tests::{atelier_avec, attendre_l_index, petit_depot};
use crate::daemon_host::chat::ChatModel;
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

#[path = "../../tests/common/fake_sse.rs"]
mod fake_sse;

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
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let binary = navigateur_ou_saut("two_agents_finish_a_delivery_summary_in_the_ide")
        .expect("a browser is required; absence is not a successful attempt");
    let d = tempfile::tempdir().unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let workshop = atelier_avec(d.path(), orchestrator(seen.clone()));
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
    declared["tools"]["ask_delivery_analyst"] = json!({
        "graph": "ask_delivery_analyst.mmd", "description": "Ask the read-only delivery analyst to check Wednesday's source.",
        "policy": {"call_models": true, "read_files": true}
    });
    std::fs::write(
        manifest.parent().unwrap().join("ask_delivery_analyst.mmd"),
        include_str!("../../tests/fixtures/team-dispatch/ask_delivery_analyst.mmd"),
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
    let analyst = fake_sse::FakeServer::start_sequence(analyst_replies());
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
        json!({"roles": {"delivery-analyst": ["scripted-analyst"]}}).to_string(),
    )
    .unwrap();
    std::fs::write(config.join("models/catalog.json"), json!({"models": [{"name": "scripted-analyst", "access": "compatible", "provider": "openai", "model": "scripted-analyst", "address": analyst.url}]}).to_string()).unwrap();
    let mut agents: Value =
        serde_json::from_str(include_str!("../../templates/dataflow/agents.json")).unwrap();
    agents["agents"]["analyste"] = json!({"adapter": "teammate", "role": "delivery-analyst", "instruction": ANALYST,
        "tools": ["read_file"], "reports_usage": true, "resume_session": false, "streams_events": false, "delegates_writes": false});
    std::fs::write(config.join("dataflow/agents.json"), agents.to_string()).unwrap();

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || {
        crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".to_string()))
    });
    let mut n = Navigateur::lancer(&binary);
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
    set(&mut n, "[data-ask]", REQUEST);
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
    n.attendre(
        "!!document.querySelector('[data-task-thread] [data-conclusion]')",
        "task conclusion",
    );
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
        assert!(
            std::time::Instant::now() < journal_deadline,
            "task journals missing after conclusion"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let evidence = json!({"scenario":"team-dispatch", "model_kind":"scripted", "actual_model_calls":false, "journals": journals,
        "ui":visible, "output":output, "orchestrator":seen.lock().unwrap().clone(), "analyst_requests":requests});
    eprintln!("[team-proof] {evidence}");
    if let Some(folder) = std::env::var_os("RAG3WEAVER_TEAM_PROOF") {
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(std::path::Path::new(&folder).join("trace.json"))
            .unwrap();
        serde_json::to_writer_pretty(file, &evidence).unwrap();
    }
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
    assert!(n.erreurs.is_empty(), "IDE errors: {:?}", n.erreurs);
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
        factory,
        |m| {
            m["models"]["llm"] = json!({"access":"compatible","provider":"openai","name":"scripted-orchestrator","model":"scripted-orchestrator","address":"http://127.0.0.1:1"});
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
    assert!(
        result.is_err(),
        "unexpected model reached generate; actual callbacks={}",
        calls.load(Ordering::SeqCst)
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}
