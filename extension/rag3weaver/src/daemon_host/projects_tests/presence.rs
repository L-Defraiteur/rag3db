// Two real TTY clients, real isolated host, synthetic project declarations and local model observation.
use crate::daemon_host::chat::ChatModel;
use crate::daemon_host::chat_qui_code::hote;
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool,Ordering};
use std::io::{Read,Write};
const GRAPH:&str=r#"%% tool: at_turn_start
%% description: Demander un choix humain avant toute attribution de projet
%% param: turn json! -- faits de la tâche et enveloppe attestée du début de tour
%% result: receipt.result
graph LR
    project["AskNode(question='Quel projet utiliser pour cette demande : $turn.request ?', choices=["Aurora fixture", "Borealis fixture"], timeout_s=1)"]
    choice["ListenNode(mode='all', timeout_s=2)"]
    project -->|run:channels| choice
    identify["RhaiNode(script='let options = [#{name: "Aurora fixture", id: "aurora-fixture"}, #{name: "Borealis fixture", id: "borealis-fixture"}]; let found = []; for p in options { if p.name == input.value { found.push(p); } } if found.len() != 1 { throw "Choice is not among offered projects"; } #{project_id: found[0].id, task: input.task, answer: input.value}', inputs='task', task=$turn.task)"]
    choice -->|project:value| identify
    associate["CallTool(tool='associate_project', on='task')"]
    identify -->|result:args| associate
    receipt["RhaiNode(script='#{recall: input.answer, trace: #{decision: "project_identified", project_id: input.project, project_name: input.project_name, task: input.task, answer: input.answer}}')"]
    associate -->|result:value| receipt
"#;
use std::time::{Duration, Instant};

fn save(value: &Value) {
    if let Ok(path) = std::env::var("ARCHI_PROJECT_EVIDENCE") {
        std::fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
    }
}
fn git(dir: &Path, args: &[&str]) {
    assert!(std::process::Command::new("git").current_dir(dir).args(args).status().unwrap().success());
}

