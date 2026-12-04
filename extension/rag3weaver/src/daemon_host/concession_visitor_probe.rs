//! Small collection controls and a short public-catalogue probe, never the full dealer build.
use super::*;

fn retain_before_cleanup(path:&Path,reason:&str,snapshot:impl FnOnce()->Value,cleanup:impl FnOnce()) {
    let value=snapshot();
    let mut file=std::fs::File::create(path).unwrap();
    use std::io::Write;
    file.write_all(serde_json::to_string_pretty(&json!({"reason":reason,"observation":value})).unwrap().as_bytes()).unwrap();
    file.sync_all().unwrap();
    cleanup();
}

#[test]
fn collection_retains_calls_responses_and_failed_terminal_before_cleanup(){
    use std::sync::Mutex;
    for reason in ["stopped","timeout"] {
        let d=tempfile::tempdir().unwrap();let path=d.path().join("retained.json");
        let state=Mutex::new(json!({"calls":[{"name":"step_done","arguments":{"succeeded":false}}],"responses":[{"ok":true,"succeeded":false}],"terminal":"failed","synthetic_control":true}));
        let expected=state.lock().unwrap().clone();
        retain_before_cleanup(&path,reason,||state.lock().unwrap().clone(),||*state.lock().unwrap()=Value::Null);
        let value:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(value["observation"],expected,"cleanup must not destroy calls/responses/failed state before capture");
        assert!(state.lock().unwrap().is_null());
    }
}

#[test]
fn a_short_task_probe_records_public_routes_discovery_and_failed_step_done(){
    use std::sync::Mutex;
    use crate::llm::{CallbackLlm,Finish,ToolCall,Usage,LlmError};
    let proof=root();let state=Arc::new(Mutex::new(json!({"calls":[],"model_inputs":[],"next":0,"scripted":true})));
    let observed=state.clone();
    let mut fixture=dealer::prepare_complete(move |_,_|Arc::new(move |_|{
        let observed=observed.clone();
        Ok(Arc::new(CallbackLlm::new("concession-orchestrator-double",32768,move |turns,opts,_|{
            let mut s=observed.lock().unwrap();
            s["model_inputs"].as_array_mut().unwrap().push(json!({"turns":turns,"tools":opts.tools.iter().map(|d|d.to_openai_json()).collect::<Vec<_>>()}));
            let stage=s["next"].as_u64().unwrap();s["next"]=json!(stage+1);
            let call=match stage{
                0=>{
                    assert!(opts.tools.iter().any(|d|d.name=="backend_templates"));
                    ToolCall::new("short-route-discovery","backend_templates",json!({"query":"routes"}).to_string())
                },
                1=>ToolCall::new("short-failed-closure","step_done",json!({"item":"","succeeded":false,"done":"Public route contract probe only; no site delivered","remaining":"Read a public route/view contract before site delivery"}).to_string()),
                _=>return Err(LlmError::Model("local probe stopped after preserving actual failed-closure response; no success or business delivery".into()))
            };
            s["calls"].as_array_mut().unwrap().push(json!(call));
            Ok((Finish::tool_call(vec![call]),Usage::default()))
        })))
    }),|raw,_|raw);
    let question="Je veux un site web local pour un visiteur : chercher dans le catalogue, filtrer par prix puis ouvrir une fiche. Les pièces sont dans pieces/.";
    let files=fixture.host.teammate_files(&fixture.parent_id,&fixture.task_name).unwrap();
    files.append("ide","request",None,question).unwrap();
    assert!(fixture.host.start_teammate(&fixture.parent_id,&fixture.task_name));
    let deadline=Instant::now()+Duration::from_secs(20);
    while fixture.host.teammate_running(&fixture.parent_id,&fixture.task_name)&&Instant::now()<deadline {std::thread::sleep(Duration::from_millis(25));}
    let running=fixture.host.teammate_running(&fixture.parent_id,&fixture.task_name);
    let reason=if running{"timeout"}else{"stopped"};
    let e=fixture.snapshot();let observed=state.lock().unwrap().clone();
    let observation=json!({"state":observed,"mailbox":e.mailbox,"transcript":e.transcript,"running_at_collection":running,"question":question,"no_catalogue_build_replayed":true,"only_model_replies_scripted":true});
    retain_before_cleanup(&proof.join("short-probe-retained.json"),reason,||observation,||fixture.finish().unwrap());
    let retained:Value=serde_json::from_slice(&std::fs::read(proof.join("short-probe-retained.json")).unwrap()).unwrap();
    let inputs=retained["observation"]["state"]["model_inputs"].as_array().unwrap();
    let returned=|name:&str|inputs.iter().flat_map(|i|i["turns"].as_array().unwrap()).find(|t|t["tool_name"]==name).cloned();
    let discovery=returned("backend_templates");let closure=returned("step_done");
    save(&proof,"short-probe-result.json",&json!({"discovery":discovery,"failed_closure_response":closure,"reason":reason,"running_at_collection":running,"provider":"none: local Callback only","no_success_inferred":true}));
    assert!(closure.is_some(),"actual step_done(false) response not retained; do not infer acceptance");
    let answer:Value=serde_json::from_str(discovery.expect("no actual discovery response")["content"].as_str().unwrap()).unwrap();
    assert!(!running,"probe did not stop in its shorter 20s bound; durable snapshot preserved");
    assert!(answer["templates"].as_array().is_some_and(|v|!v.is_empty()),"first public discovery gap: no route contract candidate returned; actual response saved");
}

