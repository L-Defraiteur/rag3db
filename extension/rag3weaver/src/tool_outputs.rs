//! **No tool output is lost** (2 December 2026, Lucie: « aucune sortie d'outil ne doit se perdre »). An output past
//! the bound of what the model reads ([`crate::agent::ToolOutputLimit`]) is kept whole on disk, in the folder of the
//! task or of the chat, under a handle `output:<scope>/<run>/<tool>-<call>`; the cut names it, and `read_result`
//! reads it a range of lines at a time. The handle survives a restart of the host: the file is the truth, kept as
//! long as `output_ttl_s` of `dataflow/agent_results.json` says. Agreed with the author of
//! [`crate::bounded_results`]: a prefix of its own, never `result:` (whose segments are a list's indices and an
//! object's fields), so that a handle is routed without trying.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// The prefix of a kept tool output's handle.
pub const PREFIX: &str = "output:";

/// The tool that reads a kept output, or a graph's bounded value ([`crate::bounded_results`]).
pub const READ_RESULT: &str = "read_result";

/// **Where an agent's too-large outputs are kept**: a folder, and the scope its handles name (`task/<name>`,
/// `chat/<backend>`).
#[derive(Debug, Clone)]
pub struct OutputKeep {
    dir: PathBuf,
    scope: String,
}

/// A name safe in a file name and a handle.
fn safe(s: &str) -> String {
    let n: String = s.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') { c } else { '_' }).take(80).collect();
    if n.is_empty() { "_".to_string() } else { n }
}

impl OutputKeep {
    pub fn new(dir: impl Into<PathBuf>, scope: impl Into<String>) -> Self {
        OutputKeep { dir: dir.into(), scope: scope.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// **Keeps `text` whole**: its handle and its file. The files older than the declared lifetime leave first.
    pub fn keep(&self, run: &str, tool: &str, call_id: &str, text: &str) -> Result<(String, PathBuf), String> {
        self.sweep();
        let rel = format!("{}/{}-{}", safe(if run.is_empty() { "run" } else { run }), safe(tool), safe(call_id));
        let path = self.dir.join(format!("{rel}.txt"));
        std::fs::create_dir_all(path.parent().unwrap_or(&self.dir)).and_then(|_| std::fs::write(&path, text)).map_err(|e| format!("{} : {e}", path.display()))?;
        Ok((format!("{PREFIX}{}/{rel}", self.scope), path))
    }

    /// The files past their lifetime leave; a failure to read the folder leaves everything.
    fn sweep(&self) {
        let ttl = std::time::Duration::from_secs(crate::bounded_results::limits().output_ttl_s);
        let Ok(runs) = std::fs::read_dir(&self.dir) else { return };
        for run in runs.flatten() {
            let Ok(files) = std::fs::read_dir(run.path()) else { continue };
            for f in files.flatten() {
                let old = f.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age > ttl);
                if old {
                    let _ = std::fs::remove_file(f.path());
                }
            }
            let _ = std::fs::remove_dir(run.path());
        }
    }

    /// Is this handle one of this keep's?
    pub fn owns(&self, handle: &str) -> bool {
        handle.starts_with(&format!("{PREFIX}{}/", self.scope))
    }

    /// **Lines `offset..offset+limit` of a kept output** (from 0; `limit` 0: the declared default), with the count and
    /// what remains, as the text the model reads: a head line, then the lines as they were.
    pub fn read(&self, handle: &str, offset: usize, limit: usize) -> Result<String, String> {
        let l = crate::bounded_results::limits();
        let rel = handle
            .strip_prefix(&format!("{PREFIX}{}/", self.scope))
            .filter(|r| !r.split('/').any(|seg| seg.is_empty() || seg == ".." || seg == "."))
            .ok_or_else(|| format!("read_result: the handle « {handle} » is not an output kept in this {}", self.scope))?;
        let path = self.dir.join(format!("{rel}.txt"));
        let text = std::fs::read_to_string(&path).map_err(|_| {
            format!("read_result: the handle « {handle} » is unknown or expired (an output is kept {} days)", l.output_ttl_s / 86_400)
        })?;
        let lines: Vec<&str> = text.lines().collect();
        let count = lines.len();
        let limit = if limit == 0 { l.read_default_lines } else { limit }.min(l.read_max_lines);
        let shown: Vec<&str> = lines.iter().skip(offset).take(limit).copied().collect();
        let end = offset + shown.len();
        let remaining = count.saturating_sub(end);
        let head = if shown.is_empty() {
            format!("{handle} · {count} lines · offset {offset} is past the end")
        } else {
            let next = if remaining > 0 { format!(" · {remaining} remaining — next: offset={end}") } else { String::new() };
            format!("{handle} · lines {}–{end} of {count} (offset counts lines from 0){next}", offset + 1)
        };
        Ok(format!("{head}\n{}", shown.join("\n")))
    }
}

/// **The `read_result` an agent is given**: a kept output by lines, a graph's bounded value by its own unit.
pub fn read_result_def() -> crate::tools::ToolDef {
    crate::tools::ToolDef {
        name: READ_RESULT.to_string(),
        description: "Read the rest of a result that was cut: give the handle the cut names (output:… for a tool's output, result:… for a graph's value), an offset and a limit. A tool's output is read by lines (offset counts lines from 0; 200 by default); a graph's value by its own unit (elements of a list, characters of a text), said in the answer. Says how many remain and the next offset.".to_string(),
        parameters: json!({"type": "object", "additionalProperties": false, "required": ["handle"], "properties": {
            "handle": {"type": "string", "description": "The handle the cut gave."},
            "offset": {"type": "integer", "minimum": 0, "description": "Where to start (default 0): a line from 0 for an output."},
            "limit": {"type": "integer", "minimum": 1, "description": "How many at most (default 200 lines for an output)."}
        }}),
    }
}

/// The arguments of a `read_result` call: its handle, offset and limit (0: the default).
pub fn read_args(arguments: &str) -> Option<(String, usize, usize)> {
    let v: Value = serde_json::from_str(arguments).ok()?;
    let handle = v["handle"].as_str()?.to_string();
    let n = |k: &str| v[k].as_u64().unwrap_or(0) as usize;
    Some((handle, n("offset"), n("limit")))
}
