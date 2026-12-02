//! **A witness's host closes its bases when its witness ends** (c7 and codeparsers, 2 Dec 2026: the teammate's
//! witnesses opened a host by `hote` and never shut it down — its teammate's loop holds it, waiting for its mailbox —
//! and ~20 descriptors stayed open per witness until the end of the binary, until « Too many open files » at luciepc).
//! A task started with nothing to do on a host of `hote` — its loop waits for its mailbox and holds the host —, in a
//! thread of its own as every witness is: once the thread is joined, no descriptor of the process points into the
//! witness's folder. A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::*;
use std::time::{Duration, Instant};

/// The descriptors of this process that point under `dir`.
fn open_under(dir: &std::path::Path) -> Vec<String> {
    std::fs::read_dir("/proc/self/fd")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| std::fs::read_link(e.path()).ok())
        .map(|p| p.to_string_lossy().into_owned())
        .filter(|p| p.starts_with(&*dir.to_string_lossy()))
        .collect()
}

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_witness_host_closes_its_bases_when_its_witness_ends() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().canonicalize().unwrap();
    let path = root.clone();
    std::thread::spawn(move || {
        let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Err("no step is played".into()) });
        let (_depot, manifeste) = depot_inscrit(&path, true);
        let host = Arc::new(hote(&path, model).with_runs_root(path.join("runs")).with_gate_dir(path.join("gate")));
        host.se_connaitre();
        let h = host.hosted(&manifeste).unwrap();
        host.with_backend(&h, |_| ()).expect("the repository opens");
        // A task started with nothing to do: its loop waits for its mailbox, and holds its host.
        host.ouvrir_une_tache(&h.id, "t").expect("the task opens");
        assert!(host.start_teammate(&h.id, "t"), "its loop starts");
        std::thread::sleep(Duration::from_millis(500));
        assert!(!open_under(&path).is_empty(), "while it waits, the host holds its bases");
    })
    .join()
    .expect("the witness's thread");
    // The host's own threads see it closed within their next turn.
    let fin = Instant::now() + Duration::from_secs(10);
    while !open_under(&root).is_empty() && Instant::now() < fin {
        std::thread::sleep(Duration::from_millis(100));
    }
    let open = open_under(&root);
    assert!(open.is_empty(), "once its witness ends, no descriptor points into its folder: {open:#?}");
}
