//! **What checks a change of a task's files before it is kept** (30 November 2026; the vision « un gros modèle qui
//! décide, un petit qui écrit », its precisions of the 29th: a modification that breaks the build is never kept, it
//! goes back to the model with the error). The checks are a declared table (`dataflow/change_checks.json`, the user's
//! copy in its place): by the files they are for, a command run in the nearest folder holding a marker (`cargo check`
//! where the `Cargo.toml` is), or the check the shipped tool graphs pass, for a `.mmd`. The verdict is synchronous: a
//! failing check undoes the change by the snapshot ([`crate::workspace_snapshot::restore`], bounded to the diff's paths)
//! and says why. A check already red before the change judges only the errors the change adds; a check that lasts past
//! its bound does not conclude, and never undoes (1 Dec 2026, banc).

use std::path::{Path, PathBuf};

use crate::workspace_snapshot::{Changes, Snapshot};

/// A check of the table.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Check {
    pub name: String,
    /// `*.rs` by extension, a bare name (`Cargo.toml`) by file name.
    pub files: Vec<String>,
    #[serde(default)]
    pub command: Vec<String>,
    /// The marker of the folder the command runs in: the nearest one holding it, up to the space's root.
    #[serde(default)]
    pub at: Option<String>,
    /// The check of a tool graph, as the shipped ones pass it.
    #[serde(default)]
    pub graph: bool,
}

/// The table of the checks.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Table {
    pub settle_ms: u64,
    pub max_seconds: f64,
    pub checks: Vec<Check>,
    /// The tools that announce an edit, and the argument that names its path: a change of that path by that tool is
    /// announced; any other change is not.
    #[serde(default)]
    pub announced_by: std::collections::BTreeMap<String, String>,
}

const SHIPPED: &str = include_str!("../templates/dataflow/change_checks.json");

impl Table {
    /// The user's table under `config` when there is one, the shipped one otherwise.
    pub fn of(config: Option<&Path>) -> Result<Self, String> {
        let user = config.map(|c| c.join("templates/dataflow/change_checks.json")).and_then(|p| std::fs::read_to_string(p).ok());
        let text = user.as_deref().unwrap_or(SHIPPED);
        serde_json::from_str(text).map_err(|e| format!("change_checks.json: {e}"))
    }
}

/// The outcome of one check on the files it is for.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Outcome {
    pub check: String,
    pub files: Vec<String>,
    pub ok: bool,
    pub too_long: bool,
    /// Not run: its marker is nowhere above the files (« non vérifié », never read as a green).
    #[serde(default)]
    pub skipped: bool,
    /// What the check said (its output, cut), or why it could not run.
    pub said: String,
    /// The check was already red on the state before the change: only what the change adds is judged.
    #[serde(default)]
    pub red_before: bool,
}

/// The verdict on a change: kept, or given back with what the checks said and the paths restored.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum Verdict {
    Kept(Vec<Outcome>),
    Returned { outcomes: Vec<Outcome>, restored: Vec<String> },
}

/// How a tool graph's text is checked (the host lends the check of the shipped graphs).
pub type GraphCheck<'a> = &'a dyn Fn(&str, &str) -> Result<(), String>;

