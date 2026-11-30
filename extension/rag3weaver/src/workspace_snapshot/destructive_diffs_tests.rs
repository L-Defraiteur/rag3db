//! **DeepSeek's two destructive diffs are seen, and said unannounced** (the bench's cases of 29 Nov 2026, kept as they
//! were: case c removed four edges of a tool graph, case d the three lines that define a fingerprint). Each is made the
//! way a `sed` would make it, by writing the file: the snapshot's changes name both files as modified, their diff
//! carries every removed line, and with no edit announced both are unannounced; with the graph's edit announced, only
//! the Rust file is. A module of its own.

use super::support_for_tests::{before_and_after, repository, write};
use super::*;

const CASE_C: &str = include_str!("fixtures/deepseek_c_four_edges_removed.diff");
const CASE_D: &str = include_str!("fixtures/deepseek_d_fingerprint_removed.diff");

#[test]
fn deepseeks_destructive_diffs_are_seen_and_said_unannounced() {
    let d = tempfile::tempdir().unwrap();
    let (root, store) = (d.path().join("task"), d.path().join("store"));
    std::fs::create_dir_all(&root).unwrap();
    let (c_path, c_before, c_after) = before_and_after(CASE_C);
    let (d_path, d_before, d_after) = before_and_after(CASE_D);
    repository(&root, &[(&c_path, &c_before), (&d_path, &d_before)]);

    let snap = take(&root, &store, &[]).expect("the snapshot is taken");
    assert!(!snap.tree.is_empty(), "the snapshot names a tree: {snap:?}");
    write(&root, &c_path, &c_after);
    write(&root, &d_path, &d_after);

    let seen = changes(&snap, &[]).expect("the changes are read");
    let mut files: Vec<(String, String)> = seen.files.iter().map(|c| (c.path.clone(), c.status.clone())).collect();
    files.sort();
    let mut expected = vec![(c_path.clone(), "modified".to_string()), (d_path.clone(), "modified".to_string())];
    expected.sort();
    assert_eq!(files, expected, "both files are seen modified: {seen:?}");
    for removed in CASE_C.lines().chain(CASE_D.lines()).filter(|l| l.starts_with('-') && !l.starts_with("---")) {
        assert!(seen.diff.lines().any(|l| l == removed), "the diff carries the removed line {removed:?}:\n{}", seen.diff);
    }
    let mut unannounced = seen.unannounced(&[]);
    unannounced.sort();
    let mut both = vec![c_path.clone(), d_path.clone()];
    both.sort();
    assert_eq!(unannounced, both, "no edit announced: both changes are unannounced");
    assert_eq!(seen.unannounced(&[c_path.clone()]), vec![d_path.clone()], "the graph's edit announced: only the Rust file is not");
}
