//! **Text functions for the scripts** (the vehicle catalogue, 29 November 2026): what a script needs to read the
//! values of a spreadsheet, offered to every Rhai script of every template. Unicode forms and accents, splitting on
//! several separators, regular expressions. Case is Rhai's own (`to_lower`, `to_upper`, full Unicode).

use rhai::{Array, Dynamic, EvalAltResult};
use unicode_normalization::UnicodeNormalization;

type Fallible<T> = Result<T, Box<EvalAltResult>>;

/// The largest compiled pattern a script may ask for (`regex`'s own measure, in bytes).
const PATTERN_SIZE: usize = 1 << 20;

/// Registers the text functions on `engine`.
pub(super) fn register(engine: &mut rhai::Engine) {
    engine.register_fn("normalize", normalize);
    engine.register_fn("strip_accents", |text: &str| strip_accents(text));
    engine.register_fn("split_any", |text: &str, separators: &str| -> Array {
        pieces(text.split(|c: char| separators.contains(c)))
    });
    engine.register_fn("split_any", |text: &str, separators: Array| -> Fallible<Array> {
        let words: Vec<String> = separators.into_iter().map(|s| s.into_string().map_err(|t| format!("split_any: a separator is a text, not {t}"))).collect::<Result<_, _>>()?;
        let mut parts = vec![text.to_string()];
        for w in words.iter().filter(|w| !w.is_empty()) {
            parts = parts.iter().flat_map(|p| p.split(w.as_str()).map(str::to_string).collect::<Vec<_>>()).collect();
        }
        Ok(pieces(parts.iter().map(String::as_str)))
    });
    engine.register_fn("regex_is_match", |text: &str, pattern: &str| -> Fallible<bool> { Ok(compiled(pattern)?.is_match(text)) });
    engine.register_fn("regex_find_all", |text: &str, pattern: &str| -> Fallible<Array> {
        Ok(compiled(pattern)?.find_iter(text).map(|m| Dynamic::from(m.as_str().to_string())).collect())
    });
    engine.register_fn("regex_captures", |text: &str, pattern: &str| -> Fallible<Dynamic> {
        Ok(match compiled(pattern)?.captures(text) {
            None => Dynamic::UNIT,
            Some(c) => {
                let groups: Array = c.iter().skip(1).map(|g| g.map_or(Dynamic::UNIT, |m| Dynamic::from(m.as_str().to_string()))).collect();
                Dynamic::from_array(groups)
            }
        })
    });
    // In a tool sheet (.mmd), a group of the replacement is written "${2}", between double quotes: `$2` is read as a
    // variable of the tool, and between backticks `${2}` is Rhai's interpolation; `regex` reads $2 and ${2} alike.
    engine.register_fn("regex_replace", |text: &str, pattern: &str, replacement: &str| -> Fallible<String> {
        Ok(compiled(pattern)?.replace_all(text, replacement).into_owned())
    });
}

/// A text in a Unicode normal form: `NFC`, `NFD`, `NFKC` or `NFKD`.
fn normalize(text: &str, form: &str) -> Fallible<String> {
    Ok(match form.to_ascii_uppercase().as_str() {
        "NFC" => text.nfc().collect(),
        "NFD" => text.nfd().collect(),
        "NFKC" => text.nfkc().collect(),
        "NFKD" => text.nfkd().collect(),
        other => return Err(format!("normalize: the form is NFC, NFD, NFKC or NFKD, not « {other} »").into()),
    })
}

/// A text without its accents: decomposed, its combining marks dropped, composed back.
pub(crate) fn strip_accents(text: &str) -> String {
    text.nfd().filter(|c| !unicode_normalization::char::is_combining_mark(*c)).nfc().collect()
}

/// The pieces of a split, trimmed, the empty ones dropped.
fn pieces<'a>(parts: impl Iterator<Item = &'a str>) -> Array {
    parts.map(str::trim).filter(|p| !p.is_empty()).map(|p| Dynamic::from(p.to_string())).collect()
}

fn compiled(pattern: &str) -> Fallible<regex::Regex> {
    regex::RegexBuilder::new(pattern).size_limit(PATTERN_SIZE).build().map_err(|e| format!("regex « {pattern} »: {e}").into())
}
