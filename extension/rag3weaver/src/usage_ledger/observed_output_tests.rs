//! **A reservation's output follows what the model really writes** (the ticket of 29 Nov 2026, point 4: each call
//! reserved `max_tokens`, 40 000, at the output price, about 0.08 $ on DeepSeek, and a turn of seven calls at 0.018 $
//! was cut under a cap of 0.10 $). The output reserved is the highest of the model's last calls
//! (`output_reservation_history` of `prices.json`), bounded by `max_tokens`; without history, `max_tokens`. The rule
//! « spent + the worst draw ≤ the cap » stays: it is the worst draw that was badly estimated. A module of its own.

use super::*;
use crate::llm::{CallbackLlm, Finish, GenOptions, LlmError, TokenSink, Turn, Usage};
use std::sync::Arc;

struct Quiet;
impl TokenSink for Quiet {
    fn on_token(&mut self, _: &str) -> crate::llm::Flow {
        crate::llm::Flow::Continue
    }
}

fn writes(output: usize) -> Arc<CallbackLlm> {
    Arc::new(CallbackLlm::new("paid", 8192, move |_t: &[Turn], _o: &GenOptions, _s: &mut dyn TokenSink| -> Result<(Finish, Usage), LlmError> {
        Ok((Finish::eos(), Usage { prompt_tokens: 0, completion_tokens: output, ..Default::default() }))
    }))
}

#[test]
fn a_call_reserves_the_highest_output_observed_not_its_max_tokens() {
    let d = tempfile::tempdir().unwrap();
    // 10 $ per million output tokens; a cap of 0.30 $.
    std::fs::write(d.path().join("prices.json"), r#"{"currency":"USD","monthly_cap":0.30,"prices":{"paid":[{"from":"2026-01-01","input":0,"output":10}]}}"#).unwrap();
    let l = Arc::new(Ledger::new(d.path().join("usage"), d.path().join("prices.json")));
    let small = GenOptions { max_tokens: 1_000, ..Default::default() };
    for _ in 0..3 {
        MeteredLlm::new(writes(1_000), l.clone(), "paid", "vertex", false).generate(&[Turn::user("x")], &small, &mut Quiet).unwrap();
    }
    // 0.03 $ spent; a call of max_tokens 40 000 would reserve 0.40 $ at its bound, over the cap.
    let wide = GenOptions { max_tokens: 40_000, ..Default::default() };
    let r = MeteredLlm::new(writes(1_000), l.clone(), "paid", "vertex", false).generate(&[Turn::user("x")], &wide, &mut Quiet);
    assert!(r.is_ok(), "the reservation follows the 1 000 tokens observed, not the 40 000 of max_tokens: {r:?}");
}

#[test]
fn without_history_the_reservation_is_max_tokens() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("prices.json"), r#"{"currency":"USD","monthly_cap":0.30,"prices":{"paid":[{"from":"2026-01-01","input":0,"output":10}]}}"#).unwrap();
    let l = Arc::new(Ledger::new(d.path().join("usage"), d.path().join("prices.json")));
    let wide = GenOptions { max_tokens: 40_000, ..Default::default() };
    let r = MeteredLlm::new(writes(1_000), l.clone(), "paid", "vertex", false).generate(&[Turn::user("x")], &wide, &mut Quiet);
    assert!(r.is_err(), "nothing observed yet: the worst draw is max_tokens, 0.40 $, over the cap");
}
