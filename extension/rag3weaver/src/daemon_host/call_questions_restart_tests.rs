//! A disposable host really exits, then a fresh process opens the same data.
//! No user service, model, network listener or continuation restored by a fake.
use std::path::Path;
use std::sync::Arc;
use serde_json::{json, Value};

const ASK: &str = "%% tool: ask_price\n%% description: asks how a price is written\n%% result: l.q\ngraph LR\n    q[\"AskNode(question='Le prix est-il TTC ou HT ?', choices=[\"TTC\", \"HT\"], within='30s')\"]\n    l[\"ListenNode(mode='all', timeout_s=40)\"]\n    q -->|run:channels| l\n";

struct CloseHost(Arc<super::DaemonHost>);
impl Drop for CloseHost {
    fn drop(&mut self) {
        for error in self.0.shutdown() { eprintln!("restart witness cleanup: {error}"); }
    }
}

fn put(host: &super::DaemonHost, session: &str, manifest: &Path) -> Value {
    host.handle("POST", "/call", Some(session), json!({"manifest": manifest, "name": "ask_price", "arguments": {}}).to_string().as_bytes()).1
}

fn answer(host: &super::DaemonHost, session: &str, handle: &str, value: &str) -> Value {
    host.handle("POST", "/questions/answer", Some(session), json!({"handle": handle, "answer": value}).to_string().as_bytes()).1
}

fn stage(root: &Path, phase: &str, scenario: &str) {
    let record = root.join("issued-question.json");
    if phase == "before" {
        let (host, manifest, session) = super::call_questions_tests::asking_host(root, &[("ask_price", ASK)]);
        let asked = put(&host, &session, &manifest);
        assert_eq!(asked["result"]["status"], "question", "{asked}");
        assert_eq!(host.background.alive().iter().filter(|e| e.kind == crate::dataflow::background::Kind::Question).count(), 1);
        let value = json!({"handle": asked["result"]["handle"], "manifest": manifest});
        let mut file = std::fs::File::create(record).unwrap();
        serde_json::to_writer(&mut file, &value).unwrap();
        file.sync_all().unwrap();
        // A genuine process loss while the question is open. The parent owns
        // and waits for this child; its private database is reopened next.
        std::process::exit(0);
    }
    assert_eq!(phase, "after");
    let issued: Value = serde_json::from_slice(&std::fs::read(record).unwrap()).unwrap();
    let manifest = std::path::PathBuf::from(issued["manifest"].as_str().unwrap());
    let old = issued["handle"].as_str().unwrap();
    let model: super::chat::ChatModel = Arc::new(|_| Err("no model in restart witness".into()));
    let host = Arc::new(super::chat_qui_code::hote(root, model).with_runs_root(root.join("runs")));
    let _close = CloseHost(host.clone());
    host.se_connaitre();
    let hosted = host.hosted(&manifest).unwrap();
    host.with_backend(&hosted, |_| ()).expect("the same backend reopens");
    let session = host.open_session("mcp", None, Vec::new(), None);
    assert!(host.background.alive().is_empty(), "the old run was NOT resumed");
    if scenario == "lost" {
        let lost = answer(&host, &session, old, "HT");
        assert_eq!(lost["ok"], false, "{lost}");
        assert_eq!(lost["error_kind"], "lost", "the missing wait is explicit: {lost}");
        assert_eq!(lost["resumed"], false, "no recovery is invented: {lost}");
        assert!(lost["error"].as_str().is_some_and(|e| e.contains(old)), "{lost}");
    } else {
        assert_eq!(scenario, "identity");
        let asked = put(&host, &session, &manifest);
        assert_eq!(asked["result"]["status"], "question", "{asked}");
        let fresh = asked["result"]["handle"].as_str().unwrap();
        // Always collect the new call before assertions, even on the old bug:
        // an old handle must not donate its answer to the new question.
        let stale = answer(&host, &session, old, "HT");
        let done = answer(&host, &session, fresh, "TTC");
        assert_ne!(fresh, old, "public identities must survive a process counter reset");
        assert_eq!(stale["ok"], false, "the stale answer cannot close the new question: {stale}");
        assert_eq!(done["ok"], true, "the new question remains answerable: {done}");
        assert_eq!(done["result"]["result"], "TTC", "only its own answer: {done}");
    }
    assert!(host.shutdown().is_empty(), "the disposable host closes");
}

fn restart(scenario: &str, test: &str) {
    if let Ok(phase) = std::env::var("RAG3WEAVER_QUESTION_RESTART_STAGE") {
        let root = std::env::var_os("RAG3WEAVER_QUESTION_RESTART_ROOT").expect("private witness root");
        stage(Path::new(&root), &phase, scenario);
        return;
    }
    let d = tempfile::tempdir().unwrap();
    for phase in ["before", "after"] {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test, "--nocapture", "--test-threads=1"])
            .env("RAG3WEAVER_QUESTION_RESTART_STAGE", phase)
            .env("RAG3WEAVER_QUESTION_RESTART_ROOT", d.path())
            .output().expect("own host process starts");
        assert!(output.status.success(), "{phase} host failed: {}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("running 1 test"), "the child must select the actual witness: {stdout}");
        assert!(d.path().join("issued-question.json").is_file(), "the first host really issued a question");
        if phase == "after" {
            assert!(stdout.contains("1 passed; 0 failed; 0 ignored"), "the reopened host exercised its assertions: {stdout}");
        }
    }
}

#[test]
fn a_restarted_host_reports_a_lost_question_without_resuming_it() {
    restart("lost", "daemon_host::call_questions_restart_tests::a_restarted_host_reports_a_lost_question_without_resuming_it");
}

#[test]
fn a_restarted_host_never_answers_a_new_question_with_an_old_handle() {
    restart("identity", "daemon_host::call_questions_restart_tests::a_restarted_host_never_answers_a_new_question_with_an_old_handle");
}
