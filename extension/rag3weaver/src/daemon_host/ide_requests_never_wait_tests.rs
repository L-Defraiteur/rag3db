//! The witness of the lot `ide-requests-never-wait` (29 November 2026, the ticket « la page des tâches reste vide sous
//! la charge de la suite navigateur »): a page's files never wait behind a long request — a chat turn holds its request
//! until the turn ends, and a host with few workers left a new window without its script.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::atelier_avec;
use crate::daemon_host::chat::ChatModel;
use crate::llm::{CallbackLlm, Finish, GenOptions, Llm, TokenSink, Turn, Usage};

/// **The IDE's script is served while a chat turn runs, on a host with a single worker**: the turn's model sleeps 10 s;
/// `/ide/app.js`, asked meanwhile, answers within 3 s.
#[test]
fn the_ides_script_is_served_while_a_chat_turn_runs_on_a_one_worker_host() {
    let d = tempfile::tempdir().unwrap();
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        Ok(Arc::new(CallbackLlm::new("slow", 100_000, |_: &[Turn], _: &GenOptions, sink: &mut dyn TokenSink| {
            std::thread::sleep(Duration::from_secs(10));
            sink.on_token("ok");
            sink.on_finish(&Finish::eos());
            Ok((Finish::eos(), Usage::default()))
        })))
    });
    let a = atelier_avec(d.path(), model);
    let id = a.h.id.clone();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let root = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = a.host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 1).serve(host, Some("j".to_string())));

    let turn = {
        let root = root.clone();
        std::thread::spawn(move || {
            crate::daemon::agent_with_timeout(Duration::from_secs(60))
                .post(format!("{root}/ide/chat"))
                .header("Cookie", "rag3weaver_ide=j")
                .header("content-type", "application/json")
                .send(json!({ "backend": id, "message": "bonjour" }).to_string())
                .map(|_| ())
        })
    };
    std::thread::sleep(Duration::from_secs(1));
    let started = Instant::now();
    let script = crate::daemon::agent_with_timeout(Duration::from_secs(3)).get(format!("{root}/ide/app.js")).header("Cookie", "rag3weaver_ide=j").call();
    let waited = started.elapsed();
    assert!(script.is_ok() && waited < Duration::from_secs(3), "the script waited {waited:?} behind the turn: {:?}", script.err());

    turn.join().unwrap().expect("the turn ends");
    let (status, _) = super::tests::demander("POST", &format!("{root}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
