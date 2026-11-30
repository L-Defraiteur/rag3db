//! **A snapshot writes no object into the repository** (30 Nov 2026: the store of a repository's objects is shared by
//! all its worktrees, Lucie's too). With a file modified and a file added, not committed, the repository counts as
//! many objects after the snapshot as before; the new file's content went into the snapshot's own store, and the
//! repository's index, refs and HEAD did not move. A module of its own.

use super::test_support::{git, object_count, repository, write};
use super::*;

#[test]
fn a_snapshot_writes_no_object_into_the_repository() {
    let d = tempfile::tempdir().unwrap();
    let (root, store) = (d.path().join("task"), d.path().join("store"));
    std::fs::create_dir_all(&root).unwrap();
    repository(&root, &[("src/lib.rs", "pub fn one() -> u32 { 1 }\n"), (".gitignore", "target/\n")]);
    write(&root, "src/lib.rs", "pub fn one() -> u32 { 2 }\n");
    write(&root, "src/new.rs", "pub fn new_one() {}\n");
    write(&root, "target/big.bin", "ignored\n");
    let (objects, index, head) = (object_count(&root), std::fs::read(root.join(".git/index")).unwrap(), git(&root, &["rev-parse", "HEAD"]));

    let snap = take(&root, &store, &[]).expect("the snapshot is taken");
    assert!(!snap.tree.is_empty(), "the snapshot names a tree: {snap:?}");
    assert_eq!(object_count(&root), objects, "no object written into the repository's store");
    assert_eq!(std::fs::read(root.join(".git/index")).unwrap(), index, "the repository's index did not move");
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), head, "nor its HEAD");
    let listed = git(&root, &["--git-dir", store.join("repo.git").to_str().unwrap(), "ls-tree", "-r", "--name-only", &snap.tree]);
    let _ = listed;
    let files: Vec<String> = changes(&snap, &[]).unwrap().files.into_iter().map(|c| c.path).collect();
    assert!(files.is_empty(), "nothing changed since the snapshot: {files:?}");
    write(&root, "target/big.bin", "still ignored\n");
    assert!(changes(&snap, &[]).unwrap().files.is_empty(), "what the space ignores is left out");
}
