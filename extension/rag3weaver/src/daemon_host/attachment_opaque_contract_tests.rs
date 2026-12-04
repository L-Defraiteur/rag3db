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
// Oracle only: observe the workspace captured from THIS task, never infer it from its state folder.
fn workspace_blob(workspace: Option<&std::path::Path>, relative: Option<&str>) -> Value {
    let Some(root) = workspace else {
        return json!({"error":"task workspace absent"});
    };
    let Some(relative) = relative else {
        return json!({"error":"receipt relative path absent"});
    };
    let path = std::path::Path::new(relative);
    if path.is_absolute()
        || path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return json!({"error":"unsafe receipt path","relative":relative});
    }
    let observed = (|| -> Result<Value, String> {
        let root = root.canonicalize().map_err(|e| e.to_string())?;
        let file = root.join(path).canonicalize().map_err(|e| e.to_string())?;
        if !file.starts_with(&root) || !file.is_file() {
            return Err("receipt path is not a workspace file".into());
        }
        let b = std::fs::read(&file).map_err(|e| e.to_string())?;
        Ok(
            json!({"workspace":root,"relative":relative,"canonical":file,"bytes":b.len(),"sha256":sha(&b),"data_base64":base64::engine::general_purpose::STANDARD.encode(&b)}),
        )
    })();
    observed.unwrap_or_else(|e| json!({"error":e,"workspace":root,"relative":relative}))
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
    let host = Arc::new(
        super::chat_qui_code::hote(d.path(), chat)
            .with_task_attachment_reception(4096)
            .unwrap(),
    );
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
    let workspace_before = task.workspace.as_ref().map(|w| w.racine.clone());
    let workspace = host
        .tache(&h.id, "opaque")
        .and_then(|t| t.workspace.map(|w| w.racine));
    let observed_blob = workspace_blob(
        workspace.as_deref(),
        result["result"]["line"]["attachments"][0]["path"].as_str(),
    );
    let proof = json!({"workspace_before":workspace_before,"workspace":workspace,"workspace_blob":observed_blob,"source": "oracle-only correction, runtime unchanged from 7efb068cd5", "base":base,"body":body,"http_status":status,"response":result,"mailbox":files.mailbox(),"other_mailbox":other.mailbox(),"before":before,"after":inventory(&files.dir),"input_bytes":bytes.len(),"input_sha256":sha(bytes),"factory_rejections":calls.load(Ordering::SeqCst),"no_model_instance":true,"scheduler":"test-owned occupied admission; no teammate thread","backend_reopen":"NON ATTEINT until occurrence acceptance","copy_and_import":"separate NON ATTEINT"});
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
    assert_eq!(observed_blob["relative"], item["path"], "{observed_blob}");
    assert_eq!(observed_blob["bytes"], bytes.len(), "{observed_blob}");
    assert_eq!(observed_blob["sha256"], sha(bytes), "{observed_blob}");
    let actual = base64::engine::general_purpose::STANDARD
        .decode(
            observed_blob["data_base64"]
                .as_str()
                .expect("observed workspace bytes"),
        )
        .unwrap();
    assert_eq!(actual, bytes, "received bytes in the actual task workspace");
    assert!(
        other.mailbox().iter().all(|l| l["attachments"].is_null()),
        "receipt must not be copied to another task"
    );
    let session = host.open_session("opaque-http-fixture", None, vec![], None);
    host.with_backend_id(&task.id, |_| ()).unwrap();
    let closed = host.close(Some(&session), &task.manifest);
    std::fs::write(
        dir.join("close-response.json"),
        serde_json::to_vec_pretty(&closed).unwrap(),
    )
    .unwrap();
    assert_eq!(closed["result"]["closed"], true, "{closed}");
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
    let reopened_workspace = host
        .tache(&h.id, "opaque")
        .and_then(|t| t.workspace.map(|w| w.racine));
    let reopened_blob = workspace_blob(
        reopened_workspace.as_deref(),
        receipt["attachments"][0]["path"].as_str(),
    );
    std::fs::write(dir.join("reopened.json"),serde_json::to_vec_pretty(&json!({"receipt":receipt,"workspace":reopened_workspace,"workspace_blob":reopened_blob,"state_files":inventory(&again.dir)})).unwrap()).unwrap();
    assert_eq!(
        reopened_workspace, workspace,
        "same captured task workspace after backend reopen"
    );
    assert_eq!(reopened_blob["relative"], item["path"], "{reopened_blob}");
    assert_eq!(reopened_blob["sha256"], sha(bytes), "{reopened_blob}");
    let reopened_bytes = base64::engine::general_purpose::STANDARD
        .decode(
            reopened_blob["data_base64"]
                .as_str()
                .expect("reopened workspace bytes"),
        )
        .unwrap();
    assert_eq!(
        reopened_bytes, bytes,
        "same opaque content after close/open"
    );
    host.close_session(&session);
}

