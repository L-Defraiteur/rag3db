//! **A change that breaks the build is given back, with the error, and undone** (DeepSeek's case d of 29 Nov 2026: the
//! three lines that define a fingerprint removed, the fingerprint still read). In a small crate of its own, the same
//! removal: the Rust check fails and names the value no longer found, the file is back as it was before, and a file
//! the space ignores, written meanwhile, is left alone. A change that builds is kept. A module of its own.

use super::*;
use crate::workspace_snapshot::{changes, take};

const BEFORE: &str = "pub fn fingerprint_of(x: u64) -> u64 {\n    let fingerprint = x.wrapping_mul(31);\n    fingerprint\n}\n";
const AFTER: &str = "pub fn fingerprint_of(x: u64) -> u64 {\n\n    fingerprint\n}\n";
const BUILDS: &str = "pub fn fingerprint_of(x: u64) -> u64 {\n    x.wrapping_mul(37)\n}\n";

fn crate_at(root: &Path) {
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("Cargo.toml"), "[package]\nname = \"small\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n").unwrap();
    std::fs::write(root.join(".gitignore"), "target/\n").unwrap();
    std::fs::write(root.join("src/lib.rs"), BEFORE).unwrap();
}

fn never_a_graph(_: &str, _: &str) -> Result<(), String> {
    panic!("no graph in this case")
}

#[test]
fn a_change_that_breaks_the_build_is_given_back_with_the_error_and_undone() {
    let d = tempfile::tempdir().unwrap();
    let (root, store) = (d.path().join("small"), d.path().join("store"));
    crate_at(&root);
    let table = Table::of(None).expect("the shipped table");
    let snap = take(&root, &store, &[]).unwrap();

    std::fs::write(root.join("src/lib.rs"), AFTER).unwrap();
    let verdict = judge(&snap, &changes(&snap, &[]).unwrap(), &table, &never_a_graph).unwrap();
    let Verdict::Returned { outcomes, restored } = verdict else { panic!("a broken build is given back: {verdict:?}") };
    let rust = outcomes.iter().find(|o| o.check == "rust").expect("the Rust check ran");
    assert!(!rust.ok && rust.said.contains("fingerprint"), "the check names the value no longer found: {rust:?}");
    assert_eq!(restored, vec!["src/lib.rs".to_string()], "only the diff's path is restored");
    assert_eq!(std::fs::read_to_string(root.join("src/lib.rs")).unwrap(), BEFORE, "the file is back as it was");
    assert!(root.join("target").exists(), "the check's own build is left where it is");

    std::fs::write(root.join("src/lib.rs"), BUILDS).unwrap();
    let kept = judge(&snap, &changes(&snap, &[]).unwrap(), &table, &never_a_graph).unwrap();
    assert!(matches!(kept, Verdict::Kept(ref o) if o.iter().all(|o| o.ok)), "a change that builds is kept: {kept:?}");
    assert_eq!(std::fs::read_to_string(root.join("src/lib.rs")).unwrap(), BUILDS, "and stays");
}
