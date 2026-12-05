//! **`list_files` lists like `ls`, says its counts first, and pages** (2 December 2026, Lucie: twelve calls to count 0
//! files and 15 folders at the root of `docs/`). By a real host, `POST /call`: at depth 1 (the default) the folder's
//! files and its sub-folders, each with its number of files; `depth: all` every file; `offset` the next page;
//! `depth: 0` refused, with `all` to write. The first
//! line is the summary — the files and folders counted, the range shown, « truncated » and the next offset — in
//! Markdown, and first in the JSON (`about`).

use std::path::Path;

use serde_json::{json, Value};

use super::chat_qui_code::{depot_inscrit, hote};

fn git(dir: &Path, args: &[&str]) {
    let o = std::process::Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    assert!(o.status.success(), "git {args:?} : {}", String::from_utf8_lossy(&o.stderr));
}

#[test]
fn list_files_lists_like_ls_says_its_counts_first_and_pages() {
    let d = tempfile::tempdir().unwrap();
    let (depot, manifeste) = depot_inscrit(d.path(), true);
    // `docs/`: fifteen folders of two files each, and no file of its own; `src/a/b/c.rs` below `src/lib.rs`.
    for i in 1..=15 {
        let dir = depot.join(format!("docs/d{i:02}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.md"), "# a\n").unwrap();
        std::fs::write(dir.join("b.md"), "# b\n").unwrap();
    }
    std::fs::create_dir_all(depot.join("src/a/b")).unwrap();
    std::fs::write(depot.join("src/a/b/c.rs"), "pub fn c() {}\n").unwrap();
    git(&depot, &["add", "-A"]);
    git(&depot, &["commit", "-q", "-m", "docs et src/a/b"]);

    let model: super::chat::ChatModel = std::sync::Arc::new(|_b: &crate::backend::PreparedBackend| Err("no model in this witness".to_string()));
    let host = std::sync::Arc::new(hote(d.path(), model));
    let (_, s) = host.handle("POST", "/session", None, json!({"client": "mcp"}).to_string().as_bytes());
    let s = s["session"].as_str().unwrap().to_string();
    let call = |args: Value| -> Value {
        let (_, r) = host.handle("POST", "/call", Some(&s), json!({"manifest": manifeste, "name": "list_files", "arguments": args}).to_string().as_bytes());
        assert_eq!(r["ok"], json!(true), "list_files {args}: {r}");
        r["result"]["result"].clone()
    };
    let text = |args: Value| -> String { call(args.clone()).as_str().unwrap_or_else(|| panic!("list_files {args}: Markdown")).to_string() };
    let first = |t: &str| t.lines().next().unwrap_or("").to_string();

    // Depth 1, the default: `docs/` has no file and fifteen folders, each with its two files.
    let docs = text(json!({"path_prefix": "docs/"}));
    let summary = "30 files in 15 folders under `docs/` · depth 1: 15 folders and 0 files · showing 1–15 of 15";
    assert_eq!(first(&docs), summary, "{docs}");
    // Each folder with its size (5 December 2026): two files of 4 bytes.
    assert!(docs.contains("- `docs/d01/` — 2 files, 8 B\n") && docs.contains("- `docs/d15/` — 2 files, 8 B\n"), "{docs}");
    assert!(!docs.contains("a.md"), "depth 1 does not descend: {docs}");

    // Every level, paged: rows 11 to 20 of 30, and the next offset.
    let page = text(json!({"path_prefix": "docs/", "depth": "all", "limit": 10, "offset": 10}));
    assert_eq!(first(&page), "30 files in 15 folders under `docs/` · depth all: 30 files · showing 11–20 of 30 · truncated — next: offset=20", "{page}");
    assert!(page.lines().nth(1).is_some_and(|l| l.starts_with("- `docs/d06/a.md`")), "the eleventh file first: {page}");
    let last = text(json!({"path_prefix": "docs/", "depth": "all", "limit": 10, "offset": 20}));
    assert_eq!(first(&last), "30 files in 15 folders under `docs/` · depth all: 30 files · showing 21–30 of 30", "{last}");

    // Depth 2: the files of the fifteen folders.
    let deux = text(json!({"path_prefix": "docs/", "depth": "2", "limit": 5}));
    assert_eq!(first(&deux), "30 files in 15 folders under `docs/` · depth 2: 0 folders and 30 files · showing 1–5 of 30 · truncated — next: offset=5", "{deux}");

    // The JSON: the same summary, first, and the counts.
    let j = call(json!({"path_prefix": "docs/", "format": "json"}));
    assert_eq!(j["about"], json!(summary), "{j}");
    assert_eq!(j.as_object().and_then(|o| o.keys().next().cloned()), Some("about".to_string()), "the summary first: {j}");
    assert_eq!((j["total"].clone(), j["total_dirs"].clone(), j["dirs"].as_array().map(Vec::len)), (json!(30), json!(15), Some(15)), "{j}");
    assert_eq!(j["dirs"][0], json!({"path": "docs/d01/", "files": 2, "bytes": 8}), "{j}");

    // The workspace's root: `docs/` and `src/` as folders, with their files counted at every depth.
    // `depth: 0` reads as « no depth »: refused, the message says to write `all`.
    let (_, zero) = host.handle("POST", "/call", Some(&s), json!({"manifest": manifeste, "name": "list_files", "arguments": {"depth": 0}}).to_string().as_bytes());
    assert!(zero.to_string().contains("`all`") && zero["ok"] != json!(true), "depth 0 refused, with all to write: {zero}");
    let racine = text(json!({}));
    assert!(first(&racine).contains(" in the workspace · depth 1: "), "{racine}");
    assert!(racine.contains("- `docs/` — 30 files") && racine.contains("- `src/` — 2 files") && racine.contains("- `README.md`"), "{racine}");
}
