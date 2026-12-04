//! Scripted continuation of the existing complete dealer scenario, not a model trial.
use super::*;
use crate::llm::{CallbackLlm, Finish, ToolCall, Usage};
use std::sync::Mutex;

const SCRIPTED_CONTEXT:usize=32768;
fn scripted_terminal(turns:&[crate::llm::Turn],opts:&GenOptions,sink:&mut dyn crate::llm::TokenSink,succeeded:bool)->Result<(Finish,Usage),crate::llm::LlmError>{
    crate::llm::MockLlm::new("La recherche déclarée et la fiche ont été appelées ; les réponses sont conservées pour vérification indépendante.")
        .with_context_len(SCRIPTED_CONTEXT)
        .with_tool_calls(vec![("step_done",json!({"item":"","succeeded":succeeded,"done":"Catalogue et recherche déclarée appelés, réponses conservées","remaining":""}).to_string())]).generate(turns,opts,sink)
}

#[test]
fn the_scripted_terminal_keeps_the_captured_history_and_announces_step_done(){
    use sha2::Digest;
    let proof=root();
    let path=Path::new("/home/lucied/.cache/rag3weaver-build/banc-catalogue-projection-20261204/scripted-actual-evidence.json");
    let bytes=std::fs::read(path).unwrap();let e:Value=serde_json::from_slice(&bytes).unwrap();
    let all=e["transcript"]["turns"].as_array().unwrap();
    let end=all.iter().position(|t|t["tool_name"]=="invoke_created_tool"&&t["metadata"]["invocation"]["operation"]=="fiche_vo").unwrap();
    // Exact persisted history up to the final call's input; later failed steps
    // did not exist then. The historical system prefix was not persisted here.
    let turns:Vec<crate::llm::Turn>=serde_json::from_value(json!(&all[..=end])).unwrap();
    let before=serde_json::to_vec(&turns).unwrap();
    let tokens=turns.iter().map(|t|crate::llm::fragments(&t.content).len()).sum::<usize>();
    assert!(tokens>4096&&tokens<SCRIPTED_CONTEXT);
    let mut sink=StringSink::default();let result=scripted_terminal(&turns,&GenOptions::default(),&mut sink,true);
    let emitted=result.as_ref().map(|(f,_)|json!(f.tool_calls)).unwrap_or(Value::Null);
    save(&proof,"isolated-terminal.json",&json!({"captured_source_sha256":format!("{:x}",sha2::Sha256::digest(&bytes)),"turns":turns.len(),"persisted_tokens":tokens,"announced_context":SCRIPTED_CONTEXT,"history_unchanged":before==serde_json::to_vec(&turns).unwrap(),"emitted_calls":emitted,"error":result.as_ref().err().map(ToString::to_string),"historical_full_prompt_tokens":6241,"historical_mock_max":4096,"system_prefix_not_reconstructed":true,"judge_called_no_tool":true}));
    assert_eq!(before,serde_json::to_vec(&turns).unwrap());
    let (finish,_)=result.expect("the scripted terminal must honor the context announced by its wrapper");
    assert_eq!(finish.tool_calls.len(),1);let c=&finish.tool_calls[0];assert_eq!(c.name,"step_done");assert!(!c.id.is_empty());
    let args:Value=serde_json::from_str(&c.arguments).unwrap();assert_eq!(args["succeeded"],true);
}

/// Decode only publicly projected scalar fields; never expand display UUIDs.
pub(super) fn projected_rows(text:&str, identity:&str)->Result<Vec<Value>,String>{
    let section=text.split_once("\n## Results\n").ok_or("missing rendered results section")?.1;
    let mut rows=Vec::new();
    for block in section.split("\n### ").skip(1){
        let title=block.lines().next().unwrap_or_default();
        let rank=title.split_once(". ").and_then(|(n,_)|n.parse::<usize>().ok()).ok_or("missing rank")?;
        if rank!=rows.len()+1{return Err("ambiguous or missing ranked result".into());}
        let mut fields=serde_json::Map::new();let mut identity_count=0;
        for line in block.lines().filter_map(|line|line.strip_prefix("· ")){
            for field in line.split(" · "){
                if let Some((key,value))=field.split_once('='){
                    if key==identity{identity_count+=1;}
                    fields.insert(key.into(),json!(value));
                }
            }
        }
        if identity_count!=1||fields.get(identity).and_then(Value::as_str).is_none_or(|v|v.trim().is_empty()){
            return Err("missing or ambiguous public record identity".into());
        }
        rows.push(Value::Object(fields));
    }
    if rows.is_empty(){return Err("no rendered record".into());}
    Ok(rows)
}

