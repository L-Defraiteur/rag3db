use super::super::*;
use crate::daemon_host::chat_qui_code::{depot_inscrit,hote};
use crate::dataflow::ask_node::{BusQuestionBox,QuestionBox};
use serde_json::{json,Value};
use std::io::{Read,Write};
use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;
use std::time::{Duration,Instant};

#[test]
fn a_graph_answer_is_persisted_before_its_end_can_be_consumed(){
 let d=tempfile::tempdir().unwrap();let (_,manifest)=depot_inscrit(d.path(),false);
 let host=Arc::new(hote(d.path(),Arc::new(|_|Err("no model in this witness".into()))).with_user_token("answer-human".into()));host.se_connaitre();
 let parent=host.hosted(&manifest).unwrap();host.with_backend(&parent,|_|()).unwrap();
 host.ouvrir_une_tache(&parent.id,"answer-task").unwrap();host.ouvrir_une_tache(&parent.id,"other-task").unwrap();
 let files=host.teammate_files(&parent.id,"answer-task").unwrap();let other=host.teammate_files(&parent.id,"other-task").unwrap();
 let bg=host.task_background(&parent.id,"answer-task").unwrap();
 let qbox=BusQuestionBox{bus:bg.bus.clone(),inbox:bg.inbox.clone(),tool:"recorded-answer".into()};
 let ask=|name:&str| {let handle=host.background.open_question(name,Some(format!("execution-{name}")),"Choose");qbox.ask(&handle,"Choose",&["Borealis".into()],None).unwrap();let end=Instant::now()+Duration::from_secs(3);loop {if let Some(q)=files.mailbox().into_iter().find(|q|q["handle"]==handle){break q;}assert!(Instant::now()<end,"question not delivered");std::thread::sleep(Duration::from_millis(10));}};
 let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let addr=listener.local_addr().unwrap();
 let server=DaemonServer::new(tiny_http::Server::from_listener(listener,None).unwrap(),4);let stop=server.stopper();let h=host.clone();
 struct Served(Stopper,Option<std::thread::JoinHandle<()>>);impl Drop for Served{fn drop(&mut self){self.0.stop();if let Some(h)=self.1.take(){h.join().unwrap();}}}
 let _served=Served(stop,Some(std::thread::spawn(move||server.serve(h,Some("answer-host".into())))));
 let answer=|q:&Value| {let body=json!({"backend":parent.id,"task":"answer-task","kind":"answer","text":"Borealis","reply_to":q["id"]}).to_string();let mut s=std::net::TcpStream::connect(addr).unwrap();s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();write!(s,"POST /ide/teammate/mailbox HTTP/1.1\r\nHost: fixture\r\nConnection: close\r\nAuthorization: Bearer answer-host\r\nX-Rag3weaver-User: answer-human\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();let mut raw=String::new();s.read_to_string(&mut raw).unwrap();raw};
 let human=ask("human");let human_http=answer(&human);let human_end=host.background.end_of(human["handle"].as_str().unwrap());let human_line=files.mailbox().into_iter().find(|l|l["reply_to"]==human["id"]);
 let default=ask("default");host.background.close_unanswered(default["handle"].as_str().unwrap(),Some(json!("Borealis")));let default_end=host.background.end_of(default["handle"].as_str().unwrap());
 let failed=ask("failed");let path=files.mailbox_path();let old=std::fs::metadata(&path).unwrap().permissions();std::fs::set_permissions(&path,std::fs::Permissions::from_mode(0o444)).unwrap();
 let failed_http=answer(&failed);std::fs::set_permissions(&path,old).unwrap();let failed_end=host.background.end_of(failed["handle"].as_str().unwrap());
 let proof=json!({"human_question":human,"human_http":human_http,"human_end":human_end,"human_line":human_line,"human_launcher":format!("{:?}",host.background.launcher_of(human["handle"].as_str().unwrap())),"default_question":default,"default_end":default_end,"failed_question":failed,"failed_http":failed_http,"failed_end":failed_end,"mailbox":files.mailbox(),"other_mailbox":other.mailbox()});
 let p=std::path::PathBuf::from(std::env::var("ARCHI_ANSWER_PROOF").unwrap());assert!(!p.exists());std::fs::write(&p,serde_json::to_vec_pretty(&proof).unwrap()).unwrap();
 assert!(human_http.starts_with("HTTP/1.1 200"),"{proof}");assert_eq!(proof["human_line"]["by"]["kind"],"human");assert_eq!(proof["human_end"]["résultat"],"Borealis");assert_eq!(proof["human_launcher"],"Run(Some(\"execution-human\"))");
 assert_eq!(proof["default_end"]["défaut"],true);assert!(!files.mailbox().iter().any(|l|l["reply_to"]==default["id"]));
 let refusal:Value=serde_json::from_str(failed_http.split_once("\r\n\r\n").unwrap().1).unwrap();
 assert!(refusal["error"].as_str().is_some_and(|e|e.contains("Permission denied")),"write refusal must reach the real HTTP JSON contract: {refusal}");
 assert!(failed_end.is_none(),"first invariant: failed persistence must not publish a consumable answer: {proof}");
 assert!(!files.mailbox().iter().any(|l|l["reply_to"]==failed["id"]));assert!(other.mailbox().is_empty());
}
