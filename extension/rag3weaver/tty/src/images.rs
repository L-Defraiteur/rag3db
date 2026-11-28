//! **An image joined to a request** (Lucie, 24 November 2026: « il faut pouvoir lui copier-coller des images, et il doit
//! aussi pouvoir lire des images depuis un fichier »): read from a file (`/image <path>`) or the clipboard (Ctrl-V,
//! `wl-paste`), sent with the next request or instruction as `{name, mime, data_base64}`; the host keeps it.

use serde_json::{json, Value};
use std::path::Path;

/// The media type of an image file, by its extension; `None` for another file.
pub fn mime_of(path: &Path) -> Option<&'static str> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        _ => None,
    }
}

/// An image read from a file.
pub fn from_file(path: &Path) -> Result<Value, String> {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "image".into());
    let mime = mime_of(path).ok_or_else(|| format!("{name} n'est pas une image (png, jpg, webp, gif)"))?;
    let bytes = std::fs::read(path).map_err(|e| format!("{} : {e}", path.display()))?;
    Ok(json!({ "name": name, "mime": mime, "data_base64": base64(&bytes) }))
}

/// **The clipboard's image** (`wl-paste`, Wayland): its first image type, read whole; `n` names it. An error that says
/// why when there is no `wl-paste`, or no image in the clipboard.
pub fn from_clipboard(n: usize) -> Result<Value, String> {
    let types = std::process::Command::new("wl-paste")
        .arg("--list-types")
        .output()
        .map_err(|e| format!("pas de wl-paste pour lire le presse-papiers ({e}) : joins l'image par /image <chemin>"))?;
    let types = String::from_utf8_lossy(&types.stdout).to_string();
    let mime = ["image/png", "image/jpeg", "image/webp", "image/gif"]
        .into_iter()
        .find(|m| types.lines().any(|l| l.trim() == *m))
        .ok_or("le presse-papiers n'a pas d'image (Ctrl-V colle une image ; le texte se colle comme avant)")?;
    let out = std::process::Command::new("wl-paste").args(["--type", mime]).output().map_err(|e| format!("wl-paste : {e}"))?;
    if out.stdout.is_empty() {
        return Err("le presse-papiers a rendu une image vide".into());
    }
    let ext = mime.rsplit('/').next().unwrap_or("png");
    Ok(json!({ "name": format!("capture-{n}.{ext}"), "mime": mime, "data_base64": base64(&out.stdout) }))
}

/// The bytes in base64 (standard alphabet, with padding).
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            out.push(if i <= chunk.len() { ALPHABET[(n >> shift & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// The images to send with a message: joined to its body when it is a request or an instruction, and taken.
pub fn join(body: &mut Value, images: &mut Vec<Value>) {
    if images.is_empty() || !matches!(body["kind"].as_str(), Some("request" | "instruction")) {
        return;
    }
    body["images"] = Value::Array(std::mem::take(images));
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
