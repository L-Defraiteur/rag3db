//! **No tool output is lost** (2 December 2026, Lucie: « aucune sortie d'outil ne doit se perdre »). A command that
//! prints 10,000 lines goes past the bound of what the model reads; the cut carries a handle, kept on disk in the
//! task's folder, and `read_result` reads any line of the whole output — here the 9,000th. The cut keeps a head and a
//! tail: the 5,000th line, in the middle, is the one it does not show. A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::*;
use std::time::{Duration, Instant};

/// The first handle `output:task/…` or `output:chat/…` in a text.
fn handle_in(text: &str) -> Option<String> {
    let at = text.find("output:task/").or_else(|| text.find("output:chat/"))?;
    Some(text[at..].chars().take_while(|c| !c.is_whitespace() && !matches!(c, '"' | '\'' | ')' | '`' | ',')).collect())
}

/// The model: `seq 1 10000`, then `read_result` at the 9,000th line of the handle the cut gave, then the step's end.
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
                0 => answer(turns, opts, sink, "", calls(&[("run_command", json!({ "command": "seq 1 10000" }))])),
                1 => match handle_in(&results[0]) {
                    // Around the 9,000th line: the tool's output has a few lines of its own before the command's.
                    Some(h) => answer(turns, opts, sink, "", calls(&[("read_result", json!({ "handle": h, "offset": 8990, "limit": 20 }))])),
                    None => answer(turns, opts, sink, "Fait.", done()),
                },
                _ => answer(turns, opts, sink, "Fait.", done()),
            }
        })))
    })
}

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_command_of_ten_thousand_lines_is_cut_with_a_handle_and_its_9000th_line_is_read() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let gate = d.path().join("gate");
    std::fs::create_dir_all(&gate).unwrap();
    let host = Arc::new(hote(d.path(), reader(seen.clone())).with_runs_root(d.path().join("runs")).with_gate_dir(gate));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "doc", "lucie", "request", None, "Compte jusqu'à dix mille.", &json!({ "by": { "kind": "human", "client": "tty" }, "gate": "bac" })).unwrap();
    let files = host.teammate_files(&h.id, "doc").unwrap();
    let fin = Instant::now() + Duration::from_secs(120);
    while seen.lock().unwrap().len() < 2 {
        let vus = seen.lock().unwrap().clone();
        if vus.len() == 1 && handle_in(&vus[0]).is_none() {
            panic!("the cut output of 10,000 lines carries no handle `output:…` to read the rest: …{}", &vus[0][vus[0].len().saturating_sub(600)..]);
        }
        assert!(Instant::now() < fin, "in 120 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    let vus = seen.lock().unwrap().clone();
    let (cut, read) = (&vus[0], &vus[1]);
    eprintln!("[poignée] la coupe : …{}\n[poignée] la lecture : {read}", &cut[cut.len().saturating_sub(400)..]);
    assert!(cut.len() < 40_000, "what the model reads stays bounded: {} bytes", cut.len());
    assert!(!cut.contains("\n5000\n"), "the middle of the output is past the cut");
    assert!(read.lines().any(|l| l.trim() == "9000"), "read_result gives the 9,000th line of the whole output: {read}");
    assert!(read.lines().count() == 21 && read.lines().next().is_some_and(|h| h.contains("of 10") && h.contains("next: offset=9010")), "a head line, then the 20 lines asked: {read}");
    // Its backends closed: a host left open keeps its bases' files open until the binary's end (ticket
    // 2026-12-02-les-temoins-d-equipier-laissent-leurs-bases-ouvertes).
    let _ = host.shutdown();
}
