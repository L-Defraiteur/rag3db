//! First executable contract of one opaque received file. No model or parser.
use super::*;
use base64::Engine;
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
struct Cleanup {
    host: Arc<DaemonHost>,
    base: String,
    server: Option<std::thread::JoinHandle<()>>,
}
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = super::tests::demander("POST", &format!("{}/arret", self.base), Some("j"));
        if let Some(t) = self.server.take() {
            let _ = t.join();
        }
        self.host
            .teammates
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clear();
        self.host.shutdown();
    }
}
fn sha(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(b))
}
fn inventory(root: &std::path::Path) -> Vec<Value> {
    fn walk(root: &std::path::Path, p: &std::path::Path, out: &mut Vec<Value>) {
        if let Ok(es) = std::fs::read_dir(p) {
            for e in es.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(root, &p, out)
                } else if p.is_file() {
                    let b = std::fs::read(&p).unwrap();
                    out.push(json!({"path":p.strip_prefix(root).unwrap().to_string_lossy(),"size":b.len(),"sha256":sha(&b)}));
                }
            }
        }
    }
    let mut v = vec![];
    walk(root, root, &mut v);
    v
}
#[test]
fn one_opaque_file_has_a_task_reference_and_exact_bytes_after_backend_reopen() {
    let d = tempfile::tempdir().unwrap();
    let (_, manifest) = super::chat_qui_code::depot_inscrit(d.path(), false);
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let chat: super::chat::ChatModel = Arc::new(move |_| {
        c.fetch_add(1, Ordering::SeqCst);
        Err("no model exists in opaque reception witness".into())
    });
    let host = Arc::new(super::chat_qui_code::hote(d.path(), chat));
    host.se_connaitre();
    let h = host.hosted(&manifest).unwrap();
    host.with_backend(&h, |_| ()).unwrap();
    host.ouvrir_une_tache(&h.id, "opaque").unwrap();
    host.ouvrir_une_tache(&h.id, "other").unwrap();
    let files = host.teammate_files(&h.id, "opaque").unwrap();
    let other = host.teammate_files(&h.id, "other").unwrap();
    let task = host.tache(&h.id, "opaque").unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    assert_ne!(listener.local_addr().unwrap().port(), 7991);
    let base = format!("http://{}", listener.local_addr().unwrap());
    let http = tiny_http::Server::from_listener(listener, None).unwrap();
    let hs = host.clone();
    let server =
        std::thread::spawn(move || super::DaemonServer::new(http, 2).serve(hs, Some("j".into())));
    let _cleanup = Cleanup {
        host: host.clone(),
        base: base.clone(),
        server: Some(server),
    };
    host.teammates
        .lock()
        .unwrap()
        .insert(format!("{}/opaque", h.id));
    let bytes = b"\x00\xffopaque attachment\r\n\x80exact bytes\x00";
    let body = json!({"backend":h.id,"task":"opaque","from":"ide","kind":"request","text":"Keep this opaque attachment; do not interpret it.","attachments":[{"name":"opaque.bin","mime":"application/octet-stream","data_base64":base64::engine::general_purpose::STANDARD.encode(bytes)}]});
    let before = inventory(&files.dir);
    let mut response = crate::daemon::agent_de_temoin()
        .post(format!("{base}/ide/teammate/mailbox"))
        .header("Cookie", "rag3weaver_ide=j")
        .header("content-type", "application/json")
        .send(body.to_string())
        .unwrap();
    let status = response.status().as_u16();
    let raw = response.body_mut().read_to_string().unwrap();
    let result: Value = serde_json::from_str(&raw).unwrap();
    let proof = json!({"source": "published test before correction", "base":base,"body":body,"http_status":status,"response":result,"mailbox":files.mailbox(),"other_mailbox":other.mailbox(),"before":before,"after":inventory(&files.dir),"input_bytes":bytes.len(),"input_sha256":sha(bytes),"factory_rejections":calls.load(Ordering::SeqCst),"no_model_instance":true,"scheduler":"test-owned occupied admission; no teammate thread","backend_reopen":"NON ATTEINT until occurrence acceptance","copy_and_import":"separate NON ATTEINT"});
    let dir = std::path::PathBuf::from(
        std::env::var("RAG3WEAVER_OPAQUE_PROOF").expect("external proof directory"),
    );
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("first-response.json"),
        serde_json::to_vec_pretty(&proof).unwrap(),
    )
    .unwrap();
    assert_eq!(
        calls.load(Ordering::SeqCst),
        0,
        "no model factory/generation/scout needed"
    );
    assert_eq!(status, 200);
    assert_eq!(
        result["ok"], true,
        "fixture reaches actual mailbox route: {proof}"
    );
    let refs=result["result"]["line"]["attachments"].as_array().expect("accepted request must return received occurrence references; evidence saved before assertion");
    assert_eq!(refs.len(), 1);
    let item = &refs[0];
    let handle = item["handle"].as_str().expect("opaque handle");
    assert!(
        handle.starts_with("attachment:") && !handle.contains('/') && !handle.contains('\\'),
        "reference is not an absolute storage path"
    );
    assert_eq!(item["bytes"], bytes.len());
    assert_eq!(item["sha256"], sha(bytes));
    assert!(
        inventory(&files.dir)
            .iter()
            .any(|f| f["sha256"] == sha(bytes)
                && f["path"].as_str().unwrap().starts_with("attachments/")),
        "received exact bytes persisted under task attachment store"
    );
    assert!(
        other.mailbox().iter().all(|l| l["attachments"].is_null()),
        "receipt must not be copied to another task"
    );
    let closed = host.close(None, &task.manifest);
    assert_eq!(closed["closed"], true, "{closed}");
    host.with_backend_id(&task.id, |_| ()).unwrap();
    let again = host.teammate_files(&h.id, "opaque").unwrap();
    let receipt = again
        .mailbox()
        .into_iter()
        .find(|l| l["id"] == result["result"]["line"]["id"])
        .unwrap();
    assert_eq!(
        receipt["attachments"],
        result["result"]["line"]["attachments"]
    );
    assert!(inventory(&again.dir)
        .iter()
        .any(|f| f["sha256"] == sha(bytes)
            && f["path"].as_str().unwrap().starts_with("attachments/")));
    std::fs::write(
        dir.join("reopened.json"),
        serde_json::to_vec_pretty(&json!({"receipt":receipt,"files":inventory(&again.dir)}))
            .unwrap(),
    )
    .unwrap();
}
