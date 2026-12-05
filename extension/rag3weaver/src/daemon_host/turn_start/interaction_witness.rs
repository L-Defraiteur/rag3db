// Reachability precedes envelope assertions; no scout or memory is added for this witness.
use crate::daemon_host::chat::ChatModel;
use crate::daemon_host::chat_qui_code::{depot_inscrit,hote};
use crate::llm::{CallbackLlm,Llm,MockLlm};
use serde_json::{json,Value};
use std::io::{Read,Write};
use std::sync::{Arc,Mutex};
use std::time::{Duration,Instant};
const GRAPH:&str=r#"%% tool: at_turn_start
%% description: Observe the host turn facts and classify a free input or a correlated answer
%% param: turn json! -- existing JSON port, with host facts
%% result: observe.result
graph LR
    observe["RhaiNode(script='let classification = `free`; if input.contains(`interaction`) && input.contains(`question`) { if input.interaction.contains(`reply_to`) && input.interaction.reply_to == input.question.id { classification = `correlated`; } } #{ recall: `INTERACTION-DAG:` + classification, trace: #{ received: input, decision: classification } }', value=$turn)"]
"#;
#[test]
fn a_declared_turn_graph_receives_the_human_interaction_without_optional_services(){
    let d=tempfile::tempdir().unwrap();let(_repo,manifest)=depot_inscrit(d.path(),false);
    let roots=crate::code_tree::Roots{config:d.path().join("config"),data:d.path().join("data")};
    let graphs=roots.config.join("templates/teammate/graphs");std::fs::create_dir_all(&graphs).unwrap();
    std::fs::write(graphs.join("at_turn_start.mmd"),GRAPH).unwrap();
    std::fs::write(graphs.join("at_turn_start.json"),json!({"scout":{"mode":"off","knows_threshold":0.5,"max_ms":1000,"models":[]}}).to_string()).unwrap();
    let seen=Arc::new(Mutex::new(Vec::<Value>::new()));
    let model:ChatModel={let seen=seen.clone();Arc::new(move |_|->Result<Arc<dyn Llm>,String>{let seen=seen.clone();Ok(Arc::new(CallbackLlm::new("local-interaction-observer",32768,move|turns,opts,sink|{
        let n={let mut observations=seen.lock().unwrap();let n=observations.len();observations.push(json!(turns));n};
        let (tool,args)=match n {
            1 => ("edit_plan",json!({"plan":{"request":"Question corrélée","proposal":"Demander une réponse puis clore","items":[{"id":"choix","text":"Demander une réponse","status":"blocked","alone":false,"question":"Quel identifiant veux-tu examiner ?"}]}})),
            2 => ("step_done",json!({"item":"","succeeded":true,"done":"question posée","remaining":"réponse humaine"})),
            3 => ("edit_plan",json!({"close":{"outcome":"accomplished","reason":"réponse reçue","concepts":["interaction"]}})),
            _ => ("step_done",json!({"item":"","succeeded":true,"done":"observation terminée","remaining":""})),
        };
        MockLlm::new("Observation locale sans sélection de projet.").with_context_len(32768).with_tool_calls(vec![(tool,args.to_string())]).generate(turns,opts,sink)
    })))})};
    let host=Arc::new(hote(d.path(),model).with_racines_de_code(roots).with_runs_root(d.path().join("runs")).with_user_token("interaction-human".into()));host.se_connaitre();let parent=host.hosted(&manifest).unwrap();host.with_backend(&parent,|_|()).unwrap();
    let graph=host.at_turn_start_graph().expect("the real host loads the declared replacement");
    assert_eq!(graph.result(), ("observe", "result"), "the custom graph must be loaded, not a fallback");
    graph.instantiate(&json!({"turn":{"request":"synthetic","recent":"","recall":false,"scout":false,"threshold":0.5}})).expect("the existing JSON argument binds before execution");
    let memory=host.memoire_declaree(&parent).unwrap();let mode=host.scout_settings().mode;assert!(memory.is_none()&&mode=="off","no optional service activated");
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let address=listener.local_addr().unwrap();let server=crate::daemon_host::DaemonServer::new(tiny_http::Server::from_listener(listener,None).unwrap(),4);
    struct Served(crate::daemon_host::Stopper,Option<std::thread::JoinHandle<()>>);impl Drop for Served{fn drop(&mut self){self.0.stop();if let Some(h)=self.1.take(){let _=h.join();}}}
    let stop=server.stopper();let h=host.clone();let _served=Served(stop,Some(std::thread::spawn(move||server.serve(h,Some("interaction-host".into())))));
    let post=|body:Value|->Value {
    let body=body.to_string();
    let mut socket=std::net::TcpStream::connect(address).unwrap();socket.set_read_timeout(Some(Duration::from_secs(30))).unwrap();write!(socket,"POST /ide/teammate/mailbox HTTP/1.1\r\nHost: fixture\r\nConnection: close\r\nAuthorization: Bearer interaction-host\r\nX-Rag3weaver-User: interaction-human\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();let mut raw=String::new();socket.read_to_string(&mut raw).unwrap();
    serde_json::from_str(raw.split_once("\r\n\r\n").map(|(_,b)|b).unwrap_or_default()).unwrap()
    };
    let response=post(json!({"backend":parent.id,"task":"interaction","kind":"request","text":"Je choisis le projet Borealis fixture."}));
    let files=host.teammate_files(&parent.id,"interaction").unwrap();let end=Instant::now()+Duration::from_secs(30);
    while !files.mailbox().iter().any(|l|l["kind"]=="ended")&&Instant::now()<end{std::thread::sleep(Duration::from_millis(20));}
    let lines=files.mailbox();let task=host.tache(&parent.id,"interaction").unwrap();let observed=seen.lock().unwrap().clone();
    let envelope=lines.iter().find(|l|l["kind"]=="request"&&l["from"]!="host").cloned().unwrap_or(Value::Null);
    let trace=lines.iter().find(|l|l.get("received").is_some()).cloned();
    let evidence=json!({"stage":"before_graph_reachability_judge","declared_graph":GRAPH,"graph_loaded_and_instantiated":true,"memory":memory,"scout_mode":mode,"response":response,"task":{"parent":task.parent,"name":task.nom,"backend":task.id},"human_line":envelope,"observed_turns":observed,"mailbox":lines,"graph_trace":trace});
    std::fs::write(std::env::var("ARCHI_PROJECT_EVIDENCE").unwrap(),serde_json::to_vec_pretty(&evidence).unwrap()).unwrap();
    assert_eq!(response["ok"],true,"real request accepted: {evidence}");assert_eq!(envelope["by"]["kind"],"human");assert!(envelope["id"].is_string()&&envelope.get("reply_to").is_none(),"free input actually received: {evidence}");
    assert!(trace.is_some(),"[first invariant: declared DAG reached] a service-free declared turn graph must run before envelope judges: {evidence}");
    let received=&trace.as_ref().unwrap()["received"];assert_eq!(received["task"]["backend"],json!(task.id));assert_eq!(received["interaction"]["id"],envelope["id"]);assert_eq!(received["interaction"]["by"],envelope["by"]);assert!(received["interaction"].get("reply_to").is_none());assert_eq!(trace.unwrap()["decision"],"free");
    // The question is created by a real model tool call, never appended by the judge.
    let asked=post(json!({"backend":parent.id,"task":"interaction","kind":"request","text":"Pose une question puis attends ma réponse."}));
    let deadline=Instant::now()+Duration::from_secs(30);
    let question=loop {
        if let Some(q)=files.mailbox().into_iter().find(|l|l["kind"]=="question"&&l["from"]=="teammate") {break q;}
        assert!(Instant::now()<deadline,"real question not reached: {:?}",files.mailbox());
        std::thread::sleep(Duration::from_millis(20));
    };
    let answered=post(json!({"backend":parent.id,"task":"interaction","kind":"answer","reply_to":question["id"],"text":"borealis-fixture"}));
    while files.mailbox().iter().filter(|l|l["kind"]=="ended").count()<2&&Instant::now()<deadline {std::thread::sleep(Duration::from_millis(20));}
    let after=files.mailbox();let actual_answer=after.iter().find(|l|l["kind"]=="answer"&&l["reply_to"]==question["id"]).cloned().unwrap_or(Value::Null);
    let answer_trace=after.iter().find(|l|l["received"]["interaction"]["id"]==actual_answer["id"]&&actual_answer["id"].is_string()).cloned();
    let second_evidence=json!({"stage":"after_correlated_answer","free_evidence":evidence,"question_request":asked,"question":question,"answer_response":answered,"human_answer":actual_answer,"answer_trace":answer_trace,"mailbox":after,"observed_turns":seen.lock().unwrap().clone()});
    std::fs::write(std::env::var("ARCHI_PROJECT_EVIDENCE").unwrap(),serde_json::to_vec_pretty(&second_evidence).unwrap()).unwrap();
    assert_eq!(second_evidence["question_request"]["ok"],true);assert_eq!(second_evidence["answer_response"]["ok"],true);
    assert!(answer_trace.is_some(),"the real correlated answer reaches the same DAG: {second_evidence}");
    let received=&answer_trace.as_ref().unwrap()["received"];assert_eq!(received["interaction"],actual_answer);assert_eq!(received["question"]["id"],question["id"]);assert_eq!(received["interaction"]["by"]["kind"],"human");assert_eq!(answer_trace.unwrap()["decision"],"correlated");
}
