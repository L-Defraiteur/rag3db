//! **The page counts the wait for the model** (2 December 2026: a first call to DeepSeek took 3 min 30 s and the task's
//! page said nothing). While the step's call has not answered, the page shows « en attente du modèle <name> », the
//! seconds that advance, then « réponse lente du fournisseur » past the table's threshold (2 s here); once the model
//! answers, the wait is gone. The witness in its own file.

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
fn the_task_page_counts_the_wait_for_the_model_and_says_when_it_is_slow() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("the_task_page_counts_the_wait_for_the_model_and_says_when_it_is_slow") else {
        return;
    };
    let release = Arc::new(AtomicBool::new(false));
    let model: ChatModel = {
        let release = release.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let release = release.clone();
            Ok(Arc::new(CallbackLlm::new("faux-lent", 16384, move |turns, opts, sink| {
                let since = turns.iter().rposition(|t| t.role == "user").unwrap_or(0);
                if turns[since..].iter().all(|t| t.role != "tool") {
                    // A slow provider: the first call answers once the witness has seen the page count.
                    let fin = Instant::now() + Duration::from_secs(60);
                    while !release.load(Ordering::SeqCst) && Instant::now() < fin {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                }
                MockLlm::new("Bonjour.")
                    .with_context_len(16384)
                    .with_tool_calls(vec![("step_done", &json!({ "item": "", "succeeded": true, "done": "dit bonjour", "remaining": "" }).to_string())])
                    .generate(turns, opts, sink)
            })))
        })
    };
    let mut table = crate::daemon_host::thread_progress::table();
    table["progress"]["slow_after_s"] = json!(2);
    let d = tempfile::tempdir().unwrap();
    let (_repository, manifest) = depot_inscrit(d.path(), true);
    let host = Arc::new(hote(d.path(), model).with_thread_table(table));
    host.se_connaitre();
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
    n.attendre(
        "(document.querySelector('[data-progress=\"waiting\"]')?.innerText ?? '').includes('en attente du modèle faux-lent')",
        "the page says it waits for the model",
    );
    let first = n.evaluer("Number(document.querySelector('[data-progress=\"waiting\"] [data-waited]')?.dataset.waited ?? -1)").as_i64().unwrap_or(-1);
    assert!(first >= 0, "the seconds of the wait: {first}");
    n.attendre(
        &format!("Number(document.querySelector('[data-progress=\"waiting\"] [data-waited]')?.dataset.waited ?? -1) > {first}"),
        "the seconds of the wait advance",
    );
    n.attendre(
        "(document.querySelector('[data-progress=\"waiting\"] [data-slow]')?.innerText ?? '').includes('réponse lente du fournisseur')",
        "past the threshold, the page says the provider is slow",
    );
    release.store(true, Ordering::SeqCst);
    n.attendre("!document.querySelector('[data-progress=\"waiting\"]') && !!document.querySelector('[data-conclusion]')", "the model answered: the wait is gone, the step concluded");
    assert!(n.erreurs.is_empty(), "erreurs à la console : {:#?}", n.erreurs);
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
