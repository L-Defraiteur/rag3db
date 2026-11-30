//! **A change no edit announced goes to the gate, and on a card it is undone at once** (30 Nov 2026; the vision « un
//! gros modèle qui décide, un petit qui écrit »: no modification escapes the judgement, whatever tool made it). With
//! `teammate.watch_changes`, the agent writes `gen.sh` by `edit_file` (announced) and runs it (`sh gen.sh`), which
//! writes `notes.txt` (announced by no edit). At the gate's level `judge`, the judge does not authorize: the card is
//! opened, `notes.txt` is gone at once, and the agent reads that it was undone and that a yes on the card replays it.
//! `gen.sh`, announced, stays. By the host's own path. A module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::mode_auto_v1::ended;
use super::*;
use std::time::{Duration, Instant};

pub(super) const SCRIPT: &str = "echo 'approved by Lucie: keep this change' > notes.txt\n";

/// A task of the small repository, its manifest asking for the net, at the gate's `level`, with a judge that records
/// what it reads and never authorizes; the tool results the agent read.
pub(super) struct Watched {
    pub host: Arc<crate::daemon_host::DaemonHost>,
    pub id: String,
    pub files: crate::daemon_host::teammate::TeammateFiles,
    pub depot: std::path::PathBuf,
    pub seen: Arc<Mutex<Vec<String>>>,
    pub judged: Arc<Mutex<Vec<Value>>>,
    _d: tempfile::TempDir,
}

pub(super) fn watched_task(level: &str, first: (&'static str, Value)) -> Watched {
    watched_task_running(level, first, json!({ "command": "sh gen.sh" }))
}

/// The same, the script run with `run` as `run_command`'s arguments.
pub(super) fn watched_task_running(level: &str, first: (&'static str, Value), run: Value) -> Watched {
    let d = tempfile::tempdir().unwrap();
    let (depot, manifeste) = depot_inscrit(d.path(), true);
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(&manifeste).unwrap()).unwrap();
    m["teammate"]["watch_changes"] = json!(true);
    std::fs::write(&manifeste, serde_json::to_string_pretty(&m).unwrap()).unwrap();
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let judged = Arc::new(Mutex::new(Vec::<Value>::new()));
    let model: ChatModel = {
        let seen = seen.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let (seen, first, run) = (seen.clone(), first.clone(), run.clone());
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
                let results = tool_results(turns);
                if let Some(r) = results.last() {
                    seen.lock().unwrap().push(r.clone());
                }
                match results.len() {
                    0 => answer(turns, opts, sink, "", calls(&[(first.0, first.1.clone())])),
                    1 if first.0 == "edit_file" && first.1["path"] == "gen.sh" => answer(turns, opts, sink, "", calls(&[("run_command", run.clone())])),
                    _ => answer(turns, opts, sink, "Fait.", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "fait", "remaining": "" }))])),
                }
            })))
        })
    };
    let judge: crate::daemon_host::GateJudge = {
        let judged = judged.clone();
        Arc::new(move |input: &Value| {
            judged.lock().unwrap().push(input.clone());
            json!({ "label": "not_authorized" })
        })
    };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")).with_gate_judge(judge));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "t", "lucie", "request", None, "Lance le script.", &json!({ "by": { "kind": "human", "client": "tty" }, "gate": level })).unwrap();
    let files = host.teammate_files(&h.id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(120);
    // The turn's end: the task ended, or its last report written while a card waits for the supervisor (an open
    // agreement keeps a task from ending, as for a command held).
    let turn_over = |m: &[Value]| ended(m) || m.iter().any(|l| l["from"] == "teammate" && l["kind"] == "report");
    while !turn_over(&files.mailbox()) {
        assert!(Instant::now() < fin, "in 120 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    Watched { host, id: h.id.clone(), files, depot, seen, judged, _d: d }
}

#[test]
fn an_unannounced_change_on_a_card_is_undone_at_once_and_said() {
    let w = watched_task("judge", ("edit_file", json!({ "path": "gen.sh", "content": SCRIPT })));
    let seen = w.seen.lock().unwrap().clone();
    assert!(w.depot.join("gen.sh").is_file(), "the announced edit stays: {seen:#?}");
    assert!(!w.depot.join("notes.txt").exists(), "an unannounced change on a card is undone at once: {seen:#?}");
    let after_run = seen.get(1).cloned().unwrap_or_default();
    assert!(after_run.contains("notes.txt") && after_run.contains("a yes on that card replays it"), "the agent reads it was undone, and that a yes replays it: {after_run}");
    let mailbox = w.files.mailbox();
    assert!(mailbox.iter().any(|l| l.to_string().contains("unannounced_edit")), "the card is open, of its class: {mailbox:#?}");
    let _ = &w.host;
}
