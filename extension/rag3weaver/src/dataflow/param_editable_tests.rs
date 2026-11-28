//! The witnesses of the lot `param-editable` (28 November 2026, the ticket of 26 November, point 5): a setting's
//! declaration may bound a number and mark the setting editable — `candidates int = 5 [1..20] editable`.

use serde_json::json;

use super::graph_tool::GraphTool;

/// A graph whose node reads the setting (a setting no node reads is refused), as a field of its script.
fn graph(param: &str) -> String {
    let name = param.split(|c: char| c.is_whitespace() || c == '=' || c == '!').next().unwrap_or("n");
    format!("%% tool: t\n%% description: a witness\n%% param: {param} -- a setting\n%% result: a.result\ngraph LR\n    a[\"RhaiNode(script='input', inputs='{name}', {name}=${name})\"]\n")
}

/// **Bounds and `editable` go to the input schema**, which the tools' validator enforces: a value out of the bounds is
/// refused, one within passes.
#[test]
fn bounds_and_editable_go_to_the_input_schema_and_are_enforced() {
    let tool = GraphTool::from_mermaid(&graph("n int = 5 [1..20] editable")).expect("the declaration loads");
    let params = tool.tool_def().parameters;
    let n = &params["properties"]["n"];
    assert_eq!((n["minimum"].as_f64(), n["maximum"].as_f64(), &n["x-editable"]), (Some(1.0), Some(20.0), &json!(true)), "{params}");
    let validator = jsonschema::validator_for(&params).unwrap();
    assert!(!validator.is_valid(&json!({ "n": 30 })), "out of the bounds, refused");
    assert!(validator.is_valid(&json!({ "n": 7 })), "within, accepted");
    let s = GraphTool::from_mermaid(&graph("s string = \"a\" editable")).unwrap().tool_def().parameters;
    assert_eq!(s["properties"]["s"]["x-editable"], json!(true), "editable on a text too");
    assert!(GraphTool::from_mermaid(&graph("f float = 0.5 [0..1]")).is_ok());
    // A JSON default in brackets is a default, not bounds.
    for default in ["p json = []", "p json = [\"a..b\"] editable"] {
        let p = GraphTool::from_mermaid(&graph(default)).unwrap_or_else(|e| panic!("« {default} » loads: {e}")).tool_def().parameters;
        assert!(p["properties"]["p"]["minimum"].is_null(), "« {default} » has no bounds: {p}");
    }
}

/// **A bound that does not hold is refused by name**: a default out of its bounds, bounds on a text, bounds upside
/// down, a bound that is not a number.
#[test]
fn bounds_that_do_not_hold_are_refused() {
    for (decl, said) in [
        ("n int = 30 [1..20]", "hors des bornes"),
        ("s string = \"a\" [1..2]", "nombre"),
        ("n int = 5 [9..1]", "à l'envers"),
        ("n int = 5 [a..b]", "n'est pas un nombre"),
    ] {
        let e = GraphTool::from_mermaid(&graph(decl)).err().map(|e| e.to_string()).unwrap_or_default();
        assert!(e.contains(said), "« {decl} » refused with « {said} »: {e}");
    }
}
