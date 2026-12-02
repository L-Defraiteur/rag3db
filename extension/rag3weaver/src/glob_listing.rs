//! **`glob`, like a glob** (2 December 2026, decided with Lucie: the tool is called glob, and models learned the
//! shell's sense). `*` stays within a folder and `**` crosses them: `*.rs` is the root only, `**/*.rs` every depth,
//! `src/*.toml` anchored. `!pattern` excludes as gitignore does: without a « / », at any depth, and a folder with its
//! files. Several patterns, a folder to start from, case-insensitive on request. The rows are sorted by name (stable)
//! or by modification time (the newest first), paged by `offset` and `limit`, and the first line says the counts, the
//! range shown and the next offset — the contract of `list_files`. A pattern without `**` that finds nothing at the
//! root says what `**/` would find.

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use serde::Serialize;
use std::time::SystemTime;

pub const DEFAULT_GLOB_LIMIT: usize = 200;
pub const MAX_GLOB_LIMIT: usize = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GlobSort {
    #[default]
    Name,
    /// The newest first.
    Mtime,
}

impl GlobSort {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim() {
            "" | "name" => Ok(GlobSort::Name),
            "mtime" => Ok(GlobSort::Mtime),
            other => Err(format!("glob: sort « {other} » : name (the default, stable) or mtime (the newest first)")),
        }
    }
}

/// What a `glob` call asks.
#[derive(Debug, Clone, Default)]
pub struct GlobAsk {
    pub patterns: Vec<String>,
    /// The folder the patterns start from, relative to the root ("" the root).
    pub path: String,
    pub offset: usize,
    /// 0: the default.
    pub limit: usize,
    pub sort: GlobSort,
    pub case_insensitive: bool,
}

