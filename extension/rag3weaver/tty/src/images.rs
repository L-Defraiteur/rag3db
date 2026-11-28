//! **An image joined to a request** (Lucie, 24 November 2026: « il faut pouvoir lui copier-coller des images, et il doit
//! aussi pouvoir lire des images depuis un fichier »): read from a file (`/image <path>`) or the clipboard (Ctrl-V,
//! `wl-paste`), sent with the next request or instruction as `{name, mime, data_base64}`; the host keeps it.

use serde_json::{json, Value};
use std::path::Path;

/// The media type of an image file, by its extension; `None` for another file.
pub fn mime_of(path: &Path) -> Option<&'static str> {
    let _ = path;
    None
}

/// An image read from a file.
pub fn from_file(path: &Path) -> Result<Value, String> {
    Err(format!("{} : pas encore", path.display()))
}

/// The bytes in base64 (standard alphabet, with padding).
pub fn base64(bytes: &[u8]) -> String {
    let _ = bytes;
    String::new()
}

/// The images to send with a message: joined to its body when it is a request or an instruction, and taken.
pub fn join(body: &mut Value, images: &mut Vec<Value>) {
    let _ = (body, images, json!(null));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **An image is read from a file, by its extension** (24 Nov. 2026): its name, its media type, its bytes in
    /// base64; a file that is not an image is refused, said.
    #[test]
    fn an_image_is_read_from_a_file_and_another_file_is_refused() {
        let d = std::env::temp_dir().join(format!("tty-images-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let png = d.join("capture.png");
        std::fs::write(&png, b"\\x89PNG-fake").unwrap();
        let v = from_file(&png).expect("a png is read");
        assert_eq!((v["name"].as_str(), v["mime"].as_str()), (Some("capture.png"), Some("image/png")));
        assert_eq!(v["data_base64"], base64(b"\\x89PNG-fake"));
        let txt = d.join("notes.txt");
        std::fs::write(&txt, b"x").unwrap();
        assert!(from_file(&txt).is_err_and(|e| e.contains("notes.txt")), "a file that is not an image is refused");
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **The images go with a request or an instruction, once** (24 Nov. 2026): joined to the body, then taken; a stop
    /// or an answer carries none.
    #[test]
    fn the_images_go_with_the_next_request_once() {
        let mut images = vec![json!({ "name": "a.png", "mime": "image/png", "data_base64": "AA==" })];
        let mut stop = json!({ "kind": "stop" });
        join(&mut stop, &mut images);
        assert!(stop.get("images").is_none() && images.len() == 1, "a stop carries none, they wait");
        let mut body = json!({ "kind": "instruction", "text": "regarde" });
        join(&mut body, &mut images);
        assert_eq!(body["images"].as_array().map(Vec::len), Some(1));
        assert!(images.is_empty(), "taken");
    }
}
