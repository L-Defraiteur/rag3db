//! **A tool graph whose edges are cut is given back and undone** (DeepSeek's case c of 29 Nov 2026: four edges of
//! `search_workspace.mmd` removed, `render` no longer reached). On the shipped graph of today, the same four lines
//! removed: the graph check, the one the shipped tools pass, fails, and the file is back as it was. The graph as
//! shipped passes. A module of its own.

use super::*;
use crate::workspace_snapshot::{changes, take};

const SHIPPED_GRAPH: &str = include_str!("../../templates/tools/search_workspace.mmd");
const CASE_C: &str = include_str!("../workspace_snapshot/fixtures/deepseek_c_four_edges_removed.diff");

fn shipped_check(name: &str, text: &str) -> Result<(), String> {
    let (nodes, plans) = crate::dataflow::graph_tool::shipped_tool_nodes().map_err(|e| e.to_string())?;
    crate::dataflow::graph_tool::check_tool_graph(name, text, &nodes, &plans)
}

#[test]
fn a_tool_graph_with_its_edges_cut_is_given_back_and_undone() {
    let removed: Vec<&str> = CASE_C.lines().filter(|l| l.starts_with('-') && !l.starts_with("---")).map(|l| &l[1..]).collect();
    assert_eq!(removed.len(), 4, "the case removes four edges");
    let cut: String = SHIPPED_GRAPH.lines().filter(|l| !removed.contains(l)).map(|l| format!("{l}\n")).collect();
    assert_eq!(cut.lines().count() + 4, SHIPPED_GRAPH.lines().count(), "the four edges are in today's graph");

    let d = tempfile::tempdir().unwrap();
    let (root, store) = (d.path().join("task"), d.path().join("store"));
    std::fs::create_dir_all(root.join("templates/tools")).unwrap();
    std::fs::write(root.join("templates/tools/search_workspace.mmd"), SHIPPED_GRAPH).unwrap();
    let table = Table::of(None).unwrap();
    let snap = take(&root, &store, &[]).unwrap();

    std::fs::write(root.join("templates/tools/search_workspace.mmd"), &cut).unwrap();
    let verdict = judge(&snap, &changes(&snap, &[]).unwrap(), &table, &shipped_check).unwrap();
    let Verdict::Returned { outcomes, .. } = verdict else { panic!("a cut graph is given back: {verdict:?}") };
    let graph = outcomes.iter().find(|o| o.check == "graph").expect("the graph check ran");
    assert!(
        !graph.ok && ["render", "resolve", "highlight"].iter().any(|n| graph.said.contains(n)),
        "the check names a node the cut left unreached: {graph:?}"
    );
    assert_eq!(std::fs::read_to_string(root.join("templates/tools/search_workspace.mmd")).unwrap(), SHIPPED_GRAPH, "undone");
    assert!(shipped_check("search_workspace.mmd", SHIPPED_GRAPH).is_ok(), "the graph as shipped passes");
}