impl GlobAsk {
    /// From a call's arguments: `pattern` and/or `patterns` (a list or a string), `path`, `offset`, `limit`, `sort`,
    /// `case_insensitive`.
    pub fn from_args(v: &serde_json::Value) -> Result<Self, String> {
        let mut patterns: Vec<String> = Vec::new();
        if let Some(p) = v["pattern"].as_str().filter(|p| !p.trim().is_empty()) {
            patterns.push(p.trim().to_string());
        }
        match &v["patterns"] {
            serde_json::Value::Array(a) => patterns.extend(a.iter().filter_map(|x| x.as_str()).map(|x| x.trim().to_string()).filter(|x| !x.is_empty())),
            serde_json::Value::String(s) if !s.trim().is_empty() => patterns.push(s.trim().to_string()),
            _ => {}
        }
        let n = |k: &str| v[k].as_u64().or_else(|| v[k].as_str().and_then(|s| s.trim().parse().ok())).unwrap_or(0) as usize;
        let flag = |k: &str| v[k].as_bool().or_else(|| v[k].as_str().map(|s| s.trim() == "true")).unwrap_or(false);
        Ok(GlobAsk {
            patterns,
            path: v["path"].as_str().unwrap_or("").trim().trim_matches('/').to_string(),
            offset: n("offset"),
            limit: n("limit"),
            sort: GlobSort::parse(v["sort"].as_str().unwrap_or(""))?,
            case_insensitive: flag("case_insensitive"),
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct GlobEntry {
    pub path: String,
    /// Milliseconds since the epoch, when sorted by modification time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified_ms: Option<u64>,
}

/// **A page of a glob**: the summary first (the first key of the JSON, as `list_files`'s `about`).
#[derive(Debug, Clone, Serialize)]
pub struct GlobResult {
    pub about: String,
    pub patterns: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub sort: &'static str,
    pub total: usize,
    pub offset: usize,
    pub returned: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<usize>,
    pub paths: Vec<GlobEntry>,
}

impl GlobResult {
    pub fn to_markdown(&self) -> String {
        let mut out = self.about.clone();
        out.push('\n');
        for e in &self.paths {
            out.push_str(&format!("- `{}`\n", e.path));
        }
        out
    }
}

fn glob_of(p: &str, ci: bool) -> Result<globset::Glob, String> {
    GlobBuilder::new(p).literal_separator(true).case_insensitive(ci).build().map_err(|e| format!("glob: the pattern « {p} » does not read: {e}"))
}

/// The patterns in force: the included ones (a glob's sense) and the excluded ones (`!`, gitignore's sense).
fn sets(patterns: &[String], ci: bool, deep: bool) -> Result<(GlobSet, GlobSet), String> {
    let (mut inc, mut exc, mut n) = (GlobSetBuilder::new(), GlobSetBuilder::new(), 0);
    for p in patterns {
        match p.strip_prefix('!') {
            Some(x) => {
                let x = x.trim().trim_start_matches('/').trim_end_matches('/');
                let base = if x.contains('/') { x.to_string() } else { format!("**/{x}") };
                exc.add(glob_of(&base, ci)?);
                exc.add(glob_of(&format!("{base}/**"), ci)?);
            }
            None => {
                let p = p.trim_start_matches("./");
                inc.add(glob_of(&if deep { deepened(p) } else { p.to_string() }, ci)?);
                n += 1;
            }
        }
    }
    if n == 0 {
        return Err("glob: give a pattern (`pattern: \"**/*.rs\"`, or `patterns`); `!pattern` only excludes".to_string());
    }
    Ok((inc.build().map_err(|e| e.to_string())?, exc.build().map_err(|e| e.to_string())?))
}

/// A pattern searched at every depth: `**/` before it, unless it starts so already.
fn deepened(p: &str) -> String {
    if p.starts_with("**") { p.to_string() } else { format!("**/{p}") }
}

fn counted(n: usize) -> String {
    format!("{n} {}", if n == 1 { "path" } else { "paths" })
}

/// **The page of `ask` over `paths`** (relative, `/`-separated; the source's own exclusions already applied), with
/// `modified` giving a path's time when sorted by it.
pub fn glob_page(paths: Vec<String>, ask: &GlobAsk, modified: &dyn Fn(&str) -> Option<SystemTime>) -> Result<GlobResult, String> {
    let (inc, exc) = sets(&ask.patterns, ask.case_insensitive, false)?;
    let prefix = if ask.path.is_empty() { String::new() } else { format!("{}/", ask.path) };
    let under: Vec<(String, String)> =
        paths.into_iter().filter(|p| p.starts_with(&prefix)).map(|p| (p[prefix.len()..].to_string(), p)).collect();
    let mut found: Vec<GlobEntry> = under
        .iter()
        .filter(|(rel, _)| inc.is_match(rel) && !exc.is_match(rel))
        .map(|(_, p)| GlobEntry { path: p.clone(), modified_ms: None })
        .collect();
    match ask.sort {
        GlobSort::Name => found.sort_by(|a, b| a.path.cmp(&b.path)),
        GlobSort::Mtime => {
            for e in &mut found {
                e.modified_ms = modified(&e.path).and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64);
            }
            found.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms).then_with(|| a.path.cmp(&b.path)));
        }
    }
    let total = found.len();
    let limit = if ask.limit == 0 { DEFAULT_GLOB_LIMIT } else { ask.limit.min(MAX_GLOB_LIMIT) };
    let page: Vec<GlobEntry> = found.into_iter().skip(ask.offset).take(limit).collect();
    let returned = page.len();
    let next_offset = (ask.offset + returned < total && returned > 0).then_some(ask.offset + returned);
    let shown_patterns = ask.patterns.iter().map(|p| format!("`{p}`")).collect::<Vec<_>>().join(", ");
    let place = if ask.path.is_empty() { String::new() } else { format!(" under `{}/`", ask.path) };
    let about = if total == 0 {
        // Nothing at the root: what `**/` would find, when a pattern did not search the depths.
        let shallow = ask.patterns.iter().any(|p| !p.starts_with('!') && !p.starts_with("**"));
        let deeper = if shallow {
            let (deep, _) = sets(&ask.patterns, ask.case_insensitive, true)?;
            under.iter().filter(|(rel, _)| deep.is_match(rel) && !exc.is_match(rel)).count()
        } else {
            0
        };
        if deeper > 0 {
            let deep_patterns =
                ask.patterns.iter().map(|p| if p.starts_with('!') { format!("`{p}`") } else { format!("`{}`", deepened(p)) }).collect::<Vec<_>>().join(", ");
            let at = if ask.path.is_empty() { "at the root".to_string() } else { format!("at `{}/`", ask.path) };
            format!("0 paths for {shown_patterns} {at} · {deeper} with {deep_patterns}")
        } else {
            format!("0 paths for {shown_patterns}{place}")
        }
    } else {
        let sorted = if ask.sort == GlobSort::Mtime { " · sorted by modification time, newest first" } else { "" };
        let shown = if returned > 0 {
            format!("showing {}–{} of {total}", ask.offset + 1, ask.offset + returned)
        } else {
            format!("showing none of {total} (offset {} is past the end)", ask.offset)
        };
        let next = next_offset.map(|n| format!(" · truncated — next: offset={n}")).unwrap_or_default();
        format!("{} for {shown_patterns}{place}{sorted} · {shown}{next}", counted(total))
    };
    Ok(GlobResult {
        about,
        patterns: ask.patterns.clone(),
        path: (!ask.path.is_empty()).then(|| ask.path.clone()),
        sort: if ask.sort == GlobSort::Mtime { "mtime" } else { "name" },
        total,
        offset: ask.offset,
        returned,
        next_offset,
        paths: page,
    })
}
