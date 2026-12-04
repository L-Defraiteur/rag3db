//! Real task receipt and real model-boundary capture; no hint injection by the judge.
//! Probe in the judge establishes the input prerequisite, not a production probe call.
use super::super::*;
use crate::llm::{CallbackLlm, Llm, LlmError};
use base64::Engine;
use serde_json::{json, Value};
use std::sync::{mpsc, Arc};
use std::time::Duration;

struct Cleanup { host:Arc<DaemonHost>, parent:String, task:String }
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = self.host.post_to_teammate(&self.parent,&self.task,"fixture","stop",None,"fixture cleanup",&json!({}));
        self.host.shutdown();
    }
}
fn save(name:&str,value:&Value) {
    let root=std::path::PathBuf::from(std::env::var("RAG3WEAVER_ARRIVAL_HINT_PROOF").expect("external proof root"));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(name),serde_json::to_vec_pretty(value).unwrap()).unwrap();
}
#[test]
fn a_received_xlsx_has_an_indication_in_the_actual_generation_context() {
    let d=tempfile::tempdir().unwrap();
    let (_,manifest)=super::super::chat_qui_code::depot_inscrit(d.path(),false);
    let (tx,rx)=mpsc::channel::<Value>();
    let chat: super::super::chat::ChatModel=Arc::new(move |_| {
        let tx=tx.clone();
        Ok(Arc::new(CallbackLlm::new("scripted-arrival-capture",32768,move |turns,opts,_sink| {
            // Exactly what the real Agent forwarded. No appended notice or fabricated tool answer.
            let tools=opts.tools.iter().map(|d|json!({"name":d.name,"description":d.description,"parameters":d.parameters})).collect::<Vec<_>>();
            let snapshot=json!({"turns":turns,"tools":tools,"tool_choice":format!("{:?}",opts.tool_choice)});
            let _=tx.send(snapshot);
            Err(LlmError::Model("scripted_capture_stop: no provider or business completion".into()))
        })) as Arc<dyn Llm>)
    });
    let host=Arc::new(super::super::chat_qui_code::hote(d.path(),chat)
        .with_task_attachment_reception(4096).unwrap()
        .with_modele_nomme(Arc::new(|_|Err("named/scout models not available in this fixture".into())))
        .with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h=host.hosted(&manifest).unwrap();
    let _cleanup=Cleanup{host:host.clone(),parent:h.id.clone(),task:"arrival-format-context".into()};
    let bytes=include_bytes!("../../tests/fixtures/attachment-reception/synthetic.xlsx");
    let posted=host.post_to_teammate(&h.id,"arrival-format-context","lucie","request",None,
        "Observe la pièce jointe et indique les possibilités accessibles.",
        &json!({"by":{"kind":"human","client":"fixture"},"attachments":[{"name":"piece.xlsx","mime":"application/octet-stream","data_base64":base64::engine::general_purpose::STANDARD.encode(bytes)}]}));
    save("reception-before-assert.json",&json!({"response":format!("{posted:?}")}));
    let posted=posted.expect("actual request reception");
    save("receipt.json",&posted);
    let reference=&posted["line"]["attachments"][0];
    let t=host.tache(&h.id,"arrival-format-context").expect("actual task");
    let workspace=&t.workspace.as_ref().expect("actual workspace").racine;
    let files=host.teammate_files(&h.id,"arrival-format-context").unwrap();
    // Fixture owner reopens its already-created store, not a new disk bypass in product advice.
    let store=super::super::attachment_private_store::Store::open(&files,workspace,4096).unwrap();
    let source=store.load(reference["handle"].as_str().expect("host reference")).expect("existing scope/version guard");
    let probed=docparsers::format_probe::probe_format(&mut std::io::Cursor::new(&source),Default::default());
    save("source-and-probe.json",&json!({"workspace":workspace,"reference":reference,"resolved_bytes":source.len(),"sha256":crate::document_views::sha256_hex(&source),"probe":format!("{probed:?}")}));
    assert_eq!(source.as_slice(),bytes);
    assert_eq!(reference["sha256"],crate::document_views::sha256_hex(&source));
    assert!(matches!(probed,Ok(docparsers::format_probe::FormatProbe::XlsxContainer{..})),"{probed:?}");
    let captured=rx.recv_timeout(Duration::from_secs(60));
    save("capture-status-before-assert.json",&json!({"received":captured.is_ok(),"mailbox":files.mailbox()}));
    let captured=captured.expect("actual generation, no synthetic frontier message substituted");
    save("actual-generation.json",&captured);
    let context=captured["turns"].as_array().unwrap().iter().filter_map(|t|t["content"].as_str()).collect::<Vec<_>>().join("\n");
    assert!(context.contains(reference["path"].as_str().unwrap()),"received path must reach the real turn");
    assert!(captured["tools"].as_array().unwrap().iter().any(|d|d["name"]=="backend_templates"),"public discovery prerequisite: {captured}");
    assert!(context.contains("Conteneur XLSX reconnu"),"actual generation has no verified-format advice; capture saved before assertion");
}
