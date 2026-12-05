//! **The git repositories under a folder** (5 December 2026; Lucie: one index per git repository, never one index over
//! several). One walk, [`repos_under`], with its bounds declared in `templates/repos/repos_under.json`: the `index` tool
//! refuses a folder that holds several repositories with it ([`mixed_index_refusal`]), and the host lists the indexes
//! under a folder with it. Nothing here writes, and no `git` process is started: a repository is a `.git` entry, read
//! as git lays it out.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

/// **The bounds of one walk**, a profile of the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkProfile {
    /// How deep under the folder a repository is looked for (the folder itself is depth 0).
    pub max_depth: usize,
    /// How many folders the walk visits at most; beyond, it stops and says so.
    pub max_dirs: usize,
    /// Whether a symbolic link to a folder is followed.
    pub follow_symlinks: bool,
    /// Whether `.gitignore` and `.git/info/exclude` hide folders, as they hide them from the indexer.
    pub respect_gitignore: bool,
    /// Folders never entered, by name.
    pub skip_dirs: Vec<String>,
    /// Whether a submodule counts as a repository of its own (otherwise it belongs to its parent's index).
    pub submodules_are_repos: bool,
}

/// **The table of the walks**: its profiles by name (`index`, `listing`).
#[derive(Debug, Clone)]
pub struct RepoTable {
    profiles: BTreeMap<String, WalkProfile>,
}

impl RepoTable {
    /// The table shipped with the crate.
    pub fn shipped() -> Self {
        Self::from_json(include_str!("../templates/repos/repos_under.json")).expect("templates/repos/repos_under.json")
    }

    /// Reads a table; an unknown or missing key is a refusal naming it.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| format!("repos_under.json : {e}"))?;
        let profiles = v["profiles"].as_object().ok_or("repos_under.json : « profiles » attendu, un objet par profil")?;
        let mut out = BTreeMap::new();
        for (name, p) in profiles {
            let o = p.as_object().ok_or_else(|| format!("repos_under.json : le profil « {name} » n'est pas un objet"))?;
            for key in o.keys() {
                if !["max_depth", "max_dirs", "follow_symlinks", "respect_gitignore", "skip_dirs", "submodules_are_repos"].contains(&key.as_str()) {
                    return Err(format!("repos_under.json : clé inconnue « {key} » au profil « {name} »"));
                }
            }
            let entier = |k: &str| o.get(k).and_then(Value::as_u64).map(|n| n as usize).ok_or_else(|| format!("repos_under.json : « {k} » entier attendu au profil « {name} »"));
            let booleen = |k: &str| o.get(k).and_then(Value::as_bool).ok_or_else(|| format!("repos_under.json : « {k} » booléen attendu au profil « {name} »"));
            let skip_dirs = o
                .get("skip_dirs")
                .and_then(Value::as_array)
                .ok_or_else(|| format!("repos_under.json : « skip_dirs » liste attendue au profil « {name} »"))?
                .iter()
                .map(|d| d.as_str().map(str::to_string).ok_or_else(|| format!("repos_under.json : « skip_dirs » de « {name} » : des noms")))
                .collect::<Result<Vec<_>, _>>()?;
            out.insert(
                name.clone(),
                WalkProfile {
                    max_depth: entier("max_depth")?,
                    max_dirs: entier("max_dirs")?,
                    follow_symlinks: booleen("follow_symlinks")?,
                    respect_gitignore: booleen("respect_gitignore")?,
                    skip_dirs,
                    submodules_are_repos: booleen("submodules_are_repos")?,
                },
            );
        }
        Ok(RepoTable { profiles: out })
    }

    /// The profile `name`, or a refusal listing the known ones.
    pub fn profile(&self, name: &str) -> Result<&WalkProfile, String> {
        self.profiles.get(name).ok_or_else(|| format!("repos_under : profil « {name} » inconnu ({})", self.profiles.keys().cloned().collect::<Vec<_>>().join(", ")))
    }
}

/// What a `.git` entry makes of its folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RepoKind {
    /// A `.git` folder: a repository with its main working tree.
    Repository,
    /// A `.git` file to `<repo>/.git/worktrees/<name>`: a linked worktree of a repository.
    LinkedWorktree,
    /// A `.git` file to `<repo>/.git/modules/<name>`: a submodule.
    Submodule,
}

