//! **Reading functions for the scripts** (the vehicle catalogue, 29 November 2026): a number with the separators
//! given, a date with its precision, a link by its form. A text that does not read gives `()`: nothing is invented.

use rhai::{Dynamic, Map};

/// Registers the reading functions on `engine`.
pub(super) fn register(engine: &mut rhai::Engine) {
    engine.register_fn("parse_number", |text: &str, decimal: &str, thousands: &str| parse_number(text, decimal, thousands).unwrap_or(Dynamic::UNIT));
    engine.register_fn("parse_date", |text: &str| parse_date(text).map_or(Dynamic::UNIT, Dynamic::from_map));
    engine.register_fn("check_link", check_link);
}

/// The spaces a thousands separator « » also stands for.
const SPACES: [char; 3] = [' ', '\u{a0}', '\u{202f}'];

/// **A number with the separators given**: an optional sign, digits in groups of three after the first when
/// `thousands` is not empty, then `decimal` and digits. An integer without a decimal part, a float with one.
fn parse_number(text: &str, decimal: &str, thousands: &str) -> Option<Dynamic> {
    let text = text.trim();
    let (sign, body) = match text.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, text.strip_prefix('+').unwrap_or(text)),
    };
    let (whole, fraction) = match (decimal.is_empty(), body.rsplit_once(decimal)) {
        (false, Some((w, f))) => (w, Some(f)),
        _ => (body, None),
    };
    let groups: Vec<&str> = if thousands.is_empty() {
        vec![whole]
    } else if thousands.chars().all(|c| SPACES.contains(&c)) {
        whole.split(|c: char| SPACES.contains(&c)).collect()
    } else {
        whole.split(thousands).collect()
    };
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    if !groups.iter().all(|g| digits(g)) || (groups.len() > 1 && (groups[0].len() > 3 || groups[1..].iter().any(|g| g.len() != 3))) {
        return None;
    }
    let whole: String = groups.concat();
    match fraction {
        None => whole.parse::<rhai::INT>().ok().map(|n| Dynamic::from(sign * n)),
        Some(f) if digits(f) => format!("{whole}.{f}").parse::<rhai::FLOAT>().ok().map(|n| Dynamic::from(sign as rhai::FLOAT * n)),
        Some(_) => None,
    }
}

fn days_in(year: i64, month: i64) -> i64 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// **A date with its precision**: `YYYY`; `MM/YYYY`, `MM-YYYY` or `YYYY-MM`; `DD/MM/YYYY`, `DD-MM-YYYY`,
/// `DD.MM.YYYY` (day first) or `YYYY-MM-DD`. The calendar is checked. `min` and `max` are the period's first and last
/// day, in ISO: a date of any precision is a range, filtered by `overlaps`. A day followed by an hour, with or without
/// a zone (`2024-03-12T10:00+02:00`), is brought to its day: the catalogue filters on days.
fn parse_date(text: &str) -> Option<Map> {
    let text = text.trim();
    let text = crate::filter::iso_day_of_a_time(text).unwrap_or(text);
    let parts: Vec<&str> = text.split(['/', '-', '.']).collect();
    let n = |s: &str, len: std::ops::RangeInclusive<usize>| -> Option<i64> { (len.contains(&s.len()) && s.chars().all(|c| c.is_ascii_digit())).then(|| s.parse().ok()).flatten() };
    let (year, month, day) = match parts.as_slice() {
        [y] => (n(y, 4..=4)?, None, None),
        [y, m] if y.len() == 4 => (n(y, 4..=4)?, Some(n(m, 1..=2)?), None),
        [m, y] => (n(y, 4..=4)?, Some(n(m, 1..=2)?), None),
        [y, m, d] if y.len() == 4 => (n(y, 4..=4)?, Some(n(m, 1..=2)?), Some(n(d, 1..=2)?)),
        [d, m, y] => (n(y, 4..=4)?, Some(n(m, 1..=2)?), Some(n(d, 1..=2)?)),
        _ => return None,
    };
    if !(1000..=9999).contains(&year) || month.is_some_and(|m| !(1..=12).contains(&m)) || day.is_some_and(|d| d < 1 || d > days_in(year, month.unwrap_or(1))) {
        return None;
    }
    let (iso, precision) = match (month, day) {
        (Some(m), Some(d)) => (format!("{year:04}-{m:02}-{d:02}"), "day"),
        (Some(m), None) => (format!("{year:04}-{m:02}"), "month"),
        _ => (format!("{year:04}"), "year"),
    };
    let (first, last) = match (month, day) {
        (Some(m), Some(d)) => ((m, d), (m, d)),
        (Some(m), None) => ((m, 1), (m, days_in(year, m))),
        _ => ((1, 1), (12, 31)),
    };
    let mut out = Map::new();
    out.insert("min".into(), format!("{year:04}-{:02}-{:02}", first.0, first.1).into());
    out.insert("max".into(), format!("{year:04}-{:02}-{:02}", last.0, last.1).into());
    out.insert("iso".into(), iso.into());
    out.insert("precision".into(), precision.into());
    out.insert("year".into(), year.into());
    out.insert("month".into(), month.map_or(Dynamic::UNIT, Dynamic::from));
    out.insert("day".into(), day.map_or(Dynamic::UNIT, Dynamic::from));
    Some(out)
}

/// The extensions of a path that names an image.
const IMAGE_EXTENSIONS: [&str; 10] = ["jpg", "jpeg", "png", "gif", "webp", "avif", "bmp", "svg", "tif", "tiff"];

/// **A link checked by its form**, without the network: `valid` when it is an `http` or `https` address with a host;
/// its scheme, host and path; `image` when its path ends with an image's extension.
fn check_link(text: &str) -> Map {
    let mut out = Map::new();
    match url::Url::parse(text.trim()) {
        Ok(u) => {
            let web = matches!(u.scheme(), "http" | "https") && u.host_str().is_some_and(|h| !h.is_empty());
            let image = u.path().rsplit_once('.').is_some_and(|(_, ext)| IMAGE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()));
            out.insert("valid".into(), web.into());
            out.insert("scheme".into(), u.scheme().to_string().into());
            out.insert("host".into(), u.host_str().map_or(Dynamic::UNIT, |h| h.to_string().into()));
            out.insert("path".into(), u.path().to_string().into());
            out.insert("image".into(), (web && image).into());
        }
        Err(e) => {
            out.insert("valid".into(), false.into());
            out.insert("reason".into(), e.to_string().into());
        }
    }
    out
}
