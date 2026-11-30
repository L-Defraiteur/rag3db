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
//! Restoring a space to a snapshot comes with the checks of a change (`change_checks.json`), in the next lot; the
//! graph nodes, with the teammate that wires them after each tool.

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
        self.files.iter().filter(|c| !announced.iter().any(|a| a == &c.path)).map(|c| c.path.clone()).collect()
    }
}

/// The store of a space's snapshots by default: `<data>/workspace-snapshots/<a digest of its path>`.
pub fn default_store(root: &Path) -> Result<PathBuf, String> {
    use std::hash::{Hash, Hasher};
    let canonical = root.canonicalize().map_err(|e| format!("{}: {e}", root.display()))?;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    canonical.hash(&mut h);
    Ok(crate::code_tree::Roots::of_user()?.data.join("workspace-snapshots").join(format!("{:016x}", h.finish())))
}

/// How the space is read: its repository's objects as an alternate, or a bare repository of the store's own.
enum Mode {
    Repository { objects: PathBuf },
    Private,
}

fn mode_of(root: &Path, store: &Path) -> Result<Mode, String> {
    for sub in ["objects/info", "objects/pack"] {
        std::fs::create_dir_all(store.join(sub)).map_err(|e| format!("{}: {e}", store.display()))?;
    }
    let out = std::process::Command::new("git")
        .current_dir(root)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if out.status.success() {
        let common = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
        return Ok(Mode::Repository { objects: common.join("objects") });
    }
    let bare = store.join("repo.git");
    if !bare.join("HEAD").exists() {
        run_plain(store, &["init", "-q", "--bare", "repo.git"])?;
    }
    Ok(Mode::Private)
}

fn run_plain(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = std::process::Command::new("git").current_dir(dir).args(args).output().map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// A git command on the space, its index and its new objects in the store; the repository's store only read.
fn run(mode: &Mode, root: &Path, store: &Path, args: &[&str]) -> Result<String, String> {
    let mut c = std::process::Command::new("git");
    c.current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env("GIT_INDEX_FILE", store.join("index"))
        .env("GIT_OBJECT_DIRECTORY", store.join("objects"));
    match mode {
        Mode::Repository { objects } => {
            c.env("GIT_ALTERNATE_OBJECT_DIRECTORIES", objects);
        }
        Mode::Private => {
            c.env_remove("GIT_ALTERNATE_OBJECT_DIRECTORIES").env("GIT_DIR", store.join("repo.git")).env("GIT_WORK_TREE", root);
        }
    }
    let out = c.args(args).output().map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The tree of the space as it is now, written into the store.
fn tree_now(mode: &Mode, root: &Path, store: &Path, exclude: &[String]) -> Result<String, String> {
    let excluded: Vec<String> = exclude.iter().map(|e| format!(":(exclude){e}")).collect();
    let mut add = vec!["add", "-A", "--", "."];
    add.extend(excluded.iter().map(String::as_str));
    run(mode, root, store, &add)?;
    Ok(run(mode, root, store, &["write-tree"])?.trim().to_string())
}

/// Takes the snapshot of `root` into `store`, leaving out `exclude` (paths relative to `root`).
pub fn take(root: &Path, store: &Path, exclude: &[String]) -> Result<Snapshot, String> {
    let mode = mode_of(root, store)?;
    let tree = tree_now(&mode, root, store, exclude)?;
    Ok(Snapshot { tree, root: root.to_path_buf(), store: store.to_path_buf() })
}

/// What changed in the snapshot's space since it was taken: the files, relative to the space, and the unified diff.
pub fn changes(snapshot: &Snapshot, exclude: &[String]) -> Result<Changes, String> {
    let (root, store) = (snapshot.root.as_path(), snapshot.store.as_path());
    let mode = mode_of(root, store)?;
    let now = tree_now(&mode, root, store, exclude)?;
    let listed = run(&mode, root, store, &["diff-tree", "-r", "-z", "--no-renames", "--relative", "--name-status", &snapshot.tree, &now])?;
    let mut parts = listed.split('\0').filter(|p| !p.is_empty());
    let mut files = Vec::new();
    while let (Some(status), Some(path)) = (parts.next(), parts.next()) {
        let status = match status {
            "A" => "added",
            "D" => "deleted",
            _ => "modified",
        };
        files.push(Change { path: path.to_string(), status: status.to_string() });
    }
    let diff = if files.is_empty() {
        String::new()
    } else {
        run(&mode, root, store, &["diff", "--no-color", "--no-ext-diff", "--no-renames", "--relative", &snapshot.tree, &now])?
    };
    Ok(Changes { files, diff })
}

/// **The diff of `paths` since the snapshot**, binary included, so that [`reapply`] can put it back as it was made.
pub fn diff_of(snapshot: &Snapshot, paths: &[String], exclude: &[String]) -> Result<String, String> {
    let (root, store) = (snapshot.root.as_path(), snapshot.store.as_path());
    let mode = mode_of(root, store)?;
    let now = tree_now(&mode, root, store, exclude)?;
    let mut args = vec!["diff", "--binary", "--no-color", "--no-ext-diff", "--no-renames", "--relative", snapshot.tree.as_str(), now.as_str(), "--"];
    args.extend(paths.iter().map(String::as_str));
    run(&mode, root, store, &args)
}

/// **Applies a kept diff to `root`, only if it applies cleanly** (30 Nov 2026, the yes on an unannounced change's card):
/// checked first, never forced; the error says why when the files have moved since.
pub fn reapply(root: &Path, patch: &Path) -> Result<(), String> {
    let apply = |check: bool| -> Result<(), String> {
        let mut c = std::process::Command::new("git");
        c.current_dir(root).env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_INDEX_FILE").env_remove("GIT_OBJECT_DIRECTORY");
        c.arg("apply").arg("--whitespace=nowarn");
        if check {
            c.arg("--check");
        }
        let out = c.arg(patch).output().map_err(|e| format!("git apply: {e}"))?;
        if out.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
    };
    apply(true)?;
    apply(false)
}

/// **Puts the snapshot's `paths` back as they were** (30 Nov 2026): a path the snapshot holds is written again from
/// it, one it does not hold (a file added since) is removed. Nothing else of the space is touched: never a reset nor a
/// clean of the whole. Gives back the paths restored.
pub fn restore(snapshot: &Snapshot, paths: &[String]) -> Result<Vec<String>, String> {
    let (root, store) = (snapshot.root.as_path(), snapshot.store.as_path());
    let mode = mode_of(root, store)?;
    let mut done = Vec::new();
    for p in paths {
        let held = !run(&mode, root, store, &["ls-tree", "--name-only", &snapshot.tree, "--", p])?.trim().is_empty();
        if held {
            run(&mode, root, store, &["checkout", &snapshot.tree, "--", p])?;
        } else {
            match std::fs::remove_file(root.join(p)) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("{p}: {e}")),
            }
        }
        done.push(p.clone());
    }
    Ok(done)
}

#[cfg(test)]
#[path = "workspace_snapshot/destructive_diffs_tests.rs"]
mod destructive_diffs_tests;
#[cfg(test)]
#[path = "workspace_snapshot/no_object_in_the_repository_tests.rs"]
mod no_object_in_the_repository_tests;
#[cfg(test)]
#[path = "workspace_snapshot/support_for_tests.rs"]
mod support_for_tests;
#[cfg(test)]
#[path = "workspace_snapshot/without_git_tests.rs"]
mod without_git_tests;
