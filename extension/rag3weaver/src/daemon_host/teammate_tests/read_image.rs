//! **The agent reads an image by `read_image`** (Lucie, 24 November 2026: « il doit aussi pouvoir lire des images depuis
//! un fichier ; un modèle de vision la décrit pour lui, avec un prompt de description par défaut qu'il peut remplacer en
//! option »). The tool gives the image to the model of the role `vision` (`templates/models/roles.json`), with the
//! delivered prompt `teammate/prompts/describe_image.md`, or the call's `prompt` in its place; the agent gets the
//! description, and the model that gave it. A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::*;
use std::time::{Duration, Instant};

/// A PNG of 1 × 1 pixel.
const PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15,
    0xC4, 0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0xDA, 0x63, 0xFC, 0xCF, 0xC0, 0x50, 0x0F, 0x00, 0x04, 0x85, 0x01, 0x80, 0x84, 0xA9, 0x8C, 0x21, 0x00, 0x00, 0x00, 0x00, 0x49,
    0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

fn run(prompt: Option<&str>) -> (Vec<(usize, String)>, String) {
    let d = tempfile::tempdir().unwrap();
    let (depot, manifeste) = depot_inscrit(d.path(), true);
    std::fs::write(depot.join("capture.png"), PNG).unwrap();
    for args in [&["add", "capture.png"][..], &["commit", "-q", "-m", "une capture"]] {
        assert!(std::process::Command::new("git").args(args).current_dir(&depot).status().unwrap().success());
    }
    // What the vision model was given: the number of images of its user turn, and its prompt.
    let vision_saw: Arc<Mutex<Vec<(usize, String)>>> = Arc::new(Mutex::new(Vec::new()));
    let named: super::super::chat::ModeleNomme = {
        let vision_saw = vision_saw.clone();
        Arc::new(move |_s: &crate::model_source::ModelSource| {
            let vision_saw = vision_saw.clone();
            Ok(Arc::new(CallbackLlm::new("faux-vision", 8192, move |turns, opts, sink| {
                let u = turns.iter().rev().find(|t| t.role == "user").cloned().unwrap_or_default();
                vision_saw.lock().unwrap().push((u.images.len(), u.content.clone()));
                MockLlm::new("Une barre d'outils, une icône d'image manquante en haut à gauche, le reste blanc.").generate(turns, opts, sink)
            })) as Arc<dyn Llm>)
        })
    };
    let tool_result: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let model: ChatModel = {
        let (tool_result, prompt) = (tool_result.clone(), prompt.map(str::to_string));
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let (tool_result, prompt) = (tool_result.clone(), prompt.clone());
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 8192, move |turns, opts, sink| {
                if let Some(t) = turns.last().filter(|t| t.role == "tool" && t.tool_name.as_deref() == Some("read_image")) {
                    *tool_result.lock().unwrap() = t.content.clone();
                    // Its words to the user, then its step's end: a silent step is relaunched, which would read the image again.
                    return answer(turns, opts, sink, "La capture montre une icône d'image manquante.", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "lu", "remaining": "" }))]));
                }
                let mut args = json!({ "path": "capture.png" });
                if let Some(p) = &prompt {
                    args["prompt"] = json!(p);
                }
                answer(turns, opts, sink, "", calls(&[("read_image", args)]))
            })))
        })
    };
    // The role vision resolves to a model the folder declares.
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(&manifeste).unwrap()).unwrap();
    m["models"]["llm"] = json!([{ "name": "gemini-3.1-flash-lite", "provider": "compatible", "protocol": "openai", "address": "http://127.0.0.1:9", "model": "vision-test", "vision": true }]);
    std::fs::write(&manifeste, serde_json::to_string_pretty(&m).unwrap()).unwrap();
    let host = Arc::new(hote(d.path(), model).with_modele_nomme(named).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "doc", "lucie", "request", None, "Regarde capture.png.", &json!({ "by": { "kind": "human", "client": "tty" }, "gate": "bac" })).unwrap();
    let files = host.teammate_files(&h.id, "doc").unwrap();
    let end = Instant::now() + Duration::from_secs(120);
    while !files.mailbox().iter().any(|l| l["kind"] == "ended") {
        assert!(Instant::now() < end, "in 120 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    let saw = vision_saw.lock().unwrap().clone();
    let result = tool_result.lock().unwrap().clone();
    (saw, result)
}

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn read_image_has_the_vision_role_describe_the_image_with_the_delivered_prompt() {
    let (saw, result) = run(None);
    assert_eq!(saw.len(), 1, "the vision model is called once: {saw:?}");
    assert_eq!(saw[0].0, 1, "with the image");
    let delivered = String::from_utf8_lossy(crate::builtin_templates::get("teammate/prompts/describe_image.md").expect("the delivered prompt")).to_string();
    assert!(saw[0].1.contains(delivered.trim()), "with the delivered prompt: {}", saw[0].1);
    assert!(result.contains("icône d'image manquante") && result.contains("gemini-3.1-flash-lite"), "the agent gets the description, and the model that gave it: {result}");
}

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn read_image_with_a_prompt_puts_it_in_the_place_of_the_delivered_one() {
    let (saw, _) = run(Some("La scène 3D s'affiche-t-elle à droite ?"));
    assert_eq!(saw.len(), 1, "{saw:?}");
    assert!(saw[0].1.contains("La scène 3D s'affiche-t-elle à droite ?"), "the call's prompt: {}", saw[0].1);
}
