//! Witnesses of [`super::repos_under`] and of the refusal of a mixed index (5 December 2026).

use super::*;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git").args(args).current_dir(dir).output().expect("git");
    assert!(out.status.success(), "git {args:?} in {} : {}", dir.display(), String::from_utf8_lossy(&out.stderr));
}

/// A repository at `dir` with one committed file.
fn repo(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q", "-b", "main"]);
    git(dir, &["config", "user.name", "t"]);
    git(dir, &["config", "user.email", "t@example.invalid"]);
    std::fs::write(dir.join("lib.rs"), "pub fn f() {}\n").unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "one"]);
}

fn profile(name: &str) -> WalkProfile {
    RepoTable::shipped().profile(name).unwrap().clone()
}

fn roots(found: &ReposUnder) -> Vec<PathBuf> {
    found.repos.iter().map(|r| r.root.clone()).collect()
}

#[test]
fn two_repositories_side_by_side_are_found_with_their_tracked_files() {
    let t = tempfile::tempdir().unwrap();
    repo(&t.path().join("a"));
    repo(&t.path().join("b"));
    let found = repos_under(t.path(), &profile("listing")).unwrap();
    let base = t.path().canonicalize().unwrap();
    assert_eq!(roots(&found), vec![base.join("a"), base.join("b")]);
    assert!(found.repos.iter().all(|r| r.kind == RepoKind::Repository && r.tracked_files == Some(1)), "{found:?}");
    assert_eq!((found.enclosing.as_ref(), found.truncated.as_ref()), (None, None));
}

#[test]
fn a_linked_worktree_and_a_submodule_are_told_apart_from_a_repository() {
    let t = tempfile::tempdir().unwrap();
    let a = t.path().join("a");
    repo(&a);
    git(&a, &["worktree", "add", "-q", "-b", "other", "../a-wt"]);
    // A submodule's layout, without the network: `.git` names `<parent>/.git/modules/<name>`, which has no commondir.
    std::fs::create_dir_all(a.join(".git/modules/sub")).unwrap();
    std::fs::create_dir_all(a.join("sub")).unwrap();
    std::fs::write(a.join("sub/.git"), "gitdir: ../.git/modules/sub\n").unwrap();
    let found = repos_under(t.path(), &profile("listing")).unwrap();
    let by_root = |p: &str| found.repos.iter().find(|r| r.root.ends_with(p)).unwrap_or_else(|| panic!("{p} not found: {found:?}"));
    let a_git = a.join(".git").canonicalize().unwrap();
    assert_eq!(by_root("a").kind, RepoKind::Repository);
    assert_eq!((by_root("a-wt").kind, &by_root("a-wt").common_dir), (RepoKind::LinkedWorktree, &a_git), "a linked worktree shares its repository's common dir");
    assert_eq!(by_root("sub").kind, RepoKind::Submodule);
}

#[test]
fn the_bounds_of_the_table_hold_depth_skipped_folders_and_symbolic_links() {
    let t = tempfile::tempdir().unwrap();
    repo(&t.path().join("x/y/deep"));
    repo(&t.path().join("node_modules/pkg"));
    repo(&t.path().join("elsewhere/linked"));
    std::fs::create_dir_all(t.path().join("near")).unwrap();
    std::os::unix::fs::symlink(t.path().join("elsewhere/linked"), t.path().join("near/link")).unwrap();
    let mut p = profile("listing");
    p.max_depth = 2;
    let found = repos_under(&t.path().join("near"), &p).unwrap();
    assert!(found.repos.is_empty(), "a symbolic link is not followed: {found:?}");
    let found = repos_under(t.path(), &p).unwrap();
    let base = t.path().canonicalize().unwrap();
    assert_eq!(roots(&found), vec![base.join("elsewhere/linked")], "depth 3 is beyond max_depth 2, and node_modules is never entered");
    assert_eq!(
        found.truncated,
        Some(Truncation { bound: Bound::MaxDepth, limit: 2, at: base.join("x/y") }),
        "the walk says which bound cut it and where"
    );
    p.max_depth = 8;
    p.max_dirs = 2;
    let found = repos_under(t.path(), &p).unwrap();
    assert!(found.truncated.as_ref().is_some_and(|t| t.bound == Bound::MaxDirs && t.limit == 2), "a walk stopped at its bound says so: {found:?}");
}

