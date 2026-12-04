//! Actual Agent generations and an executing fixture guard. No real provider.
use super::*;
use crate::llm::{CallbackLlm, MockLlm};
use serde_json::{json,Value};
use std::sync::{Arc,Mutex,atomic::{AtomicUsize,Ordering}};
fn def(name:&str,version:u64)->ToolDef {
    ToolDef{name:name.into(),description:format!("fixture contract v{version}"),parameters:json!({"type":"object","properties":{"version":{"const":version}},"additionalProperties":false})}
}
struct Catalog { stage:AtomicUsize, replacement:bool, calls:Mutex<Vec<String>> }
impl ToolBox for Catalog {
    fn tool_defs(&self)->Vec<ToolDef> {
        if self.stage.load(Ordering::SeqCst)==0 {vec![def("initial",0)]}
        else if self.replacement {vec![def("replacement",1)]} else {Vec::new()}
    }
    fn call(&self,call:&ToolCall)->Turn {
        self.calls.lock().unwrap().push(call.name.clone());
        let allowed=call.name=="manual" || self.tool_defs().iter().any(|d|d.name==call.name);
        if allowed && call.name=="initial" {self.stage.store(1,Ordering::SeqCst);}
        Turn::tool_result(&call.id,&call.name,json!({"ok":allowed,"name":call.name}).to_string())
    }
}
fn run(replacement:bool,explicit:bool,restated:bool)->(Vec<Value>,Vec<String>,Value) {
    let catalog=Catalog{stage:AtomicUsize::new(0),replacement,calls:Mutex::new(Vec::new())};
    let seen=Arc::new(Mutex::new(Vec::new()));let out=seen.clone();
    let model=CallbackLlm::new("capture-provenance",32768,move|turns,opts,sink| {
        let n=out.lock().unwrap().len();
        out.lock().unwrap().push(json!({"tools":opts.tools.iter().map(|d|json!({"name":d.name,"description":d.description,"parameters":d.parameters})).collect::<Vec<_>>(),"choice":format!("{:?}",opts.tool_choice)}));
        let call=if n==0 {Some(("initial",r#"{"version":0}"#))} else if n==1 && replacement {Some(("replacement",r#"{"version":1}"#))} else if n==1 && explicit {Some(("manual",r#"{"version":7}"#))} else {None};
        match call {Some((name,args))=>MockLlm::new("").with_tool_calls(vec![(name,args)]).generate(turns,opts,sink),None=>MockLlm::new("captured").generate(turns,opts,sink)}
    });
    let mut agent=Agent::new(&model,&catalog).with_limits(AgentLimits{max_iterations:5,..Default::default()});
    if explicit {agent=agent.with_gen_options(GenOptions::default().with_tools(vec![def("manual",7)]));}
    if restated {let opts=agent.gen_options().clone();agent=agent.with_gen_options(opts);}
    agent.run(&mut vec![Turn::user("capture current contracts")],&mut crate::llm::StringSink::default()).unwrap();
    let snapshots=seen.lock().unwrap().clone();let calls=catalog.calls.lock().unwrap().clone();
    let refusal=catalog.call(&ToolCall::new("after","initial","{}"));
    (snapshots,calls,serde_json::from_str(&refusal.content).unwrap())
}
#[test]
fn a_replaced_dynamic_name_and_schema_reach_the_real_generation_without_the_retired_name() {
    let (seen,calls,refusal)=run(true,false,false);println!("[replacement] {}",json!({"seen":seen,"calls":calls,"old_guard":refusal}));
    assert_eq!(seen[1]["tools"].as_array().unwrap().len(),1,"{seen:?}");
    assert_eq!(seen[1]["tools"][0]["name"],"replacement");
    assert_eq!(seen[1]["tools"][0]["parameters"]["properties"]["version"]["const"],1);
    assert_eq!(calls,vec!["initial","replacement"]);assert_eq!(refusal["ok"],false);
}
#[test]
fn a_legitimate_explicit_addition_survives_dynamic_revocation_and_is_executed() {
    let (seen,calls,refusal)=run(false,true,false);println!("[explicit] {}",json!({"seen":seen,"calls":calls,"old_guard":refusal}));
    assert_eq!(seen[1]["tools"].as_array().unwrap().len(),1,"{seen:?}");assert_eq!(seen[1]["tools"][0]["name"],"manual");
    assert_eq!(calls,vec!["initial","manual"]);assert_eq!(refusal["ok"],false);
}
#[test]
fn restating_initial_generation_options_does_not_make_dynamic_tools_permanent() {
    let (seen,_,refusal)=run(false,false,true);
    assert!(seen[1]["tools"].as_array().unwrap().is_empty(),"{seen:?}");assert_eq!(refusal["ok"],false);
}

#[test]
fn registered_dialogue_and_messaging_survive_generation_settings_replacement() {
    let source=Catalog{stage:AtomicUsize::new(0),replacement:false,calls:Mutex::new(Vec::new())};
    let seen=Arc::new(Mutex::new(Vec::new()));let out=seen.clone();
    let model=CallbackLlm::new("capture-native-additions",32768,move|turns,opts,sink| {
        *out.lock().unwrap()=opts.tools.iter().map(|d|d.name.clone()).collect::<Vec<_>>();
        MockLlm::new("captured").generate(turns,opts,sink)
    });
    Agent::new(&model,&source).with_postures(Arc::new(crate::postures::Postures::new()))
        .with_messaging(Arc::new(crate::directory::Directory::new())).unwrap()
        .with_gen_options(GenOptions::default())
        .run(&mut vec![Turn::user("capture")],&mut crate::llm::StringSink::default()).unwrap();
    let names=seen.lock().unwrap();
    assert!(names.iter().any(|n|n=="initial"));
    assert!(names.iter().any(|n|n==SEND));
    for def in Agent::dialogue_tools() {assert!(names.contains(&def.name),"{names:?}");}
}
#[test]
fn a_dynamic_schema_replacement_under_the_same_name_reaches_generation_and_execution() {
    struct Same {stage:AtomicUsize}
    impl ToolBox for Same {
        fn tool_defs(&self)->Vec<ToolDef>{vec![def("same",self.stage.load(Ordering::SeqCst) as u64)]}
        fn call(&self,call:&ToolCall)->Turn {
            let expected=self.stage.load(Ordering::SeqCst) as u64;
            let actual:Value=serde_json::from_str(&call.arguments).unwrap();
            let ok=actual["version"]==expected;
            if ok && expected==0 {self.stage.store(1,Ordering::SeqCst);}
            Turn::tool_result(&call.id,&call.name,json!({"ok":ok,"version":expected}).to_string())
        }
    }
    let source=Same{stage:AtomicUsize::new(0)};
    let seen=Arc::new(Mutex::new(Vec::new()));let out=seen.clone();
    let model=CallbackLlm::new("capture-schema",32768,move|turns,opts,sink| {
        let i=out.lock().unwrap().len();out.lock().unwrap().push(opts.tools[0].parameters.clone());
        if i<2 {let args=json!({"version":i}).to_string();MockLlm::new("").with_tool_calls(vec![("same",args.as_str())]).generate(turns,opts,sink)}
        else {MockLlm::new("captured").generate(turns,opts,sink)}
    });
    let mut turns=vec![Turn::user("capture")];
    Agent::new(&model,&source).with_limits(AgentLimits{max_iterations:5,..Default::default()})
        .run(&mut turns,&mut crate::llm::StringSink::default()).unwrap();
    assert_eq!(seen.lock().unwrap()[1]["properties"]["version"]["const"],1);
    for t in turns.iter().filter(|t|t.role=="tool") {let v:Value=serde_json::from_str(&t.content).unwrap();assert_eq!(v["ok"],true);}
}
