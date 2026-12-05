//! Un seul TTY riche, PTY local, déclarations synthétiques ; aucun choix injecté par API.
use crate::daemon_host::chat::ChatModel;
use crate::daemon_host::chat_qui_code::hote;
use crate::llm::{CallbackLlm,Llm,MockLlm};
use serde_json::{json,Value};
use std::sync::{Arc,Mutex};
use std::time::{Duration,Instant};
use std::io::Write;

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

#[test]
fn graph_project_choice_from_the_real_tty_is_persisted_and_reread() {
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
    let graphs=roots.config.join("templates/teammate/graphs");
    std::fs::create_dir_all(&graphs).unwrap();
    let configured=GRAPH.replace("Quel projet utiliser pour cette demande : $turn.request ?", "Quel projet utiliser : Aurora fixture ou Borealis fixture, pour cette demande : $turn.request ?")
        .replace("timeout_s=1)", "timeout_s=5)").replace("ListenNode(mode='all', timeout_s=2)", "ListenNode(mode='all', timeout_s=6)");
    std::fs::write(graphs.join("at_turn_start.mmd"),configured).unwrap();
    std::fs::write(graphs.join("at_turn_start.json"),json!({"scout":{"mode":"off","knows_threshold":0.5,"max_ms":5000,"models":[]}}).to_string()).unwrap();
    let seen=Arc::new(Mutex::new(Vec::<Value>::new()));
    let model:ChatModel={let seen=seen.clone();Arc::new(move |_|{
        let seen=seen.clone();
        Ok(Arc::new(CallbackLlm::new("tty-graph-observer",32768,move |turns,opts,sink|{
            seen.lock().unwrap().push(json!({"turns":turns}));
            MockLlm::new("Observation du reçu du graphe ; je n’attribue aucun projet moi-même.")
                .with_context_len(32768).with_tool_calls(vec![(String::from("step_done"),
                json!({"item":"","succeeded":false,"done":"Observation sans écriture","remaining":""}).to_string())])
                .generate(turns,opts,sink)
        })) as Arc<dyn Llm>)
    })};
    let host=Arc::new(hote(&dir,model).with_racines_de_code(roots.clone()).with_runs_root(dir.join("runs"))
        .with_user_token("project-user-fixture".into()).with_pair_registry(crate::daemon_host::pair::Registre{sessions:dir.join("sessions"),socks:dir.join("socks")}));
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
    let controller=dir.join("tty_driver.py");
    std::fs::write(&controller,r#"import os,sys,subprocess,select,json,fcntl,termios,struct,time
master,slave=os.openpty()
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
sys.exit(child.returncode)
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
    let until=Instant::now()+Duration::from_secs(5);
    let mut question=Value::Null;
    let mut parent_id=String::new();
    while Instant::now()<until {
        let task={host.taches.lock().unwrap().values().find(|t|t.nom=="tty-project-choice").cloned()};
        if let Some(t)=task {
            parent_id=t.parent.clone();
            if let Ok(files)=host.teammate_files(&t.parent,"tty-project-choice") {
                if let Some(q)=files.mailbox().into_iter().find(|l|l["kind"]=="question"&&l["from"]=="graph"){question=q;break;}
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let proposal_visible=!question.is_null()&&rendered("Aurora fixture");
    let visible_at_ms=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
    if proposal_visible {
        writeln!(input,"{}",json!({"kind":"text","text":"Borealis fixture"})).unwrap();input.flush().unwrap();
    }
    let answer_sent_at_ms=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
    let finished=wait(1);
    let task=host.tache(&parent_id,"tty-project-choice");
    let mailbox=host.teammate_files(&parent_id,"tty-project-choice").map(|f|f.mailbox()).unwrap_or_default();
    let registry_bytes=std::fs::read(dir.join("taches/registre.json")).unwrap_or_default();
    let registry:Value=serde_json::from_slice(&registry_bytes).unwrap_or(Value::Null);
    let disk_task=registry["ouvertes"].as_array().into_iter().flatten().find(|t|t["nom"]=="tty-project-choice").cloned().unwrap_or(Value::Null);
    let answer=mailbox.iter().find(|l|l["kind"]=="answer"&&l["reply_to"]==question["id"]).cloned().unwrap_or(Value::Null);
    let _=writeln!(input,"{}",json!({"kind":"stop"}));let _=input.flush();drop(input);
    let until=Instant::now()+Duration::from_secs(6);
    while client.0.as_mut().unwrap().try_wait().unwrap().is_none()&&Instant::now()<until{std::thread::sleep(Duration::from_millis(50));}
    let status=client.0.as_mut().unwrap().try_wait().unwrap().map(|s|s.code());
    let selected=task.as_ref().and_then(|t|t.project.clone());
    let proof=json!({"host_base":"506f735d22a20d653215e8eb20d7a7b916227180","question":question,"answer":answer,
        "proposal_visible":proposal_visible,"visible_at_ms":visible_at_ms,"answer_sent_at_ms":answer_sent_at_ms,"finished":finished.is_some(),"selected":selected,"registry_task":disk_task,
        "mailbox":mailbox,"observations":seen.lock().unwrap().clone(),"client_exit":status,"setter_called_by_judge":false,
        "project_injected":false,"initial_request_from_keyboard":true,"journal":std::fs::read_to_string(dir.join("tty.journal")).unwrap_or_default()});
    std::fs::write(dir.join("proof.json"),serde_json::to_vec_pretty(&proof).unwrap()).unwrap();
    assert!(!question.is_null(),"first missing: real graph question not received");
    assert!(proposal_visible,"first missing: question must be delivered in TTY before answer");
    assert!(finished.is_some(),"turn must end");
    assert_eq!(answer["text"],"Borealis fixture","ordinary typing must answer the graph question");
    assert_eq!(answer["by"]["kind"],"human");
    assert_eq!(answer["by"]["client"],"tty");
    assert_eq!(selected.as_deref(),Some("borealis-fixture"),"actual graph effect, not judge assignment");
    assert_eq!(disk_task["project"],"borealis-fixture");
    assert_eq!(status,Some(Some(0)));
    drop(_served);
    drop(host);
    let inert:ChatModel=Arc::new(|_|Ok(Arc::new(MockLlm::new("must not generate on reread"))as Arc<dyn Llm>));
    let reopened=hote(&dir,inert).with_racines_de_code(roots).with_runs_root(dir.join("runs"));
    let messages=reopened.relire_les_taches();
    let reread=reopened.tache(&parent_id,"tty-project-choice").map(|t|t.project);
    let reread_proof=json!({"project":reread,"messages":messages,
        "registry_unchanged":std::fs::read(dir.join("taches/registre.json")).unwrap()==registry_bytes});
    std::fs::write(dir.join("reread-proof.json"),serde_json::to_vec_pretty(&reread_proof).unwrap()).unwrap();
    assert_eq!(reread,Some(Some("borealis-fixture".into())));
    assert_eq!(reread_proof["registry_unchanged"],true);
}
