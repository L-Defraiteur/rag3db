//! **A turn written before the vector signal gets its vector** (ticket
//! `2026-11-23-un-tour-ecrit-avant-le-signal-dense-n-a-pas-de-vecteur`): a memory whose turns were written when Turn
//! declared only bm25, reopened under the template that declares the vector signal, finds such a turn by the vector
//! signal alone — at once with the strict consistency (the search settles the debts first), and with the eventual one
//! after the catch-up has run. A file of its own.

use super::*;

fn a_memory_written_before_the_vector_signal(dir: &Path) {
    let b = ouvrir(dir, |m| {
        m["entities"]["Turn"]["config"]["signals"] = json!(["bm25"]);
    });
    appel(&b, "put_turn", json!({"run": "task:t", "turn": 1, "seq": 0, "at": "2026-11-23T10:00:00Z", "role": "user",
        "text": "the quokkaword compositor keeps its duty cycle at seventy percent"}));
}

fn by_vector(b: &Backend, consistency: &str) -> Value {
    appel(b, "search_turns", json!({"query": "the quokkaword compositor keeps its duty cycle at seventy percent", "run": "task:t",
        "options": {"limit": 3, "signals": ["vector"], "consistency": consistency}}))
}

/// The strict consistency settles the debts of the reopened memory before searching: the old turn is found by its meaning.
#[test]
#[ignore]
fn a_turn_written_before_the_vector_signal_is_found_by_it_under_strict_consistency() {
    let dir = tempfile::tempdir().expect("dossier");
    a_memory_written_before_the_vector_signal(dir.path());
    let b = ouvrir(dir.path(), |_| {});
    let found = by_vector(&b, "strict");
    let turns = found["result"]["turns"].as_array().unwrap_or_else(|| panic!("{found}"));
    assert!(!turns.is_empty() && turns[0].to_string().contains("duty cycle"), "{found}");
}

/// The eventual consistency (the default) finds it too once a strict search has paid the debt: the vector is kept.
#[test]
#[ignore]
fn the_vector_of_an_old_turn_stays_once_the_debt_is_paid() {
    let dir = tempfile::tempdir().expect("dossier");
    a_memory_written_before_the_vector_signal(dir.path());
    let b = ouvrir(dir.path(), |_| {});
    let _ = by_vector(&b, "strict");
    let found = by_vector(&b, "eventual");
    let turns = found["result"]["turns"].as_array().unwrap_or_else(|| panic!("{found}"));
    assert!(!turns.is_empty() && turns[0].to_string().contains("duty cycle"), "{found}");
}

/// **Diagnostic, never asserted**: the state of the old turn and of its chunks before and after the reopening.
#[test]
#[ignore]
fn probe_the_state_of_an_old_turn_across_the_reopening() {
    use rag3weaver::connection::DbConnection;
    fn dump(dir: &Path, when: &str) {
        let conn = Rag3dbConnection::new(&dir.join("memoire.rag3db")).expect("la base");
        for q in [
            "MATCH (n:Turn) RETURN n._uuid, n._chunked_hash, n._content_hash",
            "CALL show_tables() RETURN name",
            "MATCH (c:Turn_Chunk) RETURN c",
        ] {
            match conn.execute(q) {
                Ok(r) => eprintln!("[{when}] {q} → {:?}", r.rows.iter().take(4).collect::<Vec<_>>()),
                Err(e) => eprintln!("[{when}] {q} → ERREUR {e}"),
            }
        }
    }
    let dir = tempfile::tempdir().expect("dossier");
    a_memory_written_before_the_vector_signal(dir.path());
    dump(dir.path(), "après l'écriture bm25");
    {
        let b = ouvrir(dir.path(), |_| {});
        let r = by_vector(&b, "strict");
        eprintln!("[recherche stricte] {}", r["result"]);
    }
    dump(dir.path(), "après la réouverture dense et la recherche stricte");
}
