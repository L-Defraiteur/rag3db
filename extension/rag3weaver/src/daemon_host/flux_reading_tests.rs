//! **A page and its host say what each saw of the stream** (banc's ticket of 5 December 2026: four browser witnesses
//! red under load — a stream « ouvert » never, a token lost, a task's conclusion published and never shown — and
//! nothing on either side said where the events went). The host publishes three events; the page's reading
//! (`window.__ide.fluxReleve()`) has them, by the shared worker, with their numbers, and the host's reading
//! (`GET /ide/flux/releve`) says the last number it published and the window listening. The witness in its own file.

use super::chat::ChatModel;
use super::chat_qui_code::hote;
use crate::llm::{Llm, MockLlm};
use serde_json::{json, Value};
use std::sync::Arc;

#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn a_page_and_its_host_say_what_each_saw_of_the_stream() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("a_page_and_its_host_say_what_each_saw_of_the_stream") else {
        return;
    };
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Ok(Arc::new(MockLlm::new("ok"))) });
    let d = tempfile::tempdir().unwrap();
    let host = Arc::new(hote(d.path(), model));
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let served = host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(served, Some("j".to_string())));

    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    n.attendre("window.__ide?.flux?.readyState === 1", "the page's stream is open");
    let ids: Vec<u64> = (0..3)
        .map(|i| {
            host.ide_flux().publier("files", "*", json!({ "kind": "FileChanged", "path": format!("temoin-{i}.rs") }));
            host.ide_flux().releve()["dernier_publie"].as_u64().unwrap_or(0)
        })
        .collect();
    let attendus = serde_json::to_string(&ids).unwrap();
    // The reading is a promise (the worker answers by its port): `attendre` takes a promise for true, so the wait is
    // a bounded loop on `evaluer`, which awaits it (banc's pass of 5 December 2026 read the page between two of them).
    let fin = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let page: Value = loop {
        let r = n.evaluer("window.__ide.fluxReleve()");
        let vus: Vec<u64> = r["page"]["recus"].as_array().map(|a| a.iter().filter_map(|e| e["id"].as_u64()).collect()).unwrap_or_default();
        if ids.iter().all(|i| vus.contains(i)) {
            break r;
        }
        assert!(std::time::Instant::now() < fin, "the page's reading never had the three events {attendus}: {r}");
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    assert_eq!(page["page"]["voie"], "worker", "the shared worker carries the stream: {page}");
    assert!(page["page"]["statuts"].as_array().is_some_and(|s| s.iter().any(|x| x["statut"] == "ouvert" && x["at_ms"].is_u64())), "the page's statuses, dated: {page}");
    let recu = page["page"]["recus"].as_array().and_then(|a| a.iter().find(|e| e["id"] == ids[2])).cloned().unwrap_or(Value::Null);
    assert!(recu["sujet"] == "files" && recu["kind"] == "FileChanged" && recu["recu_ms"].is_u64(), "an event as the page received it: {page}");
    let worker = &page["worker"];
    assert!(worker["recus"].as_array().is_some_and(|a| ids.iter().all(|i| a.iter().any(|e| e["id"] == *i))), "the worker's own ring: {page}");
    assert!(worker["ouvertures"].as_u64().is_some_and(|o| o >= 1) && worker["dernier"] == ids[2].to_string(), "{page}");

    let (status, hote) = crate::daemon_host::tests::demander("GET", &format!("{base}/ide/flux/releve"), Some("j"));
    assert_eq!(status, 200, "{hote}");
    assert_eq!(hote["dernier_publie"], ids[2], "{hote}");
    assert!(hote["fenetres"].as_array().is_some_and(|f| f.iter().any(|w| w["navigateur"] == true && w["vivant"] == true && w["dernier"] == ids[2])), "the page's window, up to date: {hote}");
    assert_eq!(hote["abandons"]["file_pleine"], 0, "{hote}");

    assert!(n.erreurs.is_empty(), "erreurs à la console : {:#?}", n.erreurs);
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
