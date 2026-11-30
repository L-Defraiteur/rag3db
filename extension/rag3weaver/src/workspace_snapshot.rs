//! **The snapshot of a task's files, and what changed since** (30 November 2026; the vision « un gros modèle qui
//! décide, un petit qui écrit », its precisions of the 29th: no modification escapes the judgement, whatever tool made
//! it). After each tool and at each step the host compares the task's space to the snapshot taken before; a change
//! that no announced edit explains becomes an edit request.
//!
//! **A private tree, written outside the repository.** A snapshot is the tree of the space, written by `git add -A`
//! and `git write-tree` into an index and an object store of its own (`GIT_INDEX_FILE`, `GIT_OBJECT_DIRECTORY`), under
//! a store folder in the user's data. The repository's own store is only read, as an alternate: no commit, no ref, no
//! index of the task moves, and no object lands in the store the repository's worktrees share. A space without git
//! (a task's copy) goes through a bare repository of its own in the same store. What the space ignores
//! (`.gitignore`), and the paths given as excluded, are left out.
//!
//! Restoring a space to a snapshot comes with the checks of a change (`change_checks.json`), in the next lot.

use std::path::{Path, PathBuf};

/// A snapshot: the tree of `root`, kept in `store`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Snapshot {
    pub tree: String,
    pub root: PathBuf,
    pub store: PathBuf,
}

/// A file changed since a snapshot: `added`, `modified` or `deleted`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Change {
    pub path: String,
    pub status: String,
}

/// What changed since a snapshot: the files, and the unified diff.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Changes {
    pub files: Vec<Change>,
    pub diff: String,
}

impl Changes {
    /// The changed paths no announced edit explains, in the order of the files.
    pub fn unannounced(&self, announced: &[String]) -> Vec<String> {
        let _ = announced;
        Vec::new()
    }
}

/// The store of a space's snapshots by default: `<data>/workspace-snapshots/<a digest of its path>`.
pub fn default_store(root: &Path) -> Result<PathBuf, String> {
    let _ = root;
    Err("default_store: not written yet".into())
}

/// Takes the snapshot of `root` into `store`, leaving out `exclude` (paths relative to `root`).
pub fn take(root: &Path, store: &Path, exclude: &[String]) -> Result<Snapshot, String> {
    Ok(Snapshot { tree: String::new(), root: root.to_path_buf(), store: store.to_path_buf() })
        .map(|s| {
            let _ = exclude;
            s
        })
}

/// What changed in the snapshot's space since it was taken.
pub fn changes(snapshot: &Snapshot, exclude: &[String]) -> Result<Changes, String> {
    let _ = (snapshot, exclude);
    Ok(Changes::default())
}

#[cfg(test)]
#[path = "workspace_snapshot/destructive_diffs_tests.rs"]
mod destructive_diffs_tests;
#[cfg(test)]
#[path = "workspace_snapshot/no_object_in_the_repository_tests.rs"]
mod no_object_in_the_repository_tests;
#[cfg(test)]
#[path = "workspace_snapshot/without_git_tests.rs"]
mod without_git_tests;
#[cfg(test)]
#[path = "workspace_snapshot/test_support.rs"]
mod test_support;
