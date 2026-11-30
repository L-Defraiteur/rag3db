//! The witnesses of the lot `board` (29 November 2026, lot A of the hive's home): the host composes the board — the
//! declared columns, the open tickets of the repositories it holds, the agents' tasks — and the user's copy of the
//! table replaces the shipped one.
use super::board::column_of;
use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index, petit_depot};
use serde_json::{json, Value};

fn ticket(title: &str, state: &str) -> String {
    format!("# {title}\n\n- **État** : {state}\n- **Gravité** : gêne\n- **Atteignable en service** : oui\n- **Touche rag3weaver** : oui\n- **Famille** : produit\n")
}

fn ids(board: &Value) -> Vec<String> {
    board["columns"].as_array().unwrap_or_else(|| panic!("{board}")).iter().map(|c| c["id"].as_str().unwrap().to_string()).collect()
}

/// **The board, from what the host holds**: the four shipped columns; a held repository's open ticket in « À faire »
/// with its fields, its closed ticket nowhere, its misfiled one listed apart; « Prêt à merger » says what it waits for.
#[test]
fn the_board_shows_the_open_tickets_of_the_held_repositories_in_the_declared_columns() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let depot = petit_depot(d.path());
    for (rel, text) in [("docs/tickets/a.md", ticket("Le ticket ouvert", "ouvert")), ("docs/tickets/closed/b.md", ticket("Fermé", "corrigé")), ("docs/s/tickets/c.md", ticket("Mal rangé", "corrigé"))] {
        std::fs::create_dir_all(depot.join(rel).parent().unwrap()).unwrap();
        std::fs::write(depot.join(rel), text).unwrap();
    }
    a.appeler("attach_worktree", json!({ "path": depot })).unwrap();
    attendre_l_index(&a, &depot);

    let board = a.host.board_with(&d.path().join("no-user-copy.json"));
    assert_eq!(ids(&board), ["todo", "doing", "review", "merge"], "{board}");
    assert_eq!(board["source"], json!("shipped"));
    let todo = &board["columns"][0]["cards"];
    let card = todo.as_array().unwrap().iter().find(|c| c["title"] == "Le ticket ouvert").unwrap_or_else(|| panic!("the open ticket in « À faire »: {board}"));
    assert_eq!((card["kind"].as_str(), card["path"].as_str(), card["family"].as_str(), card["project"].as_str()), (Some("ticket"), Some("docs/tickets/a.md"), Some("produit"), Some("rag3db-essai")), "{card}");
    assert!(!board.to_string().contains("\"Fermé\""), "a closed ticket is not on the board");
    assert_eq!(board["misfiled"], json!([{ "project": "rag3db-essai", "path": "docs/s/tickets/c.md" }]), "{board}");
    assert!(board["columns"][3]["soon"].as_str().is_some_and(|s| !s.is_empty()), "« Prêt à merger » says what it waits for");
}

/// **The user's copy replaces the table whole**; an unreadable copy leaves the shipped table, and says so by its path.
#[test]
fn the_users_copy_of_the_board_replaces_the_shipped_table() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let copy = d.path().join("board.json");
    std::fs::write(&copy, json!({ "columns": [{ "id": "all", "title": "Tout", "color": "#fff", "takes": [{ "kind": "ticket" }, { "kind": "task" }] }] }).to_string()).unwrap();
    let board = a.host.board_with(&copy);
    assert_eq!((ids(&board), board["source"].clone()), (vec!["all".to_string()], json!("user")), "{board}");

    std::fs::write(&copy, "{ not json").unwrap();
    let board = a.host.board_with(&copy);
    assert_eq!(ids(&board), ["todo", "doing", "review", "merge"]);
    assert!(board["warning"].as_str().is_some_and(|w| w.contains("board.json")), "the unreadable copy is named: {board}");
}

/// **A card goes to the first column that takes it**: a ticket to « À faire », a task by its teammate's state.
#[test]
fn a_card_goes_to_the_first_column_that_takes_it() {
    let table: Value = serde_json::from_str(include_str!("../../templates/ide/board.json")).unwrap();
    let columns = table["columns"].as_array().unwrap();
    for (card, column) in [
        (json!({ "kind": "ticket" }), Some("todo")),
        (json!({ "kind": "task", "state": "running" }), Some("doing")),
        (json!({ "kind": "task", "state": "waiting" }), Some("doing")),
        (json!({ "kind": "task", "state": "ended" }), Some("review")),
        (json!({ "kind": "task", "state": "error" }), Some("review")),
        (json!({ "kind": "mail" }), None),
    ] {
        assert_eq!(column_of(columns, &card).as_deref(), column, "{card}");
    }
}

/// **The tickets are ordered by their gravity, as the table ranks it** (Lucie, 29 November 2026: « 335 cartes, c'est
/// trop »): the column says how many cards it shows first (`shown`, from the table), and its cards come from the
/// gravest down — a gravity the table does not rank goes between the ranked ones and the last; within a rank, by path.
#[test]
fn the_tickets_are_ordered_by_their_gravity_as_the_table_ranks_it() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let depot = petit_depot(d.path());
    for (name, gravity) in [("a", "basse"), ("b", "blocage : rien ne passe"), ("c", "quelque chose d'inconnu"), ("d", "réponse fausse"), ("e", "Blocage du push")] {
        let rel = format!("docs/tickets/{name}.md");
        std::fs::create_dir_all(depot.join(&rel).parent().unwrap()).unwrap();
        std::fs::write(depot.join(&rel), ticket(name, "ouvert").replace("- **Gravité** : gêne", &format!("- **Gravité** : {gravity}"))).unwrap();
    }
    a.appeler("attach_worktree", json!({ "path": depot })).unwrap();
    attendre_l_index(&a, &depot);
    let board = a.host.board_with(&d.path().join("no-user-copy.json"));
    let todo = &board["columns"][0];
    let order: Vec<&str> = todo["cards"].as_array().unwrap().iter().map(|c| c["title"].as_str().unwrap()).collect();
    assert_eq!(order, ["b", "e", "d", "c", "a"], "{board}");
    assert!(todo["shown"].as_u64().is_some_and(|n| n > 0), "the column says how many it shows first: {todo}");
}
