//! **`glob` reads under a view, like `list_files` and `grep_files`** (2 December 2026: a task of twelve calls met
//! « l'outil glob ne lit pas sous une vue »). End to end through the host: a view opened by `open_view`, a file added to
//! its worktree without a commit, `glob` called with `view` — the file is found, and the first line is the summary.

use serde_json::{json, Value};

use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index as wait_for_the_index, petit_depot as small_repository};

#[test]
fn glob_reads_the_worktree_of_a_view_uncommitted_files_included() {
    let dir = tempfile::tempdir().unwrap();
    let workshop = atelier(dir.path());
    let repository = small_repository(&dir.path().join("B"));
    workshop.appeler("attach_worktree", json!({ "path": repository })).unwrap();
    wait_for_the_index(&workshop, &repository);
    let tree = crate::code_tree::name_of_tree(&repository.canonicalize().unwrap()).unwrap();
    let manifest = workshop.host.racines_de_code().unwrap().manifest(&tree);
    let space = dir.path().join("e/git_workspaces");
    std::fs::create_dir_all(space.join("witness")).unwrap();
    let table = dir.path().join("e/dossiers-des-sessions.json");
    std::fs::write(&table, json!({ "witness": "witness" }).to_string()).unwrap();
    workshop.host.set_espace(space, table);
    workshop.host.set_vues_dir(dir.path().join("e/vues"));
    let body = json!({ "client": "mcp (pid 1)", "claude": { "session_id": "S1", "name": "witness" } }).to_string();
    let (_, opened) = workshop.host.handle("POST", "/session", None, body.as_bytes());
    let session = opened["session"].as_str().unwrap().to_string();
    let view = workshop.host.open_view(Some(&session), &manifest, "glob", None);
    assert_eq!(view["ok"], json!(true), "{view}");
    assert!(workshop.host.attendre_l_ecriture_des_vues(std::time::Duration::from_secs(120)), "the view's layer is not written");
    let worktree = std::path::PathBuf::from(view["path"].as_str().unwrap());
    let layer = view["layer"].as_str().expect("the view's layer").to_string();
    std::fs::create_dir_all(worktree.join("src/neuf")).unwrap();
    std::fs::write(worktree.join("src/neuf/vue_seule.rs"), "pub fn vue_seule() {}\n").unwrap();

    let hosted = workshop.host.hosted(&manifest).unwrap();
    let glob = |args: Value| -> Result<Value, String> { workshop.host.with_backend(&hosted, |b| b.call("glob", args)).and_then(|r| r) };
    let found = glob(json!({ "pattern": "**/*.rs", "view": { "layer": layer } })).unwrap_or_else(|e| panic!("glob under the view: {e}"));
    let text = found["result"].as_str().unwrap_or_else(|| panic!("the Markdown: {found}"));
    let first = text.lines().find(|l| !l.starts_with('>') && !l.trim().is_empty()).unwrap_or("");
    assert!(first.contains(" paths for `**/*.rs`") && first.contains("showing 1–"), "the summary first: {text}");
    assert!(text.contains("src/neuf/vue_seule.rs"), "the uncommitted file of the view's worktree is found: {text}");
    let _ = workshop.host.close_view(Some(&session), &manifest, &view["name"].as_str().unwrap().to_string(), true);
}
