//! **A large image is reduced, and the model told** (Lucie, 30 Nov 2026: a phone's photo of 4 000 × 3 000 pixels was
//! refused; it is reduced instead). Past the side of `teammate/images.json`, the host reduces the image with the
//! declared filter, writes the reduced one in the task's `images/`, and the request's text says both sizes, for the
//! model to read. By the host's own path. A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::*;
use base64::Engine;

/// A PNG of `w` × `h` pixels, a gradient.
fn png(w: u32, h: u32) -> String {
    let img = image::RgbImage::from_fn(w, h, |x, y| image::Rgb([(x % 256) as u8, (y % 256) as u8, ((x + y) % 256) as u8]));
    let mut bytes = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png).unwrap();
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_photo_past_the_side_is_reduced_and_its_sizes_said() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Err("no step is needed".into()) });
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    let extra = json!({ "by": { "kind": "human", "client": "tty" }, "images": [{ "name": "photo.png", "mime": "image/png", "data_base64": png(4000, 3000) }] });
    let posted = host.post_to_teammate(&h.id, "doc", "lucie", "request", None, "Que vois-tu ?", &extra);
    assert!(posted.is_ok(), "a large image is taken, reduced, not refused: {posted:?}");
    let files = host.teammate_files(&h.id, "doc").unwrap();
    let request = files.mailbox().into_iter().find(|l| l["kind"] == "request").unwrap();
    let path = std::path::PathBuf::from(request["images"][0].as_str().unwrap_or_default());
    let (w, h) = super::super::request_images::dimensions(&std::fs::read(&path).unwrap()).expect("a PNG or a JPEG");
    assert_eq!((w, h), (2048, 1536), "reduced to the side of teammate/images.json, its proportions kept: {}", path.display());
    let text = request["text"].as_str().unwrap_or_default();
    assert!(text.contains("4000 × 3000") && text.contains("2048 × 1536"), "the model is told both sizes: {text}");
}
