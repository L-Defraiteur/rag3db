//! Bench observation is distinct from task completion and never changes model policy.
use super::teammate_tests::concession_two_agents as dealer;
use serde_json::{json,Value};

pub(super) fn take(fixture:&dealer::DealerFixture)->Value {
    let running_before=fixture.host.teammate_running(&fixture.parent_id,&fixture.task_name);
    let e=fixture.snapshot();
    let running=fixture.host.teammate_running(&fixture.parent_id,&fixture.task_name);
    let ended=e.mailbox.iter().any(|m|m.get("kind").and_then(Value::as_str)==Some("ended"));
    let terminal=!running_before && !running && ended;
    let mut deliverables=Vec::new();
    if terminal {
        // Read only safe textual files attested by the product's merge receipt.
        for m in &e.mailbox {
            if m.get("kind").and_then(Value::as_str)!=Some("merged") {continue;}
            let Some(root)=m.get("into").and_then(Value::as_str).and_then(|p|std::fs::canonicalize(p).ok()) else {continue;};
            for path in m.get("paths").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
                let relative=std::path::Path::new(path);
                if relative.components().any(|c|!matches!(c,std::path::Component::Normal(_)))
                    || relative.components().any(|c|c.as_os_str().to_string_lossy().starts_with('.'))
                    || !matches!(relative.extension().and_then(|x|x.to_str()),Some("md"|"txt"|"csv")) {continue;}
                let Ok(full)=root.join(relative).canonicalize() else {continue;};
                if !full.starts_with(&root) || !full.metadata().is_ok_and(|m|m.is_file()&&m.len()<=1_048_576) {continue;}
                if let Ok(content)=std::fs::read_to_string(&full) {
                    deliverables.push(json!({"path":path,"content":content,"source":"product_merge_receipt_readback"}));
                }
            }
        }
    }
    json!({"phase":if terminal {"final"} else {"provisional"},
        "terminal_attested":terminal,"running":running,"ended_receipt":ended,
        "chat_persistence":if e.transcript.get("not_started")==Some(&Value::Bool(true)){"pending"}else{"available"},
        "transcript":e.transcript,"mailbox":e.mailbox,"deliverables":deliverables})
}

#[test]
fn a_delayed_local_turn_keeps_early_observation_provisional_and_late_delivery_final() {
    use crate::llm::{CallbackLlm,Finish,ToolCall,Usage};
    use std::sync::{Arc,Condvar,Mutex,mpsc,atomic::{AtomicUsize,Ordering}};
    use std::time::{Duration,Instant};
    let proof=std::path::PathBuf::from(std::env::var_os("RAG3WEAVER_CONCESSION_PROOF").expect("private observation proof"));
    std::fs::create_dir_all(&proof).unwrap();
    let gate=Arc::new((Mutex::new(false),Condvar::new()));
    struct Release(Arc<(Mutex<bool>,Condvar)>);
    impl Drop for Release {fn drop(&mut self){*self.0.0.lock().unwrap()=true;self.0.1.notify_all();}}
    let (sender,receiver)=mpsc::sync_channel(1);
    let count=Arc::new(AtomicUsize::new(0));let root_count=count.clone();let root_gate=gate.clone();
    let mut fixture=dealer::prepare_complete_with_host(
        move |_,_|Arc::new(move |_|{
            let calls=root_count.clone();let gate=root_gate.clone();let sender=sender.clone();
            Ok(Arc::new(CallbackLlm::new("concession-orchestrator-double",32768,move |_,_,sink|{
                let index=calls.fetch_add(1,Ordering::SeqCst);
                if index==0 {
                    let _=sender.send(());
                    let mut released=gate.0.lock().unwrap();
                    while !*released {released=gate.1.wait(released).unwrap();}
                    let _=sink.on_token("Le rapport arrive après l'observation initiale.");
                    Ok((Finish::tool_call(vec![ToolCall::new("late-write","edit_file",json!({"path":"late-report.md","content":"# Rapport tardif\n\nRésultat local conservé.\n"}).to_string())]),Usage::default()))
                } else {
                    let _=sink.on_token("Rapport tardif livré et relu.");
                    Ok((Finish::tool_call(vec![ToolCall::new("late-done","step_done",json!({"item":"","done":"late-report.md livré","succeeded":true,"remaining":""}).to_string())]),Usage::default()))
                }
            })))
        }),
        |raw,_|raw,|host|host,
    );
    let release=Release(gate.clone());
    assert_eq!(take(&fixture)["phase"],"provisional","not running alone does not attest a completed turn");
    let files=fixture.host.teammate_files(&fixture.parent_id,&fixture.task_name).unwrap();
    files.append("ide","request",None,"Contrôle local : produire late-report.md puis terminer.").unwrap();
    assert!(fixture.host.start_teammate(&fixture.parent_id,&fixture.task_name));
    receiver.recv_timeout(Duration::from_secs(30)).expect("local model barrier reached");
    let early=take(&fixture);
    super::concession_ide_tests::save(&proof,"early-observation.json",&early);
    let was_running=fixture.host.teammate_running(&fixture.parent_id,&fixture.task_name);
    drop(release);
    let until=Instant::now()+Duration::from_secs(60);
    while fixture.host.teammate_running(&fixture.parent_id,&fixture.task_name) {assert!(Instant::now()<until,"local delayed fixture did not end");std::thread::sleep(Duration::from_millis(20));}
    let late=take(&fixture);
    super::concession_ide_tests::save(&proof,"final-observation.json",&late);
    let generated=count.load(Ordering::SeqCst);
    fixture.finish().unwrap();
    assert!(was_running,"early observation must be taken during a real admitted local turn");
    assert_eq!(early["phase"],"provisional","missing chat file during a running turn is not a final empty report");
    assert_eq!(late["phase"],"final");
    assert!(late["transcript"].to_string().contains("late-write"),"late real tool receipt retained");
    assert!(late["deliverables"].as_array().unwrap().iter().any(|d|d["path"]=="late-report.md"&&d["content"].as_str().is_some_and(|s|s.contains("Résultat local conservé"))),"late artifact read back into final report");
    assert!(generated>=2,"local model actually released and finished, never skipped");
}
