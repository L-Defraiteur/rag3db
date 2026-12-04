//! The real IDE selector must deliver a non-image occurrence, preserving image reception.
//! No scheduler/model is exercised: test-owned occupied slots stop start_teammate at admission.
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
fn persisted(root: &std::path::Path) -> Value {
    fn walk(root: &std::path::Path, p: &std::path::Path, out: &mut Vec<Value>) {
        if let Ok(entries) = std::fs::read_dir(p) {
            for e in entries.flatten() {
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
    let mut out = Vec::new();
    walk(root, root, &mut out);
    json!(out)
}
fn sha(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "requires actual browser")]
fn a_png_then_a_workbook_selected_in_the_ide_reach_their_request_as_authorized_occurrences() {
    reception(None);
}
fn reception(only: Option<&str>) {
    use super::navigateur::{navigateur_ou_saut, Navigateur};
    let bin = navigateur_ou_saut("attachment_reception").expect("browser required");
    let d = tempfile::tempdir().unwrap();
    let (_, manifest) = super::chat_qui_code::depot_inscrit(d.path(), false);
    let ct = Arc::new(AtomicUsize::new(0));
    let counter = ct.clone();
    let chat: super::chat::ChatModel = Arc::new(move |_| {
        counter.fetch_add(1, Ordering::SeqCst);
        Err("no model factory admitted in reception witness".into())
    });
    let owned = super::chat_qui_code::hote(d.path(), chat);
    let owned = if only.is_none() {
        owned.with_task_attachment_reception(4096).unwrap()
    } else {
        owned
    };
    let host = Arc::new(owned);
    host.se_connaitre();
    let h = host.hosted(&manifest).unwrap();
    host.with_backend(&h, |_| ()).unwrap();
    for t in ["png-reception", "xlsx-reception", "txt-reception"] {
        host.ouvrir_une_tache(&h.id, t).unwrap();
    }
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
    let png=base64::engine::general_purpose::STANDARD.decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==").unwrap();
    let xlsx = include_bytes!("../../tests/fixtures/attachment-reception/synthetic.xlsx").to_vec();
    // Validate the synthetic fixture with the existing workbook parser, not by extension alone.
    let source = d.path().join("selected");
    std::fs::create_dir(&source).unwrap();
    let pp = source.join("witness.png");
    std::fs::write(&pp, &png).unwrap();
    let xp = source.join("synthetic.xlsx");
    std::fs::write(&xp, &xlsx).unwrap();
    let book = crate::documents::read_workbook(&xp).expect("valid synthetic XLSX");
    assert_eq!(book.sheets.len(), 1);
    assert!(!book.sheets[0].cells.is_empty());
    let mut n = Navigateur::lancer(&bin);
    n.aller(
        &format!("{base}/ide/entrer?jeton=j"),
        "location.pathname.startsWith('/ide/')",
    );
    let proofdir = std::path::PathBuf::from(
        std::env::var("RAG3WEAVER_ATTACHMENT_PROOF").expect("external proof directory"),
    );
    std::fs::create_dir_all(&proofdir).unwrap();
    let mut all = Vec::new();
    let tp = source.join("selected-note.txt");
    let tb = b"selected-note: available at the next turn\n".to_vec();
    std::fs::write(&tp, &tb).unwrap();
    let mut cases = vec![
        ("png-reception", pp, png),
        ("xlsx-reception", xp, xlsx),
        ("txt-reception", tp, tb),
    ];
    if let Some(format) = only {
        let (name, bytes): (&str, &[u8]) = match format {
            "txt" => (
                "synthetic.txt",
                include_bytes!("../../tests/fixtures/attachment-reception/matrix/synthetic.txt"),
            ),
            "md" => (
                "synthetic.md",
                include_bytes!("../../tests/fixtures/attachment-reception/matrix/synthetic.md"),
            ),
            "csv" => (
                "synthetic.csv",
                include_bytes!("../../tests/fixtures/attachment-reception/matrix/synthetic.csv"),
            ),
            "pdf" => (
                "synthetic.pdf",
                include_bytes!("../../tests/fixtures/attachment-reception/matrix/synthetic.pdf"),
            ),
            "docx" => (
                "synthetic.docx",
                include_bytes!("../../tests/fixtures/attachment-reception/matrix/synthetic.docx"),
            ),
            "odt" => (
                "synthetic.odt",
                include_bytes!("../../tests/fixtures/attachment-reception/matrix/synthetic.odt"),
            ),
            "pptx" => (
                "synthetic.pptx",
                include_bytes!("../../tests/fixtures/attachment-reception/matrix/synthetic.pptx"),
            ),
            "xlsm" => (
                "synthetic.xlsm",
                include_bytes!("../../tests/fixtures/attachment-reception/matrix/synthetic.xlsm"),
            ),
            "xls" => (
                "types.xls",
                include_bytes!("../../tests/fixtures/documents/types.xls"),
            ),
            "xlsb" => (
                "date.xlsb",
                include_bytes!("../../tests/fixtures/documents/date.xlsb"),
            ),
            "ods" => (
                "types.ods",
                include_bytes!("../../tests/fixtures/attachment-reception/matrix/types.ods"),
            ),
            _ => panic!("unknown fixture"),
        };
        let path = source.join(name);
        std::fs::write(&path, bytes).unwrap();
        if ["xlsm", "xls", "xlsb", "ods"].contains(&format) {
            let book = crate::documents::read_workbook(&path)
                .expect("valid project/synthetic workbook fixture");
            assert!(!book.sheets.is_empty());
            assert!(book.sheets.iter().any(|s| !s.cells.is_empty()));
        }
        cases = vec![("document-reception", path, bytes.to_vec())];
        host.ouvrir_une_tache(&h.id, "document-reception").unwrap();
    }
    for (task, path, bytes) in cases {
        n.aller(
            &format!("{base}/ide/code/{}/taches/{task}", h.id),
            "!!document.querySelector('[data-task-thread] [data-editor]')",
        );
        n.evaluer(r#"(() => {window.__attachmentRequests=[];window.__selectedFiles=[];document.addEventListener('change',e=>{if(e.target.matches('input[type=file]'))window.__selectedFiles.push([...e.target.files].map(f=>({name:f.name,type:f.type,size:f.size})));},true);const f=window.fetch;window.fetch=async function(input,init){const r=await f.call(this,input,init);if(String(input).endsWith('/ide/teammate/mailbox')&&init?.method==='POST'){window.__attachmentRequests.push({url:String(input),method:init.method,body:JSON.parse(init.body),status:r.status,response:await r.clone().json()});}return r;};return true;})()"#);
        let doc = n.commande("DOM.getDocument", json!({}));
        let node=n.commande("DOM.querySelector",json!({"nodeId":doc["root"]["nodeId"],"selector":"[data-task-thread] input[type=file]"}));
        n.commande(
            "DOM.setFileInputFiles",
            json!({"nodeId":node["nodeId"],"files":[path]}),
        );
        n.attendre(
            "document.querySelectorAll('[data-task-thread] [data-attached] li').length===1",
            "real file selector accepted one file",
        );
        let selection=n.evaluer("(() => {const e=document.querySelector('[data-task-thread] input[type=file]');return {files:window.__selectedFiles,attached:document.querySelector('[data-attached]').innerText};})()");
        n.evaluer("(() => {const e=document.querySelector('[data-task-thread] [data-editor]');e.focus();document.execCommand('insertText',false,'Reception witness only.');return true;})()");
        let before = persisted(&host.teammate_files(&h.id, task).unwrap().dir);
        // This is a reception-only fixture: occupy the scheduler slot AFTER UI state loaded.
        // No real teammate exists and no model/scout is allowed; the genuine HTTP route/receipt are unchanged.
        host.teammates
            .lock()
            .unwrap()
            .insert(format!("{}/{task}", h.id));
        n.evaluer("(() => {const b=[...document.querySelectorAll('[data-task-thread] button')].find(b=>b.textContent.trim()==='Envoyer');b.click();return true;})()");
        n.attendre(
            "window.__attachmentRequests.length===1",
            "actual mailbox response",
        );
        let observed = n.evaluer("window.__attachmentRequests[0]");
        let files = host.teammate_files(&h.id, task).unwrap();
        let mut proof = json!({"task":task,"base":base,"selection":selection,"observed":observed,"input_size":bytes.len(),"input_sha256":sha(&bytes),"mailbox":files.mailbox(),"persisted_before":before,"persisted":persisted(&files.dir),"format_case":only,"durable_copy":"not exercised: direct workspace reception requires no copy","dom":n.evaluer("document.querySelector('[data-task-thread]').innerText"),"factory_rejections":ct.load(Ordering::SeqCst),"model_instances":0,"model_generate_calls":0,"scheduler":"fixture-owned occupied admission slot, no running agent"});
        all.push(proof.clone());
        std::fs::write(
            proofdir.join(format!("{task}.json")),
            serde_json::to_vec_pretty(&proof).unwrap(),
        )
        .unwrap();
        std::fs::write(
            proofdir.join("requests.json"),
            serde_json::to_vec_pretty(&all).unwrap(),
        )
        .unwrap();
        let body = &observed["body"];
        assert_eq!(body["kind"], "request", "must use real request envelope");
        let sent = base64::engine::general_purpose::STANDARD
            .decode(
                body[if task == "png-reception" {
                    "images"
                } else {
                    "attachments"
                }][0]["data_base64"]
                    .as_str()
                    .expect("actual encoded body"),
            )
            .unwrap();
        assert_eq!(
            sent, bytes,
            "selected bytes reach the real HTTP body unchanged"
        );
        // The old source consults the refusing factory for chat_state metadata.
        // It returns Err before any Llm can exist; this is not a generate/scout call.
        if task == "png-reception" {
            assert_eq!(
                observed["response"]["ok"], true,
                "PNG compatibility: {proof}"
            );
            let req = files
                .mailbox()
                .into_iter()
                .find(|l| l["kind"] == "request")
                .unwrap();
            let saved = req["images"][0].as_str().unwrap();
            assert_eq!(std::fs::read(saved).unwrap(), bytes);
            host.teammates
                .lock()
                .unwrap()
                .remove(&format!("{}/{task}", h.id));
        } else if only.is_some() {
            // Known common defect mapped independently, not a green reception capability.
            assert_eq!(
                observed["response"]["ok"], false,
                "new acceptance divergence: {proof}"
            );
            let error = observed["response"]["error"]
                .as_str()
                .expect("exact refusal");
            assert!(
                error.contains("réception de fichiers joints non activée"),
                "unexplained new refusal: {proof}"
            );
            assert!(
                files.mailbox().iter().all(|l| l["kind"] != "request"),
                "refused attachment must not acquire an accepted request"
            );
            let after = persisted(&files.dir);
            assert!(
                files.mailbox().iter().all(|l| l["kind"] == "gate_level"),
                "unexplained new mailbox effect: {proof}"
            );
            assert!(
                after.as_array().unwrap().iter().all(|f| !f["path"]
                    .as_str()
                    .unwrap()
                    .starts_with("images/")
                    && f["sha256"] != sha(&bytes)),
                "unexpected attachment content persisted: {proof}"
            );
        } else {
            assert_eq!(observed["response"]["ok"],true,"a selected file must be accepted by the configured real route; evidence saved: {proof}");
            let receipt = &observed["response"]["result"]["line"];
            let reference = &receipt["attachments"][0];
            assert_eq!(reference["sha256"], sha(&bytes));
            assert_eq!(reference["bytes"], bytes.len());
            let path = reference["path"].as_str().expect("relative workspace path");
            assert!(!std::path::Path::new(path).is_absolute());
            let t = host.tache(&h.id, task).unwrap();
            let workspace = &t.workspace.as_ref().expect("real task workspace").racine;
            assert_eq!(std::fs::read(workspace.join(path)).unwrap(), bytes);
            let next = super::teammate::frontier_message(
                2,
                &files.mailbox(),
                &Default::default(),
                false,
                "",
                &[],
                &super::prompts::Texts::shipped(),
            );
            assert!(
                next.contains(path),
                "next turn uses the real mailbox context: {next}"
            );
            let session = host.open_session("attachment-selector-fixture", None, vec![], None);
            host.with_backend_id(&t.id, |_| ()).unwrap();
            let closed = host.close(Some(&session), &t.manifest);
            assert_eq!(closed["result"]["closed"], true, "{closed}");
            host.with_backend_id(&t.id, |_| ()).unwrap();
            assert_eq!(std::fs::read(workspace.join(path)).unwrap(), bytes);
            proof["next_turn_context"] = json!(next);
            proof["workspace"] = json!(workspace);
            proof["reopened_bytes_sha256"] =
                json!(sha(&std::fs::read(workspace.join(path)).unwrap()));
            if task == "txt-reception" {
                let tool = host
                    .with_backend_id(&t.id, |b| {
                        use crate::agent::ToolBox;
                        let backend = crate::backend_tools::BackendTools { backend: b };
                        let declared = crate::declare::DeclarationTools {
                            backend: b,
                            inner: &backend,
                        };
                        let tools = super::chat::OutilsDuChat::de(b, &declared, true);
                        assert!(tools.tool_defs().iter().any(|d| d.name == "read_file"));
                        tools.call(&crate::llm::ToolCall {
                            id: "read-received".into(),
                            name: "read_file".into(),
                            arguments: json!({"path":path,"format":"brut"}).to_string(),
                            provider_extra: None,
                            at_ms: None,
                        })
                    })
                    .unwrap();
                assert!(
                    tool.content
                        .contains("selected-note: available at the next turn"),
                    "{}",
                    tool.content
                );
                proof["real_file_tool_result"] = json!(tool.content);
            }
            host.close_session(&session);
            *all.last_mut().unwrap() = proof.clone();
            std::fs::write(
                proofdir.join(format!("{task}.json")),
                serde_json::to_vec_pretty(&proof).unwrap(),
            )
            .unwrap();
            std::fs::write(
                proofdir.join("requests.json"),
                serde_json::to_vec_pretty(&all).unwrap(),
            )
            .unwrap();
        }
    }
}

// Independent cases: stop the driver on the first new unexplained divergence.
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "requires actual browser")]
fn reception_matrix_txt() {
    reception(Some("txt"));
}
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "requires actual browser")]
fn reception_matrix_md() {
    reception(Some("md"));
}
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "requires actual browser")]
fn reception_matrix_csv() {
    reception(Some("csv"));
}
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "requires actual browser")]
fn reception_matrix_pdf() {
    reception(Some("pdf"));
}
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "requires actual browser")]
fn reception_matrix_docx() {
    reception(Some("docx"));
}
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "requires actual browser")]
fn reception_matrix_odt() {
    reception(Some("odt"));
}
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "requires actual browser")]
fn reception_matrix_pptx() {
    reception(Some("pptx"));
}
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "requires actual browser")]
fn reception_matrix_xlsm() {
    reception(Some("xlsm"));
}
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "requires actual browser")]
fn reception_matrix_xls() {
    reception(Some("xls"));
}
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "requires actual browser")]
fn reception_matrix_xlsb() {
    reception(Some("xlsb"));
}
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "requires actual browser")]
fn reception_matrix_ods() {
    reception(Some("ods"));
}