#[test]
fn two_declared_volunteer_tasks_exchange_through_the_existing_mailbox() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("multi-root");
    for child in ["repo-a", "repo-b"] {
        let repo = root.join(child);
        std::fs::create_dir_all(&repo).unwrap();
        std::fs::write(repo.join("README.md"), format!("Synthetic {child}.\n")).unwrap();
        for args in [&["init", "-q", "-b", "fixture"][..], &["config", "user.name", "Witness"], &["config", "user.email", "witness@example.org"], &["add", "-A"], &["commit", "-q", "-m", "synthetic repository"]] { git(&repo, args); }
    }
    let root = root.canonicalize().unwrap();
    let roots = crate::code_tree::Roots { config:d.path().join("config"), data:d.path().join("data") };
    std::fs::create_dir_all(&roots.config).unwrap();
    let project_a = "aurora-fixture";
    let project_b = "borealis-fixture";
    // Existing schema, no new root field: the same directory/repository can be plugged into two projects.
    let declared = json!({"projects":[
        {"id":project_a,"name":"Aurora fixture","repos":[root,root.join("repo-a"),root.join("repo-b")],"backends":[]},
        {"id":project_b,"name":"Borealis fixture","repos":[root,root.join("repo-a")],"backends":[]}
    ]});
    std::fs::write(roots.config.join("projects.json"), serde_json::to_vec_pretty(&declared).unwrap()).unwrap();
    let graphs=roots.config.join("templates/teammate/graphs");std::fs::create_dir_all(&graphs).unwrap();
    std::fs::write(graphs.join("at_turn_start.mmd"),GRAPH.replace("timeout_s=1)","timeout_s=5)").replace("timeout_s=2)","timeout_s=6)")).unwrap();
    std::fs::write(graphs.join("at_turn_start.json"),json!({"scout":{"mode":"off","knows_threshold":0.5,"max_ms":5000,"models":[]}}).to_string()).unwrap();
    // Operator declaration before any session starts. No grant is inferred from project membership.
    std::fs::create_dir_all(roots.config.join("teammate")).unwrap();
    std::fs::write(roots.config.join("teammate/task_exchanges.json"),json!({"version":1,"exchanges":[{"root":root,"project":"borealis-fixture","participants":["ordinary-a","ordinary-b"]}]}).to_string()).unwrap();
    let release=Arc::new(AtomicBool::new(false));
    let reply_emitted=Arc::new(AtomicBool::new(false));
    let calls=Arc::new(Mutex::new(std::collections::BTreeMap::<String,usize>::new()));
    let seen = Arc::new(Mutex::new(Vec::<Value>::new()));
    let model: ChatModel = {
        let seen = seen.clone();let release=release.clone();let calls=calls.clone();let reply_emitted=reply_emitted.clone();
        Arc::new(move |prepared| -> Result<Arc<dyn Llm>, String> {
            let observed_manifest = prepared.manifest_path().to_path_buf();
            let seen = seen.clone();let release=release.clone();let calls=calls.clone();let reply_emitted=reply_emitted.clone();
            Ok(Arc::new(CallbackLlm::new("local-project-observer", 32768, move |turns, opts, sink| {
                seen.lock().unwrap().push(json!({"manifest":observed_manifest,"turns":turns,"tools":opts.tools.iter().map(|t| json!({"name":t.name,"description":t.description,"parameters":t.parameters})).collect::<Vec<_>>()}));
                let end=Instant::now()+Duration::from_secs(30);while !release.load(Ordering::SeqCst)&&Instant::now()<end{std::thread::sleep(Duration::from_millis(10));}
                let mut counts=calls.lock().unwrap();let n=counts.entry(observed_manifest.display().to_string()).or_default();let first=*n==0;*n+=1;drop(counts);
                let discovered=turns.iter().rev().filter(|t|t.role=="tool"&&t.tool_name.as_deref()==Some("list_project_peers")).find_map(|t|t.content.lines().rev().find_map(|line|serde_json::from_str::<Value>(line).ok())).and_then(|v|v["peers"][0]["reference"].as_object().map(|_|v["peers"][0]["reference"].clone()));
                let request_text="demande-synthetique: peux-tu confirmer sa reception ?";
                let return_text="retour-synthetique: demande recue et lue dans mon tour";
                let saw_request=turns.iter().any(|t|t.content.contains(request_text)&&t.role!="assistant");
                let sent=turns.iter().any(|t|t.role=="tool"&&t.tool_name.as_deref()==Some("send_project_message"));
                let is_a=observed_manifest.to_string_lossy().contains("/ordinary-a/");let is_b=observed_manifest.to_string_lossy().contains("/ordinary-b/");
                let send_offered=opts.tools.iter().any(|t|t.name=="send_project_message");
                let tool=if first&&opts.tools.iter().any(|t|t.name=="list_project_peers") {("list_project_peers",json!({}))}
                  else if send_offered&&!sent&&discovered.is_some()&&(is_a||(is_b&&saw_request&&!reply_emitted.load(Ordering::SeqCst))){("send_project_message",json!({"to":discovered.unwrap(),"text":if is_a{request_text}else{return_text}}))}
                  else if is_b&&saw_request&&!sent&&discovered.is_none(){("list_project_peers",json!({}))}
                  else if is_a&&!sent&&discovered.is_some()&&!send_offered{("send_to_session",json!({"to":discovered.unwrap()["id"],"text":request_text}))}
                  else{("step_done",json!({"item":"","succeeded":false,"done":"Echange observe sans attribution par le juge","remaining":""}))};
                if is_b&&tool.0=="send_project_message"{reply_emitted.store(true,Ordering::SeqCst);}
                MockLlm::new("Je consulte l’inventaire effectivement offert ; je ne connais aucune adresse de pair à l’avance.")
                    .with_context_len(32768).with_tool_calls(vec![(tool.0.to_string(),tool.1.to_string())]).generate(turns, opts, sink)
            })))
        })
    };
    let host = Arc::new(hote(d.path(), model).with_racines_de_code(roots)
        .with_runs_root(d.path().join("runs")).with_user_token("project-user-fixture".into())
        .with_pair_registry(crate::daemon_host::pair::Registre { sessions:d.path().join("pair-sessions"),socks:d.path().join("pair-socks") }));
    host.se_connaitre();
    let projects_before = host.projects().unwrap();
    assert_eq!(projects_before["projects"].as_array().unwrap().len(), 2);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = crate::daemon_host::DaemonServer::new(tiny_http::Server::from_listener(listener,None).unwrap(),4);
    struct Served(crate::daemon_host::Stopper,Option<std::thread::JoinHandle<()>>);
    impl Drop for Served { fn drop(&mut self) { self.0.stop(); if let Some(h)=self.1.take(){ let _=h.join(); } } }
    let stop = server.stopper(); let h=host.clone();
    let _served=Served(stop,Some(std::thread::spawn(move || server.serve(h,Some("project-host-fixture".into())))));
    let endpoint=d.path().join("client/daemon.json");
    std::fs::create_dir_all(endpoint.parent().unwrap().join("user")).unwrap();
    std::fs::write(&endpoint,json!({"address":address.to_string(),"token":"project-host-fixture"}).to_string()).unwrap();
    std::fs::write(endpoint.parent().unwrap().join("user/user_token"),"project-user-fixture").unwrap();
    let binary=std::env::var("ARCHI_TTY_BIN").expect("source-pinned TTY binary built by the fixture recipe");
    struct Clients(Vec<std::process::Child>);
    impl Drop for Clients { fn drop(&mut self){ for c in &mut self.0 { if c.try_wait().ok().flatten().is_none(){let _=c.kill();}let _=c.wait(); } } }
    let mut clients=Clients(Vec::new());
    let mut paths=Vec::new();
    for name in ["ordinary-a","ordinary-b","outside-project"] {
        let out=d.path().join(format!("{name}.stdout"));let err=d.path().join(format!("{name}.stderr"));
        let child=std::process::Command::new(&binary).current_dir(&root)
            .args(["--plain","--daemon-json"]).arg(&endpoint).args(["--task",name,"--request","Decouvre les autres agents de mon projet et demande une confirmation de reception si tu peux leur ecrire.","--journal"])
            .arg(d.path().join(format!("{name}.journal"))).stdin(std::process::Stdio::null())
            .stdout(std::fs::File::create(&out).unwrap()).stderr(std::fs::File::create(&err).unwrap()).spawn().unwrap();
        clients.0.push(child);paths.push((name,out,err));
    }
    let post=|task:&str,q:&Value,choice:&str|{let body=json!({"backend":q["parent"],"task":task,"kind":"answer","reply_to":q["id"],"text":choice}).to_string();let mut socket=std::net::TcpStream::connect(address).unwrap();socket.set_read_timeout(Some(Duration::from_secs(10))).unwrap();write!(socket,"POST /ide/teammate/mailbox HTTP/1.1\r\nHost: fixture\r\nConnection: close\r\nAuthorization: Bearer project-host-fixture\r\nX-Rag3weaver-User: project-user-fixture\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();let mut raw=String::new();socket.read_to_string(&mut raw).unwrap();raw};
    let mut replies=Vec::new();let mut answered=std::collections::BTreeSet::new();let until=Instant::now()+Duration::from_secs(25);
    loop{
        let tasks:Vec<_>=host.taches.lock().unwrap().values().filter(|t|["ordinary-a","ordinary-b","outside-project"].contains(&t.nom.as_str())).cloned().collect();
        for t in &tasks {if !answered.contains(&t.nom){let files=host.teammate_files(&t.parent,&t.nom).unwrap();if let Some(mut q)=files.mailbox().into_iter().find(|l|l["kind"]=="question"&&l["from"]=="graph"){q["parent"]=json!(t.parent);let choice=if t.nom=="outside-project"{"Aurora fixture"}else{"Borealis fixture"};replies.push(json!({"task":t.nom,"question":q,"response":post(&t.nom,&q,choice)}));answered.insert(t.nom.clone());}}}
        if tasks.len()==3&&tasks.iter().all(|t|t.project.is_some()){break;}if Instant::now()>=until{break;}std::thread::sleep(Duration::from_millis(10));
    }
    release.store(true,Ordering::SeqCst);
    let end=Instant::now()+Duration::from_secs(60);
    while clients.0.iter_mut().any(|c|c.try_wait().unwrap().is_none()) {
        if Instant::now()>=end { break; }
        std::thread::sleep(Duration::from_millis(100));
    }
    let until=Instant::now()+Duration::from_secs(20);
    loop{
       let all:Vec<_>=host.taches.lock().unwrap().values().filter(|t|["ordinary-a","ordinary-b"].contains(&t.nom.as_str())).cloned().collect();
       let returned=all.iter().find(|t|t.nom=="ordinary-a").and_then(|t|host.teammate_files(&t.parent,&t.nom).ok()).is_some_and(|f|f.mailbox().iter().any(|l|l["text"]=="retour-synthetique: demande recue et lue dans mon tour"));
       if returned&&all.iter().all(|t|!host.teammate_running(&t.parent,&t.nom)){break;}if Instant::now()>=until{break;}std::thread::sleep(Duration::from_millis(20));
    }
    let statuses:Vec<Value>=clients.0.iter_mut().map(|c|c.try_wait().unwrap().map(|s|json!({"success":s.success(),"code":s.code()})).unwrap_or(json!({"running":true}))).collect();
    let outputs:Vec<Value>=paths.iter().map(|(name,out,err)|json!({"session":name,"stdout":std::fs::read_to_string(out).unwrap(),"stderr":std::fs::read_to_string(err).unwrap()})).collect();
    let observations=seen.lock().unwrap().clone();
    let ordinary:Vec<_>=host.taches.lock().unwrap().values().filter(|t|["ordinary-a","ordinary-b","outside-project"].contains(&t.nom.as_str())).cloned().collect();
    let task_contexts:Vec<Value>=ordinary.iter().map(|t|json!({"task":t.nom,"parent":t.parent,"backend":t.id,"agent_key":t.agent_key,
        "manifest":t.manifest,"selected_project":t.project,"resolved_project":host.project_of_task(t)})).collect();
    let mut evidence=json!({"stage":"two_ordinary_clients_finished","binary":binary,"root":root,"declared_projects":declared,
        "human_project_replies":replies,"client_sha256":"299a1e1a766e9e0fe51d7afd478cf575a5b1112f2b54c6e9357efaa3b5f2f72d","projects_before":projects_before,"projects_after":host.projects().unwrap(),"statuses":statuses,"client_outputs":outputs,
        "model_observations":observations,"tasks":task_contexts});
    save(&evidence);
    assert!(statuses.iter().all(|s|s["success"]==true),"[first invariant: ordinary startup] real clients must complete: {evidence}");
    assert_eq!(ordinary.len(),3,"three ordinary tasks must exist");
    for t in &ordinary{assert_eq!(t.project.as_deref(),Some(if t.nom=="outside-project"{"aurora-fixture"}else{"borealis-fixture"}),"project must come from the human graph answer");}
    evidence["stage"]=json!("three_tasks_associated_before_presence_judge");save(&evidence);
    for name in ["ordinary-a","ordinary-b"] {
        let task=ordinary.iter().find(|t|t.nom==name).unwrap();let peer=ordinary.iter().find(|t|t.nom!=name&&t.nom!="outside-project").unwrap();let foreign=ordinary.iter().find(|t|t.nom=="outside-project").unwrap();
        let obs:Vec<_>=observations.iter().filter(|o|o["manifest"]==json!(task.manifest)).collect();
        let receipts:Vec<_>=obs.iter().flat_map(|o|o["turns"].as_array().into_iter().flatten()).filter(|turn|turn["role"]=="tool").cloned().collect();
        let receipt_text=serde_json::to_string(&receipts).unwrap();
        evidence["presence_checks"][name]=json!({"own_agent":task.agent_key,"expected_peer":peer.agent_key,"foreign_agent":foreign.agent_key,"receipts":receipts});save(&evidence);
        assert!(!obs.is_empty(),"real task model observations");
        assert!(peer.agent_key.as_ref().is_some_and(|key|receipt_text.contains(key)),"first missing: the tools actually offered and called do not reveal the same-project peer identity; see evidence");
        assert!(!foreign.agent_key.as_ref().is_some_and(|key|receipt_text.contains(key)),"other-project identity must not be advertised as a project peer");
    }
    let a=ordinary.iter().find(|t|t.nom=="ordinary-a").unwrap();let b=ordinary.iter().find(|t|t.nom=="ordinary-b").unwrap();let c=ordinary.iter().find(|t|t.nom=="outside-project").unwrap();
    let a_observations:Vec<_>=observations.iter().filter(|o|o["manifest"]==json!(a.manifest)).collect();
    let send_offered=a_observations.iter().any(|o|o["tools"].as_array().unwrap().iter().any(|t|t["name"]=="send_project_message"));
    let send_results:Vec<_>=a_observations.iter().flat_map(|o|o["turns"].as_array().into_iter().flatten()).filter(|t|t["role"]=="tool"&&t["tool_name"]=="send_project_message").cloned().collect();
    let send_calls:Vec<_>=a_observations.iter().flat_map(|o|o["turns"].as_array().into_iter().flatten()).flat_map(|t|t["tool_calls"].as_array().into_iter().flatten()).filter(|call|call["name"]=="send_project_message").cloned().collect();
    let target=send_calls.first().and_then(|call|call["arguments"].as_str()).and_then(|args|serde_json::from_str::<Value>(args).ok()).and_then(|args|args["to"]["id"].as_str().map(str::to_string));
    let resolved:Vec<_>=ordinary.iter().filter(|t|target.is_some()&&t.agent_key==target).map(|t|json!({"parent":t.parent,"task":t.nom,"project":t.project})).collect();
    let b_box=host.teammate_files(&b.parent,&b.nom).unwrap().mailbox();let c_box=host.teammate_files(&c.parent,&c.nom).unwrap().mailbox();
    let b_entered=b_box.iter().any(|l|l["text"].as_str().is_some_and(|s|s.contains("demande-synthetique:")));
    let b_consumed=observations.iter().filter(|o|o["manifest"]==json!(b.manifest)).any(|o|o["turns"].to_string().contains("demande-synthetique:"));
    let a_box=host.teammate_files(&a.parent,&a.nom).unwrap().mailbox();
    let returned=a_box.iter().find(|l|l["text"]=="retour-synthetique: demande recue et lue dans mon tour").cloned();
    let c_has_exchange=c_box.iter().any(|l|l["text"].as_str().is_some_and(|s|s.contains("demande-synthetique:")||s.contains("retour-synthetique:")));
    let c_send_offered=observations.iter().filter(|o|o["manifest"]==json!(c.manifest)).any(|o|o["tools"].as_array().unwrap().iter().any(|t|t["name"]=="send_project_message"));
    evidence["delivery"]=json!({"reference_source":"actual list_project_peers receipt in the caller model turns","actual_send_calls":send_calls,"actual_target_reference":target,"target_resolution_read_only":resolved,"send_offered":send_offered,"send_results":send_results,"b_mailbox":b_box,"b_entered":b_entered,"b_consumed":b_consumed,"c_mailbox":c_box,"judge_sent_message":false,"pair_enabled":false,"a_mailbox":a_box,"return_to_a":returned,"third_exchange":c_has_exchange,"third_send_offered":c_send_offered});
    evidence["stage"]=json!("after_native_send_attempt_before_delivery_judge");save(&evidence);
    assert_eq!(resolved.len(),1,"no ambiguous destination may be chosen");
    assert!(!send_results.is_empty(),"actual call refusal must be observed, not inferred from catalogue alone");
    assert!(b_entered,"first missing: discovered reference resolved but ordinary session cannot deliver with the offered authority; see actual send result");
    assert!(b_consumed,"entry and consumption are separate");
    assert!(returned.is_some(),"actual return must enter A mailbox");
    let incoming=b_box.iter().find(|l|l["text"]=="demande-synthetique: peux-tu confirmer sa reception ?").unwrap();
    assert_eq!(incoming["from"],json!(a.agent_key));assert_eq!(incoming["by"]["kind"],"agent");
    assert_eq!(returned.as_ref().unwrap()["from"],json!(b.agent_key));assert_eq!(returned.as_ref().unwrap()["by"]["kind"],"agent");
    assert!(!c_has_exchange&&!c_send_offered,"third task is not a participant");
    assert_eq!(b_box.iter().filter(|l|l["text"]=="demande-synthetique: peux-tu confirmer sa reception ?").count(),1,"one scripted request");
    assert_eq!(a_box.iter().filter(|l|l["text"]=="retour-synthetique: demande recue et lue dans mon tour").count(),1,"one scripted return, no double from lost model-history state");

}