/// One working tree found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FoundRepo {
    /// The folder that holds the `.git` entry.
    pub root: PathBuf,
    /// Its git directory.
    pub git_dir: PathBuf,
    /// The repository's common directory: equal for the worktrees of one repository.
    pub common_dir: PathBuf,
    pub kind: RepoKind,
    /// The entries of its git index (the files git tracks), read from the index's header; `None` without an index.
    pub tracked_files: Option<u32>,
}

/// Which bound stopped the walk short.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Bound {
    MaxDirs,
    MaxDepth,
}

/// **Where and why the walk stopped short**: the bound, its value, and the folder it stopped at, so that a caller can
/// say « cut at 4 levels under X: run again on a narrower folder ».
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Truncation {
    pub bound: Bound,
    pub limit: usize,
    pub at: PathBuf,
}

impl Truncation {
    /// The truncation in a sentence, with what to do.
    pub fn text(&self, dir: &Path) -> String {
        match self.bound {
            Bound::MaxDirs => format!(
                "le parcours s'arrête à {} dossiers (max_dirs), à {} : d'autres dépôts peuvent exister plus loin ; relancez sur un dossier plus précis",
                self.limit,
                self.at.display()
            ),
            Bound::MaxDepth => format!(
                "le parcours s'arrête à {} niveaux sous {} (max_depth), à {} et à ses pareils : d'autres dépôts peuvent exister plus bas ; relancez sur un dossier plus précis",
                self.limit,
                dir.display(),
                self.at.display()
            ),
        }
    }
}

/// **The repositories under a folder.**
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReposUnder {
    pub dir: PathBuf,
    /// The working trees found under `dir`, `dir` itself first when it holds a `.git`, then by path.
    pub repos: Vec<FoundRepo>,
    /// The repository `dir` lies in, when `dir` holds no `.git` of its own.
    pub enclosing: Option<FoundRepo>,
    /// The walk stopped short at a bound: which, and where. Other repositories may lie beyond.
    pub truncated: Option<Truncation>,
}

impl ReposUnder {
    /// The working trees an index of `dir` would cover: the enclosing one and those found, submodules apart unless the
    /// profile counts them.
    pub fn covered(&self, profile: &WalkProfile) -> Vec<&FoundRepo> {
        self.enclosing
            .iter()
            .chain(self.repos.iter())
            .filter(|r| profile.submodules_are_repos || r.kind != RepoKind::Submodule)
            .collect()
    }
}

/// Reads what a `.git` entry under `root` makes of it; `None` for no `.git`, a symbolic link, or a file that names no
/// git directory.
fn read_git_entry(root: &Path) -> Option<FoundRepo> {
    let dot_git = root.join(".git");
    let meta = std::fs::symlink_metadata(&dot_git).ok()?;
    let canon = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    let (git_dir, kind, common_dir) = if meta.is_dir() {
        let g = canon(&dot_git);
        (g.clone(), RepoKind::Repository, g)
    } else if meta.is_file() {
        let text = std::fs::read_to_string(&dot_git).ok()?;
        let target = text.lines().find_map(|l| l.strip_prefix("gitdir:")).map(str::trim)?;
        let g = canon(&root.join(target));
        match std::fs::read_to_string(g.join("commondir")) {
            Ok(c) => {
                let common = canon(&g.join(c.trim()));
                (g, RepoKind::LinkedWorktree, common)
            }
            Err(_) => (g.clone(), RepoKind::Submodule, g),
        }
    } else {
        return None;
    };
    let tracked_files = std::fs::read(git_dir.join("index")).ok().filter(|b| b.len() >= 12 && &b[..4] == b"DIRC").map(|b| u32::from_be_bytes([b[8], b[9], b[10], b[11]]));
    Some(FoundRepo { root: canon(root), git_dir, common_dir, kind, tracked_files })
}

