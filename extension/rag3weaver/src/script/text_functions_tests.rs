//! The witnesses of the scripts' text functions, each by a real `RhaiNode` in a declared graph.

use std::sync::Arc;

use serde_json::{json, Value};

use crate::dataflow::graph_tool::{execute_definition, GraphTool, NodeTypePolicy};
use crate::dataflow::{NodeRegistry, ServiceRegistry};

/// What `script` gives on `input`, run by a `RhaiNode` fed by a `ValueNode`. Strings in the script are written
/// between backticks (Rhai's raw strings), so that a pattern keeps its backslashes.
pub(crate) fn script_on(input: Value, script: &str) -> Result<Value, String> {
    let mut r = NodeRegistry::new();
    crate::dataflow::node_factories::register_builtins(&mut r);
    let mmd = format!(
        "%% tool: t\n%% description: a witness\n%% result: read.result\ngraph LR\n    n[\"ValueNode(type='Any', value={input})\"]\n    read[\"RhaiNode(script='{script}')\"]\n    n -->|value:value| read\n"
    );
    let tool = GraphTool::from_mermaid(&mmd).and_then(|t| t.bind(&r)).map_err(|e| e.to_string())?;
    let def = tool.instantiate(&json!({})).map_err(|e| e.to_string())?;
    let out = execute_definition(&def, &r, Arc::new(ServiceRegistry::new()), &NodeTypePolicy::All, tool.result()).map_err(|e| e.to_string())?;
    serde_json::from_str(&out).map_err(|e| e.to_string())
}

/// **Unicode forms, accents, case and splitting**: a composed letter decomposes, accents leave, case follows Unicode,
/// a text splits on several separators, single characters or words.
#[test]
fn a_script_normalizes_strips_accents_changes_case_and_splits_on_several_separators() {
    let out = script_on(
        json!({ "e": "é", "model": "Électrique Zoé", "colours": "rouge, bleu;vert / noir", "range": "10 à 15" }),
        "#{ nfd: normalize(input.e, `NFD`).len(), nfc: normalize(normalize(input.e, `NFD`), `NFC`).len(), plain: strip_accents(input.model), lower: to_lower(`ÉLECTRIQUE`), colours: split_any(input.colours, `,;/`), range: split_any(input.range, [`à`, `-`]) }",
    )
    .expect("the script runs");
    assert_eq!(out["nfd"], json!(2), "é decomposes into a letter and its accent");
    assert_eq!(out["nfc"], json!(1), "and composes back");
    assert_eq!(out["plain"], json!("Electrique Zoe"));
    assert_eq!(out["lower"], json!("électrique"), "Rhai's own case, full Unicode");
    assert_eq!(out["colours"], json!(["rouge", "bleu", "vert", "noir"]), "trimmed, no empty piece");
    assert_eq!(out["range"], json!(["10", "15"]), "on words too");
}

/// **Regular expressions**: whether a text matches, every match, the groups of the first, a replacement; a pattern
/// that does not compile is refused by its message.
#[test]
fn a_script_matches_finds_captures_and_replaces_by_regular_expressions() {
    let out = script_on(
        json!({ "prices": "12 500 € et 9 990 €", "car": "Clio V 2019" }),
        // The groups of the replacement between double quotes: between backticks, ${2} is Rhai's interpolation.
        r#"#{ matches: regex_is_match(input.car, `\d{4}$`), all: regex_find_all(input.prices, `\d[\d ]*\d`), groups: regex_captures(input.car, `^(\w+) (\w+) (\d{4})$`), none: regex_captures(input.car, `^\d+$`), swapped: regex_replace(input.car, `^(\w+) (\w+)`, "${2} ${1}") }"#,
    )
    .expect("the script runs");
    assert_eq!(out["matches"], json!(true));
    assert_eq!(out["all"], json!(["12 500", "9 990"]));
    assert_eq!(out["groups"], json!(["Clio", "V", "2019"]), "the groups of the first match");
    assert_eq!(out["none"], Value::Null, "no match, nothing");
    assert_eq!(out["swapped"], json!("V Clio 2019"));
    let e = script_on(json!({}), "regex_is_match(`a`, `(`)").expect_err("an unclosed group");
    assert!(e.contains("regex") || e.contains("regular expression"), "{e}");
}

/// **A group written `$2` in a tool sheet is answered with the form that passes**: the error proposes `${2}`, and the
/// schema of `RhaiNode` says it before anyone writes it.
#[test]
fn a_group_written_dollar_digit_in_a_tool_sheet_is_answered_with_the_form_that_passes() {
    let e = script_on(json!({}), "regex_replace(`ab`, `(a)(b)`, `$2$1`)").expect_err("$2 is read as a variable of the tool");
    assert!(e.contains("$2") && e.contains("${2}"), "the error proposes the form that passes: {e}");
    let mut r = NodeRegistry::new();
    crate::dataflow::node_factories::register_builtins(&mut r);
    let schema = r.schema_for("RhaiNode", &json!({})).expect("RhaiNode's schema");
    assert!(schema.description.contains("${2}") && schema.description.contains("regex_replace"), "{}", schema.description);
}
