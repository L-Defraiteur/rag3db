//! **An announced edit that breaks a tool graph is undone and given back** (30 Nov 2026; DeepSeek's case c of the 29th:
//! a graph left with nodes no edge reaches). With `teammate.watch_changes`, at the gate's level `bac`, the agent writes
//! a `.mmd` whose graph does not hold: the check the shipped tool graphs pass fails, the file is gone, and the agent
//! reads that the change was undone with what the check said. By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use super::unannounced_change_card::watched_task;
use super::*;

const BROKEN: &str = "%% tool: broken\n%% description: a graph that does not hold\n%% result: render.text\n\ngraph LR\n    render[\"RenderResultsNode\"]\n";

#[test]
fn an_announced_edit_that_breaks_a_tool_graph_is_undone_and_given_back() {
    let w = watched_task("bac", ("edit_file", json!({ "path": "templates/tools/broken.mmd", "content": BROKEN })));
    let seen = w.seen.lock().unwrap().clone();
    let first = seen.first().cloned().unwrap_or_default();
    assert!(!w.depot.join("templates/tools/broken.mmd").exists(), "the broken graph is undone: {seen:#?}");
    assert!(first.contains("défaite") && first.contains("broken.mmd"), "the agent reads the change was undone, with the check's words: {first}");
}