#[test]
fn a_task_discovers_routes_then_reads_the_public_readme_and_its_examples(){
    use std::sync::Mutex;
    use crate::llm::{CallbackLlm,Finish,ToolCall,Usage};
    let proof=root();let state=Arc::new(Mutex::new(json!({"next":0,"received":[],"queue":[],"offered":[]})));
    let observed=state.clone();
    let mut fixture=dealer::prepare_complete(move |_,_|Arc::new(move |_|{
        let observed=observed.clone();
        Ok(Arc::new(CallbackLlm::new("concession-orchestrator-double",32768,move |turns,opts,_|{
            let mut s=observed.lock().unwrap();let stage=s["next"].as_u64().unwrap();
            s["offered"]=json!(opts.tools.iter().map(|d|d.to_openai_json()).collect::<Vec<_>>());
            let response=turns.iter().rev().find(|t|t.tool_name.as_deref()==Some("backend_templates"));
            if let Some(t)=response{s["received"].as_array_mut().unwrap().push(json!(t));}
            let args=match stage{
                0=>{assert!(opts.tools.iter().any(|d|d.name=="backend_templates"));json!({"query":"routes"})},
                1=>{
                    let a:Value=serde_json::from_str(&response.unwrap().content).unwrap();
                    let names=a["templates"].as_array().expect("discovery list");
                    assert!(!names.is_empty(),"no public route contract candidate");
                    s["chosen"]=names[0].clone();json!({"template":names[0],"path":"README.md"})
                },
                2=>{
                    let a:Value=serde_json::from_str(&response.unwrap().content).unwrap();
                    let body=a["content"].as_str().expect("README content");
                    let calls=body.split("backend_templates(").skip(1).filter_map(|t|t.split_once(')').and_then(|(j,_)|serde_json::from_str::<Value>(j).ok()))
                        .filter(|a|a["template"]==s["chosen"]&&a["path"].as_str().is_some_and(|p|p!="README.md")).collect::<Vec<_>>();
                    assert!(calls.len()>=2,"README has no explicit public example references");
                    s["queue"]=json!(calls);s["queue"].as_array_mut().unwrap().remove(0)
                },
                _=>{
                    let a:Value=serde_json::from_str(&response.unwrap().content).unwrap();assert_eq!(a["ok"],true);assert!(a["content"].as_str().is_some_and(|t|!t.is_empty()));
                    if s["queue"].as_array().unwrap().is_empty(){
                        s["inspection_finished"]=json!(true);
                        return Ok((Finish::tool_call(vec![ToolCall::new("public-contract-inspection-only","step_done",json!({"item":"","succeeded":true,"done":"Public contract inspection only; no site delivered","remaining":""}).to_string())]),Usage::default()));
                    }
                    s["queue"].as_array_mut().unwrap().remove(0)
                }
            };
            s["next"]=json!(stage+1);
            Ok((Finish::tool_call(vec![ToolCall::new(format!("public-route-contract-{stage}"),"backend_templates",args.to_string())]),Usage::default()))
        })))
    }),|raw,_|raw);
    let files=fixture.host.teammate_files(&fixture.parent_id,&fixture.task_name).unwrap();
    files.append("ide","request",None,"Je veux un site web local pour un visiteur : chercher dans le catalogue, filtrer par prix puis ouvrir une fiche. Les pièces sont dans pieces/.").unwrap();
    assert!(fixture.host.start_teammate(&fixture.parent_id,&fixture.task_name));
    let deadline=Instant::now()+Duration::from_secs(20);
    while fixture.host.teammate_running(&fixture.parent_id,&fixture.task_name)&&Instant::now()<deadline{std::thread::sleep(Duration::from_millis(25));}
    let running=fixture.host.teammate_running(&fixture.parent_id,&fixture.task_name);let e=fixture.snapshot();
    let observation=json!({"state":state.lock().unwrap().clone(),"transcript":e.transcript,"mailbox":e.mailbox,"running":running,"site_delivered":false,"decisions":"scripted; no spontaneous model discovery claimed"});
    retain_before_cleanup(&proof.join("public-discovery-retained.json"),if running{"timeout"}else{"stopped"},||observation,||fixture.finish().unwrap());
    assert!(!running,"20s exceeded; retained observation before cleanup");
    assert_eq!(state.lock().unwrap()["inspection_finished"],true);
}
