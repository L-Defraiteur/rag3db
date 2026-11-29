//! **The images joined to a request** (Lucie, 24 November 2026: « il faut pouvoir lui copier-coller des images »):
//! bounded by the delivered table `teammate/images.json`, written in the task's `images/` folder, given back to the
//! step as images of its user turn.

use base64::Engine;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn table() -> Value {
    crate::builtin_templates::get("teammate/images.json").and_then(|b| serde_json::from_slice(b).ok()).unwrap_or(Value::Null)
}

/// The most bytes an image may have, decoded.
pub(crate) fn max_bytes() -> usize {
    table()["max_bytes"].as_u64().unwrap_or(5 << 20) as usize
}

fn max_pixels() -> u64 {
    table()["max_pixels"].as_u64().unwrap_or(1 << 24)
}

fn types() -> Vec<String> {
    table()["types"].as_array().map(|a| a.iter().filter_map(|t| t.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

/// Width and height read from a PNG or a JPEG header; `None` for another format.
pub(crate) fn dimensions(bytes: &[u8]) -> Option<(u64, u64)> {
    if bytes.len() >= 24 && bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
        let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
        return Some((w as u64, h as u64));
    }
    if bytes.starts_with(&[0xFF, 0xD8]) {
        let mut i = 2;
        while i + 9 < bytes.len() {
            if bytes[i] != 0xFF {
                return None;
            }
            let marker = bytes[i + 1];
            let len = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
            if matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) {
                let h = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u64;
                let w = u16::from_be_bytes([bytes[i + 7], bytes[i + 8]]) as u64;
                return Some((w, h));
            }
            i += 2 + len;
        }
    }
    None
}

/// A file name kept to letters, digits, `.`, `-` and `_`.
fn safe_name(name: &str) -> String {
    let n: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' }).collect();
    if n.trim_matches('.').is_empty() { "image".into() } else { n }
}

/// **Writes the images of a request** (`[{name, mime, data_base64}]`) in `<task dir>/images/`, each checked against
/// the declared bounds; the paths written, in order. An image refused is said by its name, and none is written.
pub(crate) fn save(task_dir: &Path, images: &Value) -> Result<Vec<PathBuf>, String> {
    let list = images.as_array().ok_or("images : une liste de {name, mime, data_base64}")?;
    let (max_b, max_p, taken) = (max_bytes(), max_pixels(), types());
    let mut decoded = Vec::new();
    for i in list {
        let name = i["name"].as_str().unwrap_or("image");
        let mime = i["mime"].as_str().unwrap_or_default();
        if !taken.iter().any(|t| t == mime) {
            return Err(format!("{name} : le type « {mime} » n'est pas pris ({})", taken.join(", ")));
        }
        let encoded = i["data_base64"].as_str().unwrap_or_default();
        if encoded.len() / 4 * 3 > max_b + 3 {
            return Err(format!("{name} : plus de {max_b} octets, la borne de teammate/images.json ; réduis-la avant de la joindre"));
        }
        let bytes = base64::engine::general_purpose::STANDARD.decode(encoded.trim()).map_err(|e| format!("{name} : base64 illisible : {e}"))?;
        if bytes.len() > max_b {
            return Err(format!("{name} : {} octets, plus que la borne de {max_b} (teammate/images.json) ; réduis-la avant de la joindre", bytes.len()));
        }
        if let Some((w, h)) = dimensions(&bytes).filter(|(w, h)| w * h > max_p) {
            return Err(format!("{name} : {w} × {h} pixels, plus que la borne de {max_p} (teammate/images.json) ; réduis-la avant de la joindre"));
        }
        decoded.push((safe_name(name), bytes));
    }
    let dir = task_dir.join("images");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{} : {e}", dir.display()))?;
    let stamp = crate::events::maintenant_ms();
    let mut paths = Vec::new();
    for (n, (name, bytes)) in decoded.into_iter().enumerate() {
        let p = dir.join(format!("{stamp}-{n}-{name}"));
        std::fs::write(&p, bytes).map_err(|e| format!("{} : {e}", p.display()))?;
        paths.push(p);
    }
    Ok(paths)
}

/// **What an image costs in a model's context, estimated** (29 Nov 2026), by the declared rule of
/// `templates/models/image_tokens.json` (a model's own rule in its place): small, or tiles; the provider's figure takes
/// its place after a call.
pub(crate) fn estimated_tokens(path: &Path, model: Option<&str>) -> u64 {
    let all = crate::builtin_templates::get("models/image_tokens.json").and_then(|b| serde_json::from_slice::<Value>(b).ok()).unwrap_or(Value::Null);
    let rule = model.map(|m| &all["models"][m]).filter(|r| r.is_object()).unwrap_or(&all);
    let n = |k: &str, d: u64| rule[k].as_u64().or_else(|| all[k].as_u64()).unwrap_or(d);
    let Some((w, h)) = std::fs::read(path).ok().and_then(|b| dimensions(&b)) else { return n("default_tokens", 1290) };
    if w <= n("small_px", 384) && h <= n("small_px", 384) {
        return n("small_tokens", 258);
    }
    let tile = n("tile_px", 768).max(1);
    w.div_ceil(tile) * h.div_ceil(tile) * n("tile_tokens", 258)
}

/// **An image of the task, as an image of a turn**: its bytes in base64, its media type from its extension.
pub(crate) fn turn_image(path: &Path) -> Option<crate::llm::TurnImage> {
    let bytes = std::fs::read(path).ok()?;
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => return None,
    };
    Some(crate::llm::TurnImage {
        name: path.file_name()?.to_string_lossy().into_owned(),
        mime: mime.into(),
        data_base64: base64::engine::general_purpose::STANDARD.encode(bytes),
    })
}
