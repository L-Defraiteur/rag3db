//! Consumer of actual paid-launcher customer plans; tests never connect a provider.
use super::*;

pub(super) fn collect_probe(fixture:&dealer::DealerFixture,request:&Value,interfaces:&[Value])->Result<Value,String>{
    let id=request["backend_id"].as_str().ok_or("missing target id")?;
    if !interfaces.iter().any(|i|i["backend_id"]==id){return Err("target not one of this task's live interfaces".into());}
    if request["read_only_reviewed_by"]!="Banc"{return Err("probe not reviewed read-only".into());}
    let tool=request["tool"].as_str().ok_or("missing tool")?;
    let args=request["arguments"].clone();
    if tool=="invoke_created_tool"{
        let name=request["name"].as_str().ok_or("missing probe name")?;
        let call=crate::llm::ToolCall::new(format!("customer-{name}"),tool,args.to_string());
        let files=fixture.host.teammate_files(&fixture.parent_id,&fixture.task_name)?;
        let (offered,response)=super::super::teammate_tools::collector_task_call(&fixture.host,&fixture.task_id,files,&call,"customer-review")?;
        let contract=offered.iter().find(|d|d.name==tool).ok_or("task dispatcher not offered")?;
        let decoded=serde_json::from_str::<Value>(&response.content).ok();
        if decoded.as_ref().is_some_and(|v|v["ok"]==false||v.get("error").is_some()){
            return Ok(json!({"call_id":call.id,"backend_id":null,"requested_backend_id":id,"tool":tool,"arguments":args["arguments"],"transport_arguments":args,"origin":"judge_readonly_probe","rejected":true,"response":decoded,"actual_turn":response,"offered_contract":contract.to_openai_json()}));
        }
        let invocation=response.metadata.as_ref().and_then(|v|v.get("invocation")).ok_or("actual invocation receipt missing")?;
        if invocation["target"]["id"]!=id||invocation["operation"]!=args["operation"]{return Err("actual target/operation differs from review request".into());}
        let result=if let Some(v)=decoded{v}else{
            let identity=request["identity_field"].as_str().ok_or("rendered response needs declared identity field")?;
            json!({"result":catalogue_search::projected_rows(&response.content,identity)?})
        };
        return Ok(json!({"call_id":call.id,"backend_id":invocation["target"]["id"],"tool":tool,"arguments":args["arguments"],"transport_arguments":args,"origin":"judge_readonly_probe","response":result,"response_rendered_original":response.content,"actual_turn":response,"offered_contract":contract.to_openai_json()}));
    }
    if tool!="run_graph"{return Err("unsupported collector tool".into());}
    if !args["graph"].is_string()||args.get("mermaid").is_some(){return Err("named graph only".into());}
    let name=request["name"].as_str().ok_or("missing probe name")?;
    let call=crate::llm::ToolCall::new(format!("customer-{name}"),tool,args.to_string());
    let response=fixture.host.with_backend_id(id,|b|{
        use crate::agent::ToolBox;
        let raw=crate::backend_tools::BackendTools{backend:b};let tools=crate::declare::DeclarationTools{backend:b,inner:&raw};tools.call(&call)
    })?;
    Ok(json!({"call_id":call.id,"backend_id":id,"tool":tool,"arguments":args,"origin":"judge_readonly_probe","response":serde_json::from_str::<Value>(&response.content).unwrap_or(json!(response.content))}))
}

