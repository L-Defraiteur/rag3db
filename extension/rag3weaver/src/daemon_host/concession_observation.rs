//! Bench observation is distinct from task completion and never changes model policy.
use super::teammate_tests::concession_two_agents as dealer;
use serde_json::{json,Value};

pub(super) fn take(fixture:&dealer::DealerFixture)->Value {
    let e=fixture.snapshot();
    json!({"phase":"final","transcript":e.transcript,"mailbox":e.mailbox,"deliverables":[]})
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