#[test]
fn unconfigured_or_invalid_generic_reception_refuses_without_a_successful_receipt() {
    for enabled in [false, true] {
        let d = tempfile::tempdir().unwrap();
        let (_, m) = super::chat_qui_code::depot_inscrit(d.path(), false);
        let chat: super::chat::ChatModel = Arc::new(|_| Err("no model in refusal witness".into()));
        let owned = super::chat_qui_code::hote(d.path(), chat);
        let owned = if enabled {
            owned.with_task_attachment_reception(32).unwrap()
        } else {
            owned
        };
        let host = Arc::new(owned);
        host.se_connaitre();
        let b = host.hosted(&m).unwrap();
        host.with_backend(&b, |_| ()).unwrap();
        host.ouvrir_une_tache(&b.id, "refusal").unwrap();
        let files = host.teammate_files(&b.id, "refusal").unwrap();
        let t = host.tache(&b.id, "refusal").unwrap();
        let workspace = &t.workspace.as_ref().unwrap().racine;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        assert_ne!(listener.local_addr().unwrap().port(), 7991);
        let base = format!("http://{}", listener.local_addr().unwrap());
        let http = tiny_http::Server::from_listener(listener, None).unwrap();
        let hs = host.clone();
        let server = std::thread::spawn(move || {
            super::DaemonServer::new(http, 2).serve(hs, Some("j".into()))
        });
        let _cleanup = Cleanup {
            host: host.clone(),
            base: base.clone(),
            server: Some(server),
        };
        let valid = json!({"name":"x.bin","mime":"application/octet-stream","data_base64":"eA=="});
        let cases = if !enabled {
            vec![json!({"attachments":[valid.clone()]})]
        } else {
            vec![
                json!({"attachments":[{"name":"../outside","data_base64":"eA=="}]}),
                json!({"attachments":[{"name":"large.bin","data_base64":base64::engine::general_purpose::STANDARD.encode([1u8;33])}]}),
                json!({"attachments":[valid.clone()],"images":[{"name":"image.png","mime":"image/png","data_base64":"eA=="}]}),
                json!({"attachments":[valid.clone(),valid]}),
                json!({"attachments":[{"name":"invalid.bin","data_base64":"??"}]}),
                json!({"attachments":{"not":"a list"}}),
                json!({"attachments":[{"name":"foreign.bin","handle":"attachment:foreign"}]}),
            ]
        };
        let mut observations = Vec::new();
        for extra in cases {
            let mut body = json!({"backend":b.id,"task":"refusal","kind":"request","from":"ide","text":"Refusal witness only."});
            for (k, v) in extra.as_object().unwrap() {
                body[k] = v.clone();
            }
            let mut r = crate::daemon::agent_de_temoin()
                .post(format!("{base}/ide/teammate/mailbox"))
                .header("Cookie", "rag3weaver_ide=j")
                .header("content-type", "application/json")
                .send(body.to_string())
                .unwrap();
            let response: Value =
                serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap();
            observations.push(json!({"enabled":enabled,"body":body,"response":response,"mailbox":files.mailbox()}));
            let out = std::path::PathBuf::from(std::env::var("RAG3WEAVER_OPAQUE_PROOF").unwrap());
            std::fs::create_dir_all(&out).unwrap();
            std::fs::write(
                out.join(format!("refusals-{enabled}.json")),
                serde_json::to_vec_pretty(&observations).unwrap(),
            )
            .unwrap();
            assert_eq!(
                response["ok"], false,
                "must refuse before publication: {response}"
            );
            assert!(response["error"].as_str().is_some_and(|s| !s.is_empty()));
            assert!(
                files.mailbox().is_empty(),
                "refusal cannot publish an accepted request"
            );
            assert!(!workspace.join("pieces").exists());
            assert!(!files.dir.join("attachment-records-private").exists());
        }
    }
}
