//! **« Lancer » joins a file to the request** (the data demo, 2 December 2026: the client's export goes with the
//! request, for the team to build its backend from it). The home takes a file, shows it, and sends it with the
//! request; the host writes it in the task's folder under `pieces/` and the request says it. The witness in its file.

use super::chat::ChatModel;
use super::chat_qui_code::{depot_inscrit, hote};
use crate::llm::{Llm, MockLlm};
use serde_json::json;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn launch_joins_a_file_to_the_request_in_the_tasks_folder() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("launch_joins_a_file_to_the_request_in_the_tasks_folder") else {
        return;
    };
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Ok(Arc::new(MockLlm::new(""))) });
    let d = tempfile::tempdir().unwrap();
    let (_repository, manifest) = depot_inscrit(d.path(), true);
    let host = Arc::new(hote(d.path(), model));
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
    n.aller(&format!("{base}/ide/"), "!!document.querySelector('[data-attach-input]') && !!document.querySelector('[data-ask]')");
    n.evaluer(
        "(() => { const i = document.querySelector('[data-attach-input]'); const t = new DataTransfer(); \
         t.items.add(new File(['client;montant\\nA;12\\n'], 'export.csv', { type: 'text/csv' })); i.files = t.files; \
         i.dispatchEvent(new Event('change', { bubbles: true })); return true; })()",
    );
    n.attendre("!!document.querySelector('[data-pieces] [data-piece=\"export.csv\"]')", "the joined file shows before the launch");
    n.evaluer("(() => { const i = document.querySelector('[data-ask]'); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, 'Bâtis un backend de ces données'); i.dispatchEvent(new Event('input', { bubbles: true })); return true; })()");
    n.attendre("!document.querySelector('[data-launch]').disabled", "Lancer is ready");
    n.cliquer("[data-launch]");
    n.attendre("(document.querySelector('[data-launch-note]')?.innerText ?? '').includes('lancé')", "the request is launched");
    assert_eq!(n.evaluer("!!document.querySelector('[data-pieces]')"), json!(false), "the joined files are cleared once sent");

    let fin = Instant::now() + Duration::from_secs(30);
    let found = loop {
        let state = host.handle("GET", "/etat", None, &[]).1;
        let task = state["backends"].as_array().into_iter().flatten().find(|b| b["tache"]["parent"] == id.as_str()).and_then(|b| b["tache"]["nom"].as_str().map(str::to_string));
        if let Some(t) = task {
            let files = host.teammate_files(&id, &t).unwrap();
            if files.dir.join("pieces/export.csv").is_file() {
                break files;
            }
        }
        assert!(Instant::now() < fin, "the joined file in the task's folder, in 30 s: {state}");
        std::thread::sleep(Duration::from_millis(100));
    };
    assert_eq!(std::fs::read_to_string(found.dir.join("pieces/export.csv")).unwrap(), "client;montant\nA;12\n");
    let request = found.mailbox().into_iter().find(|l| l["kind"] == "request").expect("the request");
    assert!(request["text"].as_str().is_some_and(|t| t.contains("[pièce jointe : pieces/export.csv]")), "{request}");
    assert!(n.erreurs.is_empty(), "erreurs à la console : {:#?}", n.erreurs);
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
