//! What the snapshot's witnesses share: a repository with one commit, and a diff's file before and after it.

use std::path::Path;
use std::process::Command;

pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git").current_dir(dir).args(args).output().expect("git runs");
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// A repository in `dir`, its `files` committed.
pub fn repository(dir: &Path, files: &[(&str, &str)]) {
    git(dir, &["init", "-q", "-b", "main"]);
    git(dir, &["config", "user.name", "Someone Test"]);
    git(dir, &["config", "user.email", "someone@example.org"]);
    for (path, text) in files {
        write(dir, path, text);
    }
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "the files"]);
}

pub fn write(dir: &Path, path: &str, text: &str) {
    let p = dir.join(path);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

/// The objects of a repository, loose and packed.
pub fn object_count(dir: &Path) -> u64 {
    git(dir, &["count-objects", "-v"])
        .lines()
        .filter_map(|l| l.split_once(": "))
        .filter(|(k, _)| *k == "count" || *k == "in-pack")
        .map(|(_, v)| v.trim().parse::<u64>().unwrap_or(0))
        .sum()
}

/// A one-file unified diff read back into (path, text before, text after): its context and removed lines make the
/// file before, its context and added lines the file after.
pub fn before_and_after(diff: &str) -> (String, String, String) {
    let path = diff.lines().find_map(|l| l.strip_prefix("+++ b/")).expect("a +++ line").to_string();
    let (mut before, mut after) = (String::new(), String::new());
    let mut in_hunk = false;
    for l in diff.lines() {
        if l.starts_with("@@") {
            in_hunk = true;
            continue;
        }
        if !in_hunk {
            continue;
        }
        let (mark, rest) = l.split_at(l.len().min(1));
        match mark {
            " " | "" => {
                before.push_str(rest);
                before.push('\n');
                after.push_str(rest);
                after.push('\n');
            }
            "-" => {
                before.push_str(rest);
                before.push('\n');
            }
            "+" => {
                after.push_str(rest);
                after.push('\n');
            }
            _ => {}
        }
    }
    (path, before, after)
}
