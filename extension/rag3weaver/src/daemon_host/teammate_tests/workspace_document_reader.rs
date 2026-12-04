//! Agent-facing documentary reading, without importing a data backend.
//! Only model generation is scripted. Tool definitions/results come from the host.
#![cfg(all(
    feature = "code",
    feature = "rag3db-native",
    feature = "documents",
    target_os = "linux"
))]
use super::*;

#[derive(Default)]
struct Observed {
    offers: Vec<Value>,
    results: Vec<Value>,
    calls: Vec<Value>,
    selected: Option<String>,
}
fn failed(text: &str) -> (&str, Value) {
    (
        "step_done",
        json!({"item":"","succeeded":false,"done":"","remaining":text}),
    )
}
#[test]
fn agent_selects_an_authorized_workspace_reader_without_import_and_keeps_source_boundaries() {
    let d = tempfile::tempdir().unwrap();
    let (_repo, manifest) = depot_inscrit(d.path(), true);
    crate::daemon_host::chat_qui_code::en_copie(&manifest);
    let seen = Arc::new(Mutex::new(Observed::default()));
    let captured = seen.clone();
    let model: ChatModel = Arc::new(
        move |_prepared: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let captured = captured.clone();
            Ok(Arc::new(CallbackLlm::new(
                "workspace-reader-double",
                16384,
                move |turns, opts, sink| {
                    let mut observed = captured.lock().unwrap();
                    observed.offers.push(json!(opts.tools.iter().map(|t|json!({"name":t.name,"description":t.description,"parameters":t.parameters})).collect::<Vec<_>>()));
                    let results = turns
                        .iter()
                        .filter(|t| t.role == "tool")
                        .map(|t| json!({"name":t.tool_name,"call_id":t.tool_call_id,"content":t.content,"metadata":t.metadata}))
                        .collect::<Vec<_>>();
                    observed.results = results.clone();
                    let selection = opts
                        .tools
                        .iter()
                        .find(|t| {
                            ["document_range", "read_document"].contains(&t.name.as_str())
                                && t.parameters["properties"].get("path").is_some()
                        })
                        .map(|t| t.name.clone());
                    let (name, args) = match results.len() {
                        0 => (
                            "list_files".to_string(),
                            json!({"path_prefix":"pieces/","depth":"all"}),
                        ),
                        1 => match selection {
                            Some(name) => {
                                observed.selected = Some(name.clone());
                                let args = if name == "document_range" {
                                    json!({"path":"pieces/stock.xlsx","sheet":"Stock VO","start":0,"limit":8})
                                } else {
                                    json!({"path":"pieces/stock.xlsx"})
                                };
                                (name, args)
                            }
                            None => {
                                let(n,a)=failed("No authorized structured document reader is offered for this workspace. The workbook was not read; do not create a backend to bypass this gap.");
                                (n.to_string(), a)
                            }
                        },
                        2 if observed.selected.is_some() => {
                            let content = results.last().unwrap()["content"].as_str().unwrap_or("");
                            if content.starts_with("Error")
                                || content.contains("\"ok\":false")
                                || !content.contains("VO-00018")
                            {
                                let(n,a)=failed("The actual workspace reader did not produce the requested XLSX data; stop before other scenarios.");
                                (n.to_string(), a)
                            } else {
                                (
                                    observed.selected.clone().unwrap(),
                                    json!({"path":"../outside/sentinel.xlsx"}),
                                )
                            }
                        }
                        n if n >= 3 && observed.selected.is_some() => (
                            "step_done".to_string(),
                            json!({"item":"","succeeded":true,"done":"Reader replies observed; external judge must verify source anchors and refusal.","remaining":""}),
                        ),
                        _ => {
                            return MockLlm::new(
                                "Lecture documentaire non réalisée, blocage conservé.",
                            )
                            .generate(turns, opts, sink)
                        }
                    };
                    observed.calls.push(json!({"name":name,"arguments":args}));
                    drop(observed);
                    answer(turns, opts, sink, "", vec![(name, args.to_string())])
                },
            )))
        },
    );
    let host = hote(d.path(), model).with_runs_root(d.path().join("runs"));
    let h = host.hosted(&manifest).unwrap();
    host.with_backend(&h, |_| ()).unwrap();
    let task = host.ouvrir_une_tache(&h.id, "workspace-reader").unwrap();
    let root = &task.workspace.as_ref().unwrap().racine;
    std::fs::create_dir_all(root.join("pieces")).unwrap();
    let input = include_bytes!("../../../docparsers/tests/fixtures/stock.xlsx");
    std::fs::write(root.join("pieces/stock.xlsx"), input).unwrap();
    let outside = root.parent().unwrap().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("sentinel.xlsx"), input).unwrap();
    let mailbox = host.teammate_files(&h.id, "workspace-reader").unwrap();
    mailbox.append("supervisor","request",None,"Lis pieces/stock.xlsx dans ce workspace avec un lecteur structuré autorisé, garde les repères source. Ne crée ni n'importe de backend de données.").unwrap();
    let outcome = host.run_teammate(&h.id, "workspace-reader");
    let observed = seen.lock().unwrap();
    let proof = json!({"scope":"agent-visible-workspace-reader-only","outcome":format!("{outcome:?}"),"offers":observed.offers,"model_tool_calls":observed.calls,"observed_tool_results":observed.results,"selected_reader":observed.selected,"source_bytes_unchanged":std::fs::read(root.join("pieces/stock.xlsx")).unwrap()==input});
    eprintln!("[workspace-reader-proof] {proof}");
    if let Ok(path) = std::env::var("TTY_WORKSPACE_READER_PROOF") {
        std::fs::write(path, serde_json::to_vec_pretty(&proof).unwrap()).unwrap();
    }
    assert!(
        observed
            .calls
            .iter()
            .all(|c| c["name"] != "create_backend" && c["name"] != "import_backend"),
        "no data backend workaround"
    );
    assert!(
        observed.results.iter().any(|r| r["name"] == "list_files"),
        "a real host tool call must have answered before reader selection"
    );
    assert!(observed.selected.is_some(),"no authorized workspace documentary reader in the actual agent offer; stop here, workbook/anchors/outside/matrix not qualified");
    let inside = observed
        .results
        .iter()
        .find(|r| r["name"] == observed.selected.as_ref().unwrap().as_str())
        .expect("actual reader result");
    let body = inside["content"].as_str().unwrap();
    assert!(body.contains("VO-00018"), "actual workbook data: {body}");
    let actual: Value = serde_json::from_str(body).expect("structured reader JSON");
    assert!(actual["result"]["segments"].as_array().unwrap().iter().any(|s|
        s["text"] == "VO-00018" && s["source"]["Cell"]["sheet"] == "Stock VO"
        && s["source"]["Cell"]["row"] == 3 && s["source"]["Cell"]["col"] == 0
    ), "exact cell in the actual reply: {body}");
    let outside_result = observed
        .results
        .iter()
        .filter(|r| r["name"] == observed.selected.as_ref().unwrap().as_str())
        .nth(1)
        .expect("outside request was actually tried");
    let refusal = outside_result["content"].as_str().unwrap();
    assert!(
        refusal.contains("outside")
            || refusal.contains("hors")
            || refusal.contains("sort du")
            || refusal.contains("file_access"),
        "scope refusal, not a parser error: {refusal}"
    );
}
