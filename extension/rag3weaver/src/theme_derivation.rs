//! **The themes derived from « ruche »** (30 November 2026, Lucie: « les autres thèmes en dérivent par les mêmes
//! écarts »). A theme that declares only its principal colour (`principale`) and no `ide` block gets the IDE's tokens by
//! applying to its colour the deviations of each « ruche » token from « ruche »'s principal colour — the hue shifted by
//! the same angle, the saturation and the value in the same ratio —, read from the declared table
//! `templates/theme-derivation.json`, which `scripts/themes_derivation.py` writes from « ruche ». The host derives at
//! load, so the IDE and the terminal read the same result. Python's `colorsys` and its rounding, to the pixel.
use serde_json::{json, Map, Value};

const TABLE: &str = include_str!("../templates/theme-derivation.json");

fn hsv(hex: &str) -> Option<(f64, f64, f64)> {
    let b = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok().map(|x| x as f64 / 255.0);
    let (r, g, bl) = (b(1)?, b(3)?, b(5)?);
    // colorsys.rgb_to_hsv
    let maxc = r.max(g).max(bl);
    let minc = r.min(g).min(bl);
    let v = maxc;
    if minc == maxc {
        return Some((0.0, 0.0, v));
    }
    let s = (maxc - minc) / maxc;
    let rc = (maxc - r) / (maxc - minc);
    let gc = (maxc - g) / (maxc - minc);
    let bc = (maxc - bl) / (maxc - minc);
    let h = if r == maxc { bc - gc } else if g == maxc { 2.0 + rc - bc } else { 4.0 + gc - rc };
    Some(((h / 6.0).rem_euclid(1.0), s, v))
}

fn hex((h, s, v): (f64, f64, f64)) -> String {
    let (h, s, v) = (h.rem_euclid(1.0), s.clamp(0.0, 1.0), v.clamp(0.0, 1.0));
    // colorsys.hsv_to_rgb
    let (r, g, b) = if s == 0.0 {
        (v, v, v)
    } else {
        let i = (h * 6.0).floor();
        let f = h * 6.0 - i;
        let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
        match (i as i64).rem_euclid(6) {
            0 => (v, t, p),
            1 => (q, v, p),
            2 => (p, v, t),
            3 => (p, q, v),
            4 => (t, p, v),
            _ => (v, p, q),
        }
    };
    // Python's round: halves to even.
    let c = |x: f64| (x * 255.0).round_ties_even() as u8;
    format!("#{:02x}{:02x}{:02x}", c(r), c(g), c(b))
}

/// The IDE's tokens for a principal colour, by the table.
pub fn derive_tokens(principal: &str) -> Option<Map<String, Value>> {
    let table: Value = serde_json::from_str(TABLE).ok()?;
    let (h0, s0, v0) = hsv(principal)?;
    let mut out = Map::new();
    for (k, d) in table["deltas"].as_object()? {
        let (dh, ds, dv) = (d["h"].as_f64()?, d["s"].as_f64()?, d["v"].as_f64()?);
        out.insert(k.clone(), json!(hex((h0 + dh, s0 * ds, v0 * dv))));
    }
    for (k, v) in table["copied"].as_object()? {
        out.insert(k.clone(), v.clone());
    }
    Some(out)
}

/// A theme with its IDE tokens derived from its principal colour, when it does not declare them; else as it is.
pub fn derive_theme(mut theme: Value) -> Value {
    if theme.get("ide").is_some() {
        return theme;
    }
    if let Some(mut tokens) = theme["principale"].as_str().and_then(derive_tokens) {
        // What the theme says itself wins: its own ground and text (`couleurs`), the derivation fills the rest.
        for (token, own) in [("fond", "fond"), ("texte", "texte")] {
            if let Some(c) = theme["couleurs"][own].as_str() {
                tokens.insert(token.into(), json!(c));
            }
        }
        theme["ide"] = Value::Object(tokens);
    }
    theme
}

#[cfg(test)]
#[path = "theme_derivation_tests.rs"]
mod tests;
