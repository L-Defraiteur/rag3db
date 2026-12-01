//! **The pull requests of an agent** (`GET /agents/prs`, `/agents/prs/diff`; the IDE's Merge view): a pull request is an
//! agent's when its head branch is one of its own (a view the host opened for its session, or one of its tasks).
//! Read only: `gh pr list`, `gh pr view`, `gh pr diff`, `gh api user`; never a write to GitHub, never `gh auth switch`.

use std::collections::HashMap;

use serde_json::{json, Value};

use super::DaemonHost;

/// At most this many branches are asked to `gh`, each call bounded in time.
const MAX_BRANCHES: usize = 32;
const GH_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);
const PATCH_BOUND: usize = 64 * 1024;
/// The fields of `gh pr list --json` the Merge view reads, in one call per branch.
const PR_FIELDS: &str = "number,title,url,state,headRefName,baseRefName,updatedAt,isDraft,mergeable,reviewDecision,statusCheckRollup,additions,deletions,changedFiles";

/// A branch of an agent: its name, where it comes from (`view` or `task`), the view's or task's name, its agent key.
struct AgentBranch {
    branch: String,
    from: &'static str,
    name: String,
    agent: Option<String>,
}

impl DaemonHost {
    /// The `gh` program to run: the one the witnesses give, else `gh`.
    pub fn set_gh_program(&self, program: Option<std::path::PathBuf>) {
        *self.gh_program.lock().unwrap_or_else(|e| e.into_inner()) = program;
    }

    /// Runs `gh` with `args`, at most [`GH_TIMEOUT`]; its standard output, or why not.
    fn gh(&self, args: &[&str]) -> Result<String, String> {
        let programme = self.gh_program.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_else(|| "gh".into());
        let mut enfant = std::process::Command::new(&programme)
            .args(args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| format!("gh absent ({}) : {e}", programme.display()))?;
        let debut = std::time::Instant::now();
        loop {
            match enfant.try_wait().map_err(|e| format!("gh : {e}"))? {
                Some(_) => break,
                None if debut.elapsed() > GH_TIMEOUT => {
                    let _ = enfant.kill();
                    let _ = enfant.wait();
                    return Err(format!("gh {} : pas de réponse en {} s", args.join(" "), GH_TIMEOUT.as_secs()));
                }
                None => std::thread::sleep(std::time::Duration::from_millis(20)),
            }
        }
        let sortie = enfant.wait_with_output().map_err(|e| format!("gh : {e}"))?;
        if sortie.status.success() {
            Ok(String::from_utf8_lossy(&sortie.stdout).into_owned())
        } else {
            Err(format!("gh {} : {}", args.join(" "), String::from_utf8_lossy(&sortie.stderr).trim()))
        }
    }

