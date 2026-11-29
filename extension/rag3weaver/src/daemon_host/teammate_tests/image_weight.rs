//! **An image in the step's context counts in its budget** (the ticket of 29 November 2026,
//! `docs/tty/tickets/2026-11-29-le-poids-d-une-image-dans-le-budget-du-pas.md`): before the provider says what a call
//! cost, an image the step carries is estimated by the declared rule of `templates/models/image_tokens.json` (tiles or
//! pixels → tokens); once the provider gives its figure (`generation_end`), the figure takes its place. A module of
//! its own.

use super::super::teammate::{record_context, Step, TeammateFiles};
use serde_json::json;

/// A PNG header of `w` × `h` pixels (the bytes the host reads its size from).
fn png(w: u32, h: u32) -> Vec<u8> {
    let mut b = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
    b.extend(w.to_be_bytes());
    b.extend(h.to_be_bytes());
    b.extend([8, 6, 0, 0, 0, 0, 0, 0, 0]);
    b
}

#[test]
fn an_image_counts_in_the_steps_budget_until_the_provider_says_its_figure() {
    let d = tempfile::tempdir().unwrap();
    let image = d.path().join("capture.png");
    std::fs::write(&image, png(4000, 3000)).unwrap();
    let policy = crate::backend::TeammatePolicy { step_context_tokens: 1000, step_context_share: 0.0, ..Default::default() };
    let step = Step::new(TeammateFiles::new(d.path().join("boite"), "p/t"), "t", "regarde", None, 1).with_policy(&policy).with_images(vec![image]);
    let facts = step.step_facts(None);
    assert!(facts["image_tokens"].as_u64().is_some_and(|n| n > 1000), "a 4000 × 3000 image is estimated by the declared tiles: {facts}");
    assert_eq!(facts["context_full"], true, "the estimate counts in the budget before any figure of the provider: {facts}");
    record_context(&step.context_meter(), &json!({ "event": "generation_end", "prompt_tokens": 600, "completion_tokens": 10 }));
    assert_eq!(step.step_facts(None)["context_full"], false, "the provider's figure takes the estimate's place");
}
