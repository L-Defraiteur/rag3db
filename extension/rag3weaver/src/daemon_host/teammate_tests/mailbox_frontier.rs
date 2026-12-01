//! **The frontier of a step, out of the loop** (G2 of the teammate's loop as a declared graph, 1 Dec 2026): what the
//! loop reads before a step — the news addressed to the teammate, the cursor moved past them, a stop that ends the turn
//! when nothing came after it, and whether there is work — is one function of the mailbox and the loop's state, the
//! piece the graph's wait node will call. On a task's real files. A module of its own.

use super::super::teammate::{mailbox_frontier, LoopState, TeammateFiles};

#[test]
fn the_frontier_takes_the_news_moves_the_cursor_and_sees_a_stop() {
    let d = tempfile::tempdir().unwrap();
    let files = TeammateFiles::new(d.path().to_path_buf(), "doc");
    let mut st = LoopState::default();

    files.append("lucie", "request", None, "Lis src/lib.rs.").unwrap();
    let fr = mailbox_frontier(&files, &mut st);
    assert_eq!(fr.news.len(), 1, "the request is news");
    assert!(fr.work && !fr.stopped, "a request is work, no stop");
    assert!(fr.lines.len() == 1 && fr.before == 0 && !fr.last && !fr.suspended && fr.plans.plans.is_empty(), "the mailbox read, from the cursor before it, no plan, nothing waited for");
    assert_eq!((st.read, files.read_cursor()), (1, 1), "the cursor moved past it, kept in the files");

    let fr = mailbox_frontier(&files, &mut st);
    assert!(fr.news.is_empty() && !fr.work, "nothing new: no work");

    files.append("lucie", "stop", None, "Arrête.").unwrap();
    let fr = mailbox_frontier(&files, &mut st);
    assert!(fr.stopped, "a stop with nothing after it ends the turn");
}
