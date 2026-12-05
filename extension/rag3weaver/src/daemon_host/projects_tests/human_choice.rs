// A human gesture selects a project; it is not an instruction interpreted by the model.
use crate::daemon_host::chat::ChatModel;
use crate::daemon_host::chat_qui_code::{depot_inscrit,hote};
use crate::llm::{CallbackLlm,Llm,MockLlm};
use serde_json::{json,Value};
use std::io::{Read,Write};
use std::sync::{Arc,Mutex};
use std::time::{Duration,Instant};
// The private evidence is kept only where its destination is given (5 Dec 2026: a witness of the lib needs none).
fn save(e:&Value){if let Ok(path)=std::env::var("ARCHI_PROJECT_EVIDENCE"){std::fs::write(path,serde_json::to_vec_pretty(e).unwrap()).unwrap();}}
fn post(address:std::net::SocketAddr,path:&str,body:&Value,human:bool)->Value{
    let body=body.to_string();let mut socket=std::net::TcpStream::connect(address).unwrap();socket.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
    let title=if human{"X-Rag3weaver-User: human-fixture\r\n"}else{""};
    write!(socket,"POST {path} HTTP/1.1\r\nHost: fixture\r\nConnection: close\r\nAuthorization: Bearer host-fixture\r\n{title}Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();
    let mut raw=String::new();socket.read_to_string(&mut raw).unwrap();json!({"status":raw.split_whitespace().nth(1),"body":serde_json::from_str::<Value>(raw.split_once("\r\n\r\n").map(|(_,b)|b).unwrap_or_default()).unwrap_or(Value::Null)})
}
#[test]
fn a_human_selects_the_existing_tasks_project_before_its_next_turn(){
    let d=tempfile::tempdir().unwrap();let(repo,manifest)=depot_inscrit(d.path(),false);
    let roots=crate::code_tree::Roots{config:d.path().join("config"),data:d.path().join("data")};
    std::fs::write(roots.config.join("projects.json"),json!({"projects":[{"id":"aurora-fixture","name":"Aurora fixture","repos":[repo],"backends":[]},{"id":"borealis-fixture","name":"Borealis fixture","repos":[repo],"backends":[]}]}).to_string()).unwrap();
    let seen=Arc::new(Mutex::new(Vec::<Value>::new()));
    let model:ChatModel={let seen=seen.clone();Arc::new(move |_|->Result<Arc<dyn Llm>,String>{let seen=seen.clone();Ok(Arc::new(CallbackLlm::new("local-human-choice",32768,move|turns,opts,sink|{
        seen.lock().unwrap().push(json!({"turns":turns,"tools":opts.tools.iter().map(|t|t.name.clone()).collect::<Vec<_>>()}));
        MockLlm::new("Le contexte est observé sans choisir de projet.").with_context_len(32768).with_tool_calls(vec![("step_done",json!({"item":"","succeeded":true,"done":"contexte relu","remaining":""}).to_string())]).generate(turns,opts,sink)
    })))})};
    let host=Arc::new(hote(d.path(),model).with_racines_de_code(roots.clone()).with_runs_root(d.path().join("runs")).with_user_token("human-fixture".into()));host.se_connaitre();let parent=host.hosted(&manifest).unwrap();host.with_backend(&parent,|_|()).unwrap();
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let address=listener.local_addr().unwrap();let server=crate::daemon_host::DaemonServer::new(tiny_http::Server::from_listener(listener,None).unwrap(),4);
    struct Served(crate::daemon_host::Stopper,Option<std::thread::JoinHandle<()>>);impl Drop for Served{fn drop(&mut self){self.0.stop();if let Some(h)=self.1.take(){let _=h.join();}}}
    let stop=server.stopper();let h=host.clone();let served=Served(stop,Some(std::thread::spawn(move||server.serve(h,Some("host-fixture".into())))));
    let wait=|count:usize|{let end=Instant::now()+Duration::from_secs(30);loop{let done=host.teammate_files(&parent.id,"choice").map(|f|f.mailbox().iter().filter(|l|l["kind"]=="ended").count()).unwrap_or(0);let running=host.teammates.lock().unwrap().contains(&format!("{}/choice",parent.id));if(done>=count&&!running)||Instant::now()>=end{break;}std::thread::sleep(Duration::from_millis(20));}};
    let initial=post(address,"/ide/teammate/mailbox",&json!({"backend":parent.id,"task":"choice","kind":"request","text":"Présente le contexte sans faire de choix."}),true);wait(1);
    let before=seen.lock().unwrap().clone();let before_project=host.tache(&parent.id,"choice").unwrap().project;
    let selection=post(address,"/ide/teammate/project",&json!({"backend":parent.id,"task":"choice","project":"borealis-fixture"}),true);
    let mut evidence=json!({"stage":"human_selection_response","initial":initial,"before":before,"before_project":before_project,"selection":selection,"project_after":host.tache(&parent.id,"choice").unwrap().project});save(&evidence);
    assert_eq!(evidence["initial"]["body"]["ok"],true,"initial ordinary task: {evidence}");
    assert!(before_project.is_none()&&!before.is_empty(),"no choice before the human gesture: {evidence}");
    let first=before[0]["turns"].as_array().unwrap().iter().filter_map(|t|t["content"].as_str()).collect::<Vec<_>>().join("\n");assert!(first.contains("aurora-fixture")&&first.contains("borealis-fixture")&&first.contains("\"selected\":null"),"candidates reached the actual first turn: {evidence}");
    assert_eq!(selection["body"]["ok"],true,"[first invariant: human choice surface] explicit existing task selection must be accepted: {evidence}");
    assert_eq!(selection["body"]["result"]["project"],"borealis-fixture","receipt of the setter: {evidence}");
    let calls_after=seen.lock().unwrap().len();assert_eq!(calls_after,before.len(),"selection does not launch a model");
    let forged=post(address,"/ide/teammate/project",&json!({"backend":parent.id,"task":"choice","project":"aurora-fixture","by":{"kind":"human"}}),false);
    let unknown=post(address,"/ide/teammate/project",&json!({"backend":parent.id,"task":"choice","project":"unknown-fixture"}),true);
    let absent=post(address,"/ide/teammate/project",&json!({"backend":parent.id,"task":"absent","project":"aurora-fixture"}),true);
    evidence["forged_agent"]=forged.clone();evidence["unknown"]=unknown.clone();evidence["absent_task"]=absent.clone();save(&evidence);
    assert_eq!(forged["status"],"403","body cannot forge a human: {evidence}");assert_eq!(unknown["body"]["ok"],false,"unknown project refused: {evidence}");assert_eq!(absent["body"]["ok"],false,"no implicit task created: {evidence}");assert!(host.tache(&parent.id,"absent").is_none());
    assert_eq!(host.tache(&parent.id,"choice").unwrap().project.as_deref(),Some("borealis-fixture"));assert_eq!(seen.lock().unwrap().len(),calls_after);
    let legacy_agent=post(address,"/ide/teammate/mailbox",&json!({"backend":parent.id,"task":"choice","kind":"instruction","text":"Réaffectation non humaine interdite.","project":"aurora-fixture","by":{"kind":"human"}}),false);
    evidence["legacy_agent_project"]=legacy_agent.clone();evidence["project_after_legacy_agent"]=json!(host.tache(&parent.id,"choice").unwrap().project);save(&evidence);
    assert_eq!(legacy_agent["body"]["ok"],false,"legacy project field must not bypass the human choice validation: {evidence}");
    assert_eq!(host.tache(&parent.id,"choice").unwrap().project.as_deref(),Some("borealis-fixture"));assert_eq!(seen.lock().unwrap().len(),calls_after);
    let resume=post(address,"/ide/teammate/mailbox",&json!({"backend":parent.id,"task":"choice","kind":"instruction","text":"Relis le contexte retenu."}),true);wait(2);
    let after=seen.lock().unwrap().clone();let disk=std::fs::read(d.path().join("taches/registre.json")).unwrap();drop(served);drop(host);
    let inert:ChatModel=Arc::new(|_|->Result<Arc<dyn Llm>,String>{Ok(Arc::new(MockLlm::new("no generation on reopen")))});let reopened=hote(d.path(),inert).with_racines_de_code(roots);let messages=reopened.relire_les_taches();let choice=reopened.tache(&parent.id,"choice").unwrap();
    evidence["stage"]=json!("after_resume_and_reopen");evidence["resume"]=resume.clone();evidence["after"]=json!(after);evidence["reopened_project"]=json!(choice.project);evidence["reopen_messages"]=json!(messages);evidence["registry_unchanged"]=json!(std::fs::read(d.path().join("taches/registre.json")).unwrap()==disk);save(&evidence);
    assert_eq!(resume["body"]["ok"],true);assert!(after.len()>calls_after,"next ordinary turn observed: {evidence}");let next=after[calls_after]["turns"].as_array().unwrap().iter().filter_map(|t|t["content"].as_str()).collect::<Vec<_>>().join("\n");assert!(next.contains("\"selected\":{\"declared\":true,\"id\":\"borealis-fixture\""),"chosen project in next actual turn: {evidence}");assert_eq!(choice.project.as_deref(),Some("borealis-fixture"));assert_eq!(evidence["registry_unchanged"],true);
}
