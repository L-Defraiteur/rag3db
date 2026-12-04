use super::*;
use crate::llm::{CallbackLlm, MockLlm};
use crate::tools::ToolDef;
use std::sync::{Arc, Mutex};
fn discovery() -> ToolDef {
    ToolDef {
        name: "backend_templates".into(),
        description: "fixture of the actually supplied discovery contract".into(),
        parameters: json!({"type":"object","properties":{"query":{"type":"string"}},"additionalProperties":false}),
    }
}
#[test]
fn actual_adapter_recomputes_choices_revocation_and_version_without_persisting_notice() {
    let d = tempfile::tempdir().unwrap();
    let w = d.path().join("workspace");
    std::fs::create_dir(&w).unwrap();
    let files = TeammateFiles::new(d.path().join("task"), "A");
    std::fs::create_dir(&files.dir).unwrap();
    let store = Store::open(&files, &w, 4096).unwrap();
    let r = store
        .put(
            "piece.xlsx",
            include_bytes!("../../tests/fixtures/attachment-reception/synthetic.xlsx"),
        )
        .unwrap();
    files
        .append_with(
            "lucie",
            "request",
            None,
            "observe",
            &json!({"attachments":[r]}),
        )
        .unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let capture = seen.clone();
    let model = CallbackLlm::new("capture", 32768, move |turns, opts, sink| {
        capture.lock().unwrap().push(
            turns
                .iter()
                .filter(|t| {
                    t.metadata
                        .as_ref()
                        .is_some_and(|m| m["kind"] == "attachment_format_hint")
                })
                .count(),
        );
        MockLlm::new("captured").generate(turns, opts, sink)
    });
    let advice = ArrivalAdvice::for_step(
        &model,
        files,
        w.clone(),
        4096,
        crate::code_tools::RootPolicy::under([w.clone()]),
    )
    .unwrap();
    let turns = vec![Turn::user("observe")];
    let mut opts = GenOptions::default();
    opts.tools = vec![
        discovery(),
        ToolDef {
            name: "read_file".into(),
            description: "authorized reader fixture".into(),
            parameters: json!({"type":"object"}),
        },
    ];
    let mut sink = crate::llm::StringSink::default();
    advice.generate(&turns, &opts, &mut sink).unwrap();
    opts.tools.clear();
    advice.generate(&turns, &opts, &mut sink).unwrap();
    opts.tools = vec![
        discovery(),
        ToolDef {
            name: "read_file".into(),
            description: "authorized reader fixture".into(),
            parameters: json!({"type":"object"}),
        },
    ];
    opts.tool_choice = ToolChoice::None;
    advice.generate(&turns, &opts, &mut sink).unwrap();
    opts.tool_choice = ToolChoice::Function("read_file".into());
    advice.generate(&turns, &opts, &mut sink).unwrap();
    opts.tool_choice = ToolChoice::Function("backend_templates".into());
    advice.generate(&turns, &opts, &mut sink).unwrap();
    opts.tool_choice = ToolChoice::Required;
    advice.generate(&turns, &opts, &mut sink).unwrap();
    std::fs::write(w.join(&r.path), b"changed").unwrap();
    advice.generate(&turns, &opts, &mut sink).unwrap();
    assert_eq!(*seen.lock().unwrap(), vec![1, 0, 0, 0, 1, 1, 0]);
    assert_eq!(turns.len(), 1);
    assert!(turns[0].metadata.is_none());
}
#[test]
fn no_receipt_means_no_store_and_no_state_creation() {
    let d = tempfile::tempdir().unwrap();
    let w = d.path().join("workspace");
    std::fs::create_dir(&w).unwrap();
    let files = TeammateFiles::new(d.path().join("task"), "A");
    let m = MockLlm::new("unused");
    assert!(ArrivalAdvice::for_step(
        &m,
        files,
        w.clone(),
        4096,
        crate::code_tools::RootPolicy::under([w.clone()])
    )
    .is_none());
    assert!(!w.join("pieces").exists());
    assert!(!d.path().join("task/attachment-records-private").exists());
}