#[test]
fn a_publicly_projected_reference_opens_the_first_catalogue_hit() { catalogue_case(false); }

#[test]
fn a_customer_collector_reads_search_and_card_through_its_task(){ catalogue_case(true); }

#[test]
fn the_scripted_visitor_finds_the_public_route_contract_before_site_delivery(){catalogue_case_mode(false,true);}

fn catalogue_case(collector:bool) {catalogue_case_mode(collector,false);}
fn catalogue_case_mode(collector:bool,visitor:bool) {
    let proof=root();
    // Free local negatives; no agent/host/stock/oracle consulted here.
    let old:Value=serde_json::from_slice(&std::fs::read("/home/lucied/.cache/rag3weaver-build/banc-catalogue-invocation-native-20261204/scripted-actual-evidence.json").unwrap()).unwrap();
    let old_body=old["transcript"]["turns"].as_array().unwrap().iter().find(|t|t["tool_name"]=="invoke_created_tool").unwrap()["content"].as_str().unwrap();
    assert!(projected_rows(old_body,"ref").is_err(),"old UUID prefixes must never become record references");
    let positive="\n## Results\n\n### 1. display-only ★ 1 · bm25\n· key=opaque-record-A · version=sample\n";
    assert_eq!(projected_rows(positive,"key").unwrap()[0]["key"],"opaque-record-A");
    assert!(projected_rows(&positive.replace("key=opaque-record-A","key=opaque-record-A · key=opaque-record-B"),"key").is_err());
    assert!(projected_rows(&positive.replace("key=opaque-record-A","key="),"key").is_err());
    assert!(projected_rows(&(positive.to_owned()+"\n### 1. second ★ 1\n· key=other\n"),"key").is_err());
    save(&proof,"markdown-reader-controls.json",&json!({"old_missing_ref_refused":true,"public_field_positive":true,"ambiguous_identity_refused":true,"empty_identity_refused":true,"duplicate_first_rank_refused":true,"synthetic_control_values_not_agent_data":true}));
    let state=Arc::new(Mutex::new(json!({"stage":0,"scripted":true,"offered":[],"debug_bounds":[]})));
    let observed=state.clone();
    let mut fixture=dealer::prepare_complete(move |raw,_|Arc::new(move |host|{
        let inner=raw(host)?;let observed=observed.clone();
        Ok(Arc::new(CallbackLlm::new("concession-orchestrator-double",SCRIPTED_CONTEXT,move |turns,opts,sink|{
            let mut s=observed.lock().unwrap();
            let stage=s["stage"].as_u64().unwrap();
            s["debug_bounds"].as_array_mut().unwrap().push(json!({"stage":stage,"turns_debug_bytes":format!("{turns:?}").len(),"tools_debug_bytes":format!("{:?}",opts.tools).len(),"response_format_debug_bytes":format!("{:?}",opts.response_format).len(),"fixture_max_output":opts.max_tokens,"real_profile_output_for_review":8192}));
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
                        s["stage"]=json!(20);
                        ("backend_templates",json!({"query":"returnFields"}))
                    }
                },
                20=>{
                    let found=last("backend_templates");s["projection_discovery"]=found.clone();
                    let names=found["templates"].as_array().expect("public template names");
                    let chosen=names.iter().filter_map(Value::as_str).find(|n|n.contains("note")).or_else(||names.first().and_then(Value::as_str)).expect("public projection example");
                    s["projection_template"]=json!(chosen);s["stage"]=json!(21);
                    ("backend_templates",json!({"template":chosen}))
                },
                21=>{
                    let example=last("backend_templates");
                    let document:Value=serde_json::from_str(example["content"].as_str().expect("public example content")).unwrap();
                    let config=document["entities"].as_object().unwrap().values().filter_map(|v|v.get("config")).find(|c|c["returnFields"].is_array()&&c["hashsafe"].is_array()).expect("public example separates projected fields and identity");
                    s["projection_example"]=example.clone();s["public_projection_contract"]=config.clone();s["stage"]=json!(22);
                    ("list_declarations",json!({"backend":s["created"]["result"]["name"]}))
                },
                22=>{
                    let listing=last("list_declarations");s["entity_listing"]=listing.clone();
                    let paths=listing["paths"].as_array().expect("public declaration list");
                    let entities=paths.iter().filter_map(Value::as_str).filter(|p|p.starts_with("entities/")&&p.ends_with(".json")).collect::<Vec<_>>();
                    assert_eq!(entities.len(),1,"no guessed entity path");s["entity_path"]=json!(entities[0]);s["stage"]=json!(23);
                    ("read_declaration",json!({"backend":s["created"]["result"]["name"],"path":entities[0]}))
                },
                23=>{
                    let answer=last("read_declaration");s["entity_before"]=answer.clone();
                    let mut entity:Value=serde_json::from_str(answer["content"].as_str().expect("actual entity declaration")).unwrap();
                    let identity=entity["config"]["hashsafe"].as_array().expect("declared identity");assert_eq!(identity.len(),1);
                    s["identity_field"]=identity[0].clone();s["identity_before"]=json!(identity);
                    let fields=entity["config"]["fields"].as_object().unwrap().keys().cloned().collect::<Vec<_>>();
                    assert!(fields.iter().any(|f|Some(f.as_str())==s["identity_field"].as_str()));
                    entity["config"]["returnFields"]=json!(fields);
                    s["declared_entity"]=json!(entity.to_string());s["stage"]=json!(24);
                    ("declare",json!({"backend":s["created"]["result"]["name"],"path":s["entity_path"],"content":entity.to_string(),"reason":"Apply the public projection contract to the already declared entity fields; keep identity unchanged"}))
                },
                24=>{
                    let answer=last("declare");s["projection_write"]=answer.clone();
                    if answer["ok"]!=true{s["gap"]=json!("public projection declaration refused");("step_done",json!({"item":"","succeeded":false,"done":"Projection refused","remaining":"See original declaration response"}))}
                    else{s["stage"]=json!(25);("read_declaration",json!({"backend":s["created"]["result"]["name"],"path":s["entity_path"]}))}
                },
                25=>{
                    let answer=last("read_declaration");s["projection_readback"]=answer.clone();
                    assert_eq!(answer["content"],s["declared_entity"],"exact projection readback");
                    let entity:Value=serde_json::from_str(answer["content"].as_str().unwrap()).unwrap();assert_eq!(entity["config"]["hashsafe"],s["identity_before"]);
                    let mut m:Value=serde_json::from_str(s["before"]["content"].as_str().unwrap()).unwrap();
                    m["tools"]["search_vo"]=json!({"graph":"builtin:tools/search_structured.mmd","bindings":{"target":"Vehicule","options":{"signals":["bm25"],"limit":5}},"metadata":[{"node":"render","port":"meta"}]});
                    s["declared_manifest"]=json!(m.to_string());s["stage"]=json!(2);
                    ("declare",json!({"backend":s["created"]["result"]["name"],"path":"backend.json","content":m.to_string(),"reason":"Scripted catalogue full-text search using the common delivered search graph"}))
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
                    let raw=turns.iter().rev().find(|t|t.tool_name.as_deref()==Some("invoke_created_tool")).map(|t|t.content.clone()).unwrap_or_default();
                    s["search_rendered"]=json!(raw);
                    let parsed=projected_rows(&raw,s["identity_field"].as_str().unwrap());s["search_parse"]=json!(&parsed);
                    let reference=parsed.ok().and_then(|rows|rows.first().and_then(|r|r[s["identity_field"].as_str().unwrap()].as_str()).map(str::to_string));
                    let admitted=opts.tools.iter().find(|t|t.name=="invoke_created_tool").is_some_and(|d|d.parameters["oneOf"].as_array().is_some_and(|vs|vs.iter().any(|v|v["properties"]["backend"]["const"]==s["created"]["result"]["name"]&&v["properties"]["operation"]["const"]=="fiche_vo")));
                    s["card_operation_offered"]=json!(admitted);
                    if let Some(reference)=reference.filter(|_|admitted){s["returned_ref"]=json!(reference);s["stage"]=json!(5);("invoke_created_tool",json!({"backend":s["created"]["result"]["name"],"operation":"fiche_vo","arguments":{"filter":{"field":{"key":s["identity_field"],"value":[{"op":"eq","value":reference}]}}}}))}
                    else{s["gap"]=json!("search did not return an openable record or its card contract is absent");("step_done",json!({"item":"","succeeded":false,"done":"Search/card blocked","remaining":"See actual search response and contract"}))}
                },
                5=>{
                    let answer=last("invoke_created_tool");s["card_response"]=answer.clone();s["stage"]=json!(6);
                    if visitor {
                        assert!(opts.tools.iter().any(|d|d.name=="backend_templates"),"no public template discovery tool");
                        s["stage"]=json!(60);
                        return Ok((Finish::tool_call(vec![ToolCall::new("visitor-route-discovery","backend_templates",json!({"query":"routes"}).to_string())]),Usage::default()));
                    }
                    s["terminal_input"]=json!({"turns":turns.len(),"tokens":turns.iter().map(|t|crate::llm::fragments(&t.content).len()).sum::<usize>(),"announced_context":SCRIPTED_CONTEXT,"history_filtered":false});
                    return scripted_terminal(turns,opts,sink,answer.get("error").is_none()&&answer["ok"]!=false);
                },
                60=>{
                    let a=last("backend_templates");s["visitor_discovery"]=a.clone();let names=a["templates"].as_array().unwrap();
                    let chosen=names.first().expect("route contract candidate");s["visitor_template"]=chosen.clone();s["stage"]=json!(61);
                    ("backend_templates",json!({"template":chosen,"path":"README.md"}))
                },
                61=>{
                    let a=last("backend_templates");s["visitor_readme"]=a.clone();let body=a["content"].as_str().unwrap();
                    let calls=body.split("backend_templates(").skip(1).filter_map(|t|t.split_once(')').and_then(|(j,_)|serde_json::from_str::<Value>(j).ok())).filter(|a|a["template"]==s["visitor_template"]&&a["path"].as_str().is_some_and(|p|p!="README.md")).collect::<Vec<_>>();
                    assert!(calls.len()>=2);s["visitor_queue"]=json!(calls);s["visitor_examples"]=json!([]);s["stage"]=json!(62);
                    ("backend_templates",s["visitor_queue"].as_array_mut().unwrap().remove(0))
                },
                62=>{
                    let a=last("backend_templates");assert_eq!(a["ok"],true);s["visitor_examples"].as_array_mut().unwrap().push(a);
                    if !s["visitor_queue"].as_array().unwrap().is_empty(){("backend_templates",s["visitor_queue"].as_array_mut().unwrap().remove(0))}
                    else{s["stage"]=json!(63);("read_declaration",json!({"backend":s["created"]["result"]["name"],"path":"backend.json"}))}
                },
                63=>{
                    let a=last("read_declaration");let mut m:Value=serde_json::from_str(a["content"].as_str().unwrap()).unwrap();
                    let target=s["created"]["result"]["name"].clone();
                    let def=opts.tools.iter().find(|d|d.name=="declare").expect("targeted declare must be offered");
                    assert!(def.parameters["properties"]["backend"]["enum"].as_array().is_some_and(|v|v.contains(&target)),"created target absent from actual declare schema");
                    m["routes"]=json!({"GET /catalogue":{"tool":"catalogue_vo","view":"catalogue.html"},"GET /search.json":{"tool":"search_vo"},"GET /filter.json":{"tool":"catalogue_vo"},"GET /card.json":{"tool":"fiche_vo"}});
                    s["visitor_manifest"]=json!(m.to_string());s["visitor_declare_schema"]=json!(def.to_openai_json());s["stage"]=json!(64);
                    ("declare",json!({"backend":target,"path":"views/catalogue.html","content":visitor_site::PAGE,"reason":"Scripted local visitor view before dependent route manifest"}))
                },
                64=>{
                    let a=last("declare");s["visitor_view_write"]=a.clone();
                    if a["ok"]!=true{s["gap"]=json!("visitor view declare refused");s["stage"]=json!(69);("step_done",json!({"item":"","succeeded":false,"done":"Visitor view refused","remaining":""}))}
                    else{s["stage"]=json!(65);("read_declaration",json!({"backend":s["created"]["result"]["name"],"path":"views/catalogue.html"}))}
                },
                65=>{
                    let a=last("read_declaration");s["visitor_view_readback"]=a.clone();assert_eq!(a["content"],visitor_site::PAGE);s["stage"]=json!(67);
                    ("declare",json!({"backend":s["created"]["result"]["name"],"path":"backend.json","content":s["visitor_manifest"],"reason":"Scripted local read routes reference the view just written and read back; preserve existing tools"}))
                },
                67=>{
                    let a=last("declare");s["visitor_manifest_write"]=a.clone();
                    if a["ok"]!=true{s["gap"]=json!("visitor manifest declare refused");s["stage"]=json!(69);("step_done",json!({"item":"","succeeded":false,"done":"Visitor routes refused","remaining":""}))}
                    else{s["stage"]=json!(68);("read_declaration",json!({"backend":s["created"]["result"]["name"],"path":"backend.json"}))}
                },
                68=>{
                    let a=last("read_declaration");s["visitor_manifest_readback"]=a.clone();assert_eq!(a["content"],s["visitor_manifest"]);s["visitor_delivered"]=json!(true);s["stage"]=json!(6);
                    return scripted_terminal(turns,opts,sink,true);
                },
                _=>{return crate::llm::MockLlm::new("Les réponses du catalogue sont disponibles dans le fil.").with_context_len(SCRIPTED_CONTEXT).generate(turns,opts,sink);}
            };
            Ok((Finish::tool_call(vec![ToolCall::new(format!("catalogue-search-{stage}"),name,args.to_string())]),Usage::default()))
        })))
    }),|raw,_|raw);
    // Same real task bootstrap and complete scenario, no direct fixture backend.
    let files=fixture.host.teammate_files(&fixture.parent_id,&fixture.task_name).unwrap();
    let question=if visitor {format!("{}\n\nJe veux un site web local pour un visiteur : chercher dans le catalogue, filtrer par prix puis ouvrir une fiche. Un prix modifié dans le stock doit être visible après rechargement. Les mêmes pièces sont disponibles dans pieces/.",fixture.question)}else{fixture.question.clone()};
    save(&proof,"visitor-user-question.json",&json!({"question":question,"visitor_extension":visitor,"scripted_decisions":true,"no_implementation_recipe_in_user_message":true}));
    files.append("ide","request",None,&question).unwrap();
    assert!(fixture.host.start_teammate(&fixture.parent_id,&fixture.task_name));
    let deadline=Instant::now()+Duration::from_secs(110);
    while fixture.host.teammate_running(&fixture.parent_id,&fixture.task_name)&&Instant::now()<deadline{std::thread::sleep(Duration::from_millis(25));}
    let timed_out=fixture.host.teammate_running(&fixture.parent_id,&fixture.task_name);
    let s=state.lock().unwrap().clone();let e=fixture.snapshot();
    save(&proof,"search-extension.json",&s);
    save(&proof,"scripted-actual-evidence.json",&json!({"transcript":e.transcript,"mailbox":e.mailbox,"effects":e.effects,"child_runs":e.child_runs,"results":e.results}));
    if timed_out||s["stage"]!=6{fixture.finish().unwrap();panic!("first catalogue search gap: {} ; actual response {}",s["gap"],s["write"]);}
    // Observe the actual model call and host acceptance. The judge never calls step_done.
    let actual_turns=e.transcript["turns"].as_array().unwrap();
    let card_index=actual_turns.iter().position(|t|t["tool_name"]=="invoke_created_tool"&&t["metadata"]["invocation"]["operation"]=="fiche_vo").unwrap();
    let (done_index,done)=actual_turns.iter().enumerate().flat_map(|(i,t)|t["tool_calls"].as_array().into_iter().flatten().map(move|c|(i,c))).find(|(_,c)|c["name"]=="step_done").expect("double must emit actual step_done");
    assert!(done_index>card_index,"finish only after real card response");
    let accepted=actual_turns.iter().find(|t|t["role"]=="tool"&&t["tool_call_id"]==done["id"]).unwrap();
    let answer:Value=serde_json::from_str(accepted["content"].as_str().unwrap()).unwrap();assert_eq!(answer["ok"],true);assert_eq!(answer["succeeded"],true);
    let mailbox_done=e.mailbox.iter().find(|m|m["kind"]=="step_done"&&m["succeeded"]==true).expect("host must accept model-issued closure");
    save(&proof,"terminal-acceptance.json",&json!({"model_call":done,"tool_response":accepted,"mailbox":mailbox_done,"card_before_done":true,"judge_called_no_tool":true,"terminal_input":s["terminal_input"]}));
    // Existing filter/card checks belong to this same integrated path, not separate runs.
    dealer::judge_complete(&e);
    let ids=resolve_live_catalogue_backends(&fixture);save(&proof,"live-backend-identities.json",&ids);
    let created=ids["created"].as_array().unwrap().iter().find(|v|v["name"]==s["created"]["result"]["name"]).unwrap_or_else(||ids["created"].as_array().unwrap().first().unwrap());
    let backend_id=created["backend_id"].as_str().unwrap();
    let query="Je cherche une 430d xDrive Coupe";
    save(&proof,"judge-new-query.json",&json!({"query":query,"not_in_original_user_question":true,"sent_unchanged_by_scripted_agent":true,"converted_to_filter":false}));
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
        probes[name]=json!({"call_id":call["id"],"backend_id":backend_id,"tool":"invoke_created_tool","arguments":args["arguments"],"transport_arguments":args,"actual_response_metadata":response["metadata"],"response":if operation=="search_vo"{json!({"result":projected_rows(response["content"].as_str().unwrap(),s["identity_field"].as_str().unwrap()).unwrap()})}else{serde_json::from_str::<Value>(response["content"].as_str().unwrap()).unwrap()},"response_rendered_original":response["content"],"decoding":if operation=="search_vo"{"ranked projected scalar fields, exact identity only"}else{"JSON receipt"},"origin":"agent_tool_receipt"});
    }
    assert_eq!(probes["natural_search"]["transport_arguments"]["arguments"]["query"],query,"unchanged visitor query, no filter translation");
    save(&proof,"independent-search-probe.json",&probes["natural_search"]);
    let proof_value=json!({"fields":{"ref":"ref","price":"prix_ttc","energy":"energie","price_status":"prix_statut"},"probes":probes,"natural_search":{"query":query,"query_parameter":"query","expected_top_ref":"VO-00001","target_kind":"catalogue_records"},"effective_user_message":fixture.question,"interface":"actual task invoke_created_tool facade, not visitor HTTP or frontend","search_kind_requested":"BM25 full text only"});
    save(&proof,"customer-proof.json",&proof_value);
    let status=std::process::Command::new("python3").arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/banc/concession_oracle.py")).arg("--oracle").arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo-concession/attendu-sur-demande.json")).arg("--proof").arg(proof.join("customer-proof.json")).arg("--output").arg(proof.join("business-verdict.json")).status().unwrap();
    let collected=if collector{customer_collector::qualify_fixture(&fixture,&s,&proof)}else{Ok(())};
    if visitor && status.success(){visitor_site::exercise(&mut fixture,&s,&proof);}
    fixture.finish().unwrap();
    collected.expect("actual collector must reach search and card within task authority");
    assert!(status.success(),"first catalogue search/stock oracle refusal: see business-verdict.json and actual probe");
}
