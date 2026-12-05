// One host, one task, two distinguishable hook attempts. No bus is lent to the graph.
use crate::daemon_host::chat::ChatModel;
use crate::daemon_host::chat_qui_code::{depot_inscrit,hote};
use crate::llm::{CallbackLlm,Llm,MockLlm};
use serde_json::{json,Value};
use std::io::{Read,Write};
use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};
use std::time::{Duration,Instant};
const EMPTY:&str="%% tool: at_turn_start\n%% description: A pure graph that terminates with no output block\n%% param: turn json! -- existing turn facts\n%% result: empty.result\ngraph LR\n    empty[\"RhaiNode(script='``', value=$turn)\"]\n";
fn get(address:std::net::SocketAddr,path:&str)->Value{
    let mut s=std::net::TcpStream::connect(address).unwrap();s.set_read_timeout(Some(Duration::from_secs(30))).unwrap();write!(s,"GET {path} HTTP/1.1\r\nHost: fixture\r\nAuthorization: Bearer diagnostic-host\r\nConnection: close\r\n\r\n").unwrap();let mut raw=String::new();s.read_to_string(&mut raw).unwrap();serde_json::from_str(raw.split_once("\r\n\r\n").map(|(_,b)|b).unwrap_or_default()).unwrap()
}
#[test]
fn ordinary_diagnostics_distinguish_a_skipped_hook_from_a_completed_empty_hook(){
    let d=tempfile::tempdir().unwrap();let(_repo,manifest)=depot_inscrit(d.path(),false);let roots=crate::code_tree::Roots{config:d.path().join("config"),data:d.path().join("data")};let graphs=roots.config.join("templates/teammate/graphs");std::fs::create_dir_all(&graphs).unwrap();std::fs::write(graphs.join("at_turn_start.json"),json!({"scout":{"mode":"off","knows_threshold":0.5,"max_ms":1000,"models":[]}}).to_string()).unwrap();
    let calls=Arc::new(AtomicUsize::new(0));let model:ChatModel={let calls=calls.clone();Arc::new(move |_|->Result<Arc<dyn Llm>,String>{let calls=calls.clone();Ok(Arc::new(CallbackLlm::new("diagnostic-local",32768,move|turns,opts,sink|{calls.fetch_add(1,Ordering::SeqCst);MockLlm::new("Fin locale.").with_context_len(32768).with_tool_calls(vec![("step_done",json!({"item":"","succeeded":true,"done":"observé","remaining":""}).to_string())]).generate(turns,opts,sink)})))})};
    let host=Arc::new(hote(d.path(),model).with_racines_de_code(roots).with_runs_root(d.path().join("runs")));host.se_connaitre();let parent=host.hosted(&manifest).unwrap();host.with_backend(&parent,|_|()).unwrap();assert!(host.memoire_declaree(&parent).unwrap().is_none());
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let address=listener.local_addr().unwrap();let server=crate::daemon_host::DaemonServer::new(tiny_http::Server::from_listener(listener,None).unwrap(),4);struct Served(crate::daemon_host::Stopper,Option<std::thread::JoinHandle<()>>);impl Drop for Served{fn drop(&mut self){self.0.stop();if let Some(h)=self.1.take(){let _=h.join();}}}let stop=server.stopper();let h=host.clone();let _served=Served(stop,Some(std::thread::spawn(move||server.serve(h,Some("diagnostic-host".into())))));
    let wait=|n:usize|{let end=Instant::now()+Duration::from_secs(30);loop{let done=host.teammate_files(&parent.id,"diagnostic").map(|f|f.mailbox().iter().filter(|l|l["kind"]=="ended").count()).unwrap_or(0);let running=host.teammates.lock().unwrap().contains(&format!("{}/diagnostic",parent.id));if(done>=n&&!running)||Instant::now()>=end{break;}std::thread::sleep(Duration::from_millis(20));}};
    let first=host.post_to_teammate(&parent.id,"diagnostic","fixture","request",None,"PRIVATE_CONVERSATION_CANARY skipped",&Value::Null).unwrap();wait(1);
    std::fs::write(graphs.join("at_turn_start.mmd"),EMPTY).unwrap();assert_eq!(host.at_turn_start_graph().unwrap().result(),("empty","result"));
    let second=host.post_to_teammate(&parent.id,"diagnostic","fixture","request",None,"PRIVATE_CONVERSATION_CANARY empty",&Value::Null).unwrap();wait(2);
    let task=host.tache(&parent.id,"diagnostic").unwrap();let files=host.teammate_files(&parent.id,"diagnostic").unwrap();host.journal_des_runs().vider();
    let ordinary_task=get(address,&format!("/ide/teammate?backend={}&task=diagnostic",parent.id));
    let receipts:Vec<Value>=ordinary_task["result"]["mailbox"].as_array().cloned().unwrap_or_default().into_iter().filter(|l|l["kind"]=="turn_start"&&matches!(l["phase"].as_str(),Some("skipped"|"finished"))).collect();
    let mut diagnostics=Vec::new();for receipt in &receipts {if let Some(id)=receipt["execution_id"].as_str(){diagnostics.push(get(address,&format!("/ide/run?backend={}&run={id}",task.id)));}}
    let evidence=json!({"task":{"backend":task.id,"key":files.key},"first_interaction_id":first["line"]["id"],"second_interaction_id":second["line"]["id"],"receipts":receipts,"ordinary_run_api":diagnostics,"ordinary_run_ids":host.journal_des_runs().runs_de(&task.id),"model_calls":calls.load(Ordering::SeqCst),"ended_count":files.mailbox().iter().filter(|l|l["kind"]=="ended").count(),"empty_graph":EMPTY});std::fs::write(std::env::var("ARCHI_PROJECT_EVIDENCE").unwrap(),serde_json::to_vec_pretty(&evidence).unwrap()).unwrap();
    assert_eq!(evidence["ended_count"],2,"both ordinary turns ended: {evidence}");
    assert_eq!(receipts.len(),2,"[first invariant: host hook diagnostics] skipped and completed-empty attempts must be distinguishable from ordinary task diagnostics: {evidence}");
    assert_eq!(receipts[0]["phase"],"skipped");assert_eq!(receipts[0]["reason"],"no_declared_graph_or_optional_services");assert_eq!(receipts[1]["phase"],"finished");assert_eq!(receipts[1]["outcome"],"no_output");assert_ne!(receipts[0]["execution_id"],receipts[1]["execution_id"]);
    for (i,diag) in diagnostics.iter().enumerate(){assert_eq!(diag["ok"],true);let observation=&diag["result"]["added"]["turn_start"];assert_eq!(observation["task"]["backend"],json!(task.id));assert_eq!(observation["execution_id"],receipts[i]["execution_id"]);assert!(!diag.to_string().contains("PRIVATE_CONVERSATION_CANARY"),"no message copied into the hook diagnostic");}
    assert_eq!(diagnostics[0]["result"]["added"]["turn_start"]["lifecycle"],json!(["skipped"]));assert_eq!(diagnostics[1]["result"]["added"]["turn_start"]["lifecycle"],json!(["started","finished"]));
}
