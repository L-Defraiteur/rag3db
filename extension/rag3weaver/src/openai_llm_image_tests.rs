//! **A model that sees gets the images of a user's turn** (Lucie, 24 November 2026: « il faut pouvoir lui copier-coller
//! des images »; « savoir avoir les deux sur capacité déclarée »): a model declared `vision` gets each image of a user's
//! turn as an `image_url` part (a data URI) beside the text; a model that does not declare it gets the text alone.

use super::*;
use crate::llm::TurnImage;

fn with_an_image() -> Turn {
    let mut t = Turn::user("que vois-tu ?");
    t.images = vec![TurnImage { name: "capture.png".into(), mime: "image/png".into(), data_base64: "iVBORw0KGgo=".into() }];
    t
}

#[test]
fn a_model_that_sees_gets_the_images_of_a_users_turn_as_image_parts() {
    let llm = OpenAiLlm::new("http://x/v1", "m").with_vision(true);
    let body = llm.request_body(&[with_an_image()], &GenOptions::default());
    let content = &body["messages"][0]["content"];
    assert!(content.is_array(), "the content is parts: {body}");
    assert_eq!(content[0], serde_json::json!({ "type": "text", "text": "que vois-tu ?" }));
    assert_eq!(content[1], serde_json::json!({ "type": "image_url", "image_url": { "url": "data:image/png;base64,iVBORw0KGgo=" } }));
}

#[test]
fn a_model_that_does_not_see_gets_the_text_alone() {
    let llm = OpenAiLlm::new("http://x/v1", "m");
    let body = llm.request_body(&[with_an_image()], &GenOptions::default());
    assert_eq!(body["messages"][0]["content"], "que vois-tu ?", "{body}");
    let declared: crate::model_source::ModelSource = serde_json::from_value(serde_json::json!({ "provider": "compatible", "protocol": "openai", "model": "m", "vision": true })).unwrap();
    assert!(declared.vision, "the capacity is declared per model");
}

/// **The delivered catalogue declares the Gemini Flash models as seeing** (24 November 2026): the host's default model
/// gets its images without the user writing anything; a model the catalogue does not name does not.
#[test]
fn the_delivered_catalogue_declares_which_models_see() {
    assert!(crate::model_source::declared_vision("google/gemini-3.8-flash"));
    assert!(crate::model_source::declared_vision("google/gemini-3.1-flash-lite"));
    assert!(!crate::model_source::declared_vision("un-modele-inconnu"));
}
