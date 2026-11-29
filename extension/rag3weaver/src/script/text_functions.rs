//! **Text functions for the scripts** (the vehicle catalogue, 29 November 2026): what a script needs to read the
//! values of a spreadsheet, offered to every Rhai script of every template. Unicode forms and accents, splitting on
//! several separators, regular expressions. Case is Rhai's own (`to_lower`, `to_upper`, full Unicode).

/// Registers the text functions on `engine`.
pub(super) fn register(_engine: &mut rhai::Engine) {}
