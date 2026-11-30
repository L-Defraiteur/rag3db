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
//! both through Vertex's OpenAI-compatible endpoint, with the same access (`GOOGLE_APPLICATION_CREDENTIALS`,
//! `GOOGLE_CLOUD_PROJECT`, `CACHE_PROBE_VERTEX_LOCATION`, `global` by default):
//! - Gemini, `CACHE_PROBE_GEMINI_MODEL` (`google/gemini-3.8-flash` by default), with the Google extensions;
//! - DeepSeek as a model of Vertex's (MaaS), `CACHE_PROBE_DEEPSEEK_MODEL` (`deepseek-ai/deepseek-v4.1-flash-maas` by
//!   default), without the Google extensions and with `reasoning_effort: medium`, as the bench's configuration has it.
//!   `CACHE_PROBE_MODELS=gemini` or `deepseek` probes one only.
//!
//! ```sh
//! RAG3WEAVER_PROBE_CACHE=1 GOOGLE_APPLICATION_CREDENTIALS=<…> GOOGLE_CLOUD_PROJECT=<…> \
//!   cargo test --test e2e e2e_sonde_cache:: -- --ignored --nocapture --test-threads=1
//! ```
//!
//! The calls go through the host's own client, so that what is measured is what the host reads
//! (`cached_prompt_tokens`). They are not written to the spending ledger (the e2e binary has a state folder of its
//! own): the cost is printed at the end, from the tokens. Bounds: a prefix of `CACHE_PROBE_PREFIX_TOKENS` (30 000 by
//! default), at most 8 output tokens a call but the rewind's first, at most 256.
#![cfg(feature = "openai-llm")]

use std::sync::Arc;

use rag3weaver::llm::{GenOptions, Llm, ReasoningEffort, StringSink, Turn};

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

/// A model to probe: its name, its client, and the reasoning effort its calls carry.
pub(crate) struct Target {
    pub label: String,
    pub llm: Arc<dyn Llm>,
    pub effort: Option<ReasoningEffort>,
}

impl Target {
    /// The options of a call to this model: at most `max_tokens` out, its effort.
    pub fn opts(&self, max_tokens: usize) -> GenOptions {
        let o = GenOptions::default().with_max_tokens(max_tokens);
        match self.effort {
            Some(e) => o.with_reasoning(e),
            None => o,
        }
    }
}

/// The models to probe, both through Vertex's compatible endpoint with the access of the environment.
pub(crate) fn targets() -> Vec<Target> {
    use rag3weaver::openai_llm::OpenAiLlm;
    let project = std::env::var("GOOGLE_CLOUD_PROJECT").unwrap_or_else(|_| panic!("asked, but GOOGLE_CLOUD_PROJECT is not set"));
    let location = std::env::var("CACHE_PROBE_VERTEX_LOCATION").unwrap_or_else(|_| "global".into());
    let source: Arc<dyn rag3weaver::gcp_auth::AccessTokenSource> =
        Arc::new(rag3weaver::gcp_auth::TokenSource::from_env().unwrap_or_else(|e| panic!("asked, but no Vertex access: {e}")));
    let only = std::env::var("CACHE_PROBE_MODELS").unwrap_or_default();
    let mut out = Vec::new();
    if only.is_empty() || only.contains("gemini") {
        let model = std::env::var("CACHE_PROBE_GEMINI_MODEL").unwrap_or_else(|_| "google/gemini-3.8-flash".into());
        out.push(Target { label: model.clone(), llm: Arc::new(OpenAiLlm::vertex_with_source(&project, &location, source.clone(), model)), effort: None });
    }
    if only.is_empty() || only.contains("deepseek") {
        let model = std::env::var("CACHE_PROBE_DEEPSEEK_MODEL").unwrap_or_else(|_| "deepseek-ai/deepseek-v4.1-flash-maas".into());
        let llm = OpenAiLlm::vertex_with_source(&project, &location, source.clone(), model.clone()).without_google_extras();
        out.push(Target { label: model, llm: Arc::new(llm), effort: Some(ReasoningEffort::Medium) });
    }
    assert!(!out.is_empty(), "CACHE_PROBE_MODELS names neither gemini nor deepseek");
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
