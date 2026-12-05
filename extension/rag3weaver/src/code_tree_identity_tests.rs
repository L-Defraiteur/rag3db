//! Identity is an occurrence's canonical root, not its name or Git common directory.
use super::*;

fn register(roots: &Roots, key: &str, root: &Path, label: &str) -> PathBuf {
    let manifest = roots.config.join(key).join("templates/backends/code/custom.json");
    std::fs::create_dir_all(manifest.parent().unwrap()).unwrap();
    std::fs::write(&manifest, serde_json::json!({"name":label,"database":roots.data.join(format!("{key}.rag3db")),"tools":{},"workspace":{"root":root}}).to_string()).unwrap();
    manifest
}

#[test]
fn canonical_occurrences_preserve_custom_manifests_and_allocate_labels_without_overwriting() {
    let d = tempfile::tempdir().unwrap();
    let roots = Roots { config:d.path().join("config"), data:d.path().join("data") };
    let a = d.path().join("A/server");
    let b = d.path().join("B/server");
    for root in [&a, &b] { std::fs::create_dir_all(root).unwrap(); }
    let m = register(&roots, "legacy-storage", &a, "server");
    let original = std::fs::read(&m).unwrap();
    assert_eq!(roots.manifest_for_tree(&a).unwrap(), Some(m.clone()));
    assert!(roots.manifest_for_tree(&b).unwrap().is_none());
    let (key, label) = roots.available_tree_slot(&b).unwrap();
    assert_eq!(label, "server (1)");
    let n = register(&roots, &key, &b, &label);
    assert_eq!(roots.manifest_for_tree(&b).unwrap(), Some(n));
    assert_eq!(std::fs::read(&m).unwrap(), original);
    std::fs::write(roots.marque_de_l_atelier("legacy-storage"), "owned A").unwrap();
    assert!(roots.mark_for_tree(&a).unwrap().unwrap().is_file());
    assert!(!roots.mark_for_tree(&b).unwrap().unwrap().exists());
    #[cfg(unix)] {
        let alias = d.path().join("alias");
        std::os::unix::fs::symlink(&a, &alias).unwrap();
        assert_eq!(roots.manifest_for_tree(&alias).unwrap(), Some(m.clone()));
    }
    register(&roots, "duplicate", &a, "duplicate");
    assert!(roots.manifest_for_tree(&a).unwrap_err().contains("ambigu"));
}

#[test]
fn storage_slots_refuse_existing_database_sidecars_and_dangling_links() {
    let d = tempfile::tempdir().unwrap();
    let roots = Roots { config:d.path().join("config"), data:d.path().join("data") };
    let root = d.path().join("server");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&roots.data).unwrap();
    std::fs::write(roots.data.join("code-server.rag3db.readers"), "old lock").unwrap();
    #[cfg(unix)] {
        std::fs::create_dir_all(&roots.config).unwrap();
        std::os::unix::fs::symlink("missing", roots.config.join("code-server-1")).unwrap();
        assert_eq!(roots.available_tree_slot(&root).unwrap().0, "code-server-2");
    }
    assert_eq!(std::fs::read(roots.data.join("code-server.rag3db.readers")).unwrap(), b"old lock");
}

#[test]
fn two_linked_worktrees_share_git_but_never_the_registered_occurrence() {
    let d = tempfile::tempdir().unwrap();
    let roots = Roots { config:d.path().join("config"), data:d.path().join("data") };
    let a = d.path().join("A/server");
    let b = d.path().join("B/server");
    std::fs::create_dir_all(&a).unwrap();
    for args in [vec!["init", "-q", "-b", "main"], vec!["-c", "user.name=Fixture", "-c", "user.email=fixture@example.org", "commit", "-q", "--allow-empty", "-m", "fixture"], vec!["worktree", "add", "-q", "-b", "other", b.to_str().unwrap()]] {
        assert!(Command::new("git").args(args).current_dir(&a).status().unwrap().success());
    }
    let m = register(&roots, "first", &a, "server");
    assert!(roots.manifest_for_tree(&b).unwrap().is_none());
    let (key, label) = roots.available_tree_slot(&b).unwrap();
    let n = register(&roots, &key, &b, &label);
    assert_ne!(m, n);
    assert_eq!(roots.manifest_for_tree(&a).unwrap(), Some(m));
    assert_eq!(roots.manifest_for_tree(&b).unwrap(), Some(n));
}
