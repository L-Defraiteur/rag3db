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

fn num(key: &str, default: u64) -> u64 {
    table()[key].as_u64().unwrap_or(default)
}

/// The filter of a reduction, by its name in the table.
fn filter() -> image::imageops::FilterType {
    use image::imageops::FilterType::*;
    match table()["filter"].as_str().unwrap_or("lanczos3") {
        "nearest" => Nearest,
        "triangle" => Triangle,
        "catmull_rom" => CatmullRom,
        "gaussian" => Gaussian,
        _ => Lanczos3,
    }
}

/// Whether the bytes are a HEIC or HEIF photo: a box `ftyp` of one of their brands.
fn is_heic(mime: &str, bytes: &[u8]) -> bool {
    let brand = bytes.get(4..12).is_some_and(|b| {
        b.starts_with(b"ftyp") && matches!(&b[4..8], b"heic" | b"heix" | b"hevc" | b"hevx" | b"heim" | b"heis" | b"mif1" | b"msf1")
    });
    matches!(mime, "image/heic" | "image/heif" | "image/heic-sequence" | "image/heif-sequence") || brand
}

/// The size a `w` × `h` image is reduced to, within `side` and `pixels`, its proportions kept; `None` within them.
fn reduced_size(w: u64, h: u64, side: u64, pixels: u64) -> Option<(u32, u32)> {
    if w.max(h) <= side && w * h <= pixels {
        return None;
    }
    let scale = (side as f64 / w.max(h) as f64).min((pixels as f64 / (w * h) as f64).sqrt()).min(1.0);
    Some((((w as f64 * scale).floor() as u32).max(1), ((h as f64 * scale).floor() as u32).max(1)))
}

/// **Reduces an image past the bounds** (30 Nov 2026): decoded, scaled with the declared filter, re-encoded under
/// `max_bytes`; its bytes, its extension, and what to tell the model. `None` for an image within the bounds.
fn reduce(name: &str, mime: &str, bytes: &[u8]) -> Result<Option<(Vec<u8>, &'static str, String)>, String> {
    let (side, pixels, max_b) = (num("max_side", 2048), max_pixels(), max_bytes());
    let header = dimensions(bytes);
    if header.is_some_and(|(w, h)| reduced_size(w, h, side, pixels).is_none()) && bytes.len() <= max_b {
        return Ok(None);
    }
    if let Some((w, h)) = header.filter(|(w, h)| w * h > num("max_input_pixels", 100_000_000)) {
        return Err(format!("{name} : {w} × {h} pixels, trop pour être lue (max_input_pixels de teammate/images.json) ; réduis-la avant de la joindre"));
    }
    let img = image::load_from_memory(bytes).map_err(|e| format!("{name} : illisible comme image ({e})"))?;
    let (w, h) = (img.width() as u64, img.height() as u64);
    if w * h > num("max_input_pixels", 100_000_000) {
        return Err(format!("{name} : {w} × {h} pixels, trop pour être lue (max_input_pixels de teammate/images.json) ; réduis-la avant de la joindre"));
    }
    let (nw, nh) = reduced_size(w, h, side, pixels).unwrap_or((w as u32, h as u32));
    if (nw as u64, nh as u64) == (w, h) && bytes.len() <= max_b {
        return Ok(None);
    }
    let small = if (nw as u64, nh as u64) == (w, h) { img } else { img.resize_exact(nw, nh, filter()) };
    let said = |kind: &str| format!("réduite de {w} × {h} à {nw} × {nh} pixels{kind} (teammate/images.json)");
    if matches!(mime, "image/png" | "image/gif") {
        let mut out = Vec::new();
        small.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).map_err(|e| format!("{name} : {e}"))?;
        if out.len() <= max_b {
            return Ok(Some((out, "png", said(""))));
        }
    }
    let rgb = small.to_rgb8();
    let qualities: Vec<u8> = table()["jpeg_qualities"].as_array().map(|a| a.iter().filter_map(|q| q.as_u64().map(|q| q.clamp(1, 100) as u8)).collect()).filter(|v: &Vec<u8>| !v.is_empty()).unwrap_or_else(|| vec![85, 75, 60, 45]);
    for q in qualities {
        let mut out = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, q).encode_image(&rgb).map_err(|e| format!("{name} : {e}"))?;
        if out.len() <= max_b {
            return Ok(Some((out, "jpg", said(&format!(", en JPEG de qualité {q}")))));
        }
    }
    Err(format!("{name} : même réduite à {nw} × {nh} pixels, plus de {max_b} octets (teammate/images.json) ; réduis-la avant de la joindre"))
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
/// the declared bounds and reduced past them; the paths written, in order, each with what to tell the model of a
/// reduction. An image refused is said by its name, and none is written.
pub(crate) fn save(task_dir: &Path, images: &Value) -> Result<Vec<(PathBuf, Option<String>)>, String> {
    let list = images.as_array().ok_or("images : une liste de {name, mime, data_base64}")?;
    let (max_in, taken) = (num("max_input_bytes", 40 << 20) as usize, types());
    let mut decoded = Vec::new();
    for i in list {
        let name = i["name"].as_str().unwrap_or("image");
        let mime = i["mime"].as_str().unwrap_or_default();
        let encoded = i["data_base64"].as_str().unwrap_or_default();
        if encoded.len() / 4 * 3 > max_in + 3 {
            return Err(format!("{name} : plus de {max_in} octets, trop pour être lue (max_input_bytes de teammate/images.json) ; réduis-la avant de la joindre"));
        }
        let bytes = base64::engine::general_purpose::STANDARD.decode(encoded.trim()).map_err(|e| format!("{name} : base64 illisible : {e}"))?;
        if is_heic(mime, &bytes) {
            return Err(format!("{name} : une photo HEIC n'est pas lue ; exporte-la en JPEG (ou en PNG) avant de la joindre"));
        }
        if !taken.iter().any(|t| t == mime) {
            return Err(format!("{name} : le type « {mime} » n'est pas pris ({})", taken.join(", ")));
        }
        let mut file = safe_name(name);
        let (bytes, said) = match reduce(name, mime, &bytes)? {
            None => (bytes, None),
            Some((small, ext, said)) => {
                let stem = Path::new(&file).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "image".into());
                file = format!("{stem}.{ext}");
                (small, Some(said))
            }
        };
        decoded.push((file, bytes, said));
    }
    let dir = task_dir.join("images");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{} : {e}", dir.display()))?;
    let stamp = crate::events::maintenant_ms();
    let mut paths = Vec::new();
    for (n, (name, bytes, said)) in decoded.into_iter().enumerate() {
        let p = dir.join(format!("{stamp}-{n}-{name}"));
        std::fs::write(&p, bytes).map_err(|e| format!("{} : {e}", p.display()))?;
        paths.push((p, said));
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
