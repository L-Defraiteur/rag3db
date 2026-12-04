//! **The projects** (the catalogue's lot 10d3, 1 December 2026; Lucie's model: a project is a board on which
//! repositories and backends plug in, and one repository or backend may plug into several). Declared in
//! `<config>/projects.json` — `{projects: [{id, name, repos: [<path>], backends: [<manifest>]}]}`, held by the person's
//! copy — and served resolved by `GET /ide/projects`, the open repositories that no project names each an implicit
//! project, as before.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{json, Value};

use super::DaemonHost;

/// One writer of the file at a time: a gesture reads, changes and writes it whole.
static WRITE: Mutex<()> = Mutex::new(());

/// The id a name gives: lower case letters and digits, the rest a single `-`.
pub(crate) fn project_id(name: &str) -> String {
    let mut id = String::new();
    for c in name.trim().chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            id.push(c);
        } else if !id.ends_with('-') {
            id.push('-');
        }
    }
    let id = id.trim_matches('-').to_string();
    if id.is_empty() {
        "project".into()
    } else {
        id
    }
}

/// **The repository a task works on**: the main root of its workspace — the folder the person opened, the same path an
/// open repository's implicit project is named after — else the repository that holds its backend.
fn task_repository(t: &super::taches::Tache) -> PathBuf {
    t.workspace.as_ref().map(|w| w.racine_principale.clone()).unwrap_or_else(|| t.depot.clone())
}

impl DaemonHost {
    fn projects_file(&self) -> Result<PathBuf, String> {
        Ok(self.racines_de_code()?.config.join("projects.json"))
    }

