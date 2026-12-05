//! **A wait that expires says what each side saw of the stream** (5 December 2026, the ticket
//! `2026-12-05-le-flux-de-l-ide-s-ouvre-tard-et-perd-des-evenements-sous-charge`: four browser witnesses red at random
//! under load, and nothing said where the stream's events went). The witnesses' driver reads, from the page, the page's
//! reading of the stream (`window.__ide.fluxReleve()`) and the host's (`GET /ide/flux/releve`); a wait that expires
//! writes them whole to the pass's journal and carries their head in its message. A reading that does not come — a
//! page or a host that does not serve it, a worker that does not answer — is said, never a second panic. A wait's
//! condition that gives a promise is awaited, never read as true. The witness in its own file.

use super::chat::ChatModel;
use super::chat_qui_code::hote;
use crate::llm::{Llm, MockLlm};
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn a_wait_that_expires_says_what_each_side_saw_of_the_stream() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("a_wait_that_expires_says_what_each_side_saw_of_the_stream") else {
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
    host.ide_flux().publier("files", "*", json!({ "kind": "FileChanged", "path": "temoin.rs" }));
    let last = host.ide_flux().releve()["dernier_publie"].as_u64().unwrap();
    n.attendre(
        &format!("(async () => ((await window.__ide.fluxReleve())?.page?.recus ?? []).some((e) => Number(e.id) === {last}))()"),
        "the page received the event",
    );

    // The reading, as the driver takes it: both sides, the event in the page's, the number in the host's.
    let reading = n.flux_reading();
    let v: serde_json::Value = serde_json::from_str(&reading).unwrap_or_else(|e| panic!("the reading as JSON ({e}): {reading}"));
    assert_eq!(v["page"]["page"]["voie"], "worker", "the page's side: {reading}");
    assert!(v["page"]["page"]["recus"].as_array().is_some_and(|a| a.iter().any(|e| e["id"] == last)), "the event the page received: {reading}");
    assert_eq!(v["hote"]["dernier_publie"], last, "the host's side, read from the page with its title: {reading}");

    // **A condition that gives a promise is awaited** (5 December 2026: `!!(promise)` is always true, and a wait on an
    // `async` condition passed at once, its witness reading the page too early): one that stays false expires.
    let awaited = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        n.attendre_borne("(async () => { await new Promise((r) => setTimeout(r, 300)); return false; })()", "an async condition that stays false", Duration::from_secs(2), Duration::from_secs(10));
    }));
    assert!(awaited.is_err(), "an async condition that stays false makes the wait expire, never passes at once");

    // A wait that expires carries the reading in its message.
    let expired = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        n.attendre_borne("false", "a condition never true", Duration::from_secs(2), Duration::from_secs(10));
    }));
    let message = expired.err().and_then(|e| e.downcast_ref::<String>().cloned()).expect("the wait expires");
    assert!(message.contains("flux : ") && message.contains("\"voie\":\"worker\"") && message.contains("dernier_publie"), "the stream on both sides in the expired wait: {message}");

    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
