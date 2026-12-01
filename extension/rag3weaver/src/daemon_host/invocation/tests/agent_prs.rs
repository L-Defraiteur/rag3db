//! **The pull requests of an agent** (the IDE's Merge view; ticket `2026-11-21-les-pr-d-un-agent-ne-se-lisent-pas.md`):
//! the witness of the lot `agent-prs`, through the real host, on a fake `gh` that logs its arguments.

use super::*;

/// A fake `gh`: `api user` gives a login; `pr list --head <b>` gives a PR for the view's branch (11) and for the task's
/// (12), none for another; `pr view <n>` gives its head branch and its files; `pr diff <n>` a patch. Every call is
/// logged, one line of arguments each.
fn faux_gh(dans: &std::path::Path, branche_vue: &str, branche_tache: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let journal = dans.join("gh.log");
    let script = dans.join("gh");
    let pr = |n: u32, b: &str| {
        json!([{ "number": n, "title": format!("PR {n}"), "url": format!("https://example.org/pr/{n}"), "state": "OPEN",
            "headRefName": b, "baseRefName": "main", "updatedAt": "2026-12-01T10:00:00Z", "isDraft": false,
            "mergeable": "MERGEABLE", "reviewDecision": null, "additions": 3, "deletions": 1, "changedFiles": 1,
            "statusCheckRollup": [{ "__typename": "CheckRun", "name": "lib", "status": "COMPLETED", "conclusion": "SUCCESS" },
                                  { "__typename": "CheckRun", "name": "e2e", "status": "COMPLETED", "conclusion": "FAILURE" }] }])
        .to_string()
    };
    let corps = format!(
        r#"#!/bin/bash
echo "$*" >> '{journal}'
case "$1 $2" in
  "api user") echo "personne-test"; exit 0;;
  "pr list")
    tete=""; prev=""; for a in "$@"; do [ "$prev" = "--head" ] && tete="$a"; prev="$a"; done
    case "$tete" in
      '{vue}') echo '{pr_vue}';;
      '{tache}') echo '{pr_tache}';;
      *) echo '[]';;
    esac; exit 0;;
  "pr view")
    case "$3" in
      11) echo '{{"headRefName":"{vue}","files":[{{"path":"src/lib.rs","additions":3,"deletions":1}}]}}';;
      12) echo '{{"headRefName":"{tache}","files":[{{"path":"src/lib.rs","additions":3,"deletions":1}}]}}';;
      *) echo '{{"headRefName":"autre","files":[]}}';;
    esac; exit 0;;
  "pr diff") printf 'diff --git a/src/lib.rs b/src/lib.rs\n--- a/src/lib.rs\n+++ b/src/lib.rs\n@@ -1 +1 @@\n-pub fn un() {{}}\n+pub fn un_change() {{}}\n'; exit 0;;
esac
exit 1
"#,
        journal = journal.display(),
        vue = branche_vue,
        tache = branche_tache,
        pr_vue = pr(11, branche_vue),
        pr_tache = pr(12, branche_tache),
    );
    std::fs::write(&script, corps).unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    (script, journal)
}

/// **A session's pull requests are those of its views' and tasks' branches, and only those; the diff of one of them is
/// read, another's is refused; nothing is written to GitHub.** Through the real host's routes.
#[test]
fn an_agents_pull_requests_are_its_branches_and_nothing_is_written() {
    let v = opened_view("prs");
    let branche_vue = String::from_utf8_lossy(&std::process::Command::new("git").arg("-C").arg(&v.chemin).args(["symbolic-ref", "--short", "HEAD"]).output().unwrap().stdout).trim().to_string();
    let h = v.a.host.hosted(&v.manifeste.canonicalize().unwrap()).unwrap();
    v.a.host.ouvrir_une_tache(&h.id, "prs-tache").expect("la tâche s'ouvre");
    // A child of the session « le témoin » (its views given at its opening: at least one).
    v.a.host.donner_les_vues(&h.id, "prs-tache", "le témoin", vec![v.nom.clone()], Some(v.nom.clone())).unwrap();
    let branche_tache = v.a.host.tache(&h.id, "prs-tache").unwrap().branche;
    let dossier = tempfile::tempdir().unwrap();
    let (gh, journal) = faux_gh(dossier.path(), &branche_vue, &branche_tache);
    v.a.host.set_gh_program(Some(gh));

    let (code, r) = v.a.host.handle("GET", "/agents/prs?session=S1", None, b"");
    assert_eq!(code, 200, "{r}");
    let prs = r["result"]["prs"].as_array().unwrap_or_else(|| panic!("no prs: {r}"));
    let mut numeros: Vec<u64> = prs.iter().filter_map(|p| p["number"].as_u64()).collect();
    numeros.sort();
    assert_eq!(numeros, [11, 12], "the session's pull requests are those of its view's and its task's branches: {r}");
    assert_eq!(r["result"]["account"], json!("personne-test"), "{r}");
    let onze = prs.iter().find(|p| p["number"] == 11).unwrap();
    assert_eq!((&onze["from"], &onze["branch"], &onze["base"]), (&json!("view"), &json!(branche_vue), &json!("main")), "{onze}");
    assert_eq!(onze["checks"], json!({ "state": "failure", "failed": ["e2e"] }), "{onze}");
    assert_eq!((&onze["mergeable"], &onze["is_draft"], &onze["additions"], &onze["deletions"], &onze["changed_files"]), (&json!("MERGEABLE"), &json!(false), &json!(3), &json!(1), &json!(1)), "{onze}");
    assert_eq!(prs.iter().find(|p| p["number"] == 12).unwrap()["from"], json!("task"));
    let lignes = std::fs::read_to_string(&journal).unwrap();
    assert!(lignes.lines().filter(|l| l.starts_with("pr list")).all(|l| l.contains("--state open")), "state open is not passed: {lignes}");

    let (_, d) = v.a.host.handle("GET", "/agents/prs/diff?session=S1&pr=11", None, b"");
    assert_eq!(d["result"]["stat"], json!([{ "path": "src/lib.rs", "added": 3, "removed": 1 }]), "{d}");
    let (_, d) = v.a.host.handle("GET", "/agents/prs/diff?session=S1&pr=11&path=src/lib.rs", None, b"");
    assert!(d["result"]["patch"].as_str().is_some_and(|p| p.contains("+pub fn un_change()")), "{d}");
    let (_, refus) = v.a.host.handle("GET", "/agents/prs/diff?session=S1&pr=99", None, b"");
    assert_eq!(refus["ok"], json!(false), "the diff of a pull request of another branch is not refused: {refus}");

    let lignes = std::fs::read_to_string(&journal).unwrap();
    for ecriture in ["pr create", "pr merge", "pr close", "pr edit", "pr comment", "pr review", "auth switch", "api -X", "--method"] {
        assert!(!lignes.contains(ecriture), "gh was asked to write ({ecriture}): {lignes}");
    }
}
