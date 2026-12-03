//! A command emits 10,000 long lines. The marker is present only near the middle of stdout,
//! absent from the model's cut and from the echoed command. The real search tool finds the
//! original output handle and line range, then read_result retrieves that range.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::*;
use std::time::{Duration, Instant};

/// The first handle `output:task/…` or `output:chat/…` in a text.
fn handle_in(text: &str) -> Option<String> {
    let at = text.find("output:task/").or_else(|| text.find("output:chat/"))?;
    Some(text[at..].chars().take_while(|c| !c.is_whitespace() && !matches!(c, '"' | '\'' | ')' | '`' | ',')).collect())
}

/// The model calls the command, searches its kept output, reads the passage, then ends the step.
fn reader(seen: Arc<Mutex<Vec<String>>>) -> ChatModel {
    Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        let seen = seen.clone();
        Ok(Arc::new(CallbackLlm::new("faux-equipier", 8192, move |turns, opts, sink| {
            let results = tool_results(turns);
            if let Some(r) = results.last() {
                seen.lock().unwrap().push(r.clone());
            }
            let done = || calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "fait", "remaining": "" }))]);
            match results.len() {
                0 => answer(turns, opts, sink, "", calls(&[("run_command", json!({ "command": "awk 'BEGIN {for(i=1;i<=10000;i++) {if(i==5000) print \"zircon\" \"needle full disk pauses the queue\"; else print i \" padding_padding_padding_padding_padding\"}}'" }))])),
                1 => match handle_in(&results[0]) {
                    // Search the whole kept output, not the prefix the model received.
                    Some(h) => answer(turns, opts, sink, "", calls(&[("search_in_files", json!({ "paths": [h], "query": "zirconneedle", "limit": 1, "format": "json" }))])),
                    None => answer(turns, opts, sink, "Fait.", done()),
                },
                2 => {
                    let found = serde_json::from_str::<Value>(&results[1]).unwrap_or(Value::Null);
                    match found["passages"].as_array().and_then(|a| a.first()) {
                        Some(p) => answer(turns, opts, sink, "", calls(&[("read_result", json!({ "handle": p["path"], "offset": p["start_line"].as_u64().unwrap_or(1) - 1, "limit": 12 }))])),
                        None => answer(turns, opts, sink, "Fait.", done()),
                    }
                }
                _ => answer(turns, opts, sink, "Fait.", done()),
            }
        })))
    })
}

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_hidden_command_passage_is_searched_by_the_exposed_tool_and_read_back() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    // The witness needs a passage absent from the model's view. A legal summary can reveal it,
    // so keep the shipped cut but disable summarization only in this isolated host's policy.
    let mut policy: Value = serde_json::from_str(include_str!("../../../templates/teammate/graphs/before_model_call.json")).unwrap();
    policy["tool_output"]["summary"] = json!("off");
    policy["light_model"]["models"] = json!([]);
    let policy_file = d.path().join("code-roots/config/templates/teammate/graphs/before_model_call.json");
    std::fs::create_dir_all(policy_file.parent().unwrap()).unwrap();
    std::fs::write(&policy_file, serde_json::to_vec_pretty(&policy).unwrap()).unwrap();

    let seen = Arc::new(Mutex::new(Vec::new()));
    let gate = d.path().join("gate");
    std::fs::create_dir_all(&gate).unwrap();
    let host = Arc::new(hote(d.path(), reader(seen.clone())).with_runs_root(d.path().join("runs")).with_gate_dir(gate));
    let settings = host.context_policy();
    assert_eq!(settings.tool_output.as_ref().unwrap().summary, "off", "the isolated policy is actually read");
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "doc", "lucie", "request", None, "Compte jusqu'à dix mille.", &json!({ "by": { "kind": "human", "client": "tty" }, "gate": "bac" })).unwrap();
    let files = host.teammate_files(&h.id, "doc").unwrap();
    let fin = Instant::now() + Duration::from_secs(120);
    while seen.lock().unwrap().len() < 3 {
        let vus = seen.lock().unwrap().clone();
        if vus.len() == 1 && handle_in(&vus[0]).is_none() {
            panic!("the cut output of 10,000 lines carries no handle `output:…` to read the rest: …{}", &vus[0][vus[0].len().saturating_sub(600)..]);
        }
        if vus.len() >= 2 && serde_json::from_str::<Value>(&vus[1]).ok().and_then(|v| v["passages"].as_array().map(|a| a.is_empty())).unwrap_or(true) {
            break;
        }
        assert!(Instant::now() < fin, "in 120 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    let vus = seen.lock().unwrap().clone();
    eprintln!("[search-proof] {}", json!({"summary": settings.tool_output.as_ref().unwrap().summary, "observed": vus}));
    let cut = &vus[0];
    assert!(!cut.contains("zirconneedle"), "the target passage must be outside what the model saw (observations are logged before this assertion)");
    let handle = handle_in(cut).expect("the cut's handle");
    let scope = handle.strip_prefix("output:").unwrap().rsplitn(3, '/').nth(2).unwrap();
    let keep = crate::tool_outputs::OutputKeep::new(files.dir.join("tool-outputs"), scope);
    let original = keep.read(&handle, 4990, 30).expect("the original kept output");
    assert!(original.contains("zirconneedle"), "fixture: the marker exists near the 5000th original line: {original}");
    let found: Value = serde_json::from_str(&vus[1]).unwrap_or(Value::Null);
    assert!(found["passages"].as_array().is_some_and(|p| p.iter().any(|p| p["text"].as_str().is_some_and(|s| s.contains("zirconneedle")))), "the exposed search_in_files must recover the hidden output passage: {}", vus[1]);
    assert!(vus.len() >= 3 && vus[2].contains("zirconneedle"), "read_result retrieves the original passage at the search's path/lines: {vus:#?}");
    // Its backends closed: a host left open keeps its bases' files open until the binary's end (ticket
    // 2026-12-02-les-temoins-d-equipier-laissent-leurs-bases-ouvertes).
    let _ = host.shutdown();
}
