//! **The teammate's notice, as a card** (29 November 2026, tty's ticket « l'IDE montre la ligne notice de l'équipier »):
//! the line `{from: teammate, kind: notice, text, link}` the teammate writes during a turn to tell the user an action
//! is done (a server started, its address) shows as a card of its own — in the task's page and in the chat, apart from
//! the answer, its link clickable. The witness in its own file.

use super::chat::ChatModel;
use super::chat_qui_code::{depot_inscrit, hote};
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::json;
use std::sync::Arc;

fn opens_the_task() -> ChatModel {
    Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        Ok(Arc::new(CallbackLlm::new("faux-modele", 8192, move |turns, opts, sink| {
            let offered = opts.tools.iter().any(|t| t.name == "open_code_task");
            if !offered || turns.last().is_some_and(|t| t.role == "tool") {
                return MockLlm::new("C'est parti dans la tâche.").generate(turns, opts, sink);
            }
            MockLlm::new("").with_tool_calls(vec![("open_code_task", "{}")]).generate(turns, opts, sink)
        })))
    })
}

/// **A notice shows as a card with its link, in the task's page and in the chat**, while the task still runs.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn a_notice_shows_as_a_card_with_its_link_in_the_task_and_in_the_chat() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("a_notice_shows_as_a_card_with_its_link_in_the_task_and_in_the_chat") else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let (_repository, manifest) = depot_inscrit(d.path(), true);
    let host = Arc::new(hote(d.path(), opens_the_task()));
    host.se_connaitre();
    let h = host.hosted(&manifest).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    let id = h.id.clone();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let served = host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(served, Some("j".to_string())));
    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    n.aller(&format!("{base}/ide/code/{id}/chat"), "document.querySelector('#send') && !document.querySelector('#send').disabled");
    n.evaluer("document.querySelector('#message').value = 'Lance-moi la page.'; document.querySelector('#send').click()");
    n.attendre(&format!("location.pathname.startsWith('/ide/code/{id}/taches/')"), "the page goes to the task");
    let task = n.evaluer("decodeURIComponent(location.pathname.split('/').pop())").as_str().unwrap_or_default().to_string();
    // The teammate's notice, as it writes it during its turn.
    let files = host.teammate_files(&id, &task).expect("the task's files");
    files.append_with("teammate", "notice", None, "le serveur répond", &json!({ "link": "http://localhost:5173/" })).unwrap();

    let card = "document.querySelector('.notice-card')";
    n.aller(&format!("{base}/ide/code/{id}/taches/{task}"), &format!("!!{card}"));
    assert!(n.evaluer(&format!("{card}.innerText")).as_str().unwrap_or_default().contains("le serveur répond"), "the notice's text in the task's page");
    assert_eq!(n.evaluer(&format!("{card}.querySelector('a[href=\"http://localhost:5173/\"]') !== null")), json!(true), "its link, clickable, in the task's page");

    n.aller(&format!("{base}/ide/code/{id}/chat"), "!!document.querySelector('.moved-to-task')");
    n.attendre("!!document.querySelector('.task-report .notice-card a[href=\"http://localhost:5173/\"]')", "the notice's card and its link in the chat");
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