#[test]
fn denied_roots_do_not_probe_or_create_state_even_with_discovery_offered() {
    let d = tempfile::tempdir().unwrap();
    let w = d.path().join("workspace");
    std::fs::create_dir(&w).unwrap();
    let files = TeammateFiles::new(d.path().join("task"), "A");
    std::fs::create_dir(&files.dir).unwrap();
    let store = Store::open(&files, &w, 4096).unwrap();
    let r = store
        .put(
            "piece.xlsx",
            include_bytes!("../../tests/fixtures/attachment-reception/synthetic.xlsx"),
        )
        .unwrap();
    files
        .append_with(
            "lucie",
            "request",
            None,
            "observe",
            &json!({"attachments":[r]}),
        )
        .unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let out = seen.clone();
    let m = CallbackLlm::new("capture", 32768, move |turns, opts, sink| {
        out.lock().unwrap().push(turns.len());
        MockLlm::new("plain").generate(turns, opts, sink)
    });
    let advice =
        ArrivalAdvice::for_step(&m, files, w, 4096, crate::code_tools::RootPolicy::closed())
            .unwrap();
    let mut opts = GenOptions::default();
    opts.tools = vec![
        discovery(),
        ToolDef {
            name: "read_file".into(),
            description: String::new(),
            parameters: json!({"type":"object"}),
        },
    ];
    advice
        .generate(
            &[Turn::user("observe")],
            &opts,
            &mut crate::llm::StringSink::default(),
        )
        .unwrap();
    assert_eq!(*seen.lock().unwrap(), vec![1]);
}

#[test]
fn actual_agent_refresh_does_not_advise_a_tool_revoked_by_its_own_guard() {
    use crate::agent::{Agent, AgentLimits, ToolBox};
    use crate::llm::ToolCall;
    use std::sync::atomic::{AtomicBool, Ordering};
    struct GuardBox {
        revoked: AtomicBool,
    }
    impl ToolBox for GuardBox {
        fn tool_defs(&self) -> Vec<ToolDef> {
            if self.revoked.load(Ordering::SeqCst) {
                Vec::new()
            } else {
                vec![
                    discovery(),
                    ToolDef {
                        name: "read_file".into(),
                        description: "fixture read capability".into(),
                        parameters: json!({"type":"object"}),
                    },
                ]
            }
        }
        fn call(&self, call: &ToolCall) -> Turn {
            let content = if self.revoked.swap(true, Ordering::SeqCst) {
                json!({"ok":false,"error":"not offered after revocation"})
            } else {
                json!({"ok":true,"catalog_revoked":true})
            };
            Turn::tool_result(&call.id, &call.name, content.to_string())
        }
    }
    let d = tempfile::tempdir().unwrap();
    let w = d.path().join("workspace");
    std::fs::create_dir(&w).unwrap();
    let files = TeammateFiles::new(d.path().join("task"), "A");
    std::fs::create_dir(&files.dir).unwrap();
    let store = Store::open(&files, &w, 4096).unwrap();
    let r = store
        .put(
            "piece.xlsx",
            include_bytes!("../../tests/fixtures/attachment-reception/synthetic.xlsx"),
        )
        .unwrap();
    files
        .append_with(
            "lucie",
            "request",
            None,
            "observe",
            &json!({"attachments":[r]}),
        )
        .unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let out = seen.clone();
    let model = CallbackLlm::new("capture-revocation", 32768, move |turns, opts, sink| {
        let n = out.lock().unwrap().len();
        out.lock().unwrap().push(json!({"tools":opts.tools.iter().map(|d|d.name.clone()).collect::<Vec<_>>(),"notices":turns.iter().filter(|t|t.metadata.as_ref().is_some_and(|m|m["kind"]=="attachment_format_hint")).count()}));
        if n == 0 {
            MockLlm::new("")
                .with_tool_calls(vec![("read_file", "{}")])
                .generate(turns, opts, sink)
        } else {
            MockLlm::new("captured").generate(turns, opts, sink)
        }
    });
    let advice = ArrivalAdvice::for_step(
        &model,
        files,
        w.clone(),
        4096,
        crate::code_tools::RootPolicy::under([w]),
    )
    .unwrap();
    let guard = GuardBox {
        revoked: AtomicBool::new(false),
    };
    Agent::new(&advice, &guard)
        .with_limits(AgentLimits {
            max_iterations: 3,
            ..Default::default()
        })
        .run(
            &mut vec![Turn::user("observe")],
            &mut crate::llm::StringSink::default(),
        )
        .unwrap();
    let capture = seen.lock().unwrap().clone();
    let refused = guard.call(&ToolCall::new("check", "backend_templates", "{}"));
    let observed = json!({"generations":capture,"guard_catalog":guard.tool_defs().iter().map(|d|d.name.clone()).collect::<Vec<_>>(),"guard_refusal":refused.content});
    let root =
        PathBuf::from(std::env::var("RAG3WEAVER_ARRIVAL_HINT_PROOF").expect("external proof root"));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("actual-agent-revocation.json"),
        serde_json::to_vec_pretty(&observed).unwrap(),
    )
    .unwrap();
    println!("[actual-revocation] {observed}");
    assert_eq!(capture.len(), 2);
    assert!(guard.tool_defs().is_empty());
    assert!(
        capture[1]["tools"].as_array().unwrap().is_empty(),
        "actual Agent still advertises revoked tools: {observed}"
    );
    assert_eq!(
        capture[1]["notices"], 0,
        "revoked capability must not be advised: {observed}"
    );
}

