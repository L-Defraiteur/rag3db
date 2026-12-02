//! **Under a view, cargo builds in the view's target** (ticket `2026-11-21-sous-une-vue-cargo-ecrit-le-target-partage-du-depot.md`):
//! the witness of the lot `view-target`, in a file of its own.

use super::*;

/// Removes the view's target the witness built, only when it is the one `open_view` noted (under
/// `~/.cache/rag3weaver-build/`, ending with the witness's lot).
struct RemoveViewTarget(std::path::PathBuf);
impl Drop for RemoveViewTarget {
    fn drop(&mut self) {
        let sous_le_cache = std::env::var_os("HOME").is_some_and(|h| self.0.starts_with(std::path::Path::new(&h).join(".cache/rag3weaver-build")));
        if sous_le_cache && self.0.to_string_lossy().ends_with("-cible") {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

/// **`cargo check` under an opened view writes the view's own target**: the sandbox's `{repo_target}` was the
/// repository's shared target, the same for every view and the main tree, so two views building at once waited on its
/// lock and rebuilt each other. It is the target `open_view` noted for the view.
#[test]
fn cargo_under_a_view_builds_in_the_views_target() {
    let v = opened_view("cible");
    let _remove = RemoveViewTarget(v.target.clone());
    std::fs::write(
        v.chemin.join("Cargo.toml"),
        "[package]\nname = \"essai_cible\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\npath = \"src/lib.rs\"\n\n[workspace]\n",
    )
    .unwrap();
    let r = v.a.host.call(Some(&v.s), &v.manifeste, "run_command", json!({"command": "cargo check --offline"}));
    assert_eq!(r["ok"], json!(true), "cargo check under the view: {r}");
    let sortie = r["result"]["result"].as_str().unwrap_or_default();
    assert!(sortie.contains("code 0"), "cargo check failed under the view: {sortie}");
    assert!(v.target.join("debug").is_dir(), "cargo did not build in the view's target {}: {sortie}", v.target.display());
}
