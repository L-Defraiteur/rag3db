//! The witnesses of the lot `board-tickets` (29 November 2026, lot A of the hive's home): the host reads a repository's
//! open tickets for the board, with the table `scripts/check_tickets.py` checks them by.
use super::*;

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn ticket(title: &str, state: &str, family: &str, reachable: &str) -> String {
    format!("# {title}\n\n- **État** : {state}\n- **Gravité** : gêne\n  sur deux lignes\n- **Atteignable en service** : {reachable}\n- **Touche rag3weaver** : oui\n- **Famille** : {family}\n\n## Ce que c'est\n\n- **État** : fermé (in the body, not the header)\n")
}

/// **A repository's open tickets**: those not under `closed/`, with their header's fields (a value over two lines read
/// whole, the body's lines not read); a ticket closed by its State but not moved is listed apart, as misfiled.
#[test]
fn a_repositorys_open_tickets_are_read_from_their_headers() {
    let d = tempfile::tempdir().unwrap();
    let r = d.path();
    write(r, "docs/tickets/a.md", &ticket("A", "ouvert (1 nov.)", "produit", "oui"));
    write(r, "docs/tickets/README.md", "# not a ticket\n");
    write(r, "docs/tickets/closed/b.md", &ticket("B", "corrigé", "moteur", "non"));
    write(r, "docs/s/tickets/c.md", &ticket("C", "ouvert", "moteur", "non : le témoin"));
    write(r, "docs/s/tickets/d.md", &ticket("D", "corrigé le 3", "produit", "oui"));
    write(r, "docs/s/notes/e.md", &ticket("E", "ouvert", "produit", "oui"));
    let read = open_tickets(r, &TicketTable::shipped().unwrap());
    let paths: Vec<&str> = read["tickets"].as_array().unwrap().iter().map(|t| t["path"].as_str().unwrap()).collect();
    assert_eq!(paths, ["docs/s/tickets/c.md", "docs/tickets/a.md"], "{read}");
    let a = &read["tickets"][1];
    assert_eq!((a["title"].as_str(), a["family"].as_str(), a["gravity"].as_str(), a["reachable"].as_str()), (Some("A"), Some("produit"), Some("gêne sur deux lignes"), Some("oui")), "{a}");
    assert_eq!(a["state"], json!("ouvert (1 nov.)"), "the header's State, not the body's");
    assert_eq!(read["tickets"][0]["reachable"], json!("non : le témoin"));
    assert_eq!(read["misfiled"], json!(["docs/s/tickets/d.md"]), "closed by its State, not moved under closed/");
}

/// **One truth**: `scripts/check_tickets.py` reads the same table — its fields, families and closing words are the
/// shipped table's.
#[test]
fn check_tickets_reads_the_shipped_table() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = std::process::Command::new("python3")
        .args(["-c", "import sys, json; sys.path.insert(0, 'scripts'); import check_tickets as c; print(json.dumps({'field': c.CHAMP.pattern, 'required': list(c.OBLIGATOIRES), 'families': list(c.FAMILLES), 'closed_words': list(c.CLOS)}))"])
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let python: Value = serde_json::from_slice(&out.stdout).unwrap();
    let table: Value = serde_json::from_slice(&std::fs::read(dir.join("templates/tickets/tickets.json")).unwrap()).unwrap();
    for key in ["field", "required", "families", "closed_words"] {
        assert_eq!(python[key], table[key], "check_tickets.py's {key} is the table's");
    }
}
