//! **The board of the hive's home** (29 November 2026, the mock-up « L'accueil de la ruche », lot A): the host composes
//! it from what it knows — the open tickets of the repositories it holds, read by the table `check_tickets.py` checks
//! (`crate::tickets`), and the agents' tasks, by their teammate's state — into the columns a declared table names
//! (`templates/ide/board.json`), which the user's copy (`~/.config/rag3weaver/board.json`) replaces whole. Nothing is
//! written; nothing of a column is in the code.
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const SHIPPED: &str = include_str!("../../templates/ide/board.json");

/// The user's copy of the board's table: `board.json` in the configuration folder (`RAG3WEAVER_CONFIG_DIR`, else
/// `~/.config/rag3weaver`), as `prices.json`.
pub fn user_copy() -> PathBuf {
    std::env::var_os("RAG3WEAVER_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default().join(".config/rag3weaver"))
        .join("board.json")
}

/// The table in force: the user's copy when it reads as a table of columns, else the shipped one — with a warning that
/// names the copy when it is there but unreadable.
fn table_in_force(user_copy: &Path) -> (Value, &'static str, Option<String>) {
    let shipped: Value = serde_json::from_str(SHIPPED).unwrap_or(json!({ "columns": [] }));
    match std::fs::read(user_copy) {
        Err(_) => (shipped, "shipped", None),
        Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
            Ok(t) if t["columns"].as_array().is_some_and(|c| !c.is_empty()) => (t, "user", None),
            Ok(_) => (shipped, "shipped", Some(format!("{} n'a pas de colonnes : le board suit la table livrée", user_copy.display()))),
            Err(e) => (shipped, "shipped", Some(format!("{} est illisible ({e}) : le board suit la table livrée", user_copy.display()))),
        },
    }
}

/// **The column a card goes to**: the first whose `takes` has an entry of the card's `kind` and, when the entry names
/// states, one of them.
pub fn column_of(columns: &[Value], card: &Value) -> Option<String> {
    columns
        .iter()
        .find(|c| {
            c["takes"].as_array().into_iter().flatten().any(|t| {
                t["kind"] == card["kind"] && t["state"].as_array().is_none_or(|states| states.iter().any(|s| *s == card["state"]))
            })
        })
        .and_then(|c| c["id"].as_str().map(str::to_string))
}

/// **A ticket's rank by its gravity**, as the table ranks it: the index of the first `gravity_ranks` entry its Gravité
/// begins with (case aside); a gravity none begins goes just before `unranked_before`.
fn gravity_rank(table: &Value, gravity: &str) -> usize {
    let ranks: Vec<String> = table["gravity_ranks"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_lowercase)).collect();
    let g = gravity.trim().trim_start_matches('*').trim().to_lowercase();
    match ranks.iter().position(|r| g.starts_with(r.as_str())) {
        Some(i) => 2 * i,
        None => table["unranked_before"].as_str().and_then(|u| ranks.iter().position(|r| r == &u.to_lowercase())).map(|i| (2 * i).saturating_sub(1)).unwrap_or(2 * ranks.len()),
    }
}

