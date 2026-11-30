//! **An agent no table declares is refused, named** (L1). The node asks for `nobody`: the call fails, naming the agent
//! and the table where agents are declared. A module of its own.

use super::*;

#[test]
fn an_unknown_agent_is_refused_named() {
    let e = turn_of(vec![], r#"agent='nobody', prompt='x'"#).expect_err("refused");
    assert!(e.contains("nobody") && e.contains("agents.json"), "{e}");
}
