//! **The workshop's `read_file` under a view** (5 December 2026): the catalog offers `view` on it, so a read
//! under a worktree view runs (the call's file source is that worktree, see `Backend::services_for_call`), and a
//! view it cannot honour (a branch layer, or a past rank) is refused by name rather than read from the disk.

use std::sync::{Arc, Mutex};

use super::*;
use crate::dataflow::node_registry::NodeFactory;
use crate::dataflow::ServiceRegistry;

/// A host that only records the reads it is asked.
#[derive(Default)]
struct RecordingHost {
    reads: Mutex<Vec<String>>,
}

impl WorktreeHost for RecordingHost {
    fn attach(&self, _path: &std::path::Path) -> Result<WorktreeAnswer, String> {
        Err("not in this test".into())
    }
    fn list(&self) -> Result<WorktreeAnswer, String> {
        Err("not in this test".into())
    }
    fn open_branch(&self, _path: &std::path::Path, _branch: &str, _from: Option<&str>) -> Result<WorktreeAnswer, String> {
        Err("not in this test".into())
    }
    fn progress(&self, _repo: Option<&str>) -> Result<WorktreeAnswer, String> {
        Err("not in this test".into())
    }
    fn read(&self, _racine: Option<&std::path::Path>, path: &str, offset: usize, length: usize) -> Result<WorktreeAnswer, String> {
        self.reads.lock().unwrap().push(format!("{path}:{offset}:{length}"));
        Ok(WorktreeAnswer { text: format!("{path} read"), ui: Vec::new() })
    }
}

fn read_under(view: Option<crate::views::ViewRequest>) -> (Result<(), String>, Vec<String>) {
    let host = Arc::new(RecordingHost::default());
    let mut services = ServiceRegistry::new();
    services.register::<Arc<dyn WorktreeHost>>(WORKTREE_HOST_SERVICE, host.clone());
    if let Some(view) = view {
        services.register(crate::views::REQUESTED_VIEW_SERVICE, view);
    }
    let mut ctx = NodeContext::with_services(Arc::new(services));
    let mut node = LireFichierNodeFactory
        .create("lire", &serde_json::json!({"action": "read", "path": "src/lib.rs", "offset": 7, "length": 1}))
        .unwrap();
    let r = node.execute(&mut ctx);
    let reads = host.reads.lock().unwrap().clone();
    (r, reads)
}

#[test]
fn the_workshop_read_file_reads_under_a_view_and_its_other_actions_do_not() {
    assert!(LireFichierNodeFactory.snapshot_safe(&serde_json::json!({"action": "read"})), "read_file only reads: it runs under a view");
    for action in ["ask", "scope", "glob"] {
        assert!(!LireFichierNodeFactory.snapshot_safe(&serde_json::json!({"action": action})), "{action} is not declared safe under a view");
    }
}

#[test]
fn the_workshop_read_file_under_a_worktree_view_reads_through_the_host() {
    let (r, reads) = read_under(Some(crate::views::ViewRequest { layer: "worktree:/somewhere/pr".into(), rank: None }));
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(reads, vec!["src/lib.rs:7:1".to_string()]);
    let (r, reads) = read_under(Some(crate::views::ViewRequest { layer: "backend".into(), rank: None }));
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(reads.len(), 1);
}

#[test]
fn the_workshop_read_file_refuses_a_view_it_cannot_read_rather_than_reading_the_disk() {
    for (view, named) in [
        (crate::views::ViewRequest { layer: "refs/heads/feature".into(), rank: None }, "refs/heads/feature"),
        (crate::views::ViewRequest { layer: "worktree:/somewhere/pr".into(), rank: Some(3) }, "3"),
    ] {
        let (r, reads) = read_under(Some(view));
        let error = r.expect_err("a view read_file cannot honour is refused");
        assert!(error.contains(named) && error.contains("worktree:"), "the refusal names the view and the way out: {error}");
        assert!(reads.is_empty(), "nothing is read from the disk under a view it cannot honour: {reads:?}");
    }
}
