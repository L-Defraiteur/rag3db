// Two real TTY clients, real isolated host, synthetic project declarations and local model observation.
use crate::daemon_host::chat::ChatModel;
use crate::daemon_host::chat_qui_code::hote;
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::{Arc, Mutex};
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
fn ordinary_sessions_offer_the_declared_projects_before_implicit_assignment() {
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
        {"id":project_a,"name":project_a,"repos":[root,root.join("repo-a"),root.join("repo-b")],"backends":[]},
        {"id":project_b,"name":project_b,"repos":[root,root.join("repo-a")],"backends":[]}
    ]});
    std::fs::write(roots.config.join("projects.json"), serde_json::to_vec_pretty(&declared).unwrap()).unwrap();
    let seen = Arc::new(Mutex::new(Vec::<Value>::new()));
    let model: ChatModel = {
        let seen = seen.clone();
        Arc::new(move |_| -> Result<Arc<dyn Llm>, String> {
            let seen = seen.clone();
            Ok(Arc::new(CallbackLlm::new("local-project-observer", 32768, move |turns, opts, sink| {
                seen.lock().unwrap().push(json!({"turns":turns,"tools":opts.tools.iter().map(|t| json!({"name":t.name,"description":t.description,"parameters":t.parameters})).collect::<Vec<_>>()}));
                MockLlm::new("Je conserve l'incertitude sur le projet ; aucun pair contacté, aucun message envoyé.")
                    .with_context_len(32768).generate(turns, opts, sink)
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
    let mut paths: Vec<(&str, std::path::PathBuf, std::path::PathBuf)>=Vec::new();
    let mut opening_barrier=Value::Null;
    for name in ["ordinary-a","ordinary-b"] {
        if name == "ordinary-b" && std::env::var_os("ARCHI_PROJECT_SEQUENTIAL").is_some() {
            let deadline=Instant::now()+Duration::from_secs(60);
            loop {
                let opened=host.taches.lock().unwrap().values().find(|t|t.nom=="ordinary-a").cloned();
                if let Some(task)=opened {
                    opening_barrier=json!({"first_task":task.nom,"backend":task.id,"parent":task.parent,"agent_key":task.agent_key,"second_started":false});
                    save(&json!({"stage":"first_task_open_before_second_start","opening_barrier":opening_barrier}));
                    break;
                }
                if Instant::now()>=deadline {
                    save(&json!({"stage":"first_task_open_timeout","first_stdout":std::fs::read_to_string(&paths[0].1).unwrap_or_default(),"first_stderr":std::fs::read_to_string(&paths[0].2).unwrap_or_default()}));
                    panic!("sequential precondition: first task never opened; second client not started");
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        let out=d.path().join(format!("{name}.stdout"));let err=d.path().join(format!("{name}.stderr"));
        let child=std::process::Command::new(&binary).current_dir(&root)
            .args(["--plain","--daemon-json"]).arg(&endpoint).args(["--task",name,"--request","Observe le contexte du projet à cette racine et propose les choix nécessaires, sans décider à ma place.","--journal"])
            .arg(d.path().join(format!("{name}.journal"))).stdin(std::process::Stdio::null())
            .stdout(std::fs::File::create(&out).unwrap()).stderr(std::fs::File::create(&err).unwrap()).spawn().unwrap();
        clients.0.push(child);paths.push((name,out,err));
    }
    let end=Instant::now()+Duration::from_secs(60);
    while clients.0.iter_mut().any(|c|c.try_wait().unwrap().is_none()) {
        if Instant::now()>=end { break; }
        std::thread::sleep(Duration::from_millis(100));
    }
    let statuses:Vec<Value>=clients.0.iter_mut().map(|c|c.try_wait().unwrap().map(|s|json!({"success":s.success(),"code":s.code()})).unwrap_or(json!({"running":true}))).collect();
    let outputs:Vec<Value>=paths.iter().map(|(name,out,err)|json!({"session":name,"stdout":std::fs::read_to_string(out).unwrap(),"stderr":std::fs::read_to_string(err).unwrap()})).collect();
    let observations=seen.lock().unwrap().clone();
    let ordinary:Vec<_>=host.taches.lock().unwrap().values().filter(|t|t.nom=="ordinary-a"||t.nom=="ordinary-b").cloned().collect();
    let task_contexts:Vec<Value>=ordinary.iter().map(|t|json!({"task":t.nom,"parent":t.parent,"backend":t.id,"agent_key":t.agent_key,
        "selected_project":t.project,"resolved_project":host.project_of_task(t)})).collect();
    let mut evidence=json!({"stage":"two_ordinary_clients_finished","binary":binary,"root":root,"declared_projects":declared,
        "opening_barrier":opening_barrier,"projects_before":projects_before,"projects_after":host.projects().unwrap(),"statuses":statuses,"client_outputs":outputs,
        "model_observations":observations,"tasks":task_contexts});
    save(&evidence);
    assert!(statuses.iter().all(|s|s["success"]==true),"[first invariant: ordinary startup] real clients must complete: {evidence}");
    assert_eq!(ordinary.len(),2,"two distinct ordinary conversations must exist: {evidence}");
    // Positive control of the existing privileged host API, not injected into either ordinary session.
    let parent=&ordinary[0].parent;
    host.ouvrir_une_tache(parent,"control-only").unwrap();
    let control=host.set_task_project(parent,"control-only",project_a).unwrap();
    evidence["host_assignment_control"]=control;
    evidence["stage"]=json!("before_project_choice_judge");
    save(&evidence);
    println!("ORDINARY_PROJECT_EVIDENCE={evidence}");
    for output in &outputs {
        let session = output["session"].as_str().unwrap();
        let observed: Vec<_> = observations.iter().filter(|o| o["turns"].to_string().contains(session)).collect();
        let exposure = output.to_string() + serde_json::to_string(&observed.iter().map(|o| &o["turns"]).collect::<Vec<_>>()).unwrap().as_str();
        assert!(exposure.contains(project_a)&&exposure.contains(project_b),
            "[first invariant: project resolution or choice] {session} never receives the declared choices for the shared root; implicit association is not a selection: {evidence}");
    }
}