#[cfg(target_os="linux")]
#[test]
fn a_direct_reader_hint_tracks_effective_choices_revocation_collision_and_selected_source() {
    assert!(crate::workspace_documents::available());
    let d=tempfile::tempdir().unwrap();
    let workspace=d.path().join("workspace"); std::fs::create_dir(&workspace).unwrap();
    let files=TeammateFiles::new(d.path().join("task"),"A");std::fs::create_dir(&files.dir).unwrap();
    let store=Store::open(&files,&workspace,4096).unwrap();
    let reference=store.put("piece.xlsx",include_bytes!("../../tests/fixtures/attachment-reception/synthetic.xlsx")).unwrap();
    files.append_with("lucie","request",None,"observe",&json!({"attachments":[reference]})).unwrap();
    let seen=Arc::new(Mutex::new(Vec::new()));let capture=seen.clone();
    let model=CallbackLlm::new("direct-controls",32768,move |turns,opts,sink| {
        capture.lock().unwrap().push(turns.iter().filter(|t|t.metadata.as_ref().is_some_and(|m|m["kind"]=="attachment_format_hint")).count());
        MockLlm::new("captured").generate(turns,opts,sink)
    });
    let source=Arc::new(crate::code_tools::WorkingTree::new(&workspace));
    let advice=ArrivalAdvice::for_step(&model,files.clone(),workspace.clone(),4096,crate::code_tools::RootPolicy::under([workspace.clone()])).unwrap().with_source(Some(source));
    let definition=crate::workspace_documents::definition();
    let reader=ToolDef{name:"read_document".into(),description:definition["description"].as_str().unwrap().into(),parameters:definition["inputSchema"].clone()};
    let read_file=ToolDef{name:"read_file".into(),description:"read grant".into(),parameters:json!({"type":"object"})};
    let mut opts=GenOptions::default();opts.tools=vec![read_file.clone(),reader.clone()];
    let turns=vec![Turn::user("observe")];let mut sink=crate::llm::StringSink::default();
    advice.generate(&turns,&opts,&mut sink).unwrap(); // actual direct offer
    opts.tool_choice=ToolChoice::None;advice.generate(&turns,&opts,&mut sink).unwrap();
    opts.tool_choice=ToolChoice::Function("read_document".into());advice.generate(&turns,&opts,&mut sink).unwrap();
    opts.tool_choice=ToolChoice::Function("read_file".into());advice.generate(&turns,&opts,&mut sink).unwrap();
    opts.tool_choice=ToolChoice::Auto;opts.tools=vec![read_file.clone()];advice.generate(&turns,&opts,&mut sink).unwrap(); // revoked
    opts.tools=vec![read_file.clone(),reader.clone(),reader.clone()];advice.generate(&turns,&opts,&mut sink).unwrap(); // collision
    let mut replaced=reader.clone();replaced.parameters["required"]=json!(["path","unknown"]);
    opts.tools=vec![read_file.clone(),replaced];advice.generate(&turns,&opts,&mut sink).unwrap();
    opts.tools=vec![read_file,reader];
    let other=d.path().join("other");std::fs::create_dir_all(other.join(std::path::Path::new(&reference.path).parent().unwrap())).unwrap();std::fs::write(other.join(&reference.path),b"different source").unwrap();
    let foreign=ArrivalAdvice::for_step(&model,files,workspace.clone(),4096,crate::code_tools::RootPolicy::under([workspace])).unwrap().with_source(Some(Arc::new(crate::code_tools::WorkingTree::new(other))));
    foreign.generate(&turns,&opts,&mut sink).unwrap();
    assert_eq!(*seen.lock().unwrap(),vec![1,0,1,0,0,0,0,0],"never advise a missing, replaced or differently sourced tool");
    assert!(turns.iter().all(|t|t.metadata.is_none()),"advice must remain ephemeral");
}
