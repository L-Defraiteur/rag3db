//! **`search_in_files`: a full-text search built on the fly over the files an agent names** (2 December 2026, Lucie's
//! idea, the hybrid validated). The files are cut in overlapping blocks of lines; a BM25 over every block answers at
//! once; the backend's sparse signal (`models.sparse`, bge-m3's lexical weights) embeds the blocks under a deadline,
//! those that hold the question's words first, and its ranking is fused with the BM25's. The sparse vectors are kept
//! in a process cache under the hash of their text, about three minutes after their last use: the next search on the
//! same files costs only the dot products, resumes where the deadline cut, and a modified file has only its changed
//! blocks embedded again. Nothing is written on disk.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::sparse_index::SparseVector;

/// Lines per block, and the step between two blocks (an overlap of three lines).
pub const BLOCK_LINES: usize = 12;
pub const BLOCK_STEP: usize = 9;
pub const DEFAULT_DEADLINE_MS: u64 = 5_000;
pub const MAX_DEADLINE_MS: u64 = 60_000;
pub const DEFAULT_CACHE_S: u64 = 180;
pub const DEFAULT_LIMIT: usize = 5;
pub const MAX_LIMIT: usize = 50;
/// The cache's bound: past it, the vectors least recently used leave first.
const CACHE_MAX_BYTES: usize = 256 << 20;
/// Blocks embedded per call to the sparse embedder.
const BATCH: usize = 16;

/// A block of a file: its lines (from 1, inclusive) and its text.
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct Block {
    pub path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub text: String,
}

/// A file cut in overlapping blocks of lines.
pub fn blocks_of(path: &str, text: &str) -> Vec<Block> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let end = (i + BLOCK_LINES).min(lines.len());
        out.push(Block { path: path.to_string(), start_line: i + 1, end_line: end, text: lines[i..end].join("\n") });
        if end == lines.len() {
            break;
        }
        i += BLOCK_STEP;
    }
    out
}

struct Kept {
    vector: SparseVector,
    used: Instant,
    bytes: usize,
}

fn cache() -> &'static Mutex<HashMap<String, Kept>> {
    static C: OnceLock<Mutex<HashMap<String, Kept>>> = OnceLock::new();
    C.get_or_init(Default::default)
}

/// The vectors older than `ttl` leave; past the bound, the least recently used too.
fn sweep(c: &mut HashMap<String, Kept>, ttl: Duration) {
    c.retain(|_, k| k.used.elapsed() <= ttl);
    let mut total: usize = c.values().map(|k| k.bytes).sum();
    if total > CACHE_MAX_BYTES {
        let mut by_age: Vec<(String, Instant, usize)> = c.iter().map(|(h, k)| (h.clone(), k.used, k.bytes)).collect();
        by_age.sort_by_key(|(_, t, _)| *t);
        for (h, _, b) in by_age {
            if total <= CACHE_MAX_BYTES {
                break;
            }
            c.remove(&h);
            total -= b;
        }
    }
}

fn dot(a: &SparseVector, b: &SparseVector) -> f32 {
    let (mut i, mut j, mut s) = (0, 0, 0.0);
    while i < a.indices.len() && j < b.indices.len() {
        match a.indices[i].cmp(&b.indices[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                s += a.values[i] * b.values[j];
                i += 1;
                j += 1;
            }
        }
    }
    s
}

fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect()
}

/// BM25 of `query` over the blocks (k1 1.2, b 0.75).
fn bm25(blocks: &[Block], query: &str) -> Vec<f32> {
    let docs: Vec<HashMap<String, f32>> = blocks
        .iter()
        .map(|b| {
            let mut tf = HashMap::new();
            for w in words(&b.text) {
                *tf.entry(w).or_insert(0.0) += 1.0;
            }
            tf
        })
        .collect();
    let lens: Vec<f32> = docs.iter().map(|d| d.values().sum()).collect();
    let avg = lens.iter().sum::<f32>() / lens.len().max(1) as f32;
    let n = docs.len() as f32;
    let mut scores = vec![0.0; docs.len()];
    let mut q = words(query);
    q.sort();
    q.dedup();
    for w in q {
        let df = docs.iter().filter(|d| d.contains_key(&w)).count() as f32;
        if df == 0.0 {
            continue;
        }
        let idf = ((n - df + 0.5) / (df + 0.5) + 1.0).ln();
        for (i, d) in docs.iter().enumerate() {
            if let Some(f) = d.get(&w) {
                scores[i] += idf * f * 2.2 / (f + 1.2 * (0.25 + 0.75 * lens[i] / avg.max(1.0)));
            }
        }
    }
    scores
}

