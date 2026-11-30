//! **DeepSeek's cache is read** (30 Nov 2026, before the measure of the cache's lifetime: a measure that cannot read
//! the cache says nothing). DeepSeek's own API says the prompt tokens read from its cache in `prompt_cache_hit_tokens`
//! (and those it computed in `prompt_cache_miss_tokens`), not in `prompt_tokens_details.cached_tokens`; when both are
//! there, the OpenAI form is kept. An answer with neither still leaves the count unreported. A module of its own.

use super::*;
use std::io::BufReader;

fn usage_of(u: serde_json::Value) -> crate::llm::Usage {
    let frames = [
        r#"{"choices":[{"index":0,"delta":{"role":"assistant","content":"ok"}}]}"#.to_string(),
        r#"{"choices":[{"index":0,"delta":{},"finish_reason":"stop"}]}"#.to_string(),
        serde_json::json!({ "choices": [], "usage": u }).to_string(),
    ];
    let body: String = frames.iter().map(|f| format!("data: {f}\n\n")).collect();
    struct Quiet;
    impl crate::llm::TokenSink for Quiet {
        fn on_token(&mut self, _: &str) -> Flow {
            Flow::Continue
        }
    }
    read_sse(&mut BufReader::new(body.as_bytes()), &GenOptions::default(), &mut Quiet).unwrap().1
}

#[test]
fn deepseeks_cache_hit_tokens_are_read_as_the_cache() {
    let u = usage_of(serde_json::json!({ "prompt_tokens": 1000, "completion_tokens": 5, "prompt_cache_hit_tokens": 640, "prompt_cache_miss_tokens": 360 }));
    assert_eq!((u.cached_prompt_tokens, u.cache_reported), (640, true), "DeepSeek's cache hit is the cache read");
    let both = usage_of(serde_json::json!({ "prompt_tokens": 1000, "completion_tokens": 5, "prompt_cache_hit_tokens": 640, "prompt_tokens_details": { "cached_tokens": 600 } }));
    assert_eq!(both.cached_prompt_tokens, 600, "the OpenAI form, when it is there, is kept");
    let none = usage_of(serde_json::json!({ "prompt_tokens": 1000, "completion_tokens": 5 }));
    assert_eq!((none.cached_prompt_tokens, none.cache_reported), (0, false), "neither: unreported, not a zero");
}
