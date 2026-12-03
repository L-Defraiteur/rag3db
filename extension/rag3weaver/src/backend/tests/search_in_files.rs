//! The witnesses of `search_in_files` (2 December 2026, Lucie's idea, the hybrid validated): a full-text search built
//! on the fly over the files an agent names — BM25 at once on every chunk, the backend's sparse signal (`models.sparse`)
//! under a deadline, the questions' words first, fused; a cache of about 3 minutes that resumes where the deadline cut.
use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A sparse embedder that counts the texts it embeds, a word's id its hash, after `delay` per text.
fn counting_sparse(delay_ms: u64) -> (Arc<dyn crate::embedder::SparseEmbedder>, Arc<AtomicUsize>) {
    let n = Arc::new(AtomicUsize::new(0));
    let c = n.clone();
    let e = crate::embedder::CallbackSparseEmbedder::new(move |texts: &[String]| {
        c.fetch_add(texts.len(), Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(delay_ms * texts.len() as u64));
        Ok(texts
            .iter()
            .map(|t| {
                let mut ids: std::collections::BTreeMap<u32, f32> = std::collections::BTreeMap::new();
                for w in t.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 2) {
                    let h = crate::hash::content_hash(&w.to_lowercase());
                    *ids.entry(u32::from_str_radix(&h[..6], 16).unwrap_or(0)).or_default() += 1.0;
                }
                crate::sparse_index::SparseVector { indices: ids.keys().copied().collect(), values: ids.values().copied().collect() }
            })
            .collect())
    });
    (Arc::new(e), n)
}

/// A code backend with `search_in_files`, two files, and the sparse embedder given (none: no sparse signal).
fn backend_with(files: &[(&str, String)], sparse: Option<Arc<dyn crate::embedder::SparseEmbedder>>) -> (tempfile::TempDir, Backend) {
    let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools");
    let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
        m["tools"]["search_in_files"] = json!({"graph": "search_in_files.mmd", "policy": {"read_files": true}});
    });
    drop(p);
    std::fs::copy(tools.join("search_in_files.mmd"), dir.path().join("search_in_files.mmd")).unwrap();
    for (f, t) in files {
        std::fs::write(dir.path().join(format!("sources/{f}")), t).unwrap();
    }
    let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
    let backend = backend_de_code(dir.path(), prepared);
    if let Some(s) = sparse {
        // As the opening does: the embedder set, then the read view published with it.
        let mut cat = backend.catalog.lock().unwrap();
        cat.set_sparse_embedder(s);
        cat.publish_read_view();
    }
    (dir, backend)
}

/// A long file of filler, the passage sought at line `at`.
fn haystack(lines: usize, at: usize, passage: &str) -> String {
    (1..=lines).map(|i| if i == at { passage.to_string() } else { format!("let filler_{i} = compute_value({i});") }).collect::<Vec<_>>().join("\n")
}

fn first_line(v: &Value) -> String {
    v["result"].as_str().unwrap_or("").lines().find(|l| !l.starts_with('>') && !l.trim().is_empty()).unwrap_or("").to_string()
}

#[test]
fn search_in_files_finds_the_passage_with_its_lines_and_says_its_counts_first() {
    let (sparse, _) = counting_sparse(0);
    let files = [("long.rs", haystack(600, 412, "// the queue pauses when the disk is full during the repose")), ("short.md", "# Notes\nnothing here\n".to_string())];
    let (_d, b) = backend_with(&files, Some(sparse));
    let r = b.call("search_in_files", json!({"paths": ["long.rs", "short.md"], "query": "disk full pauses the queue"})).expect("search_in_files");
    let t = r["result"].as_str().unwrap_or_default();
    let first = first_line(&r);
    assert!(first.contains("passage") && first.contains("indexed") && first.contains("showing 1–"), "the summary first: {t}");
    assert!(t.contains("long.rs:") && t.contains("disk is full"), "the passage, with its file and lines: {t}");
}

#[test]
fn a_second_search_is_served_by_the_cache_without_embedding_again() {
    let (sparse, n) = counting_sparse(0);
    let files = [("long.rs", haystack(300, 120, "// the cache keeps the sparse vectors"))];
    let (_d, b) = backend_with(&files, Some(sparse));
    let ask = json!({"paths": ["long.rs"], "query": "sparse vectors cache"});
    b.call("search_in_files", ask.clone()).expect("the first search");
    let before = n.load(Ordering::SeqCst);
    assert!(before > 0, "the first search embeds its chunks");
    let r = b.call("search_in_files", ask).expect("the second search");
    assert_eq!(n.load(Ordering::SeqCst), before, "the second search embeds nothing: {}", r["result"]);
    assert!(first_line(&r).contains("from the cache"), "said: {}", first_line(&r));
}

#[test]
fn a_modified_file_has_only_its_changed_chunks_embedded_again() {
    let (sparse, n) = counting_sparse(0);
    let (d, b) = backend_with(&[("long.rs", haystack(300, 120, "// first version"))], Some(sparse));
    let ask = json!({"paths": ["long.rs"], "query": "version"});
    b.call("search_in_files", ask.clone()).expect("the first search");
    let all = n.load(Ordering::SeqCst);
    std::fs::write(d.path().join("sources/long.rs"), haystack(300, 120, "// second version")).unwrap();
    b.call("search_in_files", ask).expect("after the edit");
    let again = n.load(Ordering::SeqCst) - all;
    assert!(again > 0 && again < all / 2, "only the chunks around the edit (and the question) are embedded again: {again} of {all}");
}