    /// The branches of an agent: `session=<id>` gives the views the host opened for that Claude Code session and the
    /// tasks it launched (by its name); `agent=<agent:key>` the tasks that carry that key. One of them is needed.
    fn agent_branches(&self, p: &HashMap<String, String>) -> Result<(Option<String>, Option<String>, Vec<AgentBranch>), String> {
        let agent = p.get("agent").filter(|a| !a.is_empty()).cloned();
        let session = p.get("session").filter(|s| !s.is_empty()).cloned();
        if agent.is_none() && session.is_none() {
            return Err("les PR d'un agent : « agent » (agent:<clé>) ou « session » (l'id de sa session) est attendu".into());
        }
        let mut branches = Vec::new();
        // The session's name, which its tasks carry as their parent.
        let mut nom_de_session = None;
        if let Some(s) = &session {
            nom_de_session = self.sessions.lock().unwrap_or_else(|e| e.into_inner()).values().find(|x| x.claude_session.as_deref() == Some(s.as_str())).and_then(|x| x.claude_name.clone());
            let fichier = self.fichier_de_vue(s).ok_or_else(|| format!("session illisible : « {s} »"))?;
            let etat: Value = std::fs::read_to_string(&fichier).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({}));
            for (nom, o) in etat["ouvertes"].as_object().into_iter().flatten() {
                if let Some(b) = o["branch"].as_str().filter(|b| !b.is_empty()) {
                    branches.push(AgentBranch { branch: b.to_string(), from: "view", name: nom.clone(), agent: None });
                }
            }
        }
        let mut taches: Vec<super::taches::Tache> = self.taches.lock().unwrap_or_else(|e| e.into_inner()).values().cloned().collect();
        taches.sort_by(|a, b| a.nom.cmp(&b.nom));
        for t in taches {
            let par_cle = agent.is_some() && t.agent_key == agent;
            let par_session = nom_de_session.is_some() && t.parent_session == nom_de_session;
            if (par_cle || par_session) && !t.sans_depot {
                branches.push(AgentBranch { branch: t.branche.clone(), from: "task", name: t.nom.clone(), agent: t.agent_key.clone() });
            }
        }
        branches.truncate(MAX_BRANCHES);
        Ok((agent, session, branches))
    }

    /// **`GET /agents/prs?agent=<agent:key>|session=<id>&state=open|all`** (`open` by default): the pull requests whose
    /// head branch is one of the agent's, from `gh pr list`, one call per branch, with the fields of the IDE's Merge
    /// view. `gh` absent, not logged in or silent is said in `unreachable`, as a state.
    pub fn agent_prs(&self, p: &HashMap<String, String>) -> Result<Value, String> {
        let state = match p.get("state").map(String::as_str).unwrap_or("open") {
            "open" => "open",
            "all" => "all",
            autre => return Err(format!("les PR d'un agent : « state » vaut open ou all, pas « {autre} »")),
        };
        let (agent, session, branches) = self.agent_branches(p)?;
        let account = self.gh(&["api", "user", "--jq", ".login"]).ok().map(|l| l.trim().to_string()).filter(|l| !l.is_empty());
        let mut prs = Vec::new();
        let mut unreachable = None;
        for b in &branches {
            match self.gh(&["pr", "list", "--head", &b.branch, "--state", state, "--json", PR_FIELDS, "--limit", "20"]) {
                Ok(sortie) => {
                    let lues: Vec<Value> = serde_json::from_str(&sortie).map_err(|e| format!("gh pr list --head {} : {e}", b.branch))?;
                    prs.extend(lues.iter().map(|pr| pull_request(pr, b)));
                }
                Err(e) => {
                    unreachable = Some(e);
                    break;
                }
            }
        }
        Ok(json!({ "agent": agent, "session": session, "account": account, "state": state, "prs": prs, "unreachable": unreachable }))
    }

    /// **`GET /agents/prs/diff?pr=<n>[&path=<file>]&agent=…|session=…`**: the diff of one of the agent's pull requests, in
    /// the form of `/views/diff`: the stat (`[{path, added, removed}]`), and with `path` the patch of that file, bounded
    /// (`truncated`). Refused for a pull request whose head branch is not the agent's.
    pub fn agent_pr_diff(&self, p: &HashMap<String, String>) -> Result<Value, String> {
        let n = p.get("pr").and_then(|n| n.parse::<u64>().ok()).ok_or("« pr » est attendu : le numéro de la PR")?;
        let (agent, session, branches) = self.agent_branches(p)?;
        let numero = n.to_string();
        let vue: Value = serde_json::from_str(&self.gh(&["pr", "view", &numero, "--json", "headRefName,files"])?).map_err(|e| format!("gh pr view {n} : {e}"))?;
        let tete = vue["headRefName"].as_str().unwrap_or_default();
        let b = branches
            .iter()
            .find(|b| b.branch == tete)
            .ok_or_else(|| format!("la PR {n} (branche « {tete} ») n'est pas à cet agent : ses branches sont celles de ses vues et de ses tâches"))?;
        let stat: Vec<Value> = vue["files"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|f| json!({ "path": f["path"], "added": f["additions"], "removed": f["deletions"] }))
            .collect();
        let mut reponse = json!({ "agent": agent, "session": session, "pr": n, "branch": tete, "from": b.from, "name": b.name, "stat": stat, "patch": null, "truncated": false });
        if let Some(chemin) = p.get("path").filter(|c| !c.is_empty()) {
            let tout = self.gh(&["pr", "diff", &numero])?;
            let section = patch_of(&tout, chemin);
            let (patch, coupe) = bound(section);
            reponse["patch"] = json!(patch);
            reponse["truncated"] = json!(coupe);
        }
        Ok(reponse)
    }
}

