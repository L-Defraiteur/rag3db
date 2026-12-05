//! **A listing of a workspace under a prefix, like `ls`** (2 December 2026): its shape (`ListResult`), its summary
//! first line, and its page by depth and offset, from a list of paths. `code_tools::list_files` reads a source's
//! paths and each file's index state; the teammate's fallback without an index reads the disk. Without the code
//! feature, so that both follow the same contract.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListEntry {
    pub path: String,
    /// `None` : pas lu (`with_state = false`).
    pub lines: Option<usize>,
    /// `Some(true)` : connu du catalogue.
    pub indexed: Option<bool>,
    /// `Some(true)` : connu et modifié depuis.
    pub stale: Option<bool>,
}

/// A folder of a listing, at the depth where the listing stops: its path (ending in `/`) and the number of files under
/// it, at every depth.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListDir {
    pub path: String,
    pub files: usize,
    /// The total size of its files, in bytes (5 December 2026: where the mass is, before a large grep); absent when a
    /// size is unknown or over the budget of [`fill_dir_bytes`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
}

/// **A listing of the workspace under a prefix** (2 December 2026, Lucie: twelve calls to count 0 files and 15 folders
/// at the root of `docs/`). Like `ls`: at `depth` 1 the files of the folder and its sub-folders, each with its number of
/// files; at `depth` n, n levels; at 0, every file. The rows (folders, then files) are paged by `offset` and `limit`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListResult {
    /// The summary, short and stable, the first line of the Markdown too: the counts, the range shown, and the next
    /// offset when the page is truncated. First in the JSON (its keys are sorted).
    pub about: String,
    pub cursor: String,
    pub path_prefix: Option<String>,
    /// The files under the prefix, at every depth.
    pub total: usize,
    /// The folders under the prefix, at every depth.
    pub total_dirs: usize,
    /// 0: every level.
    pub depth: usize,
    pub offset: usize,
    /// The rows at this depth: the folders where the listing stops, then the files.
    pub listed: usize,
    /// The rows of this page.
    pub returned: usize,
    /// The offset of the next page, when this one is truncated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<usize>,
    /// The folders of this page.
    pub dirs: Vec<ListDir>,
    /// The files of this page.
    pub entries: Vec<ListEntry>,
    /// Renseigné quand un préfixe ne rend rien — voir [`prefix_hint`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

/// The time given to the folders' sizes (5 December 2026: 30 ms for 10 573 files at luciepc).
pub const LIST_SIZES_BUDGET: std::time::Duration = std::time::Duration::from_millis(500);
pub const DEFAULT_LIST_LIMIT: usize = 200;
pub const MAX_LIST_LIMIT: usize = 2000;
/// Like `ls`: the folder's files and its sub-folders.
pub const DEFAULT_LIST_DEPTH: usize = 1;

