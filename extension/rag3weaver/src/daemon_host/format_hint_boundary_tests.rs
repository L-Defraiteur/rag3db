//! Isolated contract witnesses; no actual attachment, detection or model call.
//! The producer is deliberately absent (None) in this published red baseline.
//! This is not a claim that the current product already has a verified-format ingress.
use crate::tools::ToolDef;
use serde_json::{json, Value};

#[derive(Clone, Copy)]
enum VerifiedFormat { Xlsx, Unknown }
#[derive(Clone, Copy)]
enum Trigger { Attachment, TextRead }
#[derive(Debug)]
struct Hint { text: String, tool: String, arguments: Value }

// Contract seam only. No production call site; implementation awaits the first red.
fn hint(_format: VerifiedFormat, _trigger: Trigger, _catalog: &[ToolDef]) -> Option<Hint> { None }

fn reader() -> ToolDef {
    let d = crate::document_views::definitions().into_iter()
        .find(|d| d["name"] == crate::document_views::DESCRIBE).unwrap();
    ToolDef { name:d["name"].as_str().unwrap().into(),
        description:d["description"].as_str().unwrap().into(), parameters:d["inputSchema"].clone() }
}
fn discovery() -> ToolDef { super::backend_templates_tool_def() }
fn check_action(h: &Hint, catalog: &[ToolDef]) {
    let d = catalog.iter().find(|d|d.name==h.tool).expect("must be actually offered");
    let v = jsonschema::validator_for(&d.parameters).unwrap();
    assert!(v.is_valid(&h.arguments), "{} : {}",h.tool,h.arguments);
    assert!(h.text.chars().count()<=512);
    assert!(!h.text.contains("PK\u{3}\u{4}"));
}

#[test]
fn a_parent_verified_attachment_has_a_short_action_from_the_offered_schema() {
    let catalog=vec![reader(),discovery()];
    let h=hint(VerifiedFormat::Xlsx,Trigger::Attachment,&catalog)
        .expect("verified XLSX + final parent catalog must produce a bounded hint");
    check_action(&h,&catalog);
    assert_eq!(h.tool,"describe_document");
    assert!(h.text.contains("XLSX"));
}
#[test]
fn text_read_and_attachment_are_independent_triggers() {
    let catalog=vec![reader()];
    let h=hint(VerifiedFormat::Xlsx,Trigger::TextRead,&catalog).expect("text refusal must explain structured format");
    check_action(&h,&catalog);
    assert!(h.text.contains("XLSX"));
}
#[test]
fn discovery_is_not_announced_as_an_already_callable_reader() {
    let catalog=vec![discovery()];
    let h=hint(VerifiedFormat::Xlsx,Trigger::TextRead,&catalog).expect("offered public discovery");
    check_action(&h,&catalog);assert_eq!(h.tool,"backend_templates");
    assert_eq!(h.arguments,json!({"query":"classeur"}));
    assert!(!h.text.contains("describe_document"));
}
#[test]
fn child_selection_and_explicit_empty_do_not_leak_the_parent_reader() {
    let parent=vec![reader(),discovery()];
    let names=parent.iter().map(|d|d.name.clone()).collect::<Vec<_>>();
    let role=vec!["backend_templates".to_string()];
    let allowed=crate::dataflow::agent_turn_node::selected_tools(&names,None,Some(&role));
    let child=parent.into_iter().filter(|d|allowed.contains(&d.name)).collect::<Vec<_>>();
    let h=hint(VerifiedFormat::Xlsx,Trigger::Attachment,&child).expect("discovery-only child");
    check_action(&h,&child);assert_eq!(h.tool,"backend_templates");
    let empty=crate::dataflow::agent_turn_node::selected_tools(&names,Some(&[]),Some(&role));
    assert!(empty.is_empty());
    assert!(hint(VerifiedFormat::Xlsx,Trigger::TextRead,&[]).is_none());
}
#[test]
fn unknown_or_missing_rights_produce_no_action() {
    assert!(hint(VerifiedFormat::Unknown,Trigger::Attachment,&[reader(),discovery()]).is_none());
    assert!(hint(VerifiedFormat::Xlsx,Trigger::TextRead,&[]).is_none());
}
#[test]
fn recomposition_after_creation_and_revocation_uses_the_current_catalog() {
    let old=vec![discovery()];
    let before=hint(VerifiedFormat::Xlsx,Trigger::TextRead,&old).expect("discovery first");
    assert_eq!(before.tool,"backend_templates");
    let after=vec![reader(),discovery()];
    let h=hint(VerifiedFormat::Xlsx,Trigger::TextRead,&after).expect("reader newly offered");
    check_action(&h,&after);assert_eq!(h.tool,"describe_document");
    let revoked=vec![discovery()];
    let h=hint(VerifiedFormat::Xlsx,Trigger::TextRead,&revoked).expect("reader revoked");
    check_action(&h,&revoked);assert_eq!(h.tool,"backend_templates");
}