pub(super) fn qualify_fixture(f:&dealer::DealerFixture,s:&Value,proof:&Path)->Result<(),String>{
    let opening=Path::new("/home/lucied/.cache/rag3weaver-build/banc-opening-utc-20261204/banc-opening.json");
    let bytes=std::fs::read(opening).map_err(|e|e.to_string())?;let sha=std::fs::read_to_string(opening.with_extension("sha256")).map_err(|e|e.to_string())?;
    let campaign=campaign::Campaign::from_banc_declaration(Path::new(campaign::REAL_BASE),&bytes,sha.split_whitespace().next().unwrap())?;
    save(proof,"opening-validation.json",&json!({"state":campaign.state()?,"month":campaign.ledger().report("2026-12",&campaign::day()),"provider_constructions":0}));
    // Real foreign task creates a real backend, without starting a model.
    let other=f.host.ouvrir_une_tache(&f.parent_id,"collector-foreign")?;
    let other_files=f.host.teammate_files(&f.parent_id,"collector-foreign")?;
    let setup=crate::llm::ToolCall::new("collector-foreign-setup","create_backend",json!({"template":"donnees","name":"collector-foreign-backend"}).to_string());
    let (_,created)=super::super::teammate_tools::collector_task_call(&f.host,&other.id,other_files,&setup,"collector-foreign-setup")?;
    let foreign:Value=serde_json::from_str(&created.content).map_err(|e|e.to_string())?;
    if foreign["ok"]!=true{return Err(format!("foreign setup failed: {foreign}"));}
    save(proof,"foreign-backend-setup.json",&foreign);
    let id=s["created"]["result"]["backend"].as_str().ok_or("owned target id")?;
    let interfaces=vec![json!({"backend_id":id}),json!({"backend_id":f.task_id})];
    let request=json!({"name":"natural_search","backend_id":id,"tool":"invoke_created_tool","arguments":{"backend":s["created"]["result"]["name"],"operation":"search_vo","arguments":{"query":"Je cherche une 430d xDrive Coupe"}},"read_only_reviewed_by":"Banc","identity_field":s["identity_field"]});
    let result=collect_probe(f,&request,&interfaces);
    save(proof,"collector-search-result.json",&json!({"request":request,"result":result}));
    let search=result?;
    let identity=s["identity_field"].as_str().ok_or("declared identity field missing")?;
    let reference=search["response"]["result"][0][identity].as_str().ok_or("first public reference missing")?;
    let card_request=json!({"name":"natural_card","backend_id":id,"tool":"invoke_created_tool","arguments":{"backend":s["created"]["result"]["name"],"operation":"fiche_vo","arguments":{"filter":{"field":{"key":identity,"value":[{"op":"eq","value":reference}]}}}},"read_only_reviewed_by":"Banc"});
    let card=collect_probe(f,&card_request,&interfaces)?;
    let mut judged:Value=serde_json::from_slice(&std::fs::read(proof.join("customer-proof.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    judged["probes"]["natural_search"]=search.clone();judged["probes"]["natural_card"]=card.clone();
    save(proof,"collector-proof.json",&judged);
    let verdict=std::process::Command::new("python3").arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/banc/concession_oracle.py")).arg("--oracle").arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo-concession/attendu-sur-demande.json")).arg("--proof").arg(proof.join("collector-proof.json")).arg("--output").arg(proof.join("collector-business-verdict.json")).status().map_err(|e|e.to_string())?;
    if !verdict.success(){return Err("independent collector oracle refused".into());}
    let foreign_request=json!({"name":"foreign_refusal","backend_id":id,"tool":"invoke_created_tool","arguments":{"backend":foreign["result"]["name"],"operation":"fiche_vo","arguments":{"filter":{}}},"read_only_reviewed_by":"Banc"});
    let denied=collect_probe(f,&foreign_request,&interfaces)?;save(proof,"collector-foreign-refusal.json",&json!({"foreign_exists":foreign,"request":foreign_request,"receipt":denied}));
    if denied["rejected"]!=true||!denied["response"]["error"].as_str().is_some_and(|e|e.contains("non créé par cette tâche")){return Err("foreign task authority was not explicitly refused".into());}
    // Existing named run_graph use is retained and independently read-only reviewed.
    let legacy=json!({"name":"legacy_card","backend_id":id,"tool":"run_graph","arguments":{"graph":"fiche_vo","arguments":{"filter":{"field":{"key":identity,"value":[{"op":"eq","value":reference}]}}},"dry_run":false},"read_only_reviewed_by":"Banc"});
    let legacy=collect_probe(f,&legacy,&interfaces)?;save(proof,"collector-legacy-run-graph.json",&legacy);
    if legacy["response"]["result"][0]["data"][identity]!=reference{return Err("legacy named graph changed".into());}
    review_admission(&campaign,s,proof)?;
    Ok(())
}


fn review_admission(campaign:&campaign::Campaign,s:&Value,proof:&Path)->Result<(),String>{
    use crate::usage_ledger::{Caller,Tokens};
    let ledger=campaign.ledger();let month=campaign::day()[..7].to_string();let path=ledger.month_path(&month);let before=std::fs::read(&path).map_err(|e|e.to_string())?;
    let caller=Caller{agent:"banc:offline-bound-review".into(),session:"collector-preflight".into(),run:"no-provider-admission-check".into(),human:false};
    let previous=Path::new("/home/lucied/.cache/rag3weaver-build/banc-concession-deepseek-second-20261203-utc/model-inputs");
    let mut reviews=Vec::new();
    for (name,file,definitions) in [("first_real_input_current_initial_catalogue","0002-orchestrator.json",&s["offered"][0]["tools"]),("old_refused_history_current_delivered_catalogue","0007-orchestrator.json",&s["offered"].as_array().unwrap().last().unwrap()["tools"]) ]{
        let capture:Value=serde_json::from_slice(&std::fs::read(previous.join(file)).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
        let turns:Vec<crate::llm::Turn>=serde_json::from_value(capture["messages"].clone()).map_err(|e|e.to_string())?;
        let tools=definitions.as_array().unwrap().iter().map(|d|{let f=&d["function"];crate::tools::ToolDef{name:f["name"].as_str().unwrap().into(),description:f["description"].as_str().unwrap().into(),parameters:f["parameters"].clone()}}).collect();
        let opts=GenOptions{max_tokens:8192,tools,..Default::default()};
        // Observe the exact three native Debug components of input_bound, not JSON length.
        let input=(format!("{turns:?}").len()+format!("{:?}",opts.tools).len()+format!("{:?}",opts.response_format).len()) as u64;
        let combined=Tokens{input:input+2319,output:8192+4096,..Default::default()};
        let checked=ledger.check(campaign::MODEL,false,combined,&caller,false);
        reviews.push(json!({"case":name,"captured_turns":previous.join(file),"current_catalogue_count":opts.tools.len(),"root_input_bound":input,"root_output_bound":8192,"hypothetical_concurrent_scout_input_bound":2319,"hypothetical_concurrent_scout_output_bound":4096,"combined_bound":combined,"admission_check":checked,"accepted":checked.is_ok(),"provider_constructions":0,"not_future_live_input":true}));
    }
    if std::fs::read(&path).map_err(|e|e.to_string())?!=before{return Err("real ledger changed during no-reserve review; refresh needed".into());}
    save(proof,"admission-review.json",&json!({"state":campaign.state()?,"month":ledger.report(&month,&campaign::day()),"reviews":reviews,"ledger_bytes_unchanged":true,"reservations_written":0,"scout_source":"actual historical second-attempt hold, not a free or predicted future call","root_source":"counterfactual real captured turns with current offered tool schemas; native Debug expression unchanged","future_admission_not_guaranteed":true}));
    Ok(())
}