#[test]
fn the_shipped_table_skips_what_the_indexer_skips_and_refuses_an_unknown_key() {
    let table = RepoTable::shipped();
    for name in ["index", "listing"] {
        let p = table.profile(name).unwrap();
        for d in crate::code::SKIPPED_DIRS {
            assert!(p.skip_dirs.iter().any(|s| s == d), "profile {name} skips {d}, as the indexer does");
        }
    }
    assert!(table.profile("index").unwrap().respect_gitignore, "the index profile sees what the indexer sees");
    let e = RepoTable::from_json(r#"{"profiles": {"p": {"max_depth": 1, "depht": 2}}}"#).unwrap_err();
    assert!(e.contains("depht"), "{e}");
}

#[test]
fn an_index_over_several_repositories_is_refused_and_one_over_a_single_one_is_not() {
    let t = tempfile::tempdir().unwrap();
    repo(&t.path().join("a"));
    repo(&t.path().join("b"));
    let p = profile("index");
    let refusal = mixed_index_refusal(&repos_under(t.path(), &p).unwrap(), &p).expect("two repositories: refused");
    let base = t.path().canonicalize().unwrap();
    for needle in ["un index par dépôt", "Rien n'a été écrit", "attach_worktree", &base.join("a").display().to_string(), &base.join("b").display().to_string()] {
        assert!(refusal.contains(needle), "the refusal says « {needle} »: {refusal}");
    }
    assert_eq!(mixed_index_refusal(&repos_under(&t.path().join("a"), &p).unwrap(), &p), None, "one repository: indexed");
    std::fs::create_dir_all(t.path().join("a/src/deep")).unwrap();
    let inside = repos_under(&t.path().join("a/src/deep"), &p).unwrap();
    assert_eq!(inside.enclosing.as_ref().map(|r| r.root.clone()), Some(base.join("a")), "a folder inside a repository lies in it");
    assert_eq!(mixed_index_refusal(&inside, &p), None);
    // A submodule belongs to its parent's index.
    std::fs::create_dir_all(t.path().join("a/.git/modules/sub")).unwrap();
    std::fs::create_dir_all(t.path().join("a/sub")).unwrap();
    std::fs::write(t.path().join("a/sub/.git"), "gitdir: ../.git/modules/sub\n").unwrap();
    assert_eq!(mixed_index_refusal(&repos_under(&t.path().join("a"), &p).unwrap(), &p), None, "a submodule is not a second index");
}

#[test]
fn the_index_tool_refuses_a_folder_of_several_repositories_before_writing_anything() {
    use crate::dataflow::node::NodeContext;
    use crate::dataflow::node_registry::NodeFactory;
    let t = tempfile::tempdir().unwrap();
    repo(&t.path().join("a"));
    repo(&t.path().join("b"));
    let mut services = crate::dataflow::ServiceRegistry::new();
    let source: std::sync::Arc<dyn crate::code_tools::FileSource> = std::sync::Arc::new(crate::code_tools::WorkingTree::new(t.path()));
    services.register(crate::code_tools::FILE_SOURCE_SERVICE, source);
    let mut ctx = NodeContext::with_services(std::sync::Arc::new(services));
    let mut node = crate::dataflow::index_nodes::IndexNodeFactory.create("index", &serde_json::json!({"confirm": true})).unwrap();
    let e = node.execute(&mut ctx).expect_err("an index over two repositories is refused");
    assert!(e.contains("un index par dépôt") && e.contains("attach_worktree"), "the refusal, before the catalog is even asked for: {e}");
}
