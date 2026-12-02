//! **A task's page hears its stream again after a silence** (2 December 2026: on the demo host, a task's page counted
//! « en attente du modèle … depuis 249 s » three minutes after its task had ended — its stream had gone mute without
//! closing, and nothing on the page saw it). The host beats every period (here 500 ms) as a line a page reads; the stream
//! goes mute without closing while the model answers; the page opens it again after two silent periods, reads the task
//! again, shows its conclusion and says « reconnecté ». The witness in its own file.

use super::chat::ChatModel;
use super::chat_qui_code::{depot_inscrit, hote};
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn a_task_page_hears_its_stream_again_after_it_went_mute() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("a_task_page_hears_its_stream_again_after_it_went_mute") else {
        return;
    };
    let release = Arc::new(AtomicBool::new(false));
    let model: ChatModel = {
        let release = release.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let release = release.clone();
            Ok(Arc::new(CallbackLlm::new("faux-lent", 16384, move |turns, opts, sink| {
                let fin = Instant::now() + Duration::from_secs(60);
                while !release.load(Ordering::SeqCst) && Instant::now() < fin {
                    std::thread::sleep(Duration::from_millis(20));
                }
                MockLlm::new("Bonjour.")
                    .with_context_len(16384)
                    .with_tool_calls(vec![("step_done", &json!({ "item": "", "succeeded": true, "done": "dit bonjour après le silence", "remaining": "" }).to_string())])
                    .generate(turns, opts, sink)
            })))
        })
    };
    let d = tempfile::tempdir().unwrap();
    let (_repository, manifest) = depot_inscrit(d.path(), true);
    let host = Arc::new(hote(d.path(), model));
    host.se_connaitre();
    host.ide_flux().regler_battement(Duration::from_millis(500));
    let h = host.hosted(&manifest).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    let id = h.id.clone();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let served = host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(served, Some("j".to_string())));
    host.post_to_teammate(&id, "t", "lucie", "request", None, "Dis bonjour.", &json!({ "by": { "kind": "human", "client": "ide" } })).unwrap();

    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    n.aller(&format!("{base}/ide/code/{id}/taches/t"), "!!document.querySelector('[data-task-thread]')");
    n.attendre("!!document.querySelector('[data-progress]')", "the page shows the step at work");
    // The stream goes mute without closing, then the model answers and the task ends.
    host.ide_flux().taire_les_abonnes();
    release.store(true, Ordering::SeqCst);
    let files = host.teammate_files(&id, "t").unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    while !files.mailbox().iter().any(|l| l["kind"] == "ended") {
        assert!(Instant::now() < fin, "the task did not end in 60 s");
        std::thread::sleep(Duration::from_millis(50));
    }
    n.attendre(
        "(document.querySelector('[data-conclusion-head]')?.innerText ?? '').includes('dit bonjour après le silence') && !document.querySelector('[data-progress]')",
        "the page heard its stream again and shows the task's conclusion",
    );
    n.attendre("!!document.querySelector('[data-reconnected]')", "the page says it reconnected");
    assert!(n.erreurs.is_empty(), "erreurs à la console : {:#?}", n.erreurs);
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
