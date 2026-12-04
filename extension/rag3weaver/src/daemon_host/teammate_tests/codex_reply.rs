//! Scripted review handoff, with the real mailbox, task and agent tool.
use super::*;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

const UUID: &str = "01a1b6af-70d1-7b93-a9aa-0811cba4fc62";
const KEY: &str = "codex:reviewer-test";
const VIEW: &str = "vue-revue-17";
const ANSWER: &str = "vue-revue-17 bien reçue";

#[test]
fn a_codex_request_gets_the_teammates_reply_in_the_same_thread() {
    // The production subscriber obtains its configuration from the environment.
    // Scope it to an isolated test process, even under the parallel test runner.
    if std::env::var_os("RUCHE_CODEX_REPLY_WITNESS_CHILD").is_none() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        std::fs::write(root.join("session_index.jsonl"), format!("{{\"id\":\"{UUID}\",\"thread_name\":\"reviewer-test\"}}\n")).unwrap();
        let bin = root.join("codex-test");
        std::fs::write(&bin, "#!/bin/sh\nset -eu\n[ \"$#\" = 5 ] && [ \"$1\" = queue ] && [ \"$2\" = --thread ] && [ \"$4\" = --message ] || exit 2\nprintf '%s\\n%s\\n' \"$3\" \"$5\" >> \"$CODEX_HOME/recues\"\n").unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700)).unwrap();
        let status = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("{}::a_codex_request_gets_the_teammates_reply_in_the_same_thread", module_path!().split_once("::").unwrap().1), "--nocapture"])
            .env("RUCHE_CODEX_REPLY_WITNESS_CHILD", "1").env("CODEX_HOME", root).env("RAG3WEAVER_CODEX_BIN", bin)
            .status().unwrap();
        assert!(status.success(), "isolated witness failed: {status}");
        assert!(root.join("executed").is_file(), "the child must execute its judge");
        return;
    }
    let codex = std::path::PathBuf::from(std::env::var_os("CODEX_HOME").unwrap());
    // Positive control: this receiver resolves, accepts queue, and records the text.
    let probe = crate::codex_threads::traiter(&json!({"id":"control:1","from":"host","to":KEY,"text":"fixture-ready"}), &codex, &crate::codex_threads::binaire(), std::time::Duration::from_secs(3)).unwrap();
    assert_eq!(probe["delivered"], true, "{probe}");
    let received = codex.join("recues");
    assert!(std::fs::read_to_string(&received).unwrap().starts_with(UUID));
    std::fs::remove_file(&received).unwrap();

    let d = tempfile::tempdir().unwrap();
    let (_repo, manifest) = depot_inscrit(d.path(), true);
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    m["teammate"] = json!({"pair":true});
    std::fs::write(&manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    for args in [vec!["add","-A"],vec!["commit","-qm","mode pair du témoin"]] {
        assert!(Command::new("git").args(args).current_dir(manifest.parent().unwrap()).status().unwrap().success());
    }
    let trace = Arc::new(Mutex::new(Vec::new()));
    let observations = trace.clone();
    let model: ChatModel = Arc::new(move |_| {
        let observations = observations.clone();
        Ok(Arc::new(CallbackLlm::new("local-script", 16384, move |turns, opts, sink| {
            let results = tool_results(turns);
            if results.is_empty() && last_user(turns).contains(VIEW) {
                observations.lock().unwrap().push(format!("offered={}", opts.tools.iter().any(|d| d.name == "send_to_session")));
                return answer(turns, opts, sink, "", calls(&[("send_to_session", json!({"to":KEY,"text":ANSWER}))]));
            }
            observations.lock().unwrap().extend(results);
            answer(turns, opts, sink, "Fin du témoin.", calls(&[("step_done",json!({"item":"","succeeded":true,"done":"essai terminé","remaining":""}))]))
        })))
    });
    let registry = super::super::pair::Registre { sessions:d.path().join("sessions"), socks:d.path().join("socks") };
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_pair_registry(registry));
    host.se_connaitre();
    host.servir_les_livraisons_codex();
    let h = host.hosted(&manifest).unwrap();
    host.with_backend(&h, |_| ()).unwrap();
    host.ouvrir_une_tache(&h.id, "review").unwrap();
    let files = host.teammate_files(&h.id, "review").unwrap();
    let request = host.post_to_teammate(&h.id, "review", KEY, "request", None, VIEW, &json!({"to":format!("teammate:{}", files.key),"by":{"kind":"agent"}})).unwrap();
    assert_eq!(request["started"], true, "{request}");
    let lines = attendre_dans(&files, "fin du tour scripté", &|ls| ls.iter().any(|l| l["kind"]=="ended"));
    assert!(trace.lock().unwrap().iter().any(|r| r == "offered=true"), "request and agent tool must reach the model: {:?}", trace.lock().unwrap());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while !received.exists() && std::time::Instant::now() < deadline { std::thread::sleep(std::time::Duration::from_millis(25)); }
    let queued = std::fs::read_to_string(received).unwrap_or_default();
    assert!(queued.starts_with(UUID) && queued.contains(ANSWER), "expected agent reply at Codex queue; actual={queued:?}; tool results={:?}", trace.lock().unwrap());
    assert_eq!(queued.lines().filter(|l| *l == UUID).count(), 1);
    assert!(lines.iter().any(|l| l["to"]==KEY && l["reply_to"]==request["line"]["id"] && l["text"]==ANSWER), "missing correlated answer");
    std::fs::write(codex.join("executed"), b"1").unwrap();
}