fn counted(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

impl ListResult {
    /// The summary line: `30 files in 15 folders under `docs/` · depth 1: 15 folders and 0 files · showing 1–15 of 15`,
    /// and `· truncated — next: offset=N` when the page does not reach the end.
    fn summary(&self, dirs_here: usize, files_here: usize) -> String {
        let place = match self.path_prefix.as_deref().filter(|p| !p.is_empty()) {
            Some(p) => format!("under `{p}`"),
            None => "in the workspace".to_string(),
        };
        let here = if self.depth == 0 {
            format!("depth all: {}", counted(files_here, "file", "files"))
        } else {
            format!("depth {}: {} and {}", self.depth, counted(dirs_here, "folder", "folders"), counted(files_here, "file", "files"))
        };
        let shown = if self.returned > 0 {
            format!("showing {}–{} of {}", self.offset + 1, self.offset + self.returned, self.listed)
        } else if self.listed > 0 {
            format!("showing none of {} (offset {} is past the end)", self.listed, self.offset)
        } else {
            "showing none".to_string()
        };
        let suite = self.next_offset.map(|n| format!(" · truncated — next: offset={n}")).unwrap_or_default();
        format!(
            "{} in {} {place} · {here} · {shown}{suite}",
            counted(self.total, "file", "files"),
            counted(self.total_dirs, "folder", "folders")
        )
    }

    pub fn to_markdown(&self) -> String {
        let mut out = self.about.clone();
        out.push('\n');
        if let Some(hint) = &self.hint {
            out.push_str(&format!("\n{hint}\n"));
        }
        for d in &self.dirs {
            match d.bytes {
                Some(b) => out.push_str(&format!("- `{}` — {}, {}\n", d.path, counted(d.files, "file", "files"), human_bytes(b))),
                None => out.push_str(&format!("- `{}` — {}\n", d.path, counted(d.files, "file", "files"))),
            }
        }
        for e in &self.entries {
            let state = match (e.indexed, e.stale) {
                (Some(true), Some(true)) => " ⚠stale",
                (Some(true), _) => " ✓indexed",
                (Some(false), _) => " (not indexed)",
                _ => "",
            };
            match e.lines {
                Some(n) => out.push_str(&format!("- `{}` ({n} lines){state}\n", e.path)),
                None => out.push_str(&format!("- `{}`{state}\n", e.path)),
            }
        }
        out
    }
}

/// What a listing asks for: the page (`offset`, `limit`; 0 is the default limit) and the `depth` (0: every level).
#[derive(Debug, Clone, Copy)]
pub struct ListPage {
    pub offset: usize,
    pub limit: usize,
    pub depth: usize,
}

impl Default for ListPage {
    fn default() -> Self {
        ListPage { offset: 0, limit: DEFAULT_LIST_LIMIT, depth: DEFAULT_LIST_DEPTH }
    }
}

impl ListPage {
    /// Every file, the first `limit` of them (0: the default limit).
    pub fn all(limit: usize) -> Self {
        ListPage { offset: 0, limit, depth: 0 }
    }
}

/// **The depth a caller asks for** (2 December 2026): an integer of 1 or more, or `all`, as a number or a string. `0` is
/// refused: an agent reads it as « no depth », not « every level ». Gives 0 for `all`, the value [`ListPage`] keeps.
pub fn parse_list_depth(v: &serde_json::Value) -> Result<usize, String> {
    let refused = |what: &str| format!("depth « {what} » : an integer of 1 or more (1 is the folder, like ls), or `all` for every level");
    match v {
        serde_json::Value::Number(n) => match n.as_u64() {
            Some(0) => Err(refused("0")),
            Some(d) => Ok(d as usize),
            None => Err(refused(&n.to_string())),
        },
        serde_json::Value::String(s) if s.trim().eq_ignore_ascii_case("all") => Ok(0),
        serde_json::Value::String(s) => match s.trim().parse::<u64>() {
            Ok(0) | Err(_) => Err(refused(s)),
            Ok(d) => Ok(d as usize),
        },
        other => Err(refused(&other.to_string())),
    }
}

/// **The size of each folder of the page** (5 December 2026, Lucie: see where the mass is before a large `grep_files`):
/// the sum of `size` over the files under each folder, said in its line. Over `budget`, or when one size is unknown, a
/// folder's size is not said; over the budget, the summary says it.
pub fn fill_dir_bytes(r: &mut ListResult, paths: &[String], size: &dyn Fn(&str) -> Option<u64>, budget: std::time::Duration) {
    if r.dirs.is_empty() {
        return;
    }
    let start = std::time::Instant::now();
    // Each folder of the page: its total, or None once one of its files has no size.
    let mut totals: Vec<Option<u64>> = vec![Some(0); r.dirs.len()];
    for (n, path) in paths.iter().enumerate() {
        if n % 256 == 0 && start.elapsed() >= budget {
            for d in &mut r.dirs {
                d.bytes = None;
            }
            r.about.push_str(&format!(" · folder sizes not said (over {} ms)", budget.as_millis()));
            return;
        }
        let Some(i) = r.dirs.iter().position(|d| path.starts_with(d.path.as_str())) else { continue };
        totals[i] = match (totals[i], size(path)) {
            (Some(t), Some(b)) => Some(t + b),
            _ => None,
        };
    }
    for (d, t) in r.dirs.iter_mut().zip(totals) {
        d.bytes = t;
    }
}

/// A size for the reader: bytes under 1 KiB, then KiB, MiB, GiB with one decimal.
pub fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 3] = ["KiB", "MiB", "GiB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

/// **The page of a listing, from its paths** (no state read): the counts, the folders where the listing stops at the
/// depth, and the files of the page, with their summary. [`list_files`] reads a source's paths and fills each file's
/// state; the teammate's fallback without an index reads the disk.
pub fn list_page_of(paths: Vec<String>, path_prefix: Option<&str>, page: ListPage, cursor: String) -> ListResult {
    let limit = if page.limit == 0 { DEFAULT_LIST_LIMIT } else { page.limit.min(MAX_LIST_LIMIT) };
    let prefix = path_prefix.map(crate::workspace_path::slash_prefix).unwrap_or_default();
    let mut all: Vec<String> = paths.into_iter().filter(|p| p.starts_with(prefix.as_str())).collect();
    all.sort();
    let total = all.len();
    // Every folder under the prefix, and, at a depth, the folders where the listing stops with their files.
    let mut every_dir = std::collections::BTreeSet::new();
    let mut stops: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut files_here = Vec::new();
    for path in all {
        let rest = &path[prefix.len()..];
        let parts: Vec<&str> = rest.split('/').collect();
        for i in 1..parts.len() {
            every_dir.insert(parts[..i].join("/"));
        }
        if page.depth == 0 || parts.len() <= page.depth {
            files_here.push(path);
        } else {
            *stops.entry(format!("{prefix}{}/", parts[..page.depth].join("/"))).or_default() += 1;
        }
    }
    let (dirs_here, files_count) = (stops.len(), files_here.len());
    let listed = dirs_here + files_count;
    let rows_end = page.offset.saturating_add(limit).min(listed);
    let dirs: Vec<ListDir> =
        stops.into_iter().map(|(path, files)| ListDir { path, files, bytes: None }).skip(page.offset).take(rows_end.saturating_sub(page.offset)).collect();
    let files_from = page.offset.saturating_sub(dirs_here);
    let files_take = rows_end.saturating_sub(page.offset.max(dirs_here));
    let entries: Vec<ListEntry> =
        files_here.into_iter().skip(files_from).take(files_take).map(|path| ListEntry { path, lines: None, indexed: None, stale: None }).collect();
    let returned = dirs.len() + entries.len();
    let mut r = ListResult {
        about: String::new(),
        cursor,
        path_prefix: path_prefix.map(String::from),
        total,
        total_dirs: every_dir.len(),
        depth: page.depth,
        offset: page.offset,
        listed,
        returned,
        next_offset: (page.offset + returned < listed && returned > 0).then_some(page.offset + returned),
        dirs,
        entries,
        hint: None,
    };
    r.about = r.summary(dirs_here, files_count);
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn sizes(path: &str) -> Option<u64> {
        match path {
            "a/x" => Some(1000),
            "a/y" => Some(536),
            "b/z" => Some(3 * 1024 * 1024),
            "top" => Some(5),
            _ => None,
        }
    }

    fn page() -> (ListResult, Vec<String>) {
        let paths: Vec<String> = ["a/x", "a/y", "b/z", "top"].iter().map(|p| p.to_string()).collect();
        (list_page_of(paths.clone(), None, ListPage { depth: 1, offset: 0, limit: 0 }, "t".into()), paths)
    }

    #[test]
    fn folder_sizes_are_summed_and_said_in_the_folder_line() {
        let (mut r, paths) = page();
        fill_dir_bytes(&mut r, &paths, &sizes, Duration::from_secs(5));
        assert_eq!(r.dirs.iter().map(|d| d.bytes).collect::<Vec<_>>(), vec![Some(1536), Some(3 * 1024 * 1024)]);
        let md = r.to_markdown();
        assert!(md.contains("- `a/` — 2 files, 1.5 KiB\n") && md.contains("- `b/` — 1 file, 3.0 MiB\n"), "{md}");
    }

    #[test]
    fn over_budget_sizes_are_not_said_and_the_summary_says_why() {
        let (mut r, paths) = page();
        let before = r.about.clone();
        fill_dir_bytes(&mut r, &paths, &sizes, Duration::ZERO);
        assert!(r.dirs.iter().all(|d| d.bytes.is_none()), "{:?}", r.dirs);
        assert_eq!(r.about, format!("{before} · folder sizes not said (over 0 ms)"));
        assert!(r.to_markdown().contains("- `a/` — 2 files\n"));
    }

    #[test]
    fn a_folder_with_a_file_of_unknown_size_keeps_its_line() {
        let (mut r, paths) = page();
        fill_dir_bytes(&mut r, &paths, &|p: &str| if p == "a/y" { None } else { sizes(p) }, Duration::from_secs(5));
        assert_eq!(r.dirs.iter().map(|d| d.bytes).collect::<Vec<_>>(), vec![None, Some(3 * 1024 * 1024)]);
        assert!(r.to_markdown().contains("- `a/` — 2 files\n"));
    }
}