/// Whether `dir` holds a folder the walk would enter (not skipped, not `.git`; a symbolic link only if followed).
fn has_subfolder(dir: &Path, profile: &WalkProfile) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else { return false };
    entries.flatten().any(|e| {
        let name = e.file_name().to_string_lossy().to_string();
        let is_dir = match e.file_type() {
            Ok(t) if t.is_dir() => true,
            Ok(t) if t.is_symlink() => profile.follow_symlinks && e.path().is_dir(),
            _ => false,
        };
        is_dir && name != ".git" && !profile.skip_dirs.iter().any(|s| *s == name)
    })
}

/// **The git working trees under `dir`**, within the profile's bounds. Nothing is written and no process started.
pub fn repos_under(dir: &Path, profile: &WalkProfile) -> Result<ReposUnder, String> {
    let dir = dir.canonicalize().map_err(|e| format!("repos_under : {} : {e}", dir.display()))?;
    if true { return Ok(ReposUnder { dir, repos: Vec::new(), enclosing: None, truncated: None }); } // RED-STUB
    let mut repos = Vec::new();
    let mut truncated = None;
    let mut visited = 0usize;
    let skip = profile.skip_dirs.clone();
    let walker = ignore::WalkBuilder::new(&dir)
        .hidden(false)
        .follow_links(profile.follow_symlinks)
        .max_depth(Some(profile.max_depth))
        .git_ignore(profile.respect_gitignore)
        .git_exclude(profile.respect_gitignore)
        .git_global(false)
        .ignore(profile.respect_gitignore)
        .parents(profile.respect_gitignore)
        .filter_entry(move |e| {
            let name = e.file_name().to_string_lossy();
            !(e.file_type().is_some_and(|t| t.is_dir()) && (name == ".git" || skip.iter().any(|s| *s == name)))
        })
        .build();
    for entry in walker {
        let Ok(entry) = entry else { continue };
        if !entry.file_type().is_some_and(|t| t.is_dir()) {
            continue;
        }
        visited += 1;
        if visited > profile.max_dirs {
            truncated = Some(Truncation { bound: Bound::MaxDirs, limit: profile.max_dirs, at: entry.path().to_path_buf() });
            break;
        }
        // At the depth bound, a folder with a folder under it is where the walk stops short: the first one is said.
        if truncated.is_none() && entry.depth() == profile.max_depth && has_subfolder(entry.path(), profile) {
            truncated = Some(Truncation { bound: Bound::MaxDepth, limit: profile.max_depth, at: entry.path().to_path_buf() });
        }
        if let Some(found) = read_git_entry(entry.path()) {
            repos.push(found);
        }
    }
    repos.sort_by(|a, b| (a.root != dir, &a.root).cmp(&(b.root != dir, &b.root)));
    repos.dedup_by(|a, b| a.root == b.root);
    let enclosing = if repos.first().is_some_and(|r| r.root == dir) { None } else { dir.ancestors().skip(1).find_map(read_git_entry) };
    Ok(ReposUnder { dir, repos, enclosing, truncated })
}

/// **The refusal of an index over several repositories**: `None` when the folder holds one working tree at most (its
/// own, or the one it lies in); otherwise what was found and how to index each, nothing written.
pub fn mixed_index_refusal(found: &ReposUnder, profile: &WalkProfile) -> Option<String> {
    let covered = found.covered(profile);
    if covered.len() < 2 {
        return None;
    }
    let lines: Vec<String> = covered
        .iter()
        .map(|r| {
            let kind = match r.kind {
                RepoKind::Repository => "dépôt",
                RepoKind::LinkedWorktree => "worktree lié",
                RepoKind::Submodule => "sous-module",
            };
            let files = r.tracked_files.map(|n| format!(", {n} fichiers suivis")).unwrap_or_default();
            format!("- {} ({kind}{files})", r.root.display())
        })
        .collect();
    let first = covered[0].root.display();
    let tail = found.truncated.as_ref().map(|t| format!("\n({})", t.text(&found.dir))).unwrap_or_default();
    Some(format!(
        "{} tient {} dépôts ou worktrees git : un index par dépôt, jamais un index mêlé. Rien n'a été écrit.\n{}\nPour indexer l'un d'eux : attach_worktree {{\"path\": \"{first}\"}}, qui ouvre son backend et lance son index.{tail}",
        found.dir.display(),
        covered.len(),
        lines.join("\n"),
    ))
}

#[cfg(test)]
#[path = "repos_under_tests.rs"]
mod tests;