    /// The declared projects, in their order; none without a file.
    fn declared_projects(&self) -> Result<Vec<Value>, String> {
        let file = self.projects_file()?;
        match std::fs::read_to_string(&file) {
            Ok(text) => {
                let v: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))?;
                Ok(v["projects"].as_array().cloned().unwrap_or_default())
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(format!("{}: {e}", file.display())),
        }
    }

    /// The declaration written whole, beside then renamed, and said on the flux.
    fn write_projects(&self, projects: &[Value]) -> Result<(), String> {
        let file = self.projects_file()?;
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let beside = file.with_extension("json.new");
        let text = serde_json::to_string_pretty(&json!({ "projects": projects })).map_err(|e| e.to_string())? + "\n";
        std::fs::write(&beside, text).map_err(|e| format!("{}: {e}", beside.display()))?;
        std::fs::rename(&beside, &file).map_err(|e| format!("{}: {e}", file.display()))?;
        self.ide_flux().publier_etat("projects", "*", json!({ "changed": true }));
        Ok(())
    }

    /// The projects, resolved: the declared ones in their order, then one implicit project per open repository no
    /// project names, by name. A repository or a backend carries the id the host serves it under when it is open.
    pub fn projects(&self) -> Result<Value, String> {
        let declared = self.declared_projects()?;
        let state = self.state();
        let backends = state["backends"].as_array().cloned().unwrap_or_default();
        Ok(resolve_projects(&declared, &backends))
    }

    /// A new empty project, its id derived from its name when not given; an id or a name taken is refused.
    pub fn create_project(&self, id: Option<&str>, name: &str) -> Result<Value, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("a project needs a name".into());
        }
        let id = match id.map(str::trim).filter(|i| !i.is_empty()) {
            Some(given) if given.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_') => given.to_string(),
            Some(given) => return Err(format!("« {given} » is not a project id: lower case letters, digits, - and _")),
            None => project_id(name),
        };
        let _seul = WRITE.lock().unwrap_or_else(|p| p.into_inner());
        let mut projects = self.declared_projects()?;
        if projects.iter().any(|p| p["id"] == json!(id) || p["name"] == json!(name)) {
            return Err(format!("a project « {name} » (id {id}) already exists; choose another name"));
        }
        let project = json!({ "id": id, "name": name, "repos": [], "backends": [] });
        projects.push(project.clone());
        self.write_projects(&projects)?;
        Ok(project)
    }

    /// **The project a task was launched in** (lot 10d3b), by its id or its name; an unknown project is refused.
    pub fn set_task_project(&self, parent: &str, task: &str, project: &str) -> Result<Value, String> {
        let (id, name) = self.resolve_project(project)?;
        let t = self.tache(parent, task).ok_or_else(|| format!("no task « {task} » open on {parent}"))?;
        if let Some(kept) = self.taches.lock().unwrap_or_else(|p| p.into_inner()).get_mut(&t.manifest) {
            kept.project = Some(id.clone());
        }
        self.ecrire_le_registre()?;
        Ok(json!({ "project": id, "project_name": name }))
    }

    /// A declared project by its id or its name: `(id, name)`; an unknown one is refused, the projects said.
    pub(crate) fn resolve_project(&self, project: &str) -> Result<(String, String), String> {
        let projects = self.declared_projects()?;
        match projects.iter().find(|p| p["id"] == json!(project) || p["name"] == json!(project)) {
            Some(p) => {
                let id = p["id"].as_str().unwrap_or(project).to_string();
                Ok((id.clone(), p["name"].as_str().unwrap_or(&id).to_string()))
            }
            None => {
                let known: Vec<String> = projects.iter().filter_map(|p| p["id"].as_str().map(str::to_string)).collect();
                Err(format!("no project « {project} »; the projects are {}", if known.is_empty() { "none yet".into() } else { known.join(", ") }))
            }
        }
    }

    /// **The project of a task**: the one it was launched in, else the implicit project of its repository. Gives its
    /// id, its name, and whether it is implicit.
    pub(crate) fn project_of_task(&self, t: &super::taches::Tache) -> (String, String, bool) {
        if let Some(id) = &t.project {
            if let Some(p) = self.declared_projects().unwrap_or_default().into_iter().find(|p| p["id"] == json!(id)) {
                return (id.clone(), p["name"].as_str().unwrap_or(id).to_string(), false);
            }
        }
        let repository = task_repository(t);
        let name = repository.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| repository.display().to_string());
        (project_id(&name), name, true)
    }

    /// Read-only launch context: membership is declared data, not a choice or a grant.
    /// Read the current registered task because an explicit launch choice may have been
    /// persisted after the runner took its initial task snapshot.
    pub(crate) fn task_project_context(&self, task: &super::taches::Tache) -> Result<Value, String> {
        let task = self.taches.lock().unwrap_or_else(|p| p.into_inner()).get(&task.manifest).cloned().unwrap_or_else(|| task.clone());
        let root = task_repository(&task);
        let declared = self.declared_projects()?;
        let candidates: Vec<Value> = declared.iter().filter(|p| {
            p["repos"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|r| Path::new(r) == root.as_path())
        }).map(|p| json!({ "id": p["id"], "name": p["name"] })).collect();
        let selected = task.project.as_ref().map(|id| {
            let known = declared.iter().find(|p| p["id"].as_str() == Some(id.as_str()));
            json!({ "id": id, "name": known.map(|p| p["name"].clone()), "declared": known.is_some() })
        });
        Ok(json!({ "source": "projects.json", "root": root, "candidates": candidates, "selected": selected }))
    }

    /// **A backend a task created plugs into the task's project** (lot 10d3b): a declared project takes it among its
    /// backends; the implicit project of the task's repository is declared, with its repository, to take it.
    pub(crate) fn plug_into_task_project(&self, files: &super::teammate::TeammateFiles, manifest: &str) -> Result<(), String> {
        let Some((parent, task)) = files.key.split_once('/') else { return Ok(()) };
        let Some(t) = self.tache(parent, task) else { return Ok(()) };
        let (id, name, _) = self.project_of_task(&t);
        let _seul = WRITE.lock().unwrap_or_else(|p| p.into_inner());
        let mut projects = self.declared_projects()?;
        let at = match projects.iter().position(|p| p["id"] == json!(id)) {
            Some(at) => at,
            None => {
                projects.push(json!({ "id": id, "name": name, "repos": [task_repository(&t).display().to_string()], "backends": [] }));
                projects.len() - 1
            }
        };
        let mut backends = projects[at]["backends"].as_array().cloned().unwrap_or_default();
        if !backends.iter().any(|b| b == &json!(manifest)) {
            backends.push(json!(manifest));
        }
        projects[at]["backends"] = json!(backends);
        self.write_projects(&projects)
    }

    /// A repository plugged into a project, named by its id or its name; plugged once, kept where it is elsewhere.
    pub fn attach_repo(&self, project: &str, path: &Path) -> Result<Value, String> {
        if !path.is_absolute() || !path.is_dir() {
            return Err(format!("« {} » is not a folder given by its absolute path", path.display()));
        }
        let _seul = WRITE.lock().unwrap_or_else(|p| p.into_inner());
        let mut projects = self.declared_projects()?;
        let Some(at) = projects.iter().position(|p| p["id"] == json!(project) || p["name"] == json!(project)) else {
            let known: Vec<String> = projects.iter().filter_map(|p| p["id"].as_str().map(str::to_string)).collect();
            return Err(format!("no project « {project} »; the projects are {}", if known.is_empty() { "none yet".into() } else { known.join(", ") }));
        };
        let path = path.display().to_string();
        let repos = projects[at]["repos"].as_array().cloned().unwrap_or_default();
        if !repos.iter().any(|r| r == &json!(path)) {
            let mut repos = repos;
            repos.push(json!(path));
            projects[at]["repos"] = json!(repos);
            self.write_projects(&projects)?;
        }
        Ok(projects[at].clone())
    }
}

