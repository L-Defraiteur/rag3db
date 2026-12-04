//! Receipt, final model context, advised tool and real anchored result in one turn.
#![cfg(all(feature="code", feature="rag3db-native",feature="openai-llm",target_os="linux"))]
use super::*;
use crate::daemon_host::DaemonHost;
use base64::Engine;
use std::sync::mpsc;
use std::time::Duration;
#[test]
fn a_received_workbook_is_advised_read_and_rendered_by_the_same_agent_turn() {
    assert!(crate::workspace_documents::available(), "trusted worker is prerequisite, no skipped reader");
    let d=tempfile::tempdir().unwrap();
    let (_,manifest)=depot_inscrit(d.path(),false);
    let (tx,rx)=mpsc::channel::<Value>();
    let state=Arc::new(Mutex::new(Vec::<Value>::new()));
    let capture=state.clone();
    let model:ChatModel=Arc::new(move |_| {
        let tx=tx.clone(); let capture=capture.clone();
        Ok(Arc::new(CallbackLlm::new("receipt-advice-reader-script",32768,move |turns,opts,sink| {
            let notice=turns.iter().rev().find(|t|t.metadata.as_ref().is_some_and(|m|m["kind"]=="attachment_format_hint"));
            let observation=notice.and_then(|t|t.content.split_once(": ")).and_then(|(_,v)|serde_json::from_str::<Value>(v).ok());
            let replies=turns.iter().filter(|t|t.role=="tool").map(|t|json!({"name":t.tool_name,"content":t.content})).collect::<Vec<_>>();
            let frame=json!({"observation":observation,"tools":opts.tools.iter().map(|t|json!({"name":t.name,"parameters":t.parameters})).collect::<Vec<_>>(),"replies":replies});
            capture.lock().unwrap().push(frame.clone());
            if replies.is_empty() {
                let a=&frame["observation"]["action"];
                if a["tool"]!="read_document" {
                    let _=tx.send(json!({"stage":"advice","frames":*capture.lock().unwrap()}));
                    return Err(crate::llm::LlmError::Model("script stops: no offered reader action in host advice".into()));
                }
                return answer(turns,opts,sink,"",vec![(a["tool"].as_str().unwrap().into(),a["arguments"].to_string())]);
            }
            if replies.len()==1 {
                return answer(turns,opts,sink,"",vec![("read_document".into(),json!({"path":"../outside/sentinel.xlsx"}).to_string())]);
            }
            let actual:Value=serde_json::from_str(replies[0]["content"].as_str().unwrap_or("")).unwrap_or(Value::Null);
            let visible=actual["result"]["segments"].to_string();
            let _=tx.send(json!({"stage":"rendered","frames":*capture.lock().unwrap(),"visible":visible,"reader":actual,"outside":replies[1]}));
            MockLlm::new(&visible).generate(turns,opts,sink)
        })) as Arc<dyn Llm>)
    });
    let host=Arc::new(hote(d.path(),model).with_task_attachment_reception(4096).unwrap()
        .with_modele_nomme(Arc::new(|_|Err("no named model in fixture".into())))
        .with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    struct Cleanup(Arc<DaemonHost>); impl Drop for Cleanup {fn drop(&mut self){self.0.shutdown();}}
    let _cleanup=Cleanup(host.clone());
    host.se_connaitre();
    let h=host.hosted(&manifest).unwrap();
    let bytes=include_bytes!("../../../tests/fixtures/attachment-reception/synthetic.xlsx");
    let receipt=host.post_to_teammate(&h.id,"arrival-reader","lucie","request",None,
        "Lis la pièce reçue avec les capacités réellement proposées et montre les valeurs avec leurs repères.",
        &json!({"by":{"kind":"human","client":"fixture"},"attachments":[{"name":"piece.xlsx","mime":"application/octet-stream","data_base64":base64::engine::general_purpose::STANDARD.encode(bytes)}]})).unwrap();
    let observed=rx.recv_timeout(Duration::from_secs(60)).expect("real generation completes scripted observation");
    // Wait for the real host to publish the assistant answer, not merely the callback to prepare it.
    let task=host.tache(&h.id,"arrival-reader").unwrap();
    let end=std::time::Instant::now()+Duration::from_secs(30);
    let visible_turns=loop {
        let state=host.chat_state(&task.id).unwrap();
        let turns=state["turns"].as_array().cloned().unwrap_or_default();
        if observed["stage"]!="rendered" || turns.iter().any(|t|t["role"]=="assistant" && t["content"]==observed["visible"]) { break turns; }
        assert!(std::time::Instant::now()<end,"actual visible assistant answer not published: {state}");
        std::thread::sleep(Duration::from_millis(20));
    };
    let files=host.teammate_files(&h.id,"arrival-reader").unwrap();
    let public_thread=crate::daemon_host::thread_view::compose(&crate::daemon_host::thread_progress::table(),&files.mailbox(),&visible_turns,"conversation");
    let proof=json!({"receipt":receipt,"observation":observed,"published_turns":visible_turns,"public_thread":public_thread});
    let path=std::env::var("ED_ARRIVAL_READER_PROOF").expect("private proof path");
    std::fs::write(path,serde_json::to_vec_pretty(&proof).unwrap()).unwrap();
    assert_eq!(observed["stage"],"rendered","advice does not lead to the actual workspace reader: {observed}");
    assert!(observed["reader"]["result"]["segments"].as_array().unwrap().iter().any(|s|
        s["text"]=="attachment-witness-only" && s["source"]["Cell"]["sheet"]=="Synthetic" && s["source"]["Cell"]["row"]==0 && s["source"]["Cell"]["col"]==0));
    assert!(observed["visible"].as_str().unwrap().contains("attachment-witness-only"));
    assert!(public_thread.to_string().contains("attachment-witness-only"),"real public thread lacks the reader value");
    assert!(public_thread.to_string().contains("Synthetic"),"real public thread lacks its cell anchor");
    let refusal=observed["outside"]["content"].as_str().unwrap();
    assert!(refusal.contains("outside")||refusal.contains("hors")||refusal.contains("file_access"),"scope refusal required: {refusal}");
}