/// Runs the checks of `table` on what changed since `snapshot`; a failing or too long one restores the diff's paths.
pub fn judge(snapshot: &Snapshot, changes: &Changes, table: &Table, graph: GraphCheck) -> Result<Verdict, String> {
    if changes.files.is_empty() {
        return Ok(Verdict::Kept(Vec::new()));
    }
    // The writes of one tool may still be landing.
    std::thread::sleep(std::time::Duration::from_millis(table.settle_ms));
    let root = snapshot.root.as_path();
    let mut outcomes = Vec::new();
    for check in &table.checks {
        // A command checks a deletion too (a removed `.rs` breaks a build as well); a graph is read where it is.
        let files: Vec<String> = changes
            .files
            .iter()
            .filter(|c| !check.graph || c.status != "deleted")
            .map(|c| c.path.as_str())
            .filter(|p| check.files.iter().any(|f| matches(f, p)))
            .map(str::to_string)
            .collect();
        if files.is_empty() {
            continue;
        }
        if check.graph {
            let mut said = Vec::new();
            for f in &files {
                let text = std::fs::read_to_string(root.join(f)).map_err(|e| format!("{f}: {e}"))?;
                if let Err(e) = graph(f, &text) {
                    said.push(e);
                }
            }
            outcomes.push(Outcome { check: check.name.clone(), ok: said.is_empty(), too_long: false, skipped: false, said: said.join("\n"), files, red_before: false });
            continue;
        }
        // Once per folder the command runs in.
        let mut dirs: Vec<PathBuf> = Vec::new();
        for f in &files {
            match nearest_with(root, &root.join(f), check.at.as_deref()) {
                Some(dir) => dirs.push(dir),
                // **No marker above the file: not checked, and said** — never read as a green.
                None => outcomes.push(Outcome {
                    check: check.name.clone(),
                    files: vec![f.clone()],
                    ok: true,
                    too_long: false,
                    skipped: true,
                    said: format!("non vérifié : aucun {} au-dessus de {f}", check.at.as_deref().unwrap_or_default()),
                    red_before: false,
                }),
            }
        }
        dirs.sort();
        dirs.dedup();
        for dir in dirs {
            let mut o = run_command(check, &dir, &files, table.max_seconds);
            // **A check already red before the change judges only what the change adds** (banc, 1 Dec 2026).
            if !o.ok && !o.too_long {
                if let Some(before) = before_the_change(snapshot, changes, check, &dir, table.max_seconds).filter(|b| !b.ok && !b.too_long) {
                    o.red_before = true;
                    let added = added_errors(&before.said, &o.said);
                    if added.is_empty() {
                        let cause: Vec<&str> = before.said.lines().filter(|l| is_error(l)).take(3).collect();
                        o.ok = true;
                        o.said = format!(
                            "le contrôle {} échoue déjà avant ton écriture ({}) : tes écritures sont gardées, jugées sur les erreurs qu'elles ajoutent",
                            check.name,
                            cause.join(" ; ")
                        );
                    } else {
                        o.said = added.join("\n");
                    }
                }
            }
            outcomes.push(o);
        }
    }
    // **A check that did not conclude never undoes** (banc, 1 Dec 2026: a cold `cargo check` of a large repository
    // passes `max_seconds`): it is said « non conclu », and the change stays.
    if outcomes.iter().all(|o| o.ok || o.too_long) {
        return Ok(Verdict::Kept(outcomes));
    }
    let paths: Vec<String> = changes.files.iter().map(|c| c.path.clone()).collect();
    let restored = crate::workspace_snapshot::restore(snapshot, &paths)?;
    Ok(Verdict::Returned { outcomes, restored })
}

/// The outcome of a check on the state before the change, once per state, folder and check: the changed paths are put
/// back as the snapshot holds them, the check runs, and the change is written again as it was.
fn before_the_change(snapshot: &Snapshot, changes: &Changes, check: &Check, dir: &Path, max_seconds: f64) -> Option<Outcome> {
    static BEFORE: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, Outcome>>> = std::sync::OnceLock::new();
    let key = format!("{}|{}|{}", snapshot.tree, dir.display(), check.name);
    let cache = BEFORE.get_or_init(Default::default);
    if let Some(o) = cache.lock().unwrap_or_else(|p| p.into_inner()).get(&key) {
        return Some(o.clone());
    }
    let root = snapshot.root.as_path();
    let paths: Vec<String> = changes.files.iter().map(|c| c.path.clone()).collect();
    let now: Vec<(String, Option<Vec<u8>>)> = paths.iter().map(|p| (p.clone(), std::fs::read(root.join(p)).ok())).collect();
    crate::workspace_snapshot::restore(snapshot, &paths).ok()?;
    let files: Vec<String> = paths.iter().filter(|p| check.files.iter().any(|f| matches(f, p))).cloned().collect();
    let before = run_command(check, dir, &files, max_seconds);
    for (p, bytes) in now {
        let path = root.join(&p);
        match bytes {
            Some(b) => {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::write(&path, b);
            }
            None => {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
    cache.lock().unwrap_or_else(|p| p.into_inner()).insert(key, before.clone());
    Some(before)
}

/// A line of a check's output that is an error, not its summary (« could not compile … due to N previous errors »).
fn is_error(line: &str) -> bool {
    let l = line.trim();
    (l.starts_with("error") || l.contains(": error")) && !l.starts_with("error: could not compile")
}

/// The errors of `after` that `before` did not have, compared without their line and column numbers.
fn added_errors(before: &str, after: &str) -> Vec<String> {
    let place = regex::Regex::new(r"^(\S+?):\d+:\d+:").expect("a fixed pattern");
    let norm = |l: &str| place.replace(l.trim(), "$1:").into_owned();
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for l in before.lines().filter(|l| is_error(l)) {
        *seen.entry(norm(l)).or_default() += 1;
    }
    let mut added = Vec::new();
    for l in after.lines().filter(|l| is_error(l)) {
        match seen.get_mut(&norm(l)) {
            Some(n) if *n > 0 => *n -= 1,
            _ => added.push(l.trim().to_string()),
        }
    }
    added
}

/// `*.rs` by extension; a bare name by file name; anything else by the whole relative path.
fn matches(pattern: &str, path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    match pattern.strip_prefix("*.") {
        Some(ext) => name.rsplit_once('.').is_some_and(|(_, e)| e == ext),
        None if !pattern.contains('/') => name == pattern,
        None => path == pattern,
    }
}

/// The nearest folder holding `marker`, from `file` up to `root`; `root` without a marker; `None` when none holds it.
fn nearest_with(root: &Path, file: &Path, marker: Option<&str>) -> Option<PathBuf> {
    let Some(marker) = marker else { return Some(root.to_path_buf()) };
    let mut at = file.parent();
    while let Some(dir) = at {
        if dir.join(marker).exists() {
            return Some(dir.to_path_buf());
        }
        if dir == root {
            break;
        }
        at = dir.parent();
    }
    None
}

/// **Whether an announced path lies in the space** (30 Nov 2026, D4): relative, no `..`, and its nearest existing
/// ancestor, links followed, under the space's root.
pub fn inside(root: &Path, announced: &str) -> bool {
    let p = Path::new(announced);
    if p.is_absolute() || p.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_))) {
        return false;
    }
    let Ok(root) = root.canonicalize() else { return false };
    let mut at = Some(root.join(p));
    while let Some(candidate) = at {
        if let Ok(real) = candidate.canonicalize() {
            return real.starts_with(&root);
        }
        at = candidate.parent().map(Path::to_path_buf);
    }
    false
}

