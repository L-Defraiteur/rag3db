//! **How long a prefix stays in the cache.** One call writes the prefix; then, after each delay of
//! `CACHE_PROBE_DELAYS` (seconds since the call before: 0, 60, 180, 300, 600, 1200 by default), the same prefix is sent
//! again and the cached tokens read. About 40 minutes, seven calls of the prefix's size per model.

use super::*;

/// The delays, in seconds, from `CACHE_PROBE_DELAYS` (`0,60,…`), or the default.
pub(super) fn delays(declared: Option<&str>) -> Vec<u64> {
    match declared {
        Some(d) if !d.trim().is_empty() => d.split(',').filter_map(|s| s.trim().parse().ok()).collect(),
        _ => vec![0, 60, 180, 300, 600, 1200],
    }
}

/// The turns of the `n`-th call: the prefix as the system's, then a question of its own.
pub(super) fn turns(prefix: &str, n: usize) -> Vec<Turn> {
    vec![Turn::system(prefix), Turn::user(format!("Appel {n} : réponds ok."))]
}

#[test]
fn the_calls_share_their_prefix_and_the_delays_are_read() {
    let (one, two) = (turns("P", 1), turns("P", 2));
    assert_eq!(one.len(), 2, "the prefix, then the question: {one:?}");
    assert_eq!(one[0], two[0], "the same prefix turn at each call");
    assert_ne!(one[1], two[1], "a question of its own at each call");
    assert_eq!(delays(None), vec![0, 60, 180, 300, 600, 1200], "the default delays");
    assert_eq!(delays(Some("0, 30,90")), vec![0, 30, 90], "the declared delays");
}

#[test]
#[ignore]
fn how_long_the_cache_keeps_a_prefix() {
    if !asked() {
        return;
    }
    let p = prefix(prefix_tokens());
    let ds = delays(std::env::var("CACHE_PROBE_DELAYS").ok().as_deref());
    let opts = GenOptions::default().with_max_tokens(8);
    let (mut input, mut cached_total) = (0usize, 0usize);
    for (label, llm) in targets() {
        let first = call(llm.as_ref(), &turns(&p, 0), &opts);
        eprintln!("[cache] {label} write: {first:?}");
        for (n, d) in ds.iter().enumerate() {
            std::thread::sleep(std::time::Duration::from_secs(*d));
            match call(llm.as_ref(), &turns(&p, n + 1), &opts) {
                Ok((prompt, cached, reported, out, _)) => {
                    input += prompt;
                    cached_total += cached;
                    eprintln!("[cache] {label} after {d:>5} s: {cached:>6} of {prompt:>6} prompt tokens from the cache (reported: {reported}), {out} out");
                }
                Err(e) => eprintln!("[cache] {label} after {d:>5} s: error {e}"),
            }
        }
    }
    eprintln!("[cache] in all: {input} prompt tokens, {cached_total} of them from the cache");
}
