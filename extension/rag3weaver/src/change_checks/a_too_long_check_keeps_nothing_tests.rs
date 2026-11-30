//! **A check that lasts past its bound keeps nothing** (30 Nov 2026: « un dépassement rend la modification au modèle
//! avec « vérification trop longue », et ne la garde jamais par défaut »). A check that sleeps past `max_seconds` is
//! stopped, said too long, and the change undone. A module of its own.

use super::*;
use crate::workspace_snapshot::{changes, take};

#[test]
fn a_check_past_its_bound_is_stopped_said_too_long_and_keeps_nothing() {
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
    let Verdict::Returned { outcomes, .. } = verdict else { panic!("a too long check keeps nothing: {verdict:?}") };
    assert!(outcomes[0].too_long && outcomes[0].said.contains("vérification trop longue"), "said too long: {:?}", outcomes[0]);
    assert_eq!(std::fs::read_to_string(root.join("notes.txt")).unwrap(), "before\n", "undone");
}