/// **The projects, resolved from the declared ones and the open backends** (1 December 2026): a task's backend is
/// never a repository of a project — it shares its repository's root when it has no tree of its own, and taking it
/// for the repository left the repository's implicit project with no repository the home shows (one run in three, by
/// the order of the backends).
pub(crate) fn resolve_projects(declared: &[Value], backends: &[Value]) -> Value {
    let backends: Vec<Value> = backends.iter().filter(|b| b["tache"].is_null()).cloned().collect();
        let by_root = |path: &str| backends.iter().find(|b| b["root"].as_str() == Some(path)).map(|b| b["id"].clone()).unwrap_or(Value::Null);
        let by_manifest = |m: &str| backends.iter().find(|b| b["manifest"].as_str() == Some(m)).map(|b| (b["id"].clone(), b["kind"].clone()));
        let mut named = BTreeSet::new();
        let mut out: Vec<Value> = Vec::new();
        for p in declared {
            let repos: Vec<Value> = p["repos"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|r| {
                    named.insert(r.to_string());
                    json!({ "path": r, "backend": by_root(r) })
                })
                .collect();
            let plugged: Vec<Value> = p["backends"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|m| {
                    let (id, kind) = by_manifest(m).unwrap_or((Value::Null, Value::Null));
                    json!({ "manifest": m, "backend": id, "kind": kind })
                })
                .collect();
            out.push(json!({ "id": p["id"], "name": p["name"], "implicit": false, "repos": repos, "backends": plugged }));
        }
        let mut implicit: Vec<Value> = Vec::new();
        let mut seen = BTreeSet::new();
        for b in &backends {
            let Some(root) = b["root"].as_str() else { continue };
            if named.contains(root) || !seen.insert(root.to_string()) {
                continue;
            }
            let name = Path::new(root).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| root.to_string());
            implicit.push(json!({ "id": project_id(&name), "name": name, "implicit": true, "repos": [{ "path": root, "backend": b["id"] }], "backends": [] }));
        }
        implicit.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        out.extend(implicit);
    json!({ "projects": out })
}