/// The paths a call announces it edits, by the table's `announced_by` (a tool, the argument naming its path).
pub fn announced_paths(table: &Table, tool: &str, arguments: &serde_json::Value) -> Vec<String> {
    table.announced_by.get(tool).and_then(|arg| arguments[arg.as_str()].as_str()).map(|p| vec![p.trim_start_matches("./").to_string()]).unwrap_or_default()
}

/// A check's command in `dir`, in a process group of its own so that past `max_seconds` the whole of it stops (a
/// `cargo check` and its compilers). It builds where the space builds: `CARGO_TARGET_DIR` is not passed down, so the
/// second check is incremental in the space's own `target`.
fn run_command(check: &Check, dir: &Path, files: &[String], max_seconds: f64) -> Outcome {
    use std::os::unix::process::CommandExt;
    let outcome = |ok: bool, too_long: bool, said: String| Outcome { check: check.name.clone(), files: files.to_vec(), ok, too_long, skipped: false, said, red_before: false };
    let Some((program, args)) = check.command.split_first() else {
        return outcome(false, false, format!("the check « {} » has no command", check.name));
    };
    // A file of its own per run: two checks of one process at once (two tasks, two witnesses) never share it.
    static RUN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let run = RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let out = std::env::temp_dir().join(format!("change-check-{}-{run}-{}.out", std::process::id(), check.name));
    let file = match std::fs::File::create(&out) {
        Ok(f) => f,
        Err(e) => return outcome(false, false, format!("{}: {e}", out.display())),
    };
    let child = std::process::Command::new(program)
        .args(args)
        .current_dir(dir)
        .env_remove("CARGO_TARGET_DIR")
        .stdin(std::process::Stdio::null())
        .stdout(file.try_clone().map(std::process::Stdio::from).unwrap_or_else(|_| std::process::Stdio::null()))
        .stderr(std::process::Stdio::from(file))
        .process_group(0)
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => return outcome(false, false, format!("{program}: {e}")),
    };
    let t0 = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if t0.elapsed().as_secs_f64() > max_seconds => {
                let _ = std::process::Command::new("kill").args(["-KILL", "--", &format!("-{}", child.id())]).status();
                let _ = child.wait();
                break None;
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(50)),
            Err(e) => {
                let _ = std::fs::remove_file(&out);
                return outcome(false, false, format!("{program}: {e}"));
            }
        }
    };
    let text = std::fs::read_to_string(&out).unwrap_or_default();
    let _ = std::fs::remove_file(&out);
    let tail: String = { let c: Vec<char> = text.chars().collect(); c[c.len().saturating_sub(4000)..].iter().collect() };
    match status {
        None => outcome(false, true, format!("contrôle « {} » non conclu en {max_seconds} s : ton écriture est gardée, sans avoir été vérifiée", check.name)),
        Some(s) => outcome(s.success(), false, tail.trim().to_string()),
    }
}

#[cfg(test)]
#[path = "change_checks/a_broken_build_is_given_back_tests.rs"]
mod a_broken_build_is_given_back_tests;
#[cfg(test)]
#[path = "change_checks/a_check_red_before_judges_what_the_change_adds_tests.rs"]
mod a_check_red_before_judges_what_the_change_adds_tests;
#[cfg(test)]
#[path = "change_checks/a_check_without_its_marker_is_skipped_tests.rs"]
mod a_check_without_its_marker_is_skipped_tests;
#[cfg(all(test, feature = "code"))]
#[path = "change_checks/a_broken_graph_is_given_back_tests.rs"]
mod a_broken_graph_is_given_back_tests;
#[cfg(test)]
#[path = "change_checks/a_too_long_check_leaves_the_change_tests.rs"]
mod a_too_long_check_leaves_the_change_tests;
