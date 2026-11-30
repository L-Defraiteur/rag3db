//! **The trace's lines** (L2, 30 Nov 2026): one line per call under the threshold; from it, one line per tool and
//! folder, saying how many and how many failed; the order of first calls kept; the table's threshold read. A module of
//! its own.

use super::*;

fn call(tool: &str, args: Value, outcome: &str) -> Value {
    json!({ "tool": tool, "target": args.to_string(), "outcome": outcome })
}

#[test]
fn a_trace_is_one_line_per_call_until_a_tool_repeats_in_a_folder() {
    let mut trace = vec![call("search_code", json!({ "query": "where is the default name" }), "ok")];
    for (i, f) in ["a.rs", "b.rs", "c.rs", "d.rs", "e.rs"].iter().enumerate() {
        trace.push(call("read_file", json!({ "path": format!("src/teammate/{f}") }), if i == 2 { "error" } else { "ok" }));
    }
    trace.push(call("read_file", json!({ "path": "src/lib.rs" }), "ok"));
    let lines = trace_lines(&trace, 4);
    assert_eq!(
        lines,
        vec![
            "search_code « where is the default name » — ok".to_string(),
            "5 × read_file in src/teammate/ (1 failed)".to_string(),
            "read_file src/lib.rs — ok".to_string(),
        ],
        "one line per call, five reads in one folder said in one line"
    );
    assert_eq!(trace_lines(&trace, 10).len(), 7, "under the threshold, every call");
    assert_eq!(group_from(None), 4, "the shipped table's threshold");
}
