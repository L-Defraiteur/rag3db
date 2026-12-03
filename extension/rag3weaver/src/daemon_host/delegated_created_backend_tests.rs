//! Real created-backend ToolBox calls: the model alone is doubled, not its tools or their results.
use super::*;
use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use crate::llm::{CallbackLlm, Llm, MockLlm};
use crate::usage_ledger::delegation::{Limits, Scope};

struct Close(Arc<DaemonHost>);
impl Drop for Close {
    fn drop(&mut self) {
        for e in self.0.shutdown() {
            eprintln!("routing cleanup: {e}");
        }
    }
}
fn tools<'a>(
    host: &'a Arc<DaemonHost>,
    task: &crate::daemon_host::taches::Tache,
    files: TeammateFiles,
    root: std::path::PathBuf,
) -> Etanche<'a> {
    Etanche {
        host,
        hosted: host.hote_par_id(&task.id).unwrap(),
        defs: vec![create_backend_tool_def()],
        files: Some(FileTools { root }),
        hors_ligne: None,
        notice: Duration::from_secs(60),
        boite: files,
        repli: Mutex::new(Vec::new()),
        empreinte: (Arc::new(Mutex::new(Default::default())), 0),
        bus: None,
        run: "controller".into(),
    }
}
fn run(target: Option<&str>, missing: bool, role_empty: bool) -> Value {
    let d = tempfile::tempdir().unwrap();
    let (_repo, manifest) = depot_inscrit(d.path(), true);
    crate::daemon_host::chat_qui_code::en_copie(&manifest);
    let config = d.path().join("code-roots/config/templates");
    for name in ["models", "dataflow"] {
        std::fs::create_dir_all(config.join(name)).unwrap();
    }
    std::fs::write(
        config.join("models/roles.json"),
        json!({"roles":{"small":["local-child"]}}).to_string(),
    )
    .unwrap();
    std::fs::write(config.join("models/catalog.json"),json!({"models":[{"name":"local-child","access":"compatible","model":"local-child","address":"http://127.0.0.1:1"}]}).to_string()).unwrap();
    std::fs::write(config.join("dataflow/agents.json"),json!({"agents":{"inspector":{"adapter":"teammate","role":"small","tools":if role_empty{json!([])}else{json!(["document_range"])},"reports_usage":true,"streams_events":true}}}).to_string()).unwrap();
    let seen = Arc::new(Mutex::new(Vec::<Value>::new()));
    let observed = seen.clone();
    let target = target.map(str::to_string);
    let attempt_foreign = target.is_some();
    let model: crate::daemon_host::chat::ModeleNomme = Arc::new(move |_| {
        let seen = observed.clone();
        let target = target.clone();
        Ok(Arc::new(CallbackLlm::new(
            "local-child",
            32768,
            move |turns, opts, sink| {
                seen.lock().unwrap().push(json!({"tools":opts.tools.iter().map(|t|&t.name).collect::<Vec<_>>(),"turns":turns}));
                if turns.iter().any(|t| t.role == "tool") {
                    return MockLlm::new("Voici le résultat réel de mon outil.")
                        .generate(turns, opts, sink);
                }
                let mut args = json!({"path":if missing{"missing.csv"}else if target.is_some(){"foreign.csv"}else{"owned.csv"},"start":0,"limit":10});
                if let Some(target) = &target {
                    args["backend"] = json!(target);
                }
                MockLlm::new("")
                    .with_tool_calls(vec![("document_range", args.to_string().as_str())])
                    .generate(turns, opts, sink)
            },
        )))
    });
    let host = Arc::new(
        hote(
            d.path(),
            Arc::new(|_| Err("parent model is never asked in this primitive witness".into())),
        )
        .with_runs_root(d.path().join("runs"))
        .with_modele_nomme(model),
    );
    host.se_connaitre();
    let _close = Close(host.clone());
    let parent = host.hosted(&manifest).unwrap();
    host.with_backend(&parent, |_| ()).unwrap();
    let a = host.ouvrir_une_tache(&parent.id, "owner").unwrap();
    let b = host.ouvrir_une_tache(&parent.id, "other").unwrap();
    let root = |task: &crate::daemon_host::taches::Tache| {
        task.workspace
            .as_ref()
            .map(|w| w.racine.clone())
            .unwrap_or(task.arbre.clone())
    };
    assert_ne!(root(&a), root(&b), "distinct task workspaces");
    std::fs::write(
        root(&a).join("owned.csv"),
        "id,prix\nVO-SUR-DEMANDE,sur demande\n",
    )
    .unwrap();
    std::fs::write(
        root(&b).join("foreign.csv"),
        "id,prix\nPRIVATE-OTHER-TASK,FOREIGN-SECRET-NOT-OWNED\n",
    )
    .unwrap();
    assert!(!root(&a).join("foreign.csv").exists());
    let af = host.teammate_files(&parent.id, "owner").unwrap();
    let bf = host.teammate_files(&parent.id, "other").unwrap();
    let own = tools(&host, &a, af.clone(), root(&a));
    let other = tools(&host, &b, bf.clone(), root(&b));
    // These are actual create_backend tool calls of two actual distinct tasks, never forged mailbox lines.
    let create = |box_: &Etanche<'_>, name: &str, file: &str| {
        let result = box_.call(&ToolCall::new(
            "create",
            "create_backend",
            json!({"template":"donnees","name":name,"files":[file]}).to_string(),
        ));
        let value: Value = serde_json::from_str(&result.content).unwrap();
        assert_eq!(value["ok"], true, "real create_backend: {value}");
        value
    };
    let created = create(&own, "owned", "owned.csv");
    let foreign = create(&other, "foreign", "foreign.csv");
    assert!(std::path::Path::new(foreign["result"]["manifest"].as_str().unwrap()).is_file());
    let scope = Scope::root(
        crate::usage_ledger::Caller {
            agent: a
                .agent_key
                .clone()
                .unwrap_or_else(|| "controller-owner".into()),
            session: format!("teammate:{}/owner", parent.id),
            run: crate::events::new_run_id("controller"),
            human: false,
        },
        Limits {
            max_depth: 1,
            max_usd: 0.1,
            timeout: Duration::from_secs(60),
        },
    )
    .unwrap();
    let mut owner_events = host
        .with_backend_id(&a.id, |b| {
            b.bus_de_publication()
                .subscribe(crate::events::topic::AGENT)
        })
        .unwrap();
    let adapters = {
        let _authority = scope.enter();
        host.agent_adapters(&a.id)
    };
    // Authority is captured by the factory, not borrowed from ambient TLS at the point of routing.
    let worker = std::thread::spawn({
        let host = host.clone();
        let a = a.clone();
        let af = af.clone();
        let root = root(&a);
        move || {
            let own = tools(&host, &a, af, root);
            let graph="%% tool: inspect\n%% description: explicit document inspection\n%% result: child.turn\ngraph LR\n child[\"AgentTurnNode(agent='inspector',prompt='Read the document',tools=[\"document_range\"],limits={\"max_steps\":3,\"max_usd\":0.05,\"timeout_s\":20})\"]\n";
            let call = ToolCall::new(
                "inspect",
                "run_graph",
                json!({"backend":"owned","mermaid":graph,"arguments":{},"dry_run":false})
                    .to_string(),
            );
            crate::backend::with_agent_adapters(Some(adapters), || {
                own.call_in(&call, "controller-run")
            })
        }
    });
    let answer = worker.join().unwrap();
    let out: Value = serde_json::from_str(&answer.content).unwrap();
    let seen = seen.lock().unwrap().clone();
    let mut observed = Vec::new();
    while let Ok(e) = owner_events.try_recv() {
        observed.push(e.to_json());
    }
    let evidence = json!({"out":out,"models":seen,"created":created,"foreign":foreign,"owner_events":observed,"owner_mailbox":af.mailbox(),"other_mailbox":bf.mailbox()});
    eprintln!("[delegated-created] {evidence}");
    if let Some(dir) = std::env::var_os("RAG3WEAVER_ROUTING_PROOF") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            std::path::Path::new(&dir).join(format!(
                "case-{}-{}-{}.json",
                attempt_foreign, missing, role_empty
            )),
            serde_json::to_vec_pretty(&evidence).unwrap(),
        )
        .unwrap();
    }
    evidence
}
fn returned(e: &Value) -> String {
    e["models"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["turns"].as_array().into_iter().flatten())
        .filter(|t| t["role"] == "tool")
        .map(|t| t["content"].as_str().unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n")
}
#[test]
fn a_delegated_document_read_uses_the_backend_really_created_by_its_task() {
    let e = run(None, false, false);
    let read = returned(&e);
    assert!(
        read.contains("VO-SUR-DEMANDE") && read.contains("sur demande"),
        "actual tool result from the owned backend, not a model report: {e}"
    );
    let table: Value =
        serde_json::from_str(&read).expect("the real document tool returned a structured range");
    assert!(
        table["rows"].as_array().is_some_and(|rows| {
            rows.iter().any(|r| {
                r["values"]["id"] == "VO-SUR-DEMANDE" && r["values"]["prix"] == "sur demande"
            })
        }),
        "price and identifier on the same real row: {table}"
    );
    assert!(!read.contains("FOREIGN-SECRET-NOT-OWNED"));
    assert!(e["owner_events"].as_array().unwrap().iter().any(|event| event["kind"] == "ToolCallFinished" && event["tool"] == "document_range" && event["ok"] == true && event["run"] == e["out"]["result"]["usage"]["run"]), "the task's own live feed must receive the real action even when its resource backend differs: {e}");
}
#[test]
fn a_delegated_read_refuses_an_existing_backend_of_another_real_task() {
    let e = run(Some("foreign"), false, false);
    let read = returned(&e);
    assert!(
        read.contains("not one this task created"),
        "a real scope refusal, not unexposed/unknown name/syntax: {e}"
    );
    assert!(!read.contains("FOREIGN-SECRET-NOT-OWNED"));
    assert!(
        e["out"]["result"]["trace"]
            .as_array()
            .is_some_and(|t| t.iter().any(|c| c["outcome"] == "error")),
        "scope error must stay an error in the host trace: {e}"
    );
}
#[test]
fn a_json_document_error_is_not_classified_as_a_successful_tool_call() {
    let e = run(None, true, false);
    assert_eq!(
        e["out"]["result"]["status"]["tools"]["state"], "error",
        "a finished model loop must not erase the actual tool error: {e}"
    );
    assert!(
        e["out"]["result"]["trace"].as_array().is_some_and(|t| t
            .iter()
            .any(|c| c["tool"] == "document_range" && c["outcome"] == "error")),
        "JSON error remains an error: {e}"
    );
}
#[test]
fn routing_does_not_widen_an_explicit_empty_role_tool_list() {
    let e = run(None, false, true);
    assert!(e["models"][0]["tools"].as_array().unwrap().is_empty());
    let read = returned(&e);
    assert!(!read.contains("VO-SUR-DEMANDE"));
    assert!(!read.contains("FOREIGN-SECRET-NOT-OWNED"));
}