/// What a search asks.
#[derive(Debug, Clone)]
pub struct Ask {
    pub query: String,
    pub deadline: Duration,
    pub cache: Duration,
    pub offset: usize,
    pub limit: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Passage {
    pub path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub score: f32,
    pub text: String,
}

/// **A page of a search**: the summary first (the JSON's first key, as `list_files`'s `about`).
#[derive(Debug, Clone, Serialize)]
pub struct Found {
    pub about: String,
    pub query: String,
    pub total: usize,
    pub offset: usize,
    pub returned: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<usize>,
    pub blocks: usize,
    pub indexed: usize,
    pub sparse: bool,
    pub from_cache: bool,
    /// Per file, the last line indexed by the sparse signal (all of it when whole).
    pub coverage: Vec<(String, String)>,
    pub passages: Vec<Passage>,
}

impl Found {
    pub fn to_markdown(&self) -> String {
        let mut out = self.about.clone();
        out.push('\n');
        if self.coverage.iter().any(|(_, c)| c != "whole") {
            out.push_str(&format!(
                "coverage: {}\n",
                self.coverage.iter().map(|(p, c)| format!("{p} {c}")).collect::<Vec<_>>().join("; ")
            ));
        }
        for p in &self.passages {
            out.push_str(&format!("\n### `{}:{}-{}` ({:.3})\n```\n{}\n```\n", p.path, p.start_line, p.end_line, p.score, p.text));
        }
        out
    }
}

/// **The search** over the blocks of some files ([`blocks_of`]), ranked by BM25 and, under the deadline, by the sparse signal.
pub fn search(blocks: &[Block], ask: &Ask, sparse: Option<&dyn crate::embedder::SparseEmbedder>) -> Result<Found, String> {
    let started = Instant::now();
    let mut files: Vec<String> = Vec::new();
    for b in blocks {
        if files.last() != Some(&b.path) && !files.contains(&b.path) {
            files.push(b.path.clone());
        }
    }
    // The vectors are a model's: the cache keys them by the embedder too.
    let model = sparse.map(|s| format!("{:p}", s as *const dyn crate::embedder::SparseEmbedder as *const ())).unwrap_or_default();
    let lexical = bm25(&blocks, &ask.query);
    let hashes: Vec<String> = blocks.iter().map(|b| format!("{model}:{}", crate::hash::content_hash(&b.text))).collect();
    let mut embedded = 0usize;
    let mut cut = false;
    let mut vectors: Vec<Option<SparseVector>> = vec![None; blocks.len()];
    let mut query_vector = None;
    if let Some(sp) = sparse {
        {
            let mut c = cache().lock().unwrap_or_else(|p| p.into_inner());
            sweep(&mut c, ask.cache);
        }
        let qhash = format!("{model}:query:{}", crate::hash::content_hash(&ask.query));
        query_vector = take(&qhash);
        if query_vector.is_none() {
            let v = sp.embed_sparse(std::slice::from_ref(&ask.query)).map_err(|e| format!("search_in_files: the question's sparse vector: {e}"))?;
            embedded += 1;
            query_vector = v.into_iter().next();
            if let Some(v) = &query_vector {
                keep(&qhash, v);
            }
        }
        for (i, h) in hashes.iter().enumerate() {
            vectors[i] = take(h);
        }
        // The blocks that hold the question's words first, then the rest in the files' order.
        let mut order: Vec<usize> = (0..blocks.len()).filter(|&i| vectors[i].is_none()).collect();
        order.sort_by(|&a, &b| lexical[b].total_cmp(&lexical[a]).then(a.cmp(&b)));
        for batch in order.chunks(BATCH) {
            if started.elapsed() >= ask.deadline {
                cut = true;
                break;
            }
            let texts: Vec<String> = batch.iter().map(|&i| blocks[i].text.clone()).collect();
            let got = sp.embed_sparse(&texts).map_err(|e| format!("search_in_files: the blocks' sparse vectors: {e}"))?;
            embedded += texts.len();
            for (&i, v) in batch.iter().zip(got) {
                keep(&hashes[i], &v);
                vectors[i] = Some(v);
            }
        }
    }
    let indexed = vectors.iter().filter(|v| v.is_some()).count();
    // The fusion: the reciprocal ranks of the BM25 and of the sparse signal (k 60), over the blocks either finds.
    let rank_of = |scores: &[(usize, f32)]| -> HashMap<usize, usize> {
        let mut s: Vec<(usize, f32)> = scores.iter().copied().filter(|(_, x)| *x > 0.0).collect();
        s.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        s.into_iter().enumerate().map(|(r, (i, _))| (i, r)).collect()
    };
    let lex_rank = rank_of(&lexical.iter().copied().enumerate().collect::<Vec<_>>());
    let sparse_rank = match &query_vector {
        Some(q) => rank_of(&vectors.iter().enumerate().filter_map(|(i, v)| v.as_ref().map(|v| (i, dot(q, v)))).collect::<Vec<_>>()),
        None => HashMap::new(),
    };
    let mut fused: Vec<(usize, f32)> = (0..blocks.len())
        .filter_map(|i| {
            let s = lex_rank.get(&i).map(|r| 1.0 / (60.0 + *r as f32)).unwrap_or(0.0)
                + sparse_rank.get(&i).map(|r| 1.0 / (60.0 + *r as f32)).unwrap_or(0.0);
            (s > 0.0).then_some((i, s))
        })
        .collect();
    fused.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let total = fused.len();
    let limit = if ask.limit == 0 { DEFAULT_LIMIT } else { ask.limit.min(MAX_LIMIT) };
    let passages: Vec<Passage> = fused
        .iter()
        .skip(ask.offset)
        .take(limit)
        .map(|&(i, s)| Passage { path: blocks[i].path.clone(), start_line: blocks[i].start_line, end_line: blocks[i].end_line, score: s, text: blocks[i].text.clone() })
        .collect();
    let returned = passages.len();
    let next_offset = (ask.offset + returned < total && returned > 0).then_some(ask.offset + returned);
    // Per file, how far the sparse signal reached.
    let mut coverage = Vec::new();
    for p in &files {
        let mine: Vec<usize> = (0..blocks.len()).filter(|&i| blocks[i].path == *p).collect();
        let done = mine.iter().filter(|&&i| vectors[i].is_some()).count();
        let c = if sparse.is_none() {
            "lexical".to_string()
        } else if done == mine.len() {
            "whole".to_string()
        } else {
            format!("{done} of {} blocks", mine.len())
        };
        coverage.push((p.clone(), c));
    }
    let from_cache = sparse.is_some() && embedded == 0;
    let pct = if blocks.is_empty() { 100 } else { indexed * 100 / blocks.len() };
    let sparse_part = match sparse {
        None => " · no sparse signal: lexical (BM25) only — grep_files for an exact pattern".to_string(),
        Some(_) => format!(
            " · indexed {indexed} of {} blocks ({pct} %) in {:.1} s{}{}",
            blocks.len(),
            started.elapsed().as_secs_f32(),
            if from_cache { " · from the cache" } else { "" },
            if cut { " · call again to index further" } else { "" }
        ),
    };
    let shown = if returned > 0 { format!("showing {}–{} of {total}", ask.offset + 1, ask.offset + returned) } else { format!("showing none of {total}") };
    let next = next_offset.map(|n| format!(" · next: offset={n}")).unwrap_or_default();
    let about = format!(
        "{total} {} for « {} » in {} file{}{sparse_part} · {shown}{next}",
        if total == 1 { "passage" } else { "passages" },
        ask.query,
        files.len(),
        if files.len() == 1 { "" } else { "s" }
    );
    Ok(Found { about, query: ask.query.clone(), total, offset: ask.offset, returned, next_offset, blocks: blocks.len(), indexed, sparse: sparse.is_some(), from_cache, coverage, passages })
}

fn take(h: &str) -> Option<SparseVector> {
    let mut c = cache().lock().unwrap_or_else(|p| p.into_inner());
    c.get_mut(h).map(|k| {
        k.used = Instant::now();
        k.vector.clone()
    })
}

fn keep(h: &str, v: &SparseVector) {
    let bytes = v.indices.len() * 8 + h.len() + 64;
    cache().lock().unwrap_or_else(|p| p.into_inner()).insert(h.to_string(), Kept { vector: v.clone(), used: Instant::now(), bytes });
}

#[cfg(test)]
mod lifetime_and_deadline_tests {
    use super::*;
    use crate::embedder::CallbackSparseEmbedder;
    use std::sync::{atomic::{AtomicUsize, Ordering}, Arc, mpsc};

