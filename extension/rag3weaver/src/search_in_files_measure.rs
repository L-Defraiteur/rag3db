//! **The cost of a full-text index built on the fly over a few files** (2 December 2026, Lucie's idea of
//! `search_in_files`): a file of 1, 10 and 50 MB, cut in overlapping blocks of lines, indexed by lucivy in memory and by a
//! small BM25 of our own; the time to build, the memory, what lucivy writes on disk, and the time of a query. A
//! measure, played by hand: `cargo test --lib search_in_files_measure -- --ignored --nocapture --test-threads=1`.

use std::collections::HashMap;
use std::time::Instant;

/// The text of the crate's own sources, repeated up to `bytes`.
fn corpus(bytes: usize) -> String {
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    let mut stack = vec![std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() { stack.push(p) } else if p.extension().is_some_and(|x| x == "rs") { files.push(p) }
        }
    }
    files.sort();
    let mut out = String::with_capacity(bytes + 1 << 20);
    'fill: loop {
        for f in &files {
            out.push_str(&std::fs::read_to_string(f).unwrap_or_default());
            if out.len() >= bytes { break 'fill; }
        }
    }
    out.truncate(out.floor_char_boundary(bytes));
    out
}

/// Blocks of `size` lines, every `step` lines: (first line from 1, text).
fn blocks(text: &str, size: usize, step: usize) -> Vec<(usize, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        out.push((i + 1, lines[i..(i + size).min(lines.len())].join("\n")));
        if i + size >= lines.len() { break; }
        i += step;
    }
    out
}

fn rss_kb() -> u64 {
    std::fs::read_to_string("/proc/self/status").ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("VmRSS:")).and_then(|l| l.split_whitespace().nth(1)?.parse().ok()))
        .unwrap_or(0)
}

fn disk_bytes(dir: &std::path::Path) -> (usize, u64) {
    let (mut n, mut b) = (0, 0);
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() { stack.push(p) } else { n += 1; b += e.metadata().map(|m| m.len()).unwrap_or(0) }
        }
    }
    (n, b)
}

/// A small BM25 of our own: lowercase alphanumeric tokens, an inverted index, k1 1.2, b 0.75.
struct Bm25 { postings: HashMap<String, Vec<(u32, u32)>>, lens: Vec<u32>, avg: f64 }
impl Bm25 {
    fn tokens(s: &str) -> impl Iterator<Item = String> + '_ {
        s.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|t| !t.is_empty()).map(|t| t.to_lowercase())
    }
    fn build(docs: &[(usize, String)]) -> Self {
        let mut postings: HashMap<String, Vec<(u32, u32)>> = HashMap::new();
        let mut lens = Vec::with_capacity(docs.len());
        for (i, (_, d)) in docs.iter().enumerate() {
            let mut tf: HashMap<String, u32> = HashMap::new();
            let mut n = 0;
            for t in Self::tokens(d) { *tf.entry(t).or_default() += 1; n += 1; }
            lens.push(n);
            for (t, f) in tf { postings.entry(t).or_default().push((i as u32, f)); }
        }
        let avg = lens.iter().map(|&l| l as f64).sum::<f64>() / lens.len().max(1) as f64;
        Bm25 { postings, lens, avg }
    }
    fn search(&self, q: &str, k: usize) -> Vec<(u32, f64)> {
        let n = self.lens.len() as f64;
        let mut score: HashMap<u32, f64> = HashMap::new();
        for t in Self::tokens(q) {
            let Some(p) = self.postings.get(&t) else { continue };
            let idf = ((n - p.len() as f64 + 0.5) / (p.len() as f64 + 0.5) + 1.0).ln();
            for &(d, f) in p {
                let (f, l) = (f as f64, self.lens[d as usize] as f64);
                *score.entry(d).or_default() += idf * f * 2.2 / (f + 1.2 * (0.25 + 0.75 * l / self.avg));
            }
        }
        let mut v: Vec<(u32, f64)> = score.into_iter().collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v.truncate(k);
        v
    }
}

#[test]
#[ignore = "a measure, played by hand"]
fn search_in_files_measure() {
    use lucivy_core::blob_store::MemBlobStore;
    use lucivy_core::sharded_handle::{BlobShardStorage, ShardedHandle};
    for mb in [1usize, 10, 50] {
        let text = corpus(mb << 20);
        let t = Instant::now();
        let docs = blocks(&text, 40, 30);
        let cut = t.elapsed();

        // lucivy in memory.
        let tmp = tempfile::tempdir().unwrap();
        let rss0 = rss_kb();
        let t = Instant::now();
        let store = std::sync::Arc::new(MemBlobStore::new());
        let cfg = crate::fts_handle::build_schema_config(&["content".to_string()], &[], 1).unwrap();
        let storage = BlobShardStorage::new(store.clone(), crate::fts_handle::fts_index_name("Bloc"), tmp.path());
        let handle = ShardedHandle::create_with_storage(Box::new(storage), &cfg).expect("the index");
        for (i, (_, d)) in docs.iter().enumerate() {
            crate::fts_handle::index_document(&handle, &[("content".to_string(), d.clone())], i as u64).expect("a block");
        }
        handle.commit().expect("commit");
        let build = t.elapsed();
        let rss1 = rss_kb();
        let (files, bytes) = disk_bytes(tmp.path());
        let q = |json: serde_json::Value| -> (std::time::Duration, usize) {
            let q: lucivy_core::query::QueryConfig = serde_json::from_value(json).unwrap();
            let t = Instant::now();
            let hits = handle.search_with_docs(&q, 10).expect("a search");
            (t.elapsed(), hits.len())
        };
        let (t_words, n_words) = q(serde_json::json!({"type": "contains_split", "field": "content", "value": "catalogue verrou index"}));
        let (t_typo, n_typo) = q(serde_json::json!({"type": "contains", "field": "content", "value": "catalgue", "distance": 1}));
        handle.close().ok();
        drop(handle);

        // Our own BM25.
        let rss2 = rss_kb();
        let t = Instant::now();
        let bm = Bm25::build(&docs);
        let bm_build = t.elapsed();
        let rss3 = rss_kb();
        let t = Instant::now();
        let top = bm.search("catalogue verrou index", 10);
        let bm_query = t.elapsed();

        eprintln!(
            "[mesure] {mb} Mo, {} blocs (découpe {} ms) · lucivy : bâti {} ms, +{} Mo de RSS, disque {files} fichier(s) {} o, requête mots {} ms ({n_words}), faute {} ms ({n_typo}) · BM25 maison : bâti {} ms, +{} Mo, requête {} µs ({})",
            docs.len(), cut.as_millis(), build.as_millis(), rss1.saturating_sub(rss0) / 1024, bytes,
            t_words.as_millis(), t_typo.as_millis(), bm_build.as_millis(), rss3.saturating_sub(rss2) / 1024, bm_query.as_micros(), top.len()
        );
    }
}
