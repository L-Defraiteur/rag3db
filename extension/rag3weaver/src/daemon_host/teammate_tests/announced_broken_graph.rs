//! **An announced edit that breaks a tool graph is undone and given back** (30 Nov 2026; DeepSeek's case c of the 29th:
//! a graph left with nodes no edge reaches). With `teammate.watch_changes`, at the gate's level `bac`, the agent writes
//! today's `search_workspace.mmd` with the case's four edges removed: the check the shipped tool graphs pass fails, the file is gone, and the agent
//! reads that the change was undone with what the check said. By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use super::unannounced_change_card::watched_task;
use super::*;

const SHIPPED_GRAPH: &str = include_str!("../../../templates/tools/search_workspace.mmd");
const CASE_C: &str = include_str!("../../workspace_snapshot/fixtures/deepseek_c_four_edges_removed.diff");

/// Today's shipped graph, the four edges of DeepSeek's case c removed.
fn cut_graph() -> String {
    let removed: Vec<&str> = CASE_C.lines().filter(|l| l.starts_with('-') && !l.starts_with("---")).map(|l| &l[1..]).collect();
    SHIPPED_GRAPH.lines().filter(|l| !removed.contains(l)).map(|l| format!("{l}\n")).collect()
}

#[test]
fn an_announced_edit_that_breaks_a_tool_graph_is_undone_and_given_back() {
    let w = watched_task("bac", ("edit_file", json!({ "path": "templates/tools/broken.mmd", "content": cut_graph() })));
    let seen = w.seen.lock().unwrap().clone();
    let first = seen.first().cloned().unwrap_or_default();
    assert!(!w.depot.join("templates/tools/broken.mmd").exists(), "the broken graph is undone: {seen:#?}");
    assert!(first.contains("The change was undone") && first.contains("broken.mmd") && first.contains("is not connected"), "the agent reads the change was undone, with the check's words: {first}");
}
