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
