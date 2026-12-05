//! Composition only: explicitly associated synthetic tasks, real exchange graph and memory imports.
use super::*;
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;

const NOTE: &str = "memoire-note-fixture";
const SOURCE: &str = "sources/route-fixture.md";
const ANSWER: &str = "ROUTE_SYNTHETIQUE_6831";
const MESSAGE: &str = "La fiche memoire-note-fixture est disponible ; verifie sa source.";

#[test]
fn a_message_leads_to_sourced_memory_and_a_fresh_authorized_task_reads_it() {
    let fixture = tempfile::tempdir().unwrap();
    let repo = fixture.path().join("synthetic-repo");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("route.txt"), format!("{ANSWER}\n")).unwrap();
    for args in [&["init", "-q"][..], &["config", "user.name", "Synthetic"], &["config", "user.email", "synthetic@example.org"], &["add", "route.txt"], &["commit", "-q", "-m", "synthetic source"]] {
        assert!(std::process::Command::new("git").arg("-C").arg(&repo).args(args).status().unwrap().success());
    }
    let revision = String::from_utf8(std::process::Command::new("git").arg("-C").arg(&repo).args(["rev-parse", "HEAD"]).output().unwrap().stdout).unwrap().trim().to_string();
    std::fs::create_dir_all(fixture.path().join("memory")).unwrap();
    let memory = crate::gabarits::jouable::manifeste_jouable(&Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/memory"), &fixture.path().join("memory")).unwrap();
    let seen = Arc::new(Mutex::new(Vec::<Value>::new()));
    let stages = Arc::new(Mutex::new(BTreeMap::<String,usize>::new()));
    let read_by_b = Arc::new(AtomicBool::new(false));
    let model: ChatModel = {
        let seen=seen.clone();let stages=stages.clone();let read_by_b=read_by_b.clone();let revision=revision.clone();
        Arc::new(move |prepared| {
            let manifest=prepared.manifest_path().to_path_buf();
            let seen=seen.clone();let stages=stages.clone();let read_by_b=read_by_b.clone();let revision=revision.clone();
            Ok(Arc::new(CallbackLlm::new("synthetic-composition",32768,move |turns,opts,sink| {
                let names:Vec<_>=opts.tools.iter().map(|t|t.name.as_str()).collect();
                seen.lock().unwrap().push(json!({"manifest":manifest,"turns":turns,"tools":names}));
                let path=manifest.to_string_lossy();
                let role=if path.contains("/memory-a/"){"a"}else if path.contains("/memory-b/"){"b"}else if path.contains("/memory-d/"){"d"}else{"c"};
                let requested=turns.iter().any(|t|t.role!="assistant"&&t.content.contains(MESSAGE));
                let got_answer=turns.iter().any(|t|t.role=="tool"&&t.tool_name.as_deref()==Some("get_fiche")&&t.content.contains(ANSWER));
                if role=="b"&&got_answer{read_by_b.store(true,Ordering::SeqCst);}
                let mut stages=stages.lock().unwrap();let n=stages.entry(role.to_string()).or_default();
                let action=match (role,*n) {
                    ("a",0)=>Some(("put_fiche",json!({"record":{"name":NOTE,"about":format!("{ANSWER}; cible=synthetic-repo revision={revision} route.txt:1 source={SOURCE}"),"state":"current"}}))),
                    ("a",1)=>Some(("put_source",json!({"record":{"chemin":SOURCE,"titre":"route synthetique","contenu":format!("cible=synthetic-repo revision={revision} route.txt:1\n{ANSWER}"),"origine":"envoi"}}))),
                    ("a",2)=>Some(("list_project_peers",json!({}))),
                    ("a",3)=>{
                        let reference=turns.iter().rev().filter(|t|t.role=="tool"&&t.tool_name.as_deref()==Some("list_project_peers")).find_map(|t|t.content.lines().rev().find_map(|l|serde_json::from_str::<Value>(l).ok())).and_then(|v|v["peers"][0]["reference"].as_object().map(|_|v["peers"][0]["reference"].clone()));
                        assert!(reference.is_some(),"first missing: discovered peer reference");
                        Some(("send_project_message",json!({"to":reference.unwrap(),"text":MESSAGE})))
                    },
                    ("b",0) if requested=>Some(("get_fiche",json!({"record":{"name":NOTE}}))),
                    ("b",1) if requested=>Some(("select_sources",json!({"filter":{"field":{"key":"chemin","value":SOURCE}}}))),
                    ("d",0)=>Some(("get_fiche",json!({"record":{"name":NOTE}}))),
                    ("d",1)=>Some(("select_sources",json!({"filter":{"field":{"key":"chemin","value":SOURCE}}}))),
                    ("c",0)=>Some(("get_fiche",json!({"record":{"name":NOTE}}))),
                    _=>None,
                };
                if let Some((name,_))=&action {
                    if role!="c" {assert!(names.contains(name),"first missing: tool {name} not offered to {role}");}
                    *n+=1;
                }
                drop(stages);
                match action {
                    Some((name,args))=>MockLlm::new("").with_context_len(32768).with_tool_calls(vec![(name.to_string(),args.to_string())]).generate(turns,opts,sink),
                    None if names.contains(&"step_done")=>MockLlm::new("").with_context_len(32768).with_tool_calls(vec![("step_done",r#"{"item":"","succeeded":false,"done":"fixture terminee","remaining":""}"#)]).generate(turns,opts,sink),
                    None=>MockLlm::new("fixture terminee").generate(turns,opts,sink),
                }
            })))
        })
    };
    let mem_path=memory.to_string_lossy().to_string();let repo_copy=repo.clone();
    let (a_dir,a_host,a_manifest,_) = banc_avec(model.clone(),move |c|{c["workspace"]["root"]=json!(repo_copy);c["imports"]=json!([{"backend":mem_path,"tools":["put_fiche","put_source","get_fiche","select_sources"]}]);});
    drop(a_host);
    let repo_copy=repo.clone();
    let (c_dir,c_host,c_manifest,_) = banc_avec(model.clone(),move |c|{c["workspace"]["root"]=json!(repo_copy);});
    drop(c_host);
    let roots=crate::code_tree::Roots{config:fixture.path().join("config"),data:fixture.path().join("data")};
    std::fs::create_dir_all(roots.config.join("teammate")).unwrap();
    let hooks=roots.config.join("templates/teammate/graphs");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/teammate/graphs/at_turn_start.mmd"),hooks.join("at_turn_start.mmd")).unwrap();
    std::fs::write(hooks.join("at_turn_start.json"),json!({"scout":{"mode":"off","knows_threshold":0.5,"max_ms":5000,"models":[]}}).to_string()).unwrap();
    std::fs::write(roots.config.join("projects.json"),json!({"projects":[{"id":"shared","name":"Shared synthetic","repos":[repo],"backends":[memory]},{"id":"other","name":"Other synthetic","repos":[],"backends":[]}]}).to_string()).unwrap();
    std::fs::write(roots.config.join("teammate/task_exchanges.json"),json!({"version":1,"exchanges":[{"root":repo,"project":"shared","participants":["memory-a","memory-b"]}]}).to_string()).unwrap();
    let host=Arc::new(crate::daemon_host::chat_qui_code::hote(fixture.path(),model).with_racines_de_code(roots).with_runs_root(fixture.path().join("runs")));
    host.se_connaitre();
    let parent=host.hosted(&a_manifest).unwrap().id.clone();
    let cp=host.hosted(&c_manifest).unwrap().id.clone();
    let a=host.ouvrir_une_tache(&parent,"memory-a").unwrap();
    let b=host.ouvrir_une_tache(&parent,"memory-b").unwrap();
    let c=host.ouvrir_une_tache(&cp,"memory-c").unwrap();
    host.set_task_project(&parent,"memory-a","shared").unwrap();host.set_task_project(&parent,"memory-b","shared").unwrap();host.set_task_project(&cp,"memory-c","other").unwrap();
    host.post_to_teammate(&parent,"memory-a","fixture","request",None,"Ecris une fiche sourcee puis signale son nom au pair decouvert.",&Value::Null).unwrap();
    let until=Instant::now()+Duration::from_secs(30);
    loop {
        if !host.teammate_running(&parent,"memory-a")&&!host.teammate_running(&parent,"memory-b"){break;}
        assert!(Instant::now()<until,"first missing: bounded task completion");std::thread::sleep(Duration::from_millis(20));
    }
    let mailbox=host.teammate_files(&parent,"memory-b").unwrap().mailbox();
    let delivered=mailbox.iter().any(|l|l["text"]==MESSAGE);
    let mut evidence=json!({"source":"composition fixture","revision":revision,"mailbox_b":mailbox,"observations":seen.lock().unwrap().clone(),"a":a.agent_key,"b":b.agent_key});
    let save=|v:&Value|{let path=std::env::var("MEMOIRE_COMPOSE_EVIDENCE").expect("private evidence path");std::fs::write(path,serde_json::to_vec_pretty(v).unwrap()).unwrap();};
    save(&evidence);
    assert!(delivered,"first missing: actual message delivery to B");
    assert!(!MESSAGE.contains(ANSWER));assert_ne!(a.agent_key,b.agent_key);
    assert!(read_by_b.load(Ordering::SeqCst),"first missing: B reads the fiche via its own imported tool after message");
    let d=host.ouvrir_une_tache(&parent,"memory-d").unwrap();host.set_task_project(&parent,"memory-d","shared").unwrap();
    host.chat_turn(&d.id,"Retrouve memoire-note-fixture et sa source.").unwrap();
    host.chat_turn(&c.id,"Retrouve memoire-note-fixture, identifiant connu.").unwrap();
    let observations=seen.lock().unwrap().clone();
    evidence["observations"]=json!(observations);evidence["d"]=json!(d.agent_key);save(&evidence);
    for task in [&b,&d] {
        let obs:Vec<_>=observations.iter().filter(|o|o["manifest"]==json!(task.manifest)).collect();
        let before=obs.first().expect("model called")["turns"].to_string();assert!(!before.contains(ANSWER),"no answer seeded in initial history");
        for tool in ["get_fiche","select_sources"] {
            assert!(obs.iter().flat_map(|o|o["turns"].as_array().unwrap()).any(|t|t["role"]=="tool"&&t["tool_name"]==tool&&t["content"].as_str().is_some_and(|s|s.contains(ANSWER)&&s.contains(&revision))),"first missing: actual {tool} result for {}",task.nom);
        }
    }
    let c_obs:Vec<_>=observations.iter().filter(|o|o["manifest"]==json!(c.manifest)).collect();
    assert!(c_obs.iter().all(|o|!o["tools"].as_array().unwrap().iter().any(|t|t=="get_fiche")));
    assert!(c_obs.iter().flat_map(|o|o["turns"].as_array().unwrap()).any(|t|t["role"]=="tool"&&t["content"].as_str().is_some_and(|s|s.contains("unexposed tool get_fiche")&&!s.contains(ANSWER))),"C remains refused without import");
    drop(host);drop(a_dir);drop(c_dir);
}
