//! **How the providers' cache behaves, before the small model's hands are built** (30 Nov 2026; the vision « un gros
//! modèle qui décide, un petit qui écrit », step 0 of its precisions of the 29th). Two probes, each with a witness
//! without access:
//! - [`lifetime`]: how long a prefix stays in the cache between two calls (Google's implicit cache, DeepSeek's on
//!   disk) — a small model that works ten minutes between two calls of the large one may outlive it;
//! - [`rewind`]: the large model's call after a diff is judged, the diff's call and answer taken out whole and the
//!   report added: is the request taken (Gemini 3's thought signatures), and is the prefix still read from the cache?
//!
//! **Only on its word**: the suites' runner plays the `#[ignore]` cases too, so without `RAG3WEAVER_PROBE_CACHE=1` the
//! probes call nothing and say so. The targets come from the environment, never printed:
//! - Vertex: `GOOGLE_APPLICATION_CREDENTIALS`, `GOOGLE_CLOUD_PROJECT`, `CACHE_PROBE_VERTEX_LOCATION` (`global` by
//!   default), `CACHE_PROBE_VERTEX_MODEL` (`google/gemini-3.8-flash` by default);
//! - DeepSeek: `CACHE_PROBE_DEEPSEEK_MODEL` (no default: without it, DeepSeek is not probed), `DEEPSEEK_API_KEY`,
//!   `CACHE_PROBE_DEEPSEEK_BASE` (`https://api.deepseek.com/v1` by default).
//!
//! ```sh
//! RAG3WEAVER_PROBE_CACHE=1 GOOGLE_APPLICATION_CREDENTIALS=<…> GOOGLE_CLOUD_PROJECT=<…> \
//!   CACHE_PROBE_DEEPSEEK_MODEL=<…> DEEPSEEK_API_KEY=<…> \
//!   cargo test --test e2e e2e_sonde_cache:: -- --ignored --nocapture --test-threads=1
//! ```
//!
//! The calls go through the host's own client, so that what is measured is what the host reads
//! (`cached_prompt_tokens`). They are not written to the spending ledger (the e2e binary has a state folder of its
//! own): the cost is printed at the end, from the tokens. Bounds: a prefix of `CACHE_PROBE_PREFIX_TOKENS` (30 000 by
//! default), at most 8 output tokens a call but the rewind's first, at most 256.
#![cfg(feature = "openai-llm")]

use std::sync::Arc;

use rag3weaver::llm::{GenOptions, Llm, StringSink, Turn};

#[path = "e2e_sonde_cache/lifetime.rs"]
mod lifetime;
#[path = "e2e_sonde_cache/rewind.rs"]
mod rewind;

/// The word that lets the probes call.
pub(crate) fn asked() -> bool {
    if std::env::var("RAG3WEAVER_PROBE_CACHE").as_deref() == Ok("1") {
        return true;
    }
    eprintln!("[cache] not asked (RAG3WEAVER_PROBE_CACHE=1): no call made");
    false
}

/// A prefix of about `tokens` tokens: distinct lines of code, the same at each call.
pub(crate) fn prefix(tokens: usize) -> String {
    // About four characters a token; each line its own numbers, so that nothing repeats.
    let wanted = tokens * 4;
    let mut out = String::with_capacity(wanted);
    for i in 0u64.. {
        let line = format!("fn step_{i}(x: u64) -> u64 {{ x.wrapping_mul({}) ^ {} }}\n", i * 2_654_435_761 % 1_000_003, i * 40_503 % 65_521);
        if out.len() + line.len() > wanted {
            break;
        }
        out.push_str(&line);
    }
    out
}

/// The prefix's size asked for.
pub(crate) fn prefix_tokens() -> usize {
    std::env::var("CACHE_PROBE_PREFIX_TOKENS").ok().and_then(|v| v.parse().ok()).unwrap_or(30_000)
}

/// The models to probe, from the environment: (label, client).
pub(crate) fn targets() -> Vec<(String, Arc<dyn Llm>)> {
    use rag3weaver::openai_llm::{Auth, OpenAiLlm};
    let mut out: Vec<(String, Arc<dyn Llm>)> = Vec::new();
    if let Ok(project) = std::env::var("GOOGLE_CLOUD_PROJECT") {
        let location = std::env::var("CACHE_PROBE_VERTEX_LOCATION").unwrap_or_else(|_| "global".into());
        let model = std::env::var("CACHE_PROBE_VERTEX_MODEL").unwrap_or_else(|_| "google/gemini-3.8-flash".into());
        match rag3weaver::gcp_auth::TokenSource::from_env() {
            Ok(source) => out.push((model.clone(), Arc::new(OpenAiLlm::vertex_with_source(&project, &location, Arc::new(source), model)))),
            Err(e) => eprintln!("[cache] Vertex not probed: {e}"),
        }
    }
    if let Ok(model) = std::env::var("CACHE_PROBE_DEEPSEEK_MODEL") {
        let base = std::env::var("CACHE_PROBE_DEEPSEEK_BASE").unwrap_or_else(|_| "https://api.deepseek.com/v1".into());
        match std::env::var("DEEPSEEK_API_KEY") {
            Ok(key) => out.push((model.clone(), Arc::new(OpenAiLlm::new(base, model).with_auth(Auth::Bearer(key))))),
            Err(_) => eprintln!("[cache] DeepSeek not probed: DEEPSEEK_API_KEY is not set"),
        }
    }
    assert!(!out.is_empty(), "asked, but no model to probe in the environment (see the suite's head)");
    out
}

/// One call: (prompt tokens, cached tokens, cache reported, output tokens), or the error.
pub(crate) fn call(llm: &dyn Llm, turns: &[Turn], opts: &GenOptions) -> Result<(usize, usize, bool, usize, rag3weaver::llm::Finish), String> {
    let mut sink = StringSink::default();
    let (finish, u) = llm.generate(turns, opts, &mut sink).map_err(|e| e.to_string())?;
    Ok((u.prompt_tokens, u.cached_prompt_tokens, u.cache_reported, u.completion_tokens, finish))
}

/// **The prefix is the same at each call, of about the size asked, its lines distinct.**
#[test]
fn the_prefix_is_the_same_at_each_call_and_of_about_its_size() {
    let a = prefix(2_000);
    assert_eq!(a, prefix(2_000), "the same prefix at each call");
    let chars = a.chars().count();
    assert!((7_000..=9_000).contains(&chars), "about 4 characters a token, 2 000 tokens: {chars} characters");
    let lines: Vec<&str> = a.lines().collect();
    let distinct: std::collections::BTreeSet<&&str> = lines.iter().collect();
    assert_eq!(distinct.len(), lines.len(), "no line repeated");
}
