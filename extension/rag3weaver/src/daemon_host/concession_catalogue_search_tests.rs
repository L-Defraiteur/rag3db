//! Scripted continuation of the existing complete dealer scenario, not a model trial.
use super::*;
use crate::llm::{CallbackLlm, Finish, ToolCall, Usage};
use std::sync::Mutex;

#[test]
fn a_scripted_catalogue_exposes_search_then_receives_an_unchanged_new_query() {
    let proof=root();
    let state=Arc::new(Mutex::new(json!({"stage":0,"scripted":true,"offered":[]})));
    let observed=state.clone();
    let mut fixture=dealer::prepare_complete(move |raw,_|Arc::new(move |host|{
        let inner=raw(host)?;let observed=observed.clone();
        Ok(Arc::new(CallbackLlm::new("concession-orchestrator-double",32768,move |turns,opts,sink|{
            let mut s=observed.lock().unwrap();
            let stage=s["stage"].as_u64().unwrap();
            s["offered"].as_array_mut().unwrap().push(json!({"stage":stage,"tools":opts.tools.iter().map(|t|t.to_openai_json()).collect::<Vec<_>>()}));
            let last=|name:&str|turns.iter().rev().find(|t|t.tool_name.as_deref()==Some(name)).and_then(|t|serde_json::from_str::<Value>(&t.content).ok()).unwrap_or(Value::Null);
            let (name,args)=match stage {
                0=>{
                    let generated=inner.generate(turns,opts,sink)?;
                    let complete=generated.0.tool_calls.iter().any(|c|c.name=="step_done"&&serde_json::from_str::<Value>(&c.arguments).ok().is_some_and(|a|a["succeeded"]==true&&a["done"].as_str().is_some_and(|t|t.contains("Catalogue livré"))));
                    if !complete{return Ok(generated);}
                    let made=last("create_backend");s["created"]=made.clone();s["stage"]=json!(1);
                    ("read_declaration",json!({"backend":made["result"]["name"],"path":"backend.json"}))
                },
                1=>{
                    let answer=last("read_declaration");s["before"]=answer.clone();
                    if answer["ok"]!=true {
                        s["gap"]=json!("read declared catalogue manifest refused");
                        ("step_done",json!({"item":"","succeeded":false,"done":"Search attachment blocked","remaining":"Read actual manifest"}))
                    }else{
                        let mut m:Value=serde_json::from_str(answer["content"].as_str().unwrap()).unwrap();
                        m["tools"]["search_vo"]=json!({"graph":"builtin:tools/search_structured.mmd","bindings":{"target":"Vehicule","options":{"signals":["bm25"],"limit":5}},"metadata":[{"node":"render","port":"meta"}]});
                        s["declared_manifest"]=json!(m.to_string());s["stage"]=json!(2);
                        ("declare",json!({"backend":s["created"]["result"]["name"],"path":"backend.json","content":m.to_string(),"reason":"Scripted catalogue full-text search using the common delivered search graph"}))
                    }
                },
                2=>{
                    let answer=last("declare");s["write"]=answer.clone();
                    if answer["ok"]!=true{s["gap"]=json!("search attachment declaration refused");("step_done",json!({"item":"","succeeded":false,"done":"Search declaration refused","remaining":"See original tool response"}))}
                    else{s["stage"]=json!(3);("read_declaration",json!({"backend":s["created"]["result"]["name"],"path":"backend.json"}))}
                },
                _=>{
                    let answer=last("read_declaration");s["readback"]=answer.clone();
                    let same=answer["ok"]==true&&answer["content"]==s["declared_manifest"];
                    s["delivered"]=json!(same);
                    ("step_done",json!({"item":"","succeeded":same,"done":"Scripted catalogue and named full-text search attachment reread","remaining":""}))
                }
            };
            Ok((Finish::tool_call(vec![ToolCall::new(format!("catalogue-search-{stage}"),name,args.to_string())]),Usage::default()))
        })))
    }),|raw,_|raw);
    // Same real task bootstrap and complete scenario, no direct fixture backend.
    let files=fixture.host.teammate_files(&fixture.parent_id,&fixture.task_name).unwrap();
    files.append("ide","request",None,&fixture.question).unwrap();
    assert!(fixture.host.start_teammate(&fixture.parent_id,&fixture.task_name));
    let deadline=Instant::now()+Duration::from_secs(110);
    while fixture.host.teammate_running(&fixture.parent_id,&fixture.task_name){assert!(Instant::now()<deadline);std::thread::sleep(Duration::from_millis(25));}
    let s=state.lock().unwrap().clone();let e=fixture.snapshot();
    save(&proof,"search-extension.json",&s);
    save(&proof,"scripted-actual-evidence.json",&json!({"transcript":e.transcript,"mailbox":e.mailbox,"effects":e.effects,"child_runs":e.child_runs,"results":e.results}));
    if s["delivered"]!=true{fixture.finish().unwrap();panic!("first catalogue search gap: {} ; actual response {}",s["gap"],s["write"]);}
    // Existing filter/card checks belong to this same integrated path, not separate runs.
    dealer::judge_complete(&e);
    let ids=resolve_live_catalogue_backends(&fixture);save(&proof,"live-backend-identities.json",&ids);
    let created=ids["created"].as_array().unwrap().iter().find(|v|v["name"]==s["created"]["result"]["name"]).unwrap_or_else(||ids["created"].as_array().unwrap().first().unwrap());
    let backend_id=created["backend_id"].as_str().unwrap();
    let query="Je cherche une 430d xDrive Coupe";
    save(&proof,"judge-new-query.json",&json!({"query":query,"never_sent_to_scripted_agent":true,"converted_to_filter":false}));
    let mut probes=json!({});
    // Reuse actual completed filter/card receipts; do not invoke them again.
    let turns=e.transcript["turns"].as_array().unwrap();
    for (name,index) in [("filter",12),("known_card",13),("unknown_card",14)] {
        let t=turns.iter().find(|t|t["role"]=="tool"&&t["content"]==e.results[index]).expect("actual completed tool response");
        let id=t["tool_call_id"].as_str().unwrap();
        let call=turns.iter().flat_map(|t|t["tool_calls"].as_array().into_iter().flatten()).find(|c|c["id"]==id).unwrap();
        let mut args:Value=serde_json::from_str(call["arguments"].as_str().unwrap()).unwrap();args.as_object_mut().unwrap().remove("backend");
        probes[name]=json!({"call_id":id,"backend_id":backend_id,"tool":"run_graph","arguments":args,"response":serde_json::from_str::<Value>(&e.results[index]).unwrap(),"origin":"agent_tool_receipt"});
    }
    let probe=|id:&str,args:Value|->Value{
        let call=ToolCall::new(id,"run_graph",args.to_string());
        let response=fixture.host.with_backend_id(backend_id,|b|{
            use crate::agent::ToolBox;
            let raw=crate::backend_tools::BackendTools{backend:b};let tools=crate::declare::DeclarationTools{backend:b,inner:&raw};tools.call(&call)
        }).unwrap();
        json!({"call_id":id,"backend_id":backend_id,"tool":"run_graph","arguments":args,"response":serde_json::from_str::<Value>(&response.content).unwrap_or(json!(response.content)),"origin":"judge_readonly_probe"})
    };
    probes["natural_search"]=probe("judge-natural-search",json!({"graph":"search_vo","arguments":{"query":query},"dry_run":false}));
    save(&proof,"independent-search-probe.json",&probes["natural_search"]);
    let hits=probes["natural_search"]["response"]["result"].as_array().or_else(||probes["natural_search"]["response"]["result"]["head"].as_array());
    if let Some(first)=hits.and_then(|rows|rows.first()){
        let data=first.get("data").unwrap_or(first);
        if let Some(reference)=data["ref"].as_str(){probes["natural_card"]=probe("judge-natural-card",json!({"graph":"fiche_vo","arguments":{"filter":{"field":{"key":"ref","value":[{"op":"eq","value":reference}]}}},"dry_run":false}));}
    }
    let proof_value=json!({"fields":{"ref":"ref","price":"prix_ttc","energy":"energie","price_status":"prix_statut"},"probes":probes,"natural_search":{"query":query,"query_parameter":"query","expected_top_ref":"VO-00001","target_kind":"catalogue_records"},"effective_user_message":fixture.question,"interface":"native named graph API, not visitor HTTP or frontend","search_kind_requested":"BM25 full text only"});
    save(&proof,"customer-proof.json",&proof_value);
    let status=std::process::Command::new("python3").arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/banc/concession_oracle.py")).arg("--oracle").arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo-concession/attendu-sur-demande.json")).arg("--proof").arg(proof.join("customer-proof.json")).arg("--output").arg(proof.join("business-verdict.json")).status().unwrap();
    fixture.finish().unwrap();
    assert!(status.success(),"first catalogue search/stock oracle refusal: see business-verdict.json and actual probe");
}
