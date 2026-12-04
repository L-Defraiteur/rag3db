// Native HTTP launch: no privileged assignment by the witness after launch.
use crate::daemon_host::chat::ChatModel;
use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn save(v: &Value) {
    let path=std::env::var("ARCHI_PROJECT_EVIDENCE").expect("private evidence destination");
    std::fs::write(path,serde_json::to_vec_pretty(v).unwrap()).unwrap();
}
fn http(address: std::net::SocketAddr, path: &str, body: &Value) -> Value {
    let body=body.to_string();
    let mut socket=std::net::TcpStream::connect(address).unwrap();
    socket.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
    write!(socket,"POST {path} HTTP/1.1\r\nHost: fixture\r\nConnection: close\r\nAuthorization: Bearer project-host-fixture\r\nCookie: rag3weaver_ide=project-user-fixture\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();
    let mut raw=String::new(); socket.read_to_string(&mut raw).unwrap();
    json!({"status":raw.split_whitespace().nth(1),"body":serde_json::from_str::<Value>(raw.split_once("\r\n\r\n").map(|(_,b)|b).unwrap_or_default()).unwrap_or(Value::Null)})
}

#[test]
fn explicit_project_is_seen_and_persisted_before_the_first_http_turn() {
    let d=tempfile::tempdir().unwrap();
    let (root,manifest)=depot_inscrit(d.path(),false);
    let roots=crate::code_tree::Roots {config:d.path().join("config"),data:d.path().join("data")};
    let declarations=json!({"projects":[
        {"id":"aurora-fixture","name":"Aurora fixture","repos":[root],"backends":[]},
        {"id":"borealis-fixture","name":"Borealis fixture","repos":[root],"backends":[]}
    ]});
    std::fs::write(roots.config.join("projects.json"),serde_json::to_vec_pretty(&declarations).unwrap()).unwrap();
    let registry=d.path().join("taches/registre.json");
    let observations=Arc::new(Mutex::new(Vec::<Value>::new()));
    let model:ChatModel={let observations=observations.clone();let registry=registry.clone();Arc::new(move |_| -> Result<Arc<dyn Llm>,String> {
        let observations=observations.clone();let registry=registry.clone();
        Ok(Arc::new(CallbackLlm::new("local-project-observer",32768,move |turns,opts,sink| {
            let disk=std::fs::read(&registry).ok().and_then(|b|serde_json::from_slice::<Value>(&b).ok());
            observations.lock().unwrap().push(json!({"turns":turns,"registry_at_generate":disk,
                "tools":opts.tools.iter().map(|t|json!({"name":t.name,"description":t.description,"parameters":t.parameters})).collect::<Vec<_>>()}));
            MockLlm::new("Observation locale du lancement, sans sélection de projet ni contact de pair.").with_context_len(32768).generate(turns,opts,sink)
        })))
    })};
    let host=Arc::new(hote(d.path(),model).with_racines_de_code(roots.clone()).with_runs_root(d.path().join("runs")).with_user_token("project-user-fixture".into()));
    host.se_connaitre();
    let parent=host.hosted(&manifest).unwrap();host.with_backend(&parent,|_|()).unwrap();
    let before=host.projects().unwrap();
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let address=listener.local_addr().unwrap();
    let server=crate::daemon_host::DaemonServer::new(tiny_http::Server::from_listener(listener,None).unwrap(),4);
    struct Served(crate::daemon_host::Stopper,Option<std::thread::JoinHandle<()>>);
    impl Drop for Served {fn drop(&mut self){self.0.stop();if let Some(h)=self.1.take(){let _=h.join();}}}
    let stop=server.stopper();let h=host.clone();
    let served=Served(stop,Some(std::thread::spawn(move ||server.serve(h,Some("project-host-fixture".into())))));
    let request=json!({"backend":parent.id,"task":"project-choice","kind":"request","text":"Observe le contexte du projet de cette tâche sans décider à ma place.","project":"borealis-fixture"});
    let response=http(address,"/ide/teammate/mailbox",&request);
    let deadline=Instant::now()+Duration::from_secs(30);
    let mailbox=loop {
        let lines=host.teammate_files(&parent.id,"project-choice").map(|f|f.mailbox()).unwrap_or_default();
        if lines.iter().any(|l|l["kind"]=="ended")||Instant::now()>=deadline {break lines;}
        std::thread::sleep(Duration::from_millis(20));
    };
    let seen=observations.lock().unwrap().clone();
    let task=host.tache(&parent.id,"project-choice");
    let in_memory=task.as_ref().map(|t|json!({"project":t.project,"backend":t.id,"agent_key":t.agent_key}));
    let registry_bytes=std::fs::read(&registry).unwrap_or_default();
    drop(served);
    drop(host);
    // A new native host reads only the existing task registry. No set_task_project here.
    let inert:ChatModel=Arc::new(|_| -> Result<Arc<dyn Llm>,String>{Ok(Arc::new(MockLlm::new("must not generate on reopen")))});
    let reopened=hote(d.path(),inert).with_racines_de_code(roots).with_runs_root(d.path().join("runs"));
    let reread=reopened.relire_les_taches();
    let reopened_task=reopened.tache(&parent.id,"project-choice").map(|t|json!({"project":t.project,"backend":t.id,"agent_key":t.agent_key}));
    let evidence=json!({"stage":"before_first_turn_project_judges","request":request,"response":response,"declared_projects":declarations,"projects_before":before,
        "observations":seen,"mailbox":mailbox,"task":in_memory,"registry":serde_json::from_slice::<Value>(&registry_bytes).ok(),
        "reopen_messages":reread,"reopened_task":reopened_task,"registry_unchanged_on_reopen":std::fs::read(&registry).unwrap_or_default()==registry_bytes});
    save(&evidence);
    assert_eq!(evidence["response"]["body"]["ok"],true,"real endpoint accepted the explicit choice: {evidence}");
    assert!(!seen.is_empty(),"first real local generation reached: {evidence}");
    let first=&seen[0];
    let first_registry=first["registry_at_generate"]["ouvertes"].as_array().and_then(|ts|ts.iter().find(|t|t["nom"]=="project-choice"));
    assert_eq!(first_registry.map(|t|t["project"].clone()),Some(json!("borealis-fixture")),"[first invariant: explicit choice before generate] B must be persisted when the first turn starts: {evidence}");
    assert_eq!(evidence["reopened_task"]["project"],"borealis-fixture","B survives native host reopen: {evidence}");
    let first_turns=first["turns"].to_string();
    assert!(first_turns.contains("aurora-fixture")&&first_turns.contains("borealis-fixture"),"[first invariant: declared project context] first turn must receive both declarations and explicit B without inventing a choice: {evidence}");
}