#[test]
fn an_expired_cache_embeds_again() {
    let (sparse, n) = counting_sparse(0);
    let (_d, b) = backend_with(&[("long.rs", haystack(200, 50, "// expiry"))], Some(sparse));
    let ask = json!({"paths": ["long.rs"], "query": "expiry", "cache_s": 1});
    b.call("search_in_files", ask.clone()).expect("the first search");
    let all = n.load(Ordering::SeqCst);
    std::thread::sleep(std::time::Duration::from_millis(1300));
    b.call("search_in_files", ask).expect("after the expiry");
    assert!(n.load(Ordering::SeqCst) - all >= all - 1, "the cache expired: everything is embedded again");
}

#[test]
fn the_deadline_cuts_the_indexing_says_it_and_the_next_call_resumes() {
    let (sparse, n) = counting_sparse(20);
    let (_d, b) = backend_with(&[("long.rs", haystack(1200, 900, "// the needle is here"))], Some(sparse));
    let ask = json!({"paths": ["long.rs"], "query": "needle", "deadline_ms": 300});
    let r1 = b.call("search_in_files", ask.clone()).expect("the first search");
    let f1 = first_line(&r1);
    assert!(f1.contains("indexed") && f1.contains(" of ") && !f1.contains("(100 %)") && f1.contains("call again"), "a partial index said: {f1}");
    let first = n.load(Ordering::SeqCst);
    let r2 = b.call("search_in_files", ask).expect("the second search");
    assert!(n.load(Ordering::SeqCst) > first, "the second call resumes the embedding");
    assert!(first_line(&r2) != f1, "and says it went further: {}", first_line(&r2));
}

#[test]
fn without_a_sparse_signal_the_search_is_lexical_and_says_so() {
    let (_d, b) = backend_with(&[("long.rs", haystack(300, 200, "// lexical only"))], None);
    let r = b.call("search_in_files", json!({"paths": ["long.rs"], "query": "lexical"})).expect("search_in_files");
    let t = r["result"].as_str().unwrap_or_default();
    assert!(t.contains("no sparse signal") && t.contains("lexical only"), "BM25 alone, said: {t}");
}


#[test]
fn search_in_files_is_callable_from_the_shipped_code_manifest() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for name in ["backend.json", "snapshot.json"] {
        let manifest: Value = serde_json::from_slice(&std::fs::read(root.join("templates/backends/code").join(name)).unwrap()).unwrap();
        assert!(manifest["tools"]["search_in_files"].is_object(), "the shipped {name} must expose search_in_files, not only its test fixtures");
    }
    let dir = tempfile::tempdir().unwrap();
    crate::code_tree::copy(&root.join("templates"), &dir.path().join("templates"), false).unwrap();
    let source = dir.path().join("sources");
    std::fs::create_dir(&source).unwrap();
    std::fs::write(source.join("manifest.rs"), "// manifest_exposure_20261202").unwrap();
    let path = dir.path().join("templates/backends/code/backend.json");
    let mut manifest: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    // Only storage roots are isolated: the shipped tools and graphs are unchanged.
    manifest["workspace"]["root"] = json!(source);
    manifest["database"] = json!(dir.path().join("manifest.rag3db"));
    std::fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let prepared = PreparedBackend::load(&path).expect("the actual shipped manifest loads");
    let b = backend_de_code(dir.path(), prepared);
    let result = b.call("search_in_files", json!({"paths": ["manifest.rs"], "query": "manifest_exposure_20261202"})).expect("the shipped tool is callable");
    assert!(result["result"].as_str().unwrap_or_default().contains("manifest.rs:1-1"), "the actual passage is returned: {result}");
}

#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
#[test]
fn output_search_uses_the_model_published_by_the_backend_and_the_tool_wrapper() {
    use crate::agent::{ToolBox, ToolOutputLimit};
    let (sparse, calls) = counting_sparse(0);
    let (_d, backend) = backend_with(&[("source.rs", "// fixture".into())], Some(sparse));
    let dir = tempfile::tempdir().unwrap();
    let keep = crate::tool_outputs::OutputKeep::new(dir.path(), "chat/backend-model");
    let (handle, _) = keep.keep("run", "dump", "c", "backend_sparse_output the indexed model is shared").unwrap();
    let search = backend.tool_output_searcher().expect("code backend provides output ranking");
    let inner = crate::backend_tools::BackendTools { backend: &backend };
    let tools = ToolOutputLimit { inner: &inner, max_bytes:4096, spill:None, keep:Some(&keep), search:Some(search.as_ref()) };
    assert!(tools.tool_defs().iter().any(|d| d.name == "search_in_files"));
    let call = crate::llm::ToolCall::new("find", "search_in_files", &json!({"paths":[handle],"query":"backend_sparse_output","format":"json"}).to_string());
    let result: Value = serde_json::from_str(&tools.call(&call).content).unwrap();
    assert_eq!(result["sparse"], true, "the real backend's published sparse model is wired into the wrapper: {result}");
    assert!(calls.load(Ordering::SeqCst) > 0);
    assert!(result["passages"][0]["path"].as_str().is_some_and(|p| p.starts_with("output:chat/backend-model/")), "{result}");
}
