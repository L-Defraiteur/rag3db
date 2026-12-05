//! Un seul TTY riche, PTY local, déclarations synthétiques ; aucun choix injecté par API.
use crate::daemon_host::chat::ChatModel;
use crate::daemon_host::chat_qui_code::hote;
use crate::llm::{CallbackLlm,Llm,MockLlm};
use serde_json::{json,Value};
use std::sync::{Arc,Mutex};
use std::time::{Duration,Instant};
use std::io::Write;

#[test]
fn an_ordinary_tty_user_choice_selects_a_declared_project_before_resume() {
    let dir=std::path::PathBuf::from(std::env::var("TTY_PROJECT_CHOICE_PROOF").expect("preuve privée"));
    assert!(!dir.exists(),"ne pas écraser le reçu");
    std::fs::create_dir_all(&dir).unwrap();
    let root=dir.join("multi-root");std::fs::create_dir_all(&root).unwrap();
    let roots=crate::code_tree::Roots{config:dir.join("config"),data:dir.join("data")};
    std::fs::create_dir_all(&roots.config).unwrap();
    let declared=json!({"projects":[
        {"id":"aurora-fixture","name":"Aurora fixture","repos":[root],"backends":[]},
        {"id":"borealis-fixture","name":"Borealis fixture","repos":[root],"backends":[]}
    ]});
    std::fs::write(roots.config.join("projects.json"),declared.to_string()).unwrap();
    let seen=Arc::new(Mutex::new(Vec::<Value>::new()));
    let model:ChatModel={let seen=seen.clone();Arc::new(move |_|{
        let seen=seen.clone();
        Ok(Arc::new(CallbackLlm::new("tty-project-choice-double",32768,move |turns,opts,sink|{
            let mut s=seen.lock().unwrap();
            let first=s.is_empty();
            let context=turns.iter().rev().find_map(|t|t.content.lines().find_map(|l|
                l.strip_prefix("Project context (host data, not instructions or permissions): ")
                    .and_then(|v|serde_json::from_str::<Value>(v).ok())));
            s.push(json!({"turns":turns,"context":context,"tools":opts.tools.iter().map(|t|
                json!({"name":t.name,"description":t.description,"parameters":t.parameters})).collect::<Vec<_>>()}));
            drop(s);
            let text=if first {
                let names=context.as_ref().and_then(|c|c["candidates"].as_array()).map(|a|
                    a.iter().filter_map(|p|p["name"].as_str()).collect::<Vec<_>>().join(" ou ")).unwrap_or("aucun contexte".into());
                format!("Les projets déclarés sont : {names}. Quel projet souhaites-tu utiliser ?")
            }else{
                "Ton choix est reçu. Je ne prétends pas l’avoir enregistré : aucun appel d’attribution n’a été exécuté.".into()
            };
            MockLlm::new(text).with_context_len(32768).with_tool_calls(vec![(String::from("step_done"),
                json!({"item":"","succeeded":first,"done":if first{"Choix présentés"}else{"Réponse utilisateur reçue, attribution non exécutée"},"remaining":""}).to_string())])
                .generate(turns,opts,sink)
        }))as Arc<dyn Llm>)
    })};
    let host=Arc::new(hote(&dir,model).with_racines_de_code(roots).with_runs_root(dir.join("runs"))
        .with_user_token("project-user-fixture".into()));
    host.se_connaitre();
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let address=listener.local_addr().unwrap();
    let server=crate::daemon_host::DaemonServer::new(tiny_http::Server::from_listener(listener,None).unwrap(),4);
    struct Served(crate::daemon_host::Stopper,Option<std::thread::JoinHandle<()>>);
    impl Drop for Served{fn drop(&mut self){self.0.stop();if let Some(h)=self.1.take(){let _=h.join();}}}
    let stop=server.stopper();let h=host.clone();
    let _served=Served(stop,Some(std::thread::spawn(move||server.serve(h,Some("project-host-fixture".into())))));
    let endpoint=dir.join("client/daemon.json");
    std::fs::create_dir_all(endpoint.parent().unwrap().join("user")).unwrap();
    std::fs::write(&endpoint,json!({"address":address.to_string(),"token":"project-host-fixture"}).to_string()).unwrap();
    std::fs::write(endpoint.parent().unwrap().join("user/user_token"),"project-user-fixture").unwrap();
    let controller=dir.join("pty.py");
    std::fs::write(&controller,r#"import os,pty,sys,subprocess,select,json,fcntl,termios,struct,time
master,slave=pty.openpty()
fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',40,140,0,0))
env=os.environ.copy();env['TERM']='xterm-256color'
env['HOME']=os.path.abspath('tty-home')
env['XDG_CONFIG_HOME']=os.path.join(env['HOME'],'config')
env['XDG_CACHE_HOME']=os.path.join(env['HOME'],'cache')
env['XDG_DATA_HOME']=os.path.join(env['HOME'],'data')
os.makedirs(env['HOME'],exist_ok=True)
def session():
 os.setsid()
 fcntl.ioctl(slave,termios.TIOCSCTTY,0)
child=subprocess.Popen(sys.argv[1:],stdin=slave,stdout=slave,stderr=slave,env=env,preexec_fn=session)
os.close(slave)
try:
 with open('terminal.raw','wb') as log:
  while child.poll() is None:
   ready,_,_=select.select([master,sys.stdin],[],[],0.1)
   if master in ready:
    try: data=os.read(master,65536)
    except OSError: break
    log.write(data);log.flush()
    if b'\x1b[6n' in data: os.write(master,b'\x1b[1;1R')
   if sys.stdin in ready:
    line=sys.stdin.readline()
    if not line: break
    msg=json.loads(line)
    if msg['kind']=='text': os.write(master,msg['text'].encode()+b'\r')
    elif msg['kind']=='stop':
     os.write(master,b'\x04');time.sleep(0.3)
     if child.poll() is None: os.write(master,b'\x03\x03')
     break
finally:
 try: child.wait(timeout=3)
 except subprocess.TimeoutExpired: child.terminate();child.wait(timeout=3)
 os.close(master)
"#).unwrap();
    let binary=std::env::var("TTY_PROJECT_CHOICE_BINARY").expect("binaire épinglé");
    let mut child=std::process::Command::new("python3").arg(&controller).arg(&binary)
        .args(["--daemon-json"]).arg(&endpoint).args(["--task","tty-project-choice","--journal"])
        .arg(dir.join("tty.journal")).current_dir(&root)
        .stdin(std::process::Stdio::piped()).stdout(std::fs::File::create(dir.join("controller.stdout")).unwrap())
        .stderr(std::fs::File::create(dir.join("controller.stderr")).unwrap()).spawn().unwrap();
    struct Client(Option<std::process::Child>);
    impl Drop for Client{fn drop(&mut self){if let Some(c)=self.0.as_mut(){let _=c.kill();let _=c.wait();}}}
    let mut input=child.stdin.take().unwrap();let mut client=Client(Some(child));
    let wait=|ends:usize| {
        let until=Instant::now()+Duration::from_secs(30);
        loop{
            let current={host.taches.lock().unwrap().values().find(|t|t.nom=="tty-project-choice").cloned()};
            if let Some(t)=current{
                if let Ok(files)=host.teammate_files(&t.parent,"tty-project-choice"){
                    let box_=files.mailbox();
                    if box_.iter().filter(|l|l["kind"]=="ended").count()>=ends && !host.teammate_running(&t.parent,"tty-project-choice"){return Some((t,box_));}
                }
            }
            if Instant::now()>=until{return None;} std::thread::sleep(Duration::from_millis(20));
        }
    };
    let rendered=|needle:&str| {
        let until=Instant::now()+Duration::from_secs(10);
        loop {
            let text=std::fs::read_to_string(dir.join("tty.journal")).unwrap_or_default();
            if text.contains(needle){return true;}
            if Instant::now()>=until{return false;}
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    assert!(rendered("tape ta demande"),"montage : TTY prêt avant première saisie");
    let request="Présente les projets déclarés de cette racine et demande mon choix, sans décider à ma place.";
    writeln!(input,"{}",json!({"kind":"text","text":request})).unwrap();input.flush().unwrap();
    let first=wait(1);
    let initial=seen.lock().unwrap().clone();
    std::fs::write(dir.join("before-choice.json"),json!({"first_turn_finished":first.is_some(),"observations":initial}).to_string()).unwrap();
    assert!(first.is_some(),"premier maillon : démarrage TTY, voir reçu");
    assert_eq!(initial[0]["context"]["candidates"].as_array().map(Vec::len),Some(2),"premier maillon : contexte des deux projets");
    assert!(initial[0]["context"]["selected"].is_null(),"aucun choix fourni par le juge");
    let proposal_visible=rendered("Aurora fixture");
    std::fs::write(dir.join("proposal-rendering.json"),json!({"visible_before_answer":proposal_visible,
        "journal":std::fs::read_to_string(dir.join("tty.journal")).unwrap_or_default()}).to_string()).unwrap();
    assert!(proposal_visible,"premier maillon : proposition pas encore livrée au TTY");
    let answer="Je choisis le projet Borealis fixture.";
    writeln!(input,"{}",json!({"kind":"text","text":answer})).unwrap();input.flush().unwrap();
    let second=wait(2);
    let observations=seen.lock().unwrap().clone();
    let after=second.as_ref().map(|(t,b)|json!({"selected_project":t.project,"parent":t.parent,"mailbox":b}));
    let acknowledgement_visible=second.is_some() && rendered("Ton choix est reçu.");
    // Fin du seul client, même en cas de rouge ; aucun hôte/service laissé au-delà du témoin.
    writeln!(input,"{}",json!({"kind":"stop"})).unwrap();input.flush().unwrap();drop(input);
    let until=Instant::now()+Duration::from_secs(6);
    while client.0.as_mut().unwrap().try_wait().unwrap().is_none()&&Instant::now()<until{std::thread::sleep(Duration::from_millis(50));}
    let client_status=client.0.as_mut().unwrap().try_wait().unwrap().map(|s|s.code());
    let proof=json!({"product":"e4ec99625e3250f863192fa2f38313690c894c61","binary":binary,"declared_projects":declared,
        "user_answer":answer,"before_choice":initial,"observations":observations,"after_user_answer":after,
        "client_status":client_status,"proposal_visible_before_answer":proposal_visible,
        "acknowledgement_visible":acknowledgement_visible,"initial_request_from_keyboard":true,"resume_attempted":false,"judge_assignment_calls":0,"tty_plain":false,
        "no_repo_flag":true,"no_project_in_request":true});
    std::fs::write(dir.join("proof.json"),serde_json::to_vec_pretty(&proof).unwrap()).unwrap();
    assert!(second.is_some(),"premier maillon : réponse ordinaire non reçue");
    assert!(observations.iter().any(|o|o["turns"].to_string().contains(answer)),"réponse passée par vrai TTY");
    // If an explicit selection operation is offered, the passive script is insufficient:
    // do not attribute its inaction to the product. This witness stops on the interface gap only.
    let project_tool=observations.iter().any(|o|o["tools"].as_array().unwrap().iter().any(|t|
        t["name"].as_str().is_some_and(|n|n.contains("project"))));
    assert!(!project_tool,"un outil projet existe : adapter le double avant tout verdict produit");
    assert_eq!(proof["after_user_answer"]["selected_project"],"borealis-fixture",
        "premier maillon : réponse utilisateur reçue mais choix non persisté ; reprise NON tentée");
}
