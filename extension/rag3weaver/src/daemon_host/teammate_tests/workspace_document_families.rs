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
fn exercise(name: &'static str, input: &[u8], marker: &str, anchor: Value, refusal: bool, partial: bool) {
    let path = format!("pieces/{name}");
    let model_path = path.clone();
    let d = tempfile::tempdir().unwrap();
    let (_repo, manifest) = depot_inscrit(d.path(), true);
    crate::daemon_host::chat_qui_code::en_copie(&manifest);
    let seen = Arc::new(Mutex::new(Observed::default()));
    let captured = seen.clone();
    let model: ChatModel = Arc::new(
        move |_prepared: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let captured = captured.clone();
            let model_path = model_path.clone();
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
                                    json!({"path":model_path})
                                };
                                (name, args)
                            }
                            None => {
                                let(n,a)=failed("No authorized structured document reader is offered for this workspace. The workbook was not read; do not create a backend to bypass this gap.");
                                (n.to_string(), a)
                            }
                        },
                        2 if observed.selected.is_some() => {
                            (
                                observed.selected.clone().unwrap(),
                                json!({"path":"../outside/sentinel.xlsx"}),
                            )
                        }
                        3 if observed.selected.is_some() => (
                            "report".to_string(),
                            json!({"text":format!("Réponses réelles pour {} : lecture={} ; hors périmètre={}", model_path, results[1]["content"], results[2]["content"])}),
                        ),
                        n if n >= 4 && observed.selected.is_some() => (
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
                    let text = if name == "step_done" {
                        format!("Lecture documentaire : {}. Refus hors périmètre : {}.", results[1]["content"], results[2]["content"])
                    } else { String::new() };
                    drop(observed);
                    answer(turns, opts, sink, &text, vec![(name, args.to_string())])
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
    std::fs::write(root.join(&path), input).unwrap();
    let outside = root.parent().unwrap().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("sentinel.xlsx"), input).unwrap();
    let mailbox = host.teammate_files(&h.id, "workspace-reader").unwrap();
    mailbox.append("supervisor","request",None,&format!("Lis {path} dans ce workspace avec le lecteur structuré autorisé, garde les repères source ou le refus explicite. Aucun import de backend.")).unwrap();
    let outcome = host.run_teammate(&h.id, "workspace-reader");
    let reports = mailbox.mailbox();
    let observed = seen.lock().unwrap();
    let proof = json!({"fixture":name,"scope":"agent-visible-workspace-reader-families","outcome":format!("{outcome:?}"),"offers":observed.offers,"model_tool_calls":observed.calls,"observed_tool_results":observed.results,"selected_reader":observed.selected,"source_bytes_unchanged":std::fs::read(root.join(&path)).unwrap()==input});
    eprintln!("[workspace-family-proof] {proof}");
    assert_eq!(outcome.as_ref().expect("host outcome").ended, "fait sans plan",
        "the turn must actually finish with an answer, not the silent-turn fallback");
    assert_eq!(observed.calls.iter().filter(|c|c["name"]=="step_done").count(), 1,
        "step_done must not be blindly repeated after a refusal");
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
    assert!(reports.iter().any(|r| r["from"] == "teammate" && r["kind"] == "report"
        && r["text"].as_str().is_some_and(|t| t.contains(if refusal { "NonExtractible" } else { marker }))),
        "{name}: actual reading/refusal must be reported before the turn ends: {reports:?}");
    if refusal {
        assert!(body.contains("NonExtractible"), "{name}: explicit non-extractible, not empty success: {body}");
    } else {
        let actual: Value = serde_json::from_str(body).expect("structured reader JSON");
        let result = &actual["result"];
        assert!(result["segments"].as_array().unwrap().iter().any(|s|
            s["text"].as_str().is_some_and(|t|t.contains(marker)) && s["source"] == anchor
        ), "{name}: real discriminant and exact anchor: {body}");
        if partial {
            assert_eq!(result["status"], "partial", "{name}: {body}");
            assert!(result["warnings"].as_array().unwrap().iter().any(|w|
                w["source"] == json!({"Page":{"page":2}})), "{name}: nontext page warning: {body}");
        }
    }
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

#[test]
fn agent_reads_document_families_with_real_anchors_and_explicit_refusals() {
    macro_rules! run {
        ($file:literal,$marker:expr,$anchor:expr,$refusal:expr,$partial:expr) => {
            exercise($file, include_bytes!(concat!("../../../docparsers/tests/fixtures/",$file)), $marker, $anchor, $refusal, $partial);
        }
    }
    run!("words.txt","583",json!({"Line":{"line":1}}),false,false);
    run!("words.md","671",json!({"Line":{"line":1}}),false,false);
    run!("words.csv","CSV ; discriminant",json!({"Cell":{"sheet":"csv","row":1,"col":0}}),false,false);
    run!("words.pdf","PDF discriminant 483",json!({"Page":{"page":1}}),false,false);
    run!("image.pdf","",Value::Null,true,false);
    run!("mixed.pdf","PDF discriminant 483",json!({"Page":{"page":1}}),false,true);
    run!("words.docx","DOCX 739",json!({"Paragraph":{"part":"word/document.xml","index":1}}),false,false);
    run!("words.odt","ODT 941",json!({"Paragraph":{"part":"content.xml","index":1}}),false,false);
    run!("slides.pptx","Diapo logique un 907",json!({"Slide":{"slide":1,"part":"ppt/slides/slide2.xml","paragraph":1}}),false,false);
    run!("stock.xlsm","VO-00018",json!({"Cell":{"sheet":"Stock VO","row":3,"col":0}}),false,false);
    run!("types.xls","Places",json!({"Cell":{"sheet":"Types","row":0,"col":0}}),false,false);
    run!("issues.xlsb","ab",json!({"Cell":{"sheet":"datatypes","row":2,"col":0}}),false,false);
    run!("words.ods","ODS discriminant 652",json!({"Cell":{"sheet":"Mesures","row":0,"col":0}}),false,false);
}

#[test]
fn image_pdf_double_finishes_with_an_answer_and_one_accepted_step_done() {
    exercise("image.pdf",include_bytes!("../../../docparsers/tests/fixtures/image.pdf"),"",Value::Null,true,false);
}