/// One pull request of `gh pr list`, in the answer's names, with its branch's origin.
fn pull_request(pr: &Value, b: &AgentBranch) -> Value {
    json!({
        "number": pr["number"],
        "title": pr["title"],
        "url": pr["url"],
        "state": pr["state"],
        "branch": pr["headRefName"],
        "base": pr["baseRefName"],
        "updated_at": pr["updatedAt"],
        "is_draft": pr["isDraft"],
        "mergeable": pr["mergeable"],
        "review": pr["reviewDecision"],
        "checks": checks(&pr["statusCheckRollup"]),
        "additions": pr["additions"],
        "deletions": pr["deletions"],
        "changed_files": pr["changedFiles"],
        "from": b.from,
        "name": b.name,
        "agent": b.agent,
    })
}

/// The summary of a `statusCheckRollup`: `failure` when one failed (named in `failed`), else `pending` while one runs,
/// else `success`; `null` without checks.
fn checks(rollup: &Value) -> Value {
    let liste = rollup.as_array().cloned().unwrap_or_default();
    if liste.is_empty() {
        return json!({ "state": null, "failed": [] });
    }
    let mut echecs = Vec::new();
    let mut en_cours = false;
    for c in &liste {
        let nom = c["name"].as_str().or_else(|| c["context"].as_str()).unwrap_or("?").to_string();
        let conclusion = c["conclusion"].as_str().unwrap_or_default();
        let etat = c["state"].as_str().unwrap_or_default();
        if matches!(conclusion, "FAILURE" | "CANCELLED" | "TIMED_OUT" | "ACTION_REQUIRED" | "STARTUP_FAILURE") || matches!(etat, "FAILURE" | "ERROR") {
            echecs.push(nom);
        } else if (c["status"].as_str().is_some_and(|s| s != "COMPLETED")) || matches!(etat, "PENDING" | "EXPECTED") {
            en_cours = true;
        }
    }
    let state = if !echecs.is_empty() {
        "failure"
    } else if en_cours {
        "pending"
    } else {
        "success"
    };
    json!({ "state": state, "failed": echecs })
}

/// The section of a unified diff for the file `chemin` (its `diff --git` header to the next), empty when absent.
fn patch_of(tout: &str, chemin: &str) -> String {
    let mut sections = Vec::new();
    let mut courante = String::new();
    for ligne in tout.split_inclusive('\n') {
        if ligne.starts_with("diff --git ") && !courante.is_empty() {
            sections.push(std::mem::take(&mut courante));
        }
        courante.push_str(ligne);
    }
    if !courante.is_empty() {
        sections.push(courante);
    }
    sections
        .into_iter()
        .find(|s| s.lines().next().is_some_and(|h| h.ends_with(&format!(" b/{chemin}"))))
        .unwrap_or_default()
}

/// `texte` cut at [`PATCH_BOUND`] bytes on a character boundary, and whether it was cut.
fn bound(texte: String) -> (String, bool) {
    if texte.len() <= PATCH_BOUND {
        return (texte, false);
    }
    let mut fin = PATCH_BOUND;
    while !texte.is_char_boundary(fin) {
        fin -= 1;
    }
    (texte[..fin].to_string(), true)
}
