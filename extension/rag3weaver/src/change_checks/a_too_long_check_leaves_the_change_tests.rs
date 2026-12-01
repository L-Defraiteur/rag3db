//! **A check that lasts past its bound leaves the change in place** (banc's measure of the net's cost, 1 Dec 2026: a cold
//! `cargo check` of a large repository passes the 180 s of `max_seconds`, and the net undid a right edit; it reverses
//! the rule of 30 Nov, « ne la garde jamais par défaut »). A check that did not conclude never undoes: it is stopped,
//! said « non conclu » to the model, and the change stays. A module of its own.

use super::*;
use crate::workspace_snapshot::{changes, take};

#[test]
fn a_check_past_its_bound_is_stopped_said_not_concluded_and_leaves_the_change() {
    let d = tempfile::tempdir().unwrap();
    let (root, store) = (d.path().join("space"), d.path().join("store"));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("notes.txt"), "before\n").unwrap();
    let table = Table {
        settle_ms: 0,
        max_seconds: 1.0,
        checks: vec![Check { name: "slow".into(), files: vec!["*.txt".into()], command: vec!["sleep".into(), "30".into()], at: None, graph: false }],
        announced_by: Default::default(),
    };
    let snap = take(&root, &store, &[]).unwrap();
    std::fs::write(root.join("notes.txt"), "after\n").unwrap();
    let t0 = std::time::Instant::now();
    let verdict = judge(&snap, &changes(&snap, &[]).unwrap(), &table, &|_, _| Ok(())).unwrap();
    assert!(t0.elapsed() < std::time::Duration::from_secs(10), "stopped at its bound, not waited: {:?}", t0.elapsed());
    let Verdict::Kept(outcomes) = verdict else { panic!("a check that did not conclude never undoes: {verdict:?}") };
    assert!(outcomes[0].too_long && outcomes[0].said.contains("non conclu"), "said not concluded: {:?}", outcomes[0]);
    assert_eq!(std::fs::read_to_string(root.join("notes.txt")).unwrap(), "after\n", "the change stays");
}
