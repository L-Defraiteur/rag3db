//! **Taking the judged diff out, and the cache after.** The large model asks to look (a real tool call, carrying
//! Gemini 3's thought signature); the call's answer is a diff, and the large one says yes or no. Then the call and its
//! answer are taken out whole, the report put in their place, and the next call made: is it taken, and how much of it
//! is read from the cache? The vision's claim: everything up to the call, the prefix, is.

use super::*;
use rag3weaver::llm::ToolCall;

/// The history after a judged diff: the last call of the assistant and every tool answer to it taken out, the report
/// added as the user's.
pub(super) fn rewind(history: &[Turn], report: &str) -> Vec<Turn> {
    let Some(at) = history.iter().rposition(|t| !t.tool_calls.is_empty()) else {
        let mut out = history.to_vec();
        out.push(Turn::user(format!("Rapport : {report}")));
        return out;
    };
    let ids: Vec<&str> = history[at].tool_calls.iter().map(|c| c.id.as_str()).collect();
    // Everything before the call is the prefix, kept as it was; the call, its answers and what came after them go.
    let mut out = history[..at].to_vec();
    out.extend(history[at + 1..].iter().filter(|t| t.tool_call_id.as_deref().is_some_and(|id| !ids.contains(&id)) ).cloned());
    out.push(Turn::user(format!("Rapport : {report}")));
    out
}

fn look_call(id: &str) -> ToolCall {
    ToolCall { id: id.into(), name: "look".into(), arguments: r#"{"question":"q"}"#.into(), provider_extra: None, at_ms: None }
}

#[test]
fn a_rewind_keeps_the_prefix_and_takes_the_call_out_whole() {
    let history = vec![
        Turn::system("P"),
        Turn::user("task"),
        Turn::assistant_with_calls("", vec![look_call("c1")]),
        Turn::tool_result("c1", "look", "the diff"),
        Turn::user("is it good?"),
    ];
    let after = rewind(&history, "the report");
    assert_eq!(after[..2], history[..2], "the prefix is kept as it was: {after:?}");
    assert!(after.iter().all(|t| t.tool_calls.is_empty() && t.tool_call_id.is_none()), "no call nor answer left: {after:?}");
    assert_eq!(after.len(), 3, "the prefix, then the report: {after:?}");
    assert!(after[2].content.contains("the report"), "the report added last: {after:?}");
}

#[test]
#[ignore]
fn the_cache_after_a_judged_diff_is_taken_out() {
    if !asked() {
        return;
    }
    let p = prefix(prefix_tokens());
    let diff: String = (0..600).map(|i| format!("-    let a{i} = old({i});\n+    let a{i} = new({i});\n")).collect();
    let tools = vec![rag3weaver::tools::ToolDef {
        name: "look".into(),
        description: "Look at the code: a question, answered by a report".into(),
        parameters: serde_json::json!({ "type": "object", "properties": { "question": { "type": "string" } }, "required": ["question"] }),
    }];
    for (label, llm) in targets() {
        let start = vec![Turn::system(p.clone()), Turn::user("Appelle l'outil look avec la question « que fait src/lib.rs ? », puis attends.")];
        let a = call(llm.as_ref(), &start, &GenOptions::default().with_max_tokens(256).with_tools(tools.clone()));
        let calls = match &a {
            Ok((prompt, cached, _, _, finish)) if !finish.tool_calls.is_empty() => {
                eprintln!("[rewind] {label} the call to look: {prompt} prompt, {cached} cached");
                finish.tool_calls.clone()
            }
            other => {
                eprintln!("[rewind] {label} made no call to look, nothing to rewind: {:?}", other.as_ref().map(|r| (r.0, r.1)));
                continue;
            }
        };
        let mut judged = start.clone();
        judged.push(Turn::assistant_with_calls("", calls.clone()));
        for c in &calls {
            judged.push(Turn::tool_result(&c.id, &c.name, diff.clone()));
        }
        judged.push(Turn::user("Ce diff est-il bon ? Réponds oui ou non."));
        let b = call(llm.as_ref(), &judged, &GenOptions::default().with_max_tokens(8).with_tools(tools.clone()));
        eprintln!("[rewind] {label} the judgement, with the diff: {:?}", b.as_ref().map(|r| (r.0, r.1, r.2)));
        let mut next = rewind(&judged, "src/lib.rs déclare trois fonctions ; le diff remplace old par new, accepté.");
        next.push(Turn::user("Suite : réponds ok."));
        let c = call(llm.as_ref(), &next, &GenOptions::default().with_max_tokens(8).with_tools(tools.clone()));
        match c {
            Ok((prompt, cached, reported, _, _)) => eprintln!(
                "[rewind] {label} after the rewind: taken; {cached} of {prompt} prompt tokens from the cache (reported: {reported}); the prefix was about {}",
                a.as_ref().map(|r| r.0).unwrap_or(0)
            ),
            Err(e) => eprintln!("[rewind] {label} after the rewind: refused — {e}"),
        }
    }
}
