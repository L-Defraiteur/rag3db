//! **A turn past its steps is stopped, and says why** (L1). With `max_steps: 2`, a model that only ever calls a tool is
//! stopped after its second call: the status is stopped, its reason names the bound. A module of its own.

use super::*;

#[test]
fn a_turn_past_its_steps_is_stopped_and_says_why() {
    let out = turn_of(
        vec![calls_fact("c1"), calls_fact("c2"), calls_fact("c3"), calls_fact("c4")],
        r#"prompt='Cherche sans fin.', tools=["fact"], limits={"max_steps": 2}"#,
    )
    .expect("the turn runs");
    let t = the_turn(&out);
    assert_eq!(t["status"]["state"], "stopped", "{t}");
    assert!(t["status"]["why"].as_str().unwrap_or_default().contains("max_steps"), "the bound named: {t}");
}
