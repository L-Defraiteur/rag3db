//! Scripted continuation of the existing complete dealer scenario, not a model trial.
use super::*;
use crate::llm::{CallbackLlm, Finish, ToolCall, Usage};
use std::sync::Mutex;

#[test]
fn a_created_catalogue_search_is_invoked_through_the_offered_read_contract() {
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
                3=>{
                    let answer=last("read_declaration");s["readback"]=answer.clone();
                    let same=answer["ok"]==true&&answer["content"]==s["declared_manifest"];
                    s["delivered"]=json!(same);
                    let def=opts.tools.iter().find(|t|t.name=="invoke_created_tool");
                    let admitted=def.is_some_and(|d|d.parameters["oneOf"].as_array().is_some_and(|vs|vs.iter().any(|v|v["properties"]["backend"]["const"]==s["created"]["result"]["name"]&&v["properties"]["operation"]["const"]=="search_vo")));
                    s["search_operation_offered"]=json!(admitted);
                    if same&&admitted{s["stage"]=json!(4);("invoke_created_tool",json!({"backend":s["created"]["result"]["name"],"operation":"search_vo","arguments":{"query":"Je cherche une 430d xDrive Coupe"}}))}
                    else{s["gap"]=json!("read-only declared search absent from the actual offered contract");("step_done",json!({"item":"","succeeded":false,"done":"Declared search unavailable","remaining":"See offered operation variants"}))}
                },
                4=>{
                    let answer=last("invoke_created_tool");s["search_response"]=answer.clone();
                    let rows=answer["result"].as_array().or_else(||answer["result"]["head"].as_array());
                    let reference=rows.and_then(|rows|rows.first()).map(|r|r.get("data").unwrap_or(r)).and_then(|r|r["ref"].as_str()).map(str::to_string);
                    let admitted=opts.tools.iter().find(|t|t.name=="invoke_created_tool").is_some_and(|d|d.parameters["oneOf"].as_array().is_some_and(|vs|vs.iter().any(|v|v["properties"]["backend"]["const"]==s["created"]["result"]["name"]&&v["properties"]["operation"]["const"]=="fiche_vo")));
                    s["card_operation_offered"]=json!(admitted);
                    if let Some(reference)=reference.filter(|_|admitted){s["returned_ref"]=json!(reference);s["stage"]=json!(5);("invoke_created_tool",json!({"backend":s["created"]["result"]["name"],"operation":"fiche_vo","arguments":{"filter":{"field":{"key":"ref","value":[{"op":"eq","value":reference}]}}}}))}
                    else{s["gap"]=json!("search did not return an openable record or its card contract is absent");("step_done",json!({"item":"","succeeded":false,"done":"Search/card blocked","remaining":"See actual search response and contract"}))}
                },
                5=>{
                    let answer=last("invoke_created_tool");s["card_response"]=answer.clone();s["stage"]=json!(6);
                    return crate::llm::MockLlm::new("La recherche déclarée et la fiche ont été appelées ; les réponses sont conservées pour vérification indépendante.")
                        .with_tool_calls(vec![("step_done".into(),json!({"item":"","succeeded":answer.get("error").is_none()&&answer["ok"]!=false,"done":"Catalogue et recherche déclarée appelés, réponses conservées","remaining":""}).to_string())]).generate(turns,opts,sink);
                },
                _=>{return crate::llm::MockLlm::new("Les réponses du catalogue sont disponibles dans le fil.").generate(turns,opts,sink);}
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
    if s["stage"]!=6{fixture.finish().unwrap();panic!("first catalogue search gap: {} ; actual response {}",s["gap"],s["write"]);}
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
    // Actual task facade calls, not direct Backend.call probes or free run_graph.
    for (name,operation) in [("natural_search","search_vo"),("natural_card","fiche_vo")] {
        let call=turns.iter().flat_map(|t|t["tool_calls"].as_array().into_iter().flatten()).find(|c|c["name"]=="invoke_created_tool"&&serde_json::from_str::<Value>(c["arguments"].as_str().unwrap()).unwrap()["operation"]==operation).unwrap();
        let args:Value=serde_json::from_str(call["arguments"].as_str().unwrap()).unwrap();
        let response=turns.iter().find(|t|t["tool_call_id"]==call["id"]&&t["role"]=="tool").unwrap();
        assert_eq!(response["metadata"]["invocation"]["target"]["id"],backend_id,"actual routed target identity");
        assert_eq!(response["metadata"]["invocation"]["operation"],operation);
        probes[name]=json!({"call_id":call["id"],"backend_id":backend_id,"tool":"invoke_created_tool","arguments":args["arguments"],"transport_arguments":args,"actual_response_metadata":response["metadata"],"response":serde_json::from_str::<Value>(response["content"].as_str().unwrap()).unwrap(),"origin":"agent_tool_receipt"});
    }
    assert_eq!(probes["natural_search"]["transport_arguments"]["arguments"]["query"],query,"unchanged visitor query, no filter translation");
    save(&proof,"independent-search-probe.json",&probes["natural_search"]);
    let proof_value=json!({"fields":{"ref":"ref","price":"prix_ttc","energy":"energie","price_status":"prix_statut"},"probes":probes,"natural_search":{"query":query,"query_parameter":"query","expected_top_ref":"VO-00001","target_kind":"catalogue_records"},"effective_user_message":fixture.question,"interface":"actual task invoke_created_tool facade, not visitor HTTP or frontend","search_kind_requested":"BM25 full text only"});
    save(&proof,"customer-proof.json",&proof_value);
    let status=std::process::Command::new("python3").arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/banc/concession_oracle.py")).arg("--oracle").arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo-concession/attendu-sur-demande.json")).arg("--proof").arg(proof.join("customer-proof.json")).arg("--output").arg(proof.join("business-verdict.json")).status().unwrap();
    fixture.finish().unwrap();
    assert!(status.success(),"first catalogue search/stock oracle refusal: see business-verdict.json and actual probe");
}
