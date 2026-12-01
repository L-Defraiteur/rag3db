//! **The loop's state goes through JSON whole** (G0 of the teammate's loop as a declared graph, 1 Dec 2026, Lucie's
//! yes: « sinon on ne peut pas prouver que nos workflows sont stylés »). The graph's bounded loop will pass the state
//! from one iteration to the next as JSON: every field, set away from its default, comes back as it was. A module of
//! its own.

use super::super::teammate::{LoopState, Outcome};
use serde_json::json;

#[test]
fn the_loop_state_comes_back_whole_from_json() {
    let st = LoopState {
        failed: 2,
        unavailable: 1,
        woke_by: Some("bus".into()),
        outcome: Outcome { steps: vec![json!({ "n": 1 })], ended: "fait sans plan".into() },
        read: 17,
        stalled: 3,
        plan_seen: true,
        again: true,
        followed_request: Some(4),
        traced: true,
        relaunched: Some(4),
        relaunch: Some("relance".into()),
        answer_delivered: true,
        reds: 1,
        previous_step: "le pas d'avant".into(),
        block_error: Some("une erreur".into()),
        wait_until: Some(1_796_000_000_000),
        number: 5,
        counted: 4,
    };
    let back = LoopState::from_json(&st.to_json());
    assert_eq!(back.as_ref(), Some(&st), "every field comes back as it was: {}", st.to_json());
}
