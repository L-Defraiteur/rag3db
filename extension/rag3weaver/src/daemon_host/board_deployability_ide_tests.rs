//! Business proof through the actual IDE, not a pre-computed list handed to agents.
#![cfg(all(feature="code",feature="rag3db-native",feature="openai-llm",target_os="linux"))]
use super::chat::{ChatModel,ModeleNomme};
use super::chat_qui_code::{depot_inscrit,hote};
use super::navigateur::{Navigateur,film::Film,navigateur_ou_saut};
use super::hive_demo_path_tests::two_agent_ide_tests::factories::Factories;
use serde_json::{json,Value};
use std::collections::BTreeMap;
use std::path::{Path,PathBuf};
use std::sync::Arc;
use std::time::{Duration,Instant};
#[path="board_deployability_models.rs"]
mod models;

fn fixture()->PathBuf {PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/board-deployability-20261203")}
fn copy_tree(from:&Path,to:&Path){std::fs::create_dir_all(to).unwrap();for e in std::fs::read_dir(from).unwrap(){let e=e.unwrap();if e.path().is_dir(){copy_tree(&e.path(),&to.join(e.file_name()))}else{std::fs::copy(e.path(),to.join(e.file_name())).unwrap();}}}
fn hashes(root:&Path)->BTreeMap<String,String>{
    let manifest:Value=serde_json::from_slice(&std::fs::read(fixture().join("dataset-manifest.json")).unwrap()).unwrap();
    manifest["files"].as_array().unwrap().iter().map(|f|{let p=f["path"].as_str().unwrap();let bytes=std::fs::read(root.join(p)).unwrap();(p.to_string(),blake3::hash(&bytes).to_hex().to_string())}).collect()
}
fn stage(n:&mut Navigateur,proof:&Path,name:&str,seconds:u64){
    n.film_checkpoint().unwrap();let start=std::time::SystemTime::now();let until=Instant::now()+Duration::from_secs(seconds);
    while Instant::now()<until{n.film_checkpoint().unwrap();std::thread::sleep(Duration::from_millis(100));}
    n.film_checkpoint().unwrap();use std::io::Write;let mut f=std::fs::OpenOptions::new().create(true).append(true).open(proof.join("reading-stages.jsonl")).unwrap();
    writeln!(f,"{}",json!({"label":name,"requested_s":seconds,"start_epoch":start.duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64(),"end_epoch":std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64()})).unwrap();
}
fn save(proof:&Path,name:&str,v:&Value){std::fs::write(proof.join(name),serde_json::to_vec_pretty(v).unwrap()).unwrap();}
fn judge(data:&Value,visible:&str,observations:&[Value])->Value{
    // Loaded only here, after the model's actual returned report. Never copied to the workspace.
    let oracle:Value=serde_json::from_slice(&std::fs::read(fixture().join("expected-judge.json")).unwrap()).unwrap();
    let rows=data["rows"].as_array().expect("actual structured child report");assert_eq!(rows.len(),oracle["required_ticket_paths"].as_array().unwrap().len());
    let mut verified=Vec::new();
    for path in oracle["required_ticket_paths"].as_array().unwrap(){let r=rows.iter().find(|r|r["path"]==*path).expect("each actual source ticket cited");let p=path.as_str().unwrap();
        let expected=if p.contains("reposer-le-classement"){"already_recopied"}else if p.contains("p0-systemdreadnode"){"candidate_feature_code"}else{"not_integrated"};
        assert_eq!(r["status"],expected,"closed state cannot replace the deployment proof");assert!(r["id"].as_str().is_some_and(|s|s.ends_with(p)),"ID from actual list");assert!(visible.contains(r["label"].as_str().unwrap()));verified.push(json!({"ticket":p,"status":expected,"id":r["id"]}));
    }
    assert!(visible.contains("aucune pose d’un binaire contenant P0")&&visible.contains("Preuve insuffisante")&&visible.contains("Limites")&&visible.contains("pas un relevé temps réel"));
    let child=observations.iter().rev().find(|v|v["actor"]=="analyst").expect("actual child generations");let turns=child["turns"].as_array().unwrap();
    for path in oracle["required_ticket_paths"].as_array().unwrap(){assert!(turns.iter().any(|t|t["role"]=="tool"&&t["tool_name"]=="read_ticket"&&t["content"].as_str().is_some_and(|s|s.contains(path.as_str().unwrap()))),"ticket read through board tool");}
    for path in oracle["required_evidence"].as_array().unwrap(){assert!(turns.iter().any(|t|t["role"]=="tool"&&t["tool_name"]=="read_file"&&t["content"].as_str().is_some_and(|s|s.contains(path.as_str().unwrap()))),"referenced proof really read");}
    for o in observations{for t in o["turns"].as_array().unwrap(){for c in t["tool_calls"].as_array().into_iter().flatten(){assert!(!oracle["forbidden_tools"].as_array().unwrap().contains(&c["name"]),"no mutation tool executed");}}}
    json!({"checks":["three_ticket_dispositions","native_visible_result","board_reads_then_source_reads","proofs_and_limits","no_source_mutation_tools"],"verified":verified,"verdict":"VERT","oracle_not_in_workspace":true})
}

#[test]
#[cfg_attr(not(feature="navigateur"),ignore="native IDE capture needs navigateur feature")]
fn two_agents_answer_deployability_from_real_board_tickets_in_the_ide(){
    let binary=navigateur_ou_saut("two_agents_answer_deployability_from_real_board_tickets_in_the_ide").expect("required browser; no skipped qualification");
    let d=tempfile::tempdir().unwrap();let (repo,manifest)=depot_inscrit(d.path(),false);copy_tree(&fixture().join("dataset"),&repo);
    assert!(!repo.join("expected-judge.json").exists());
    for args in [vec!["add","-A"],vec!["commit","-qm","snapshot tickets and raw referenced evidence"]]{assert!(std::process::Command::new("git").arg("-C").arg(&repo).args(args).status().unwrap().success());}
    let before=hashes(&repo);
    let proof=std::env::var_os("RAG3WEAVER_DEPLOY_PROOF").map(PathBuf::from).unwrap_or_else(||d.path().join("proof"));std::fs::create_dir_all(&proof).unwrap();
    let film=Film::new(&proof.join("guarded-film"),"Deployability from real project board tickets — scripted HD");
    let gate=film.gate();let seen=Arc::new(models::Seen::default());let held=Arc::new(models::Hold::default());
    let expected=BTreeMap::from([("orchestrator".into(),models::source("orchestrator")),("analyst".into(),models::source("analyst")),("auxiliary".into(),models::source("auxiliary"))]);
    let factories=Factories::new(gate,expected);
    let ledger_dir=proof.join("synthetic-ledger");std::fs::create_dir_all(&ledger_dir).unwrap();let prices=ledger_dir.join("prices.json");
    std::fs::write(&prices,json!({"currency":"USD","monthly_cap":100,"daily_cap":10,"free_private_hosts":false,"about":"LOCAL DOUBLES ONLY; no real campaign money","prices":{"scripted-deploy-orchestrator":[{"from":"2026-01-01","input":0,"output":1}],"scripted-deploy-analyst":[{"from":"2026-01-01","input":0,"output":1}],"scripted-deploy-auxiliary":[{"from":"2026-01-01","input":0,"output":1}]}}).to_string()).unwrap();
    let ledger=Arc::new(crate::usage_ledger::Ledger::new(ledger_dir.join("usage"),prices));
    let raw=models::parent(seen.clone());let parent_ledger=ledger.clone();let metered:ChatModel=Arc::new(move|p|Ok(Arc::new(crate::usage_ledger::MeteredLlm::new(raw(p)?,parent_ledger.clone(),"scripted-deploy-orchestrator","synthetic-deploy",true))));
    let raw_named=models::named(seen.clone(),held.clone());let named_ledger=ledger.clone();let metered_named:ModeleNomme=Arc::new(move|s|Ok(Arc::new(crate::usage_ledger::MeteredLlm::new(raw_named(s)?,named_ledger.clone(),&s.model,"synthetic-deploy",true))));
    let mut m:Value=serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    m["workspace"]["read_only"]=json!(true);m["workspace"]["task_writes"]=json!(false);m["workspace"]["commands"]=json!("off");
    m["tools"].as_object_mut().unwrap().retain(|_,v|v["policy"]["write_files"]!=true&&v["policy"]["run_commands"]!=true);
    m["models"]["llm"]=serde_json::to_value(models::source("orchestrator")).unwrap();
    m["teammate"]["delegation"]=json!({"max_depth":1,"max_usd":0.1,"timeout_s":120});m["teammate"]["step_context_tokens"]=json!(65536);
    m["tools"]["deployment_review"]=json!({"graph":"deployment_review.mmd","description":"Confier à l'analyste le recoupement des tickets du tableau et des preuves de pose, sans modification.","policy":{"read_files":true,"call_models":true}});
    std::fs::write(&manifest,serde_json::to_vec_pretty(&m).unwrap()).unwrap();std::fs::write(manifest.parent().unwrap().join("deployment_review.mmd"),models::GRAPH).unwrap();
    for args in [vec!["add","backend.json","deployment_review.mmd"],vec!["-c","user.name=Personne Test","-c","user.email=personne@example.org","commit","-qm","declare read-only deployment analysis"]] {
        assert!(std::process::Command::new("git").arg("-C").arg(manifest.parent().unwrap()).args(args).status().unwrap().success(),"task must clone the committed model and declared graph");
    }
    let config=d.path().join("code-roots/config/templates");std::fs::create_dir_all(config.join("models")).unwrap();std::fs::create_dir_all(config.join("dataflow")).unwrap();
    std::fs::write(config.join("models/catalog.json"),json!({"models":[models::source("analyst"),models::source("auxiliary")]}).to_string()).unwrap();
    std::fs::write(config.join("models/roles.json"),json!({"roles":{"large":[],"deployment-analyst":["scripted-deploy-analyst"],"small":["scripted-deploy-auxiliary"],"vision":["scripted-deploy-auxiliary"]}}).to_string()).unwrap();
    let mut agents:Value=serde_json::from_str(include_str!("../../templates/dataflow/agents.json")).unwrap();agents["agents"]["analyste_deploiement"]=json!({"adapter":"teammate","role":"deployment-analyst","tools":["list_tickets","read_ticket","list_files","read_file"],"graph_nodes":[],"reports_usage":true,"streams_events":true,"resume_session":false,"delegates_writes":false});std::fs::write(config.join("dataflow/agents.json"),agents.to_string()).unwrap();
    let host=Arc::new(hote(d.path(),factories.chat(metered)).with_ledger((*ledger).clone()).with_modele_nomme(factories.named(metered_named)).with_runs_root(proof.join("runs")).with_user_token("j".into()));host.se_connaitre();let h=host.hosted(&manifest).unwrap();host.with_backend(&h,|_|()).unwrap();
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();assert_ne!(listener.local_addr().unwrap().port(),7991);let base=format!("http://{}",listener.local_addr().unwrap());let served=host.clone();let server=tiny_http::Server::from_listener(listener,None).unwrap();let thread=std::thread::spawn(move||super::DaemonServer::new(server,2).serve(served,Some("j".into())));
    let mut n=Navigateur::lancer(&binary);let _release=models::Release(held.clone());let _=n.end_the_film();n.set_capture_viewport(1920,1080);n.start_filming(film);
    n.aller(&format!("{base}/ide/entrer?jeton=j"),"location.pathname.startsWith('/ide/')");n.aller(&format!("{base}/ide/code/{}/chat",h.id),"!!document.querySelector('#send') && !document.querySelector('#send').disabled");
    assert_eq!(n.evaluer("[innerWidth,innerHeight,devicePixelRatio]"),json!([1920,1080,1]));n.prepare_model_capture(Path::new("ffmpeg")).expect("capture operational before every model");
    n.evaluer(&format!("document.querySelector('#message').value={};true",serde_json::to_string(models::QUESTION).unwrap()));stage(&mut n,&proof,"demande",5);n.cliquer("#send");save(&proof,"navigation-progress.json",&json!({"stage":"sent"}));
    n.attendre("location.pathname.includes('/taches/') && !!document.querySelector('[data-task-thread]')","native task thread");save(&proof,"navigation-progress.json",&json!({"stage":"task_visible"}));n.cliquer("[data-verbosity-choice=verbose]");save(&proof,"navigation-progress.json",&json!({"stage":"verbose_clicked"}));
    let until=Instant::now()+Duration::from_secs(90);let live=loop {
        let row=n.evaluer("(()=>{const e=[...document.querySelectorAll('[data-task-thread] [data-actor=analyste_deploiement][data-tool=read_file]')].find(e=>e.innerText.includes('pusher-recopy.log'));if(!e)return null;e.scrollIntoView({block:'center'});let r=e.getBoundingClientRect();return {text:e.innerText,actor:e.dataset.actor,run:e.dataset.run,call:e.dataset.callId,visible:r.width>0&&r.height>0&&r.top>=0&&r.bottom<=innerHeight}})()");
        save(&proof,"live-poll.json",&json!({"row":row}));n.film_checkpoint().unwrap();if held.held()&&row["visible"]==true{break row}assert!(Instant::now()<until,"child source read was not visible before its return");std::thread::sleep(Duration::from_millis(100));
    };
    assert_ne!(n.evaluer("!!document.querySelector('[data-task-thread] [data-conclusion]')"),json!(true));save(&proof,"live-before-return.json",&json!({"row":live,"held":held.held(),"parent_conclusion":false}));stage(&mut n,&proof,"analyste_lit_preuve_avant_retour",8);held.release();
    n.attendre("!!document.querySelector('[data-task-thread] [data-conclusion]')","native sourced conclusion");n.evaluer("document.querySelectorAll('[data-task-thread] details').forEach(e=>e.open=false);[...document.querySelectorAll('[data-task-thread] .hive-prose h3')].find(e=>e.innerText.includes('Que peut-on déployer')).closest('[data-item]').scrollIntoView({block:'center'});true");
    let visible=n.evaluer("document.querySelector('[data-task-thread]').innerText").as_str().unwrap().to_string();let data=seen.final_analysis.lock().unwrap().clone().expect("actual child answer accepted by parent");let observations=seen.calls.lock().unwrap().clone();
    save(&proof,"actual-analysis.json",&data);let result=judge(&data,&visible,&observations);save(&proof,"oracle-review.json",&result);save(&proof,"native-result.json",&json!({"path":n.evaluer("location.pathname"),"text":visible}));stage(&mut n,&proof,"resultat_tickets_preuves_limites",12);
    let task_path=n.evaluer("location.pathname").as_str().unwrap().to_string();
    for (needle,label) in [("p0-systemdreadnode","ticket_P0"),("pusher-recopy.log","preuve_pose_pousseur")]{
        n.aller(&format!("{base}{task_path}"),"!!document.querySelector('[data-task-thread]')");
        let selector=format!("[data-task-thread] a[href*='fichier'][href*='{needle}']");n.attendre(&format!("!!document.querySelector({})",serde_json::to_string(&selector).unwrap()),"native citation loaded after remount");n.cliquer(&selector);n.attendre("!!document.querySelector('#L1')","native source view");stage(&mut n,&proof,label,8);
    }
    assert_eq!(hashes(&repo),before,"agent leaves all ticket/evidence sources unchanged");
    let actual=observations.iter().flat_map(|o|o["turns"].as_array().unwrap().iter().filter(|t|t["role"]=="tool").map(move|t|json!({"actor":o["actor"],"tool":t["tool_name"],"call_id":t["tool_call_id"]}))).collect::<Vec<_>>();
    save(&proof,"graph-comparison.json",&json!({"declared_graph":models::GRAPH,"declared_path":serde_json::from_str::<Value>(include_str!("../../tests/fixtures/board-deployability-20261203/declared-path.json")).unwrap(),"observed_prefixes":actual,"exact_call_count_is_not_an_oracle":true,"persistent_child_not_qualified":true}));
    save(&proof,"factory-events.json",&json!(*factories.events.lock().unwrap()));let lines=ledger.lines(&crate::host_log::now_iso()[..7]).0;save(&proof,"synthetic-ledger.json",&json!({"lines":lines,"real_provider_calls":false}));
    n.film_checkpoint().unwrap();let film=n.end_the_film().unwrap().unwrap();save(&proof,"film.json",&json!({"path":film,"native_width":1920,"native_height":1080}));assert!(n.erreurs.is_empty(),"console errors: {:?}",n.erreurs);drop(n);
    let (rc,_)=super::tests::demander("POST",&format!("{base}/arret"),Some("j"));assert_eq!(rc,200);thread.join().unwrap();
}
