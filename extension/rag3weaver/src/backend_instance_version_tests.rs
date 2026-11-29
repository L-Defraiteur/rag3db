//! The witness of the lot `instance-version` (29 November 2026, Lucie's answer 2 to the framing of the instance): an
//! instance's template is shown with its version « vN · date · imprint » — N the changes of its `.mmd` in the git
//! history of the declarations, the date of the last, the imprint of its blob — computed by the host, never kept by
//! hand.
use super::*;

const GRAPH: &str = "%% tool: echo\n%% description: gives back its setting\n%% param: n int = 1 -- how many\n%% result: read.result\ngraph LR\n    read[\"RhaiNode(script='input', inputs='n', n=$n)\"]\n";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git").args(["-c", "user.email=witness@example.com", "-c", "user.name=witness"]).args(args).current_dir(dir).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn folder(with_git: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    std::fs::write(p.join("backend.json"), r#"{"version": 1, "name": "toy", "database": "data/toy.rag3db",
  "embeddings": { "address": "127.0.0.1:1", "model": "toy", "dimensions": 8 },
  "vector_extension": "vector.rag3db_extension", "entities": {},
  "tools": {"a": {"instance": "inst-a"}, "file": {"graph": "echo.mmd"}} }"#).unwrap();
    std::fs::create_dir_all(p.join("instances")).unwrap();
    std::fs::write(p.join("instances/inst-a.json"), r#"{"id": "inst-a", "template": {"graph": "echo.mmd"}, "values": {"n": 2}}"#).unwrap();
    std::fs::write(p.join("echo.mmd"), GRAPH.replace("gives back", "gave back")).unwrap();
    if with_git {
        git(p, &["init", "-q"]);
        git(p, &["add", "-A"]);
        git(p, &["commit", "-q", "-m", "v1"]);
        std::fs::write(p.join("echo.mmd"), GRAPH).unwrap();
        git(p, &["commit", "-q", "-am", "v2"]);
    } else {
        std::fs::write(p.join("echo.mmd"), GRAPH).unwrap();
    }
    dir
}

/// **An instance's template carries its version**: v2 after two changes of its `.mmd`, the date of the last commit, the
/// imprint of its blob; a tool attached to the file carries no instance; out of git, the imprint alone.
#[test]
fn an_instances_template_carries_its_version() {
    let dir = folder(true);
    let prepared = PreparedBackend::load(&dir.path().join("backend.json")).unwrap();
    let g = prepared.graph_json(&GraphTarget::Tool("a".into())).unwrap();
    let blob = git(dir.path(), &["hash-object", "echo.mmd"]);
    let date = git(dir.path(), &["log", "-1", "--format=%cI", "--", "echo.mmd"]);
    assert_eq!(g["instance"]["id"], json!("inst-a"), "{g}");
    assert_eq!(g["instance"]["version"], json!({ "n": 2, "date": date, "imprint": blob }), "{g}");
    assert!(prepared.graph_json(&GraphTarget::Tool("file".into())).unwrap().get("instance").is_none(), "a file's tool carries no instance");

    let dir = folder(false);
    let prepared = PreparedBackend::load(&dir.path().join("backend.json")).unwrap();
    let v = &prepared.graph_json(&GraphTarget::Tool("a".into())).unwrap()["instance"]["version"];
    assert!(v["n"].is_null() && v["date"].is_null() && v["imprint"].as_str().is_some_and(|h| h.len() == 40), "out of git, the imprint alone: {v}");
}
