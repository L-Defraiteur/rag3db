//! **A turn that cannot verify stops instead of looping** (the base measure of 28 Nov 2026: tasks of 120 model calls
//! around a `cargo test` that could not run, the input read again at each attempt). The rule is the table
//! `templates/teammate/graphs/command_impasse.json` (the user's own file of that name under her configuration takes
//! its place): the kinds of a failed command, each by the patterns of its result, `warn_after` and `stop_after`. The
//! host counts, for the turn, the failures of each kind; the step's tools say the warning and refuse the work past the
//! stop.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use serde::Deserialize;

use super::DaemonHost;

/// A kind's pattern: a regular expression with the feature `code`, which runs commands; without it no command runs,
/// and a pattern matches nothing.
#[cfg(feature = "code")]
type Pattern = regex::Regex;
#[cfg(not(feature = "code"))]
struct Pattern;
#[cfg(not(feature = "code"))]
impl Pattern {
    fn new(_: &str) -> Result<Self, String> {
        Ok(Pattern)
    }
    fn is_match(&self, _: &str) -> bool {
        false
    }
}

const USER_TABLE: &str = "templates/teammate/graphs/command_impasse.json";
const SHIPPED_TABLE: &str = include_str!("../../templates/teammate/graphs/command_impasse.json");

#[derive(Deserialize)]
struct Table {
    #[serde(default = "on")]
    on: bool,
    warn_after: usize,
    stop_after: usize,
    kinds: BTreeMap<String, Vec<String>>,
}

fn on() -> bool {
    true
}

/// What one failed command means for the turn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Note {
    Nothing,
    Warn { kind: String, n: usize },
    Stop { kind: String, n: usize },
}

/// **The rule, for one turn**: the table read when the turn starts, and its counts.
pub(crate) struct Impasse {
    warn_after: usize,
    stop_after: usize,
    kinds: Vec<(String, Vec<Pattern>)>,
    counts: Mutex<BTreeMap<String, usize>>,
    stopped: Mutex<Option<(String, usize)>>,
}

impl Impasse {
    fn from_table(text: &str) -> Result<Option<Self>, String> {
        let t: Table = serde_json::from_str(text).map_err(|e| format!("command_impasse.json : {e}"))?;
        if !t.on {
            return Ok(None);
        }
        if t.warn_after == 0 || t.stop_after < t.warn_after {
            return Err(format!("command_impasse.json : warn_after ({}) is above 0 and stop_after ({}) not below it", t.warn_after, t.stop_after));
        }
        let mut kinds = Vec::new();
        for (kind, patterns) in t.kinds {
            let rs = patterns.iter().map(|p| Pattern::new(p).map_err(|e| format!("command_impasse.json, {kind} : {e}"))).collect::<Result<Vec<_>, _>>()?;
            kinds.push((kind, rs));
        }
        Ok(Some(Self { warn_after: t.warn_after, stop_after: t.stop_after, kinds, counts: Mutex::new(BTreeMap::new()), stopped: Mutex::new(None) }))
    }

    /// The kind of a command's result, if it is a failure the table names.
    fn kind_of(&self, result: &str) -> Option<&str> {
        self.kinds.iter().find(|(_, rs)| rs.iter().any(|r| r.is_match(result))).map(|(k, _)| k.as_str())
    }

    /// **One command's result, counted**: nothing, the warning at `warn_after`, the stop from `stop_after`.
    pub(crate) fn note(&self, result: &str) -> Note {
        let Some(kind) = self.kind_of(result).map(str::to_string) else { return Note::Nothing };
        let n = {
            let mut counts = self.counts.lock().unwrap_or_else(|p| p.into_inner());
            let n = counts.entry(kind.clone()).or_insert(0);
            *n += 1;
            *n
        };
        if n >= self.stop_after {
            self.stopped.lock().unwrap_or_else(|p| p.into_inner()).get_or_insert((kind.clone(), n));
            Note::Stop { kind, n }
        } else if n == self.warn_after {
            Note::Warn { kind, n }
        } else {
            Note::Nothing
        }
    }

    /// The kind and count that stopped the turn's work, once one did.
    pub(crate) fn stopped(&self) -> Option<(String, usize)> {
        self.stopped.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }
}

impl DaemonHost {
    /// **The rule for a turn starting now**: the user's table when she has one, the shipped one otherwise; `None` when
    /// it is off, or when the user's table does not read (said on stderr, and the shipped one applies).
    pub(crate) fn command_impasse(&self) -> Option<Arc<Impasse>> {
        let user = self.racines_de_code().ok().and_then(|r| std::fs::read_to_string(r.config.join(USER_TABLE)).ok()).filter(|t| !t.trim().is_empty());
        if let Some(t) = &user {
            match Impasse::from_table(t) {
                Ok(i) => return i.map(Arc::new),
                Err(e) => eprintln!("[équipier] {e} : la table livrée s'applique"),
            }
        }
        Impasse::from_table(SHIPPED_TABLE).map_err(|e| eprintln!("[équipier] livrée : {e}")).ok().flatten().map(Arc::new)
    }
}

#[cfg(all(test, feature = "code"))]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_table_reads_and_names_its_kinds() {
        let i = Impasse::from_table(SHIPPED_TABLE).unwrap().expect("on");
        assert_eq!(i.kind_of("code 127 · 2 ms"), Some("not_found"));
        assert_eq!(i.kind_of("**`#a` arrêtée après 30 s (délai atteint)**"), Some("timeout"));
        assert_eq!(i.kind_of("code 0 · 1 ms"), None);
    }
}
