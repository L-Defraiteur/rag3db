//! **An image joined to a request reaches the step** (Lucie, 24 November 2026: « il faut pouvoir lui copier-coller des
//! images »). The mailbox takes `images: [{name, mime, data_base64}]` with a request: the host writes each image in the
//! task's `images/` folder, the mailbox line carries their paths and says them in its text, and the step's user turn
//! carries the images, for a model that sees to read. An image past the declared bounds is refused, said. A module of
//! its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::*;
use std::time::{Duration, Instant};

/// A PNG of 1 × 1 pixel.
const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn an_image_joined_to_a_request_reaches_the_steps_turn() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let seen: Arc<Mutex<Vec<usize>>> = Arc::new(Mutex::new(Vec::new()));
    let model: ChatModel = {
        let seen = seen.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let seen = seen.clone();
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 8192, move |turns, opts, sink| {
                if let Some(u) = turns.iter().rev().find(|t| t.role == "user") {
                    seen.lock().unwrap().push(u.images.len());
                }
                answer(turns, opts, sink, "", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "vu", "remaining": "" }))]))
            })))
        })
    };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    let extra = json!({ "by": { "kind": "human", "client": "tty" }, "gate": "bac", "images": [{ "name": "capture.png", "mime": "image/png", "data_base64": PNG }] });
    host.post_to_teammate(&h.id, "doc", "lucie", "request", None, "Que vois-tu sur cette capture ?", &extra).unwrap();
    let files = host.teammate_files(&h.id, "doc").unwrap();
    let end = Instant::now() + Duration::from_secs(120);
    while !files.mailbox().iter().any(|l| l["kind"] == "ended") {
        assert!(Instant::now() < end, "in 120 s: {:#?}", files.mailbox());
        std::thread::sleep(Duration::from_millis(100));
    }
    let request = files.mailbox().into_iter().find(|l| l["kind"] == "request").unwrap();
    let paths: Vec<String> = request["images"].as_array().map(|a| a.iter().filter_map(|p| p.as_str().map(str::to_string)).collect()).unwrap_or_default();
    assert_eq!(paths.len(), 1, "the line carries the image's path, not its bytes: {request}");
    assert!(std::path::Path::new(&paths[0]).starts_with(files.dir.join("images")) && std::path::Path::new(&paths[0]).is_file(), "written in the task's images/: {paths:?}");
    assert!(request["text"].as_str().is_some_and(|t| t.contains("capture.png")), "the text says the image: {request}");
    assert_eq!(seen.lock().unwrap().first().copied(), Some(1), "the step's user turn carries the image");

    let trop = "A".repeat(super::super::request_images::max_bytes() * 2);
    let refus = host.post_to_teammate(&h.id, "doc", "lucie", "instruction", None, "Et celle-ci ?", &json!({ "by": { "kind": "human", "client": "tty" }, "images": [{ "name": "grande.png", "mime": "image/png", "data_base64": trop }] }));
    assert!(refus.as_ref().is_err_and(|e| e.contains("grande.png")), "an image past the bounds is refused, said: {refus:?}");
}
