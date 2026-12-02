//! **A folded call says what it found** (2 December 2026: Lucie read a task whose `list_files` was cut at 200 of 336 files
//! three times, and nothing on the folded calls said so — the count lay in each call's folded detail). A call's head
//! shows the first summary line its tool declares (its text's first line that is not the host's « > » freshness line,
//! a json `summary` or `about`, or an error's message), without opening the detail. The witness in its own file.

use super::chat::ChatModel;
use super::chat_qui_code::{depot_inscrit, hote};
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::json;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn a_folded_call_shows_the_summary_its_tool_declares() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("a_folded_call_shows_the_summary_its_tool_declares") else {
        return;
    };
    // The teammate lists one file only (a listing cut short: the small repository holds two), then ends.
    let model: ChatModel = Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        Ok(Arc::new(CallbackLlm::new("faux-modele", 16384, move |turns, opts, sink| {
            let since = turns.iter().rposition(|t| t.role == "user").unwrap_or(0);
            if turns[since..].iter().all(|t| t.role != "tool") {
                return MockLlm::new("Je liste.").with_context_len(16384).with_tool_calls(vec![("list_files", &json!({ "limit": 1 }).to_string())]).generate(turns, opts, sink);
            }
            MockLlm::new("Listé.")
                .with_context_len(16384)
                .with_tool_calls(vec![("step_done", &json!({ "item": "", "succeeded": true, "done": "listé", "remaining": "" }).to_string())])
                .generate(turns, opts, sink)
        })))
    });
    let d = tempfile::tempdir().unwrap();
    let (_repository, manifest) = depot_inscrit(d.path(), true);
    let host = Arc::new(hote(d.path(), model));
    host.se_connaitre();
    let h = host.hosted(&manifest).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    let id = h.id.clone();
    host.post_to_teammate(&id, "t", "lucie", "request", None, "Liste les fichiers.", &json!({ "by": { "kind": "human", "client": "ide" } })).unwrap();
    let files = host.teammate_files(&id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    while !files.mailbox().iter().any(|l| l["kind"] == "ended") {
        assert!(Instant::now() < fin, "the task did not end in 60 s");
        std::thread::sleep(Duration::from_millis(50));
    }
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let served = host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(served, Some("j".to_string())));

    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    n.aller(&format!("{base}/ide/code/{id}/taches/t"), "!!document.querySelector('[data-item=\"tool\"][data-tool=\"list_files\"]')");
    let head = n.evaluer(
        "(() => { const d = document.querySelector('[data-item=\"tool\"][data-tool=\"list_files\"]'); return { open: d.open, head: d.querySelector('summary [data-tool-summary]')?.innerText ?? null }; })()",
    );
    assert_eq!(head["open"], json!(false), "the call stays folded: {head}");
    let said = head["head"].as_str().unwrap_or_default();
    assert!(said.contains("showing") && said.contains('1'), "the folded call's head says that the listing was cut, and where: {head}");
    assert!(!said.contains("**") && !said.starts_with('>'), "the summary is said, not its markdown nor the freshness line: {head}");
    assert!(n.erreurs.is_empty(), "erreurs à la console : {:#?}", n.erreurs);
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