fn name_of(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

impl super::DaemonHost {
    /// The board, the user's copy of its table at its usual place (or where [`Self::set_board_copy`] put it).
    pub fn board(&self) -> Value {
        let named = self.board_copy.lock().unwrap_or_else(|p| p.into_inner()).clone();
        self.board_with(&named.unwrap_or_else(user_copy))
    }

    /// Where the user's copy of the board's table is read, for a witness.
    pub fn set_board_copy(&self, path: PathBuf) {
        *self.board_copy.lock().unwrap_or_else(|p| p.into_inner()) = Some(path);
    }

    /// **The board** (`GET /ide/board`): `{columns: [{id, title, color, soon?, cards}], misfiled: [{project, path}],
    /// source: shipped | user, warning?}`. A ticket card: `{kind: ticket, id, project, repo, path, title, state, family,
    /// gravity, reachable}`; a task card: `{kind: task, id, project, parent, task, title, state, waiting_answer, at}`.
    pub fn board_with(&self, user_copy: &Path) -> Value {
        let (table, source, warning) = table_in_force(user_copy);
        let columns: Vec<Value> = table["columns"].as_array().cloned().unwrap_or_default();
        let mut cards: Vec<Value> = Vec::new();
        let mut misfiled: Vec<Value> = Vec::new();

        // The repositories the host holds: the folder a code backend serves (its `root`; `repo` names the repository
        // that holds its manifest, which for a declared backend is not the code it works on), once each, a task's
        // worktree aside.
        let state = self.state();
        let mut repos: Vec<PathBuf> = state["backends"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|b| b["kind"] == "code" && b["tache"].is_null())
            .filter_map(|b| b["root"].as_str().or(b["repo"].as_str()).map(PathBuf::from))
            .collect();
        repos.sort();
        repos.dedup();
        match crate::tickets::TicketTable::shipped() {
            Ok(tickets) => {
                for repo in &repos {
                    let read = crate::tickets::open_tickets(repo, &tickets);
                    let project = name_of(repo);
                    for t in read["tickets"].as_array().into_iter().flatten() {
                        cards.push(json!({
                            "kind": "ticket", "id": format!("{}:{}", project, t["path"].as_str().unwrap_or_default()),
                            "project": project, "repo": repo, "path": t["path"], "title": t["title"], "state": t["state"],
                            "family": t["family"], "gravity": t["gravity"], "reachable": t["reachable"],
                        }));
                    }
                    for p in read["misfiled"].as_array().into_iter().flatten() {
                        misfiled.push(json!({ "project": project, "path": p }));
                    }
                }
            }
            Err(e) => eprintln!("[hôte] board : la table des tickets ne se lit pas ({e})"),
        }
        cards.extend(self.board_tasks());

        let mut out: Vec<Value> = columns
            .iter()
            .map(|c| {
                let mut c = c.clone();
                c["cards"] = json!([]);
                if let Some(o) = c.as_object_mut() {
                    o.remove("takes");
                }
                c
            })
            .collect();
        for card in cards {
            if let Some(id) = column_of(&columns, &card) {
                if let Some(cards) = out.iter_mut().find(|c| c["id"] == id.as_str()).and_then(|c| c["cards"].as_array_mut()) {
                    cards.push(card);
                }
            }
        }
        // The cards of a column, from the gravest ticket down (the table's ranks), then by path; tasks keep their order,
        // before the tickets. How many a column shows first is the table's.
        let shown = table["shown_per_column"].as_u64().unwrap_or(12);
        for c in out.iter_mut() {
            if let Some(cards) = c["cards"].as_array_mut() {
                cards.sort_by_key(|k| {
                    let ticket = k["kind"] == "ticket";
                    (ticket, if ticket { gravity_rank(&table, k["gravity"].as_str().unwrap_or("")) } else { 0 }, if ticket { k["path"].as_str().unwrap_or("").to_string() } else { String::new() })
                });
            }
            c["shown"] = json!(shown);
        }
        let mut board = json!({ "columns": out, "misfiled": misfiled, "source": source });
        if let Some(w) = warning {
            board["warning"] = json!(w);
        }
        board
    }
}

/// The effective IDE board, projected to one captured repository. No other project's cards leave this boundary.
pub(super) struct TicketBoard {
    pub info: Value,
    assignments: std::collections::BTreeMap<String, Value>,
}
impl TicketBoard {
    pub fn column(&self, path: &str) -> Value { self.assignments.get(path).cloned().unwrap_or(Value::Null) }
}

pub(super) fn ticket_projection(board: &Value, root: &Path) -> Result<TicketBoard, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let columns = board["columns"].as_array().ok_or("the effective IDE board has no column array")?;
    let mut ids = std::collections::HashSet::new();
    let mut visible = Vec::new();
    let mut assignments = std::collections::BTreeMap::new();
    for c in columns {
        let id = c["id"].as_str().ok_or("the effective board has a column without an id")?;
        if !ids.insert(id) { return Err("the effective board has ambiguous duplicate column ids".into()); }
        let column = json!({"id":id,"title":c["title"]});
        visible.push(column.clone());
        for card in c["cards"].as_array().into_iter().flatten() {
            if card["kind"] != "ticket" { continue; }
            let same_root = card["repo"].as_str().and_then(|p| Path::new(p).canonicalize().ok()).is_some_and(|p| p == root);
            if !same_root { continue; }
            let Some(path) = card["path"].as_str() else { continue; };
            if crate::tickets::ticket_source(&root, path).is_err() { continue; }
            if assignments.get(path).is_some_and(|old| old != &column) { return Err("a ticket has ambiguous effective board membership".into()); }
            assignments.insert(path.to_string(), column.clone());
        }
    }
    let revision = crate::hash::content_hash(&json!({"columns":&visible,"assignments":&assignments}).to_string());
    let mut info = json!({"available":true,"columns":visible,"source":board["source"],"revision":revision});
    if let Some(warning) = board.get("warning") { info["warning"] = warning.clone(); }
    Ok(TicketBoard { info, assignments })
}
