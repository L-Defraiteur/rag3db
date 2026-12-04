//! Isolated contract witnesses; no actual attachment, detection or model call.
//! The historical None producer remains on 5af16616b4; this calls the pure local producer.
//! This is not a claim that the current product already has a verified-format ingress.
use crate::tools::ToolDef;
use serde_json::{json, Value};

#[derive(Clone, Copy)]
enum VerifiedFormat { Xlsx, Unknown }
#[derive(Clone, Copy)]
enum Trigger { Attachment, TextRead }
#[derive(Debug)]
struct Hint { text: String, tool: String, arguments: Value }

// Source facts below are FIXTURES, not a received or detected attachment.
const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HANDLE: &str = "attachment:00000000000000000000000000000000";
const PATH: &str = "pieces/00000000000000000000000000000000/file-piece.xlsx";
fn occurrence() -> crate::format_hints::Occurrence<'static> {
    crate::format_hints::Occurrence { scope:"fixture-task",handle:HANDLE,path:PATH,sha256:SHA }
}
fn local(format: VerifiedFormat, trigger: Trigger, catalog: &[ToolDef]) -> Option<crate::format_hints::Hint> {
    let r=occurrence();
    // Trusted mapping fixture: the workspace reader is already permitted to read PATH.
    let def=reader();let hash=crate::format_hints::contract_sha256(&def);
    let args=json!({"path":PATH,"sha256":SHA});
    let direct=crate::format_hints::DirectRead { occurrence_handle:HANDLE,sha256:SHA,tool:"describe_document",arguments:&args,contract_sha256:&hash };
    crate::format_hints::for_occurrence(&r,"fixture-task",SHA,
        match format { VerifiedFormat::Xlsx=>crate::format_hints::FormatFact::XlsxContainer,VerifiedFormat::Unknown=>crate::format_hints::FormatFact::Other },
        match trigger { Trigger::Attachment=>crate::format_hints::Trigger::Attachment,Trigger::TextRead=>crate::format_hints::Trigger::TextRead },catalog,Some(&direct))
}
fn hint(format: VerifiedFormat, trigger: Trigger, catalog: &[ToolDef]) -> Option<Hint> {
    local(format,trigger,catalog).map(|h|Hint {text:h.text,tool:h.action.tool,arguments:h.action.arguments})
}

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
    println!("HINT_COST tool={} text_chars={} text_bytes={} arguments_bytes={} tokens=UNKNOWN",h.tool,h.text.chars().count(),h.text.len(),serde_json::to_vec(&h.arguments).unwrap().len());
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

#[test]
fn no_mapping_never_invents_a_backend_or_requires_import() {
    use crate::format_hints::*;
    let r=occurrence();
    assert!(for_occurrence(&r,"fixture-task",SHA,FormatFact::XlsxContainer,crate::format_hints::Trigger::Attachment,&[reader()],None).is_none());
    let h=for_occurrence(&r,"fixture-task",SHA,FormatFact::XlsxContainer,crate::format_hints::Trigger::Attachment,&[reader(),discovery()],None).unwrap();
    assert_eq!(h.action.tool,"backend_templates");
    assert!(h.text.contains("Aucun import ni backend n'est requis"));
    assert!(!h.action.arguments.to_string().contains("backend"));
}
#[test]
fn foreign_scope_stale_version_and_bad_reference_have_no_hint() {
    use crate::format_hints::*;
    let mut r=occurrence();let c=[reader(),discovery()];
    for (scope,sha) in [("foreign",SHA),("fixture-task","bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")] {
        assert!(for_occurrence(&r,scope,sha,FormatFact::XlsxContainer,crate::format_hints::Trigger::Attachment,&c,None).is_none());
    }
    r.path="../file.xlsx";
    assert!(for_occurrence(&r,"fixture-task",SHA,FormatFact::XlsxContainer,crate::format_hints::Trigger::TextRead,&c,None).is_none());
}
#[test]
fn schema_changes_duplicates_and_required_backend_cannot_reuse_a_binding() {
    let mut changed=reader();changed.parameters["required"]=json!(["path","sha256","backend"]);
    changed.parameters["properties"]["backend"]=json!({"type":"string","enum":["owned-fixture"]});
    // Merely creating a backend is not permission/mapping to its file source.
    assert!(hint(VerifiedFormat::Xlsx,Trigger::TextRead,&[changed.clone()]).is_none());
    let h=hint(VerifiedFormat::Xlsx,Trigger::TextRead,&[changed,discovery()]).unwrap();assert_eq!(h.tool,"backend_templates");
    assert!(hint(VerifiedFormat::Xlsx,Trigger::TextRead,&[reader(),reader()]).is_none());
    let mut denied=discovery();denied.parameters["properties"]["query"]=json!({"const":"another-query"});
    assert!(hint(VerifiedFormat::Xlsx,Trigger::Attachment,&[denied]).is_none());
}
#[test]
fn text_csv_unknown_and_raw_have_no_xlsx_advice_or_mutation() {
    use crate::format_hints::*;
    for name in ["piece.txt","piece.csv","piece.xlsx","piece.bin"] {
        let path=format!("pieces/00000000000000000000000000000000/file-{name}");
        let r=Occurrence { path:&path,..occurrence() };
        let before=(r.path.to_owned(),r.sha256.to_owned());
        // Unverified/ordinary text facts are not upgraded from a filename.
        assert!(for_occurrence(&r,"fixture-task",SHA,FormatFact::Other,crate::format_hints::Trigger::TextRead,&[reader(),discovery()],None).is_none());
        assert_eq!(before,(r.path.to_owned(),r.sha256.to_owned()));
    }
    // There is deliberately no raw trigger or I/O in this producer: raw read semantics are untouched.
}
#[test]
fn the_discovery_query_is_sourced_in_the_shipped_catalog_and_schema() {
    let doc=std::str::from_utf8(crate::builtin_templates::get("backends/donnees/README.md").unwrap()).unwrap();
    assert!(doc.contains("classeur"));
    let h=hint(VerifiedFormat::Xlsx,Trigger::TextRead,&[discovery()]).unwrap();
    assert_eq!(h.arguments["query"],"classeur");check_action(&h,&[discovery()]);
}
