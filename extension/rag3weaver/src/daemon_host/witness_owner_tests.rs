//! The witness owns its host; a short-lived caller of start_teammate must not acquire its shutdown.
use super::*;
use crate::llm::{MockLlm, StringSink, Turn};
use std::time::{Duration, Instant};

fn owned(dir: &std::path::Path) -> Arc<DaemonHost> {
    let model: chat::ChatModel =
        Arc::new(|_: &crate::backend::PreparedBackend| Err("no backend model is connected".into()));
    let host = Arc::new(chat_qui_code::hote(dir, model).with_runs_root(dir.join("runs")));
    host.se_connaitre();
    host
}

fn transient_starter(host: Arc<DaemonHost>) {
    std::thread::spawn(move || {
        // Same entry as a repository chat handing off to its task, without opening a native backend.
        assert!(host.start_teammate("missing-backend", "missing-task"));
    })
    .join()
    .unwrap();
}

#[test]
fn a_transient_starter_does_not_close_the_witnesss_host() {
    let dir = tempfile::tempdir().unwrap();
    let host = owned(dir.path());
    transient_starter(host.clone());
    assert!(
        !host.shut_down.load(std::sync::atomic::Ordering::SeqCst),
        "the witness still owns and uses this host"
    );
}

#[test]
fn an_agent_after_a_transient_starter_keeps_its_beginning_and_end_in_the_journal() {
    let dir = tempfile::tempdir().unwrap();
    let host = owned(dir.path());
    let bus = crate::events::EventBus::new(64);
    host.journal.suivre("probe", &bus);
    transient_starter(host.clone());
    // Chat additions take the direct path; agent events must still take the bus path.
    host.journal.ajouter(
        "probe",
        "owner-probe",
        serde_json::from_value(serde_json::json!({"tours":[{"role":"user","content":"probe"}]}))
            .unwrap(),
    );
    let model = MockLlm::new("done");
    let tools = crate::agent::CallbackToolBox::new(vec![], |_| panic!("no tool is called"));
    crate::agent::Agent::new(&model, &tools)
        .with_events(bus)
        .with_run_id("owner-probe")
        .run(&mut vec![Turn::user("probe")], &mut StringSink::default())
        .unwrap();
    let until = Instant::now() + Duration::from_secs(2);
    let saved = loop {
        if let Some(saved) = host.journal.lire("probe", "owner-probe") {
            break Some(saved);
        }
        if Instant::now() >= until {
            break None;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(
        saved.is_some(),
        "chat additions alone must not stay pending when the real agent emitted its beginning/end"
    );
    let saved = saved.unwrap();
    assert_eq!(saved["debut"]["kind"], "RunStarted", "{saved}");
    assert_eq!(saved["fin"]["kind"], "RunFinished", "{saved}");
}
