//! **A check already red before the change judges only what the change adds** (banc, 1 Dec 2026: on a copy whose
//! `cargo check` failed before any write — a dependency by path absent —, the net undid every right edit, and the
//! teammate tried five ways, paying each). The check is played on the state before the change; already red, a change is
//! undone only when it adds errors, and what is given back is those errors alone. A module of its own.

use super::*;
use crate::workspace_snapshot::{changes, take};

const LIB: &str = "pub mod broken;\npub const EMBEDDING_CACHE_MAX: usize = 100;\n";
const BROKEN: &str = "pub fn b() -> u32 {\n    \"not a number\"\n}\n";

fn crate_at(root: &Path, dependency: bool) {
    std::fs::create_dir_all(root.join("src")).unwrap();
    let dep = if dependency { "\n[dependencies]\nabsent = { path = \"../absent\" }\n" } else { "" };
    std::fs::write(root.join("Cargo.toml"), format!("[package]\nname = \"small\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{dep}\n[workspace]\n")).unwrap();
    std::fs::write(root.join(".gitignore"), "target/\n").unwrap();
    std::fs::write(root.join("src/lib.rs"), LIB).unwrap();
    std::fs::write(root.join("src/broken.rs"), BROKEN).unwrap();
}

fn never_a_graph(_: &str, _: &str) -> Result<(), String> {
    panic!("no graph in this case")
}

#[test]
fn a_right_change_on_a_check_red_before_is_kept() {
    for dependency in [true, false] {
        let d = tempfile::tempdir().unwrap();
        let (root, store) = (d.path().join("small"), d.path().join("store"));
        crate_at(&root, dependency);
        let table = Table::of(None).expect("the shipped table");
        let snap = take(&root, &store, &[]).unwrap();
        let right = LIB.replace("100", "200");
        std::fs::write(root.join("src/lib.rs"), &right).unwrap();
        let verdict = judge(&snap, &changes(&snap, &[]).unwrap(), &table, &never_a_graph).unwrap();
        let Verdict::Kept(outcomes) = &verdict else { panic!("a change that adds no error is kept (absent dependency: {dependency}): {verdict:?}") };
        let rust = outcomes.iter().find(|o| o.check == "rust").expect("the Rust check ran");
        assert!(rust.red_before, "the check is said red before the change: {rust:?}");
        assert_eq!(std::fs::read_to_string(root.join("src/lib.rs")).unwrap(), right, "the change stays");
    }
}

#[test]
fn a_change_that_adds_an_error_to_a_red_check_is_given_back_with_that_error_alone() {
    let d = tempfile::tempdir().unwrap();
    let (root, store) = (d.path().join("small"), d.path().join("store"));
    crate_at(&root, false);
    let table = Table::of(None).expect("the shipped table");
    let snap = take(&root, &store, &[]).unwrap();
    std::fs::write(root.join("src/lib.rs"), format!("{LIB}pub const LABEL: u32 = \"added\";\n")).unwrap();
    let verdict = judge(&snap, &changes(&snap, &[]).unwrap(), &table, &never_a_graph).unwrap();
    let Verdict::Returned { outcomes, .. } = &verdict else { panic!("a change that adds an error is given back: {verdict:?}") };
    let rust = outcomes.iter().find(|o| o.check == "rust").expect("the Rust check ran");
    assert!(rust.said.contains("src/lib.rs") && !rust.said.contains("src/broken.rs"), "the added error alone, not the one before: {rust:?}");
    assert_eq!(std::fs::read_to_string(root.join("src/lib.rs")).unwrap(), LIB, "the file is back as it was");
}