    fn ask(query: &str) -> Ask {
        Ask { query: query.into(), deadline: Duration::from_millis(10), cache: Duration::from_secs(180), offset: 0, limit: 5 }
    }

    #[test]
    fn a_sparse_call_held_at_its_gate_does_not_hold_the_lexical_answer() {
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let release_rx = Mutex::new(release_rx);
        let calls = AtomicUsize::new(0);
        let sparse = CallbackSparseEmbedder::new(move |texts| {
            if calls.fetch_add(1, Ordering::SeqCst) == 0 {
                let _ = entered_tx.send(());
                release_rx.lock().unwrap().recv_timeout(Duration::from_secs(5)).expect("the test releases its sparse call");
            }
            Ok(texts.iter().map(|_| SparseVector::new(vec![1], vec![1.0])).collect())
        });
        let (answer_tx, answer_rx) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            let result = search(&blocks_of("gate.rs", "deadline_gate_20261202"), &ask("deadline_gate_20261202"), Some(&sparse));
            let _ = answer_tx.send(result);
        });
        let entered = entered_rx.recv_timeout(Duration::from_secs(2));
        let answer = answer_rx.recv_timeout(Duration::from_secs(1));
        // Always release and join the fixture before asserting, including the red path.
        let _ = release_tx.send(());
        worker.join().expect("the fixture worker joins");
        assert!(entered.is_ok(), "the sparse call reached its gate");
        let found = answer.expect("the lexical answer must arrive while the sparse call remains held").expect("lexical fallback");
        assert!(!found.passages.is_empty(), "the BM25 passage is kept");
        assert_eq!(found.indexed, 0, "no vector has crossed the held gate");
    }

    #[test]
    fn a_new_embedder_at_the_same_address_never_inherits_the_previous_models_vectors() {
        fn embedder(calls: Arc<AtomicUsize>, token: u32) -> CallbackSparseEmbedder {
            CallbackSparseEmbedder::new(move |texts| {
                calls.fetch_add(texts.len(), Ordering::SeqCst);
                Ok(texts.iter().map(|_| SparseVector::new(vec![token], vec![1.0])).collect())
            })
        }
        let first = Arc::new(AtomicUsize::new(0));
        let second = Arc::new(AtomicUsize::new(0));
        let mut slot = Box::new(embedder(first.clone(), 1));
        let blocks = blocks_of("identity.rs", "model_lifetime_20261202");
        let mut query = ask("model_lifetime_20261202");
        query.deadline = Duration::from_secs(2);
        search(&blocks, &query, Some(slot.as_ref())).unwrap();
        assert!(first.load(Ordering::SeqCst) > 0);
        // Replace the object in the same allocation: no allocator luck, no unsafe code.
        *slot = embedder(second.clone(), 2);
        let found = search(&blocks, &query, Some(slot.as_ref())).unwrap();
        assert!(second.load(Ordering::SeqCst) > 0, "a different embedder must compute its own vectors even at the same address");
        assert!(!found.from_cache, "no previous model's cache may be reported as this model's");
    }
}
