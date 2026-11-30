//! **A turn of our teammate on the role `small`** (L1). The model reads the fact twice, then answers: the report is its
//! answer, the trace has one line per call written by the host (the tool, its outcome), the usage sums the three calls,
//! the status is finished; the session, which this agent does not keep, is empty and says why. A module of its own.

use super::*;

#[test]
fn a_turn_of_the_small_teammate_gives_its_report_trace_usage_and_status() {
    let out = turn_of(
        vec![calls_fact("c1"), calls_fact("c2"), answers("La fonction bonjour rend « bonjour ».")],
        r#"prompt='Que rend bonjour ?', tools=["fact"], limits={"max_steps": 6}"#,
    )
    .expect("the turn runs");
    let t = the_turn(&out);
    assert_eq!(t["status"]["state"], "finished", "{t}");
    assert!(t["report"].as_str().unwrap_or_default().contains("rend « bonjour »"), "the report is the answer: {t}");
    let trace = t["trace"].as_array().cloned().unwrap_or_default();
    assert_eq!(trace.len(), 2, "one line per call: {t}");
    assert!(trace.iter().all(|l| l["tool"] == "fact" && l["outcome"] == "ok"), "the tool and its outcome: {t}");
    assert_eq!(t["usage"]["prompt_tokens"], json!(300), "the three calls summed: {t}");
    assert!(t["session"].is_null() && t["missing"]["session"].as_str().is_some_and(|w| !w.is_empty()), "no session, and why: {t}");
}
