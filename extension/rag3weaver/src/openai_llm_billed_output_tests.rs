//! **The ledger counts what Google bills** (the Vertex invoice of 23 Nov 2026 against the ledger: 0.87 M output tokens
//! billed, 0.43 M counted). Through Vertex's compatible API, Gemini's thinking is not in `completion_tokens`: the
//! `total_tokens` is larger than prompt and completion by it. The output counted is then the completion and that
//! thinking; an OpenAI-style answer, whose reasoning is already in its completion, is not counted twice. And the
//! prices of 3.8 Flash are the catalog's from 29 Nov 2026: a startup credit is debited at the catalog price.
//! A module of its own.

use super::*;
use crate::usage_ledger::Tokens;
use std::io::BufReader;

fn usage_of(u: serde_json::Value) -> crate::llm::Usage {
    let frames = [
        r#"{"choices":[{"index":0,"delta":{"role":"assistant","content":"571."}}]}"#.to_string(),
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
fn gemini_thinking_outside_the_completion_is_counted_as_output() {
    let u = usage_of(serde_json::json!({ "prompt_tokens": 100, "completion_tokens": 10, "total_tokens": 130, "completion_tokens_details": { "reasoning_tokens": 20 } }));
    assert_eq!(Tokens::from_usage(&u).unwrap().output, 30, "the completion and the thinking Google bills: {u:?}");
    assert_eq!(u.reasoning_tokens, 20);
}

#[test]
fn an_openai_style_reasoning_inside_the_completion_is_not_counted_twice() {
    let u = usage_of(serde_json::json!({ "prompt_tokens": 100, "completion_tokens": 30, "total_tokens": 130, "completion_tokens_details": { "reasoning_tokens": 20 } }));
    assert_eq!(Tokens::from_usage(&u).unwrap().output, 30, "{u:?}");
}

#[test]
fn flash_3_8_is_at_its_catalog_price_from_29_november() {
    let prices = crate::usage_ledger::Prices::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/prices.json")).unwrap();
    let t = prices.tariff("google/gemini-3.8-flash", "2026-11-29").expect("a price");
    assert_eq!((t.input, t.cache_read, t.output), (1.50, Some(0.15), 7.50), "the catalog price a startup credit is debited at");
}
