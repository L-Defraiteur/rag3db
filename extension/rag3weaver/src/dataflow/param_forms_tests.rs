//! The witnesses of the lot `param-required-with-default` (28 November 2026, the ticket of 26 November, point 9): a
//! setting is optional with its value or required without one; required and given a default at once means nothing,
//! and the load refuses it, saying so.

use super::graph_tool::GraphTool;

fn graph(param: &str) -> String {
    format!("%% tool: t\n%% description: a witness\n%% param: {param} -- a setting\n%% result: a.result\ngraph LR\n    a[\"RhaiNode(script='input', value=$n)\"]\n")
}

/// **The three forms load; required with a default is refused, naming the setting and what to remove.**
#[test]
fn a_setting_required_and_given_a_default_is_refused() {
    // `n int` (optional, no default) is refused when `$n` is substituted in a node, as here: the ticket of 26 November
    // says otherwise; said to the orchestration, not changed in this lot.
    for ok in ["n int = 5", "n int!", "n! int"] {
        assert!(GraphTool::from_mermaid(&graph(ok)).is_ok(), "« {ok} » loads: {:?}", GraphTool::from_mermaid(&graph(ok)).err());
    }
    for bad in ["n int! = 5", "n! int = 5"] {
        let e = GraphTool::from_mermaid(&graph(bad)).err().map(|e| e.to_string()).unwrap_or_default();
        assert!(e.contains("'n'") && e.contains("!") && e.contains("="), "« {bad} » refused, naming n and both marks: {e}");
    }
}
