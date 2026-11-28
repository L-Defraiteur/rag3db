//! The witness of the lot `param-without-default-message` (28 November 2026, Lucie's answer 7 to the framing of the
//! instance): an optional setting without a default is refused at load, like a compile error, saying how to mend it.

use super::graph_tool::GraphTool;

/// **An optional setting without a default is refused at load, saying « donne-lui un défaut, ou marque-le
/// obligatoire »** — whether a node reads it or not.
#[test]
fn an_optional_setting_without_a_default_says_how_to_mend_it() {
    for node in ["a[\"RhaiNode(script='input', inputs='n', n=$n)\"]", "a[\"RhaiNode(script='input')\"]"] {
        let mmd = format!("%% tool: t\n%% description: a witness\n%% param: n int -- a setting\n%% result: a.result\ngraph LR\n    {node}\n");
        let e = GraphTool::from_mermaid(&mmd).err().map(|e| e.to_string()).unwrap_or_default();
        assert!(e.contains("'n'") && e.contains("donne-lui un défaut, ou marque-le obligatoire"), "{e}");
    }
}
