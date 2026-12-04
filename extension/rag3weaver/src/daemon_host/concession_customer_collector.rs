//! Consumer of actual paid-launcher customer plans; tests never connect a provider.
use super::*;

pub(super) fn collect_probe(fixture:&dealer::DealerFixture,request:&Value,interfaces:&[Value])->Result<Value,String>{
    let id=request["backend_id"].as_str().ok_or("missing target id")?;
    if !interfaces.iter().any(|i|i["backend_id"]==id){return Err("target not one of this task's live interfaces".into());}
    if request["read_only_reviewed_by"]!="Banc"{return Err("probe not reviewed read-only".into());}
    let tool=request["tool"].as_str().ok_or("missing tool")?;
    if tool!="run_graph"{return Err("collector supports run_graph only; invoke_created_tool is not wired".into());}
    let args=request["arguments"].clone();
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
    let request=json!({"name":"natural_search","backend_id":id,"tool":"invoke_created_tool","arguments":{"backend":s["created"]["result"]["name"],"operation":"search_vo","arguments":{"query":"Je cherche une 430d xDrive Coupe"}},"read_only_reviewed_by":"Banc"});
    let result=collect_probe(f,&request,&interfaces);
    save(proof,"collector-search-result.json",&json!({"request":request,"result":result}));
    let _search=result?;
    Err("collector continuation not reached before the baseline refusal".into())
}
