//! **Without a trial, nothing stops** (Lucie, 30 Nov 2026: « pas pour contraindre nos démos »): the same two tasks on an
//! instance that declares no trial — the second goes on to its next step and ends by itself. By the host's own path. A
//! module of its own.
#![cfg(all(feature = "code", feature = "rag3db-native", feature = "openai-llm", target_os = "linux"))]

use super::trial_cap_stops_after_its_step::two_tasks;

#[test]
fn without_a_trial_the_same_spending_stops_nothing() {
    let (second, _, second_calls) = two_tasks(false);
    assert_eq!(second_calls, 3, "the second task goes on to its next step: {second:#?}");
    assert!(!second.iter().any(|l| l["text"].as_str().is_some_and(|t| t.contains("essai épuisé"))), "never stopped by a trial");
}
