//! **One reading of the thread's table, key by key** (1 Dec 2026, ED and archi: a person's older copy of
//! `teammate/thread.json` without `tools` or `names` lost them for the thread and the progress line, the whole copy
//! taking the place of the shipped table). Each key comes from the person's copy when it has it, else from the shipped
//! table; the thread, the progress line and the journal read the same. A module of its own.

use super::*;

#[test]
fn a_copy_with_one_key_keeps_the_shipped_others() {
    let d = tempfile::tempdir().unwrap();
    let copy = d.path().join("templates/teammate");
    std::fs::create_dir_all(&copy).unwrap();
    std::fs::write(copy.join("thread.json"), r#"{ "verbosity": { "default": "verbose", "values": ["conversation", "verbose"] } }"#).unwrap();
    let t = table_in(Some(d.path()));
    assert_eq!(t["verbosity"]["default"], "verbose", "the person's key is taken: {t:#}");
    for k in ["tools", "names", "progress", "journal", "conversation"] {
        assert!(!t[k].is_null(), "the shipped `{k}` is kept, the copy not having it: {t:#}");
    }
}
