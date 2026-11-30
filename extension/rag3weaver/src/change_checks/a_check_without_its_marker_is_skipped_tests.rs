//! **A check whose marker is nowhere above the file is skipped, and said so** (30 Nov 2026: a `.rs` in a repository
//! that is no crate — no `Cargo.toml` above it — was checked by `cargo check` at the root, which failed, and the change
//! was undone). The check is skipped, the change kept, and the outcome says « non vérifié », so that it is not read as a
//! green. A module of its own.

use super::*;
use crate::workspace_snapshot::{changes, take};

#[test]
fn a_check_without_its_marker_is_skipped_said_unchecked_and_the_change_kept() {
    let d = tempfile::tempdir().unwrap();
    let (root, store) = (d.path().join("not-a-crate"), d.path().join("store"));
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src/lib.rs"), "pub fn one() -> u32 { 1 }\n").unwrap();
    let table = Table::of(None).unwrap();
    let snap = take(&root, &store, &[]).unwrap();
    std::fs::write(root.join("src/lib.rs"), "pub fn one() -> u32 { 2 }\n").unwrap();
    let verdict = judge(&snap, &changes(&snap, &[]).unwrap(), &table, &|_, _| Ok(())).unwrap();
    let Verdict::Kept(outcomes) = verdict else { panic!("a check without its marker is skipped, not failed: {verdict:?}") };
    let rust = outcomes.iter().find(|o| o.check == "rust").expect("the Rust check is said");
    assert!(rust.skipped && rust.said.contains("non vérifié : aucun Cargo.toml au-dessus de src/lib.rs"), "said unchecked: {rust:?}");
    assert_eq!(std::fs::read_to_string(root.join("src/lib.rs")).unwrap(), "pub fn one() -> u32 { 2 }\n", "the change kept");
}
