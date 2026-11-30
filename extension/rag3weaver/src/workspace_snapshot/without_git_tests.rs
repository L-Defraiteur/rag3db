//! **A space without git is snapshotted all the same** (a task's copy of a root without git, `taches.rs`): through a
//! bare repository of the store's own. A file added, one modified and one deleted are said as such, an excluded path
//! is left out, and no `.git` appears in the space. A module of its own.

use super::support_for_tests::write;
use super::*;

#[test]
fn a_space_without_git_is_snapshotted_through_a_private_repository() {
    let d = tempfile::tempdir().unwrap();
    let (root, store) = (d.path().join("copy"), d.path().join("store"));
    write(&root, "keep.txt", "kept\n");
    write(&root, "change.txt", "before\n");
    write(&root, "gone.txt", "soon gone\n");
    let exclude = vec!["build".to_string()];

    let snap = take(&root, &store, &exclude).expect("the snapshot is taken");
    assert!(!snap.tree.is_empty(), "the snapshot names a tree: {snap:?}");
    write(&root, "change.txt", "after\n");
    write(&root, "added.txt", "new\n");
    std::fs::remove_file(root.join("gone.txt")).unwrap();
    write(&root, "build/out.o", "excluded\n");

    let mut seen: Vec<(String, String)> = changes(&snap, &exclude).unwrap().files.into_iter().map(|c| (c.path, c.status)).collect();
    seen.sort();
    assert_eq!(
        seen,
        vec![("added.txt".into(), "added".into()), ("change.txt".into(), "modified".into()), ("gone.txt".into(), "deleted".into())],
        "added, modified and deleted, the excluded path left out"
    );
    assert!(!root.join(".git").exists(), "no .git in the space");
}
