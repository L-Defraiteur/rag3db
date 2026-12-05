//! La question appartient au graphe déclaré, jamais au juge ni au modèle scripté.
use crate::daemon_host::chat::ChatModel;
use crate::daemon_host::chat_qui_code::{depot_inscrit,hote};
use crate::llm::{CallbackLlm,Llm,MockLlm};
use serde_json::{json,Value};
use std::io::{Read,Write};
use std::sync::{Arc,Mutex};
use std::time::{Duration,Instant};

const GRAPH:&str=r#"%% tool: at_turn_start
%% description: Demander un choix humain avant toute attribution de projet
%% param: turn json! -- faits de la tâche et enveloppe attestée du début de tour
%% result: choice.project
graph LR
    project["AskNode(question='Quel projet utiliser pour cette demande : $turn.request ?', choices=["Aurora fixture", "Borealis fixture"], timeout_s=1)"]
    choice["ListenNode(mode='all', timeout_s=2)"]
    project -->|run:channels| choice
"#;

#[test]
fn the_declared_project_graph_puts_a_real_question_before_a_human_choice(){
    let dir=std::path::PathBuf::from(std::env::var("TTY_PROJECT_GRAPH_PROOF").expect("preuve privée"));
    assert!(!dir.exists(),"ne pas écraser le reçu");
    std::fs::create_dir_all(&dir).unwrap();
    let(root,manifest)=depot_inscrit(&dir,false);
    let roots=crate::code_tree::Roots{config:dir.join("config"),data:dir.join("data")};
    let declared=json!({"projects":[
        {"id":"aurora-fixture","name":"Aurora fixture","repos":[root],"backends":[]},
        {"id":"borealis-fixture","name":"Borealis fixture","repos":[root],"backends":[]}
    ]});
    std::fs::write(roots.config.join("projects.json"),declared.to_string()).unwrap();
    let graphs=roots.config.join("templates/teammate/graphs");
    std::fs::create_dir_all(&graphs).unwrap();
    std::fs::write(graphs.join("at_turn_start.mmd"),GRAPH).unwrap();
    std::fs::write(graphs.join("at_turn_start.json"),
        json!({"scout":{"mode":"off","knows_threshold":0.5,"max_ms":1000,"models":[]}}).to_string()).unwrap();
    let seen=Arc::new(Mutex::new(Vec::<Value>::new()));
    let model:ChatModel={let seen=seen.clone();Arc::new(move |_|{
        let seen=seen.clone();
        Ok(Arc::new(CallbackLlm::new("local-project-graph-observer",32768,move |turns,opts,sink|{
            seen.lock().unwrap().push(json!({"turns":turns,"tools":opts.tools.iter().map(|t|t.name.clone()).collect::<Vec<_>>()}));
            MockLlm::new("Je n’ai enregistré aucun choix de projet et ne remplace pas la question du graphe.")
                .with_context_len(32768).with_tool_calls(vec![(String::from("step_done"),
                    json!({"item":"","succeeded":false,"done":"Observation du hook sans sélection","remaining":""}).to_string())])
                .generate(turns,opts,sink)
        })) as Arc<dyn Llm>)
    })};
    let host=Arc::new(hote(&dir,model).with_racines_de_code(roots)
        .with_runs_root(dir.join("runs")).with_user_token("project-graph-human".into())
        .with_pair_registry(crate::daemon_host::pair::Registre{sessions:dir.join("sessions"),socks:dir.join("socks")}));
    host.se_connaitre();
    let parent=host.hosted(&manifest).unwrap();host.with_backend(&parent,|_|()).unwrap();
    let configured=std::fs::read_to_string(graphs.join("at_turn_start.mmd")).unwrap();
    assert_eq!(configured,GRAPH,"fichier de remplacement effectivement configuré");
    let graph=crate::dataflow::graph_tool::GraphTool::from_mermaid(&configured).unwrap()
        .bind(crate::daemon_host::step_graphs::node_registry()).unwrap();
    assert_eq!(graph.result(),("choice","project"),"ports du graphe déclaré liés statiquement");
    graph.instantiate(&json!({"turn":{"request":"ambiguous","task":{},"interaction":{},"recall":false,"scout":false,"threshold":0.5,"recent":""}})).expect("liaison statique du vrai graphe");
    assert!(host.memoire_declaree(&parent).unwrap().is_none());
    assert_eq!(host.scout_settings().mode,"off");
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let address=listener.local_addr().unwrap();
    let server=crate::daemon_host::DaemonServer::new(tiny_http::Server::from_listener(listener,None).unwrap(),4);
    struct Served(crate::daemon_host::Stopper,Option<std::thread::JoinHandle<()>>);
    impl Drop for Served{fn drop(&mut self){self.0.stop();if let Some(h)=self.1.take(){let _=h.join();}}}
    let stop=server.stopper();let h=host.clone();
    let _served=Served(stop,Some(std::thread::spawn(move||server.serve(h,Some("project-graph-host".into())))));
    host.ouvrir_une_tache(&parent.id,"other-task").unwrap();
    let other=host.teammate_files(&parent.id,"other-task").unwrap();
    let post=|body:Value|->Value {
    let body=body.to_string();
    let mut socket=std::net::TcpStream::connect(address).unwrap();
    socket.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
    write!(socket,"POST /ide/teammate/mailbox HTTP/1.1\r\nHost: fixture\r\nConnection: close\r\nAuthorization: Bearer project-graph-host\r\nX-Rag3weaver-User: project-graph-human\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();
    let mut raw=String::new();socket.read_to_string(&mut raw).unwrap();
    serde_json::from_str(raw.split_once("\r\n\r\n").map(|(_,b)|b).unwrap_or_default()).unwrap()
    };
    let response=post(json!({"backend":parent.id,"task":"project-graph","kind":"request","text":"Travaillons dans cette racine partagée ; demande-moi quel projet utiliser avant d’en choisir un."}));
    let files=host.teammate_files(&parent.id,"project-graph").unwrap();
    let until=Instant::now()+Duration::from_secs(10);
    loop {
        let lines=files.mailbox();
        if lines.iter().any(|l|l["kind"]=="question"||l["kind"]=="ended")||Instant::now()>=until{break;}
        std::thread::sleep(Duration::from_millis(20));
    }
    let mailbox=files.mailbox();
    let question=mailbox.iter().find(|l|l["kind"]=="question"&&l["from"]=="graph").cloned();
    let task=host.tache(&parent.id,"project-graph").unwrap();
    let proof=json!({"base":"b8618acf05135549755ecb717fc51002891193d7","graph":GRAPH,"configured_and_statically_bound":true,
        "projects":declared,"response":response,"mailbox":mailbox,"question":question,"model_observations":seen.lock().unwrap().clone(),
        "task":{"id":task.id,"project":task.project},"question_service_added_by_judge":false,"default_supplied":false,
        "human_choice_sent":false,"correlated_answer_attempted":false,"selection_attempted":false,"tty_client_changed":false});
    std::fs::write(dir.join("proof.json"),serde_json::to_vec_pretty(&proof).unwrap()).unwrap();
    assert_eq!(response["ok"],true,"vraie demande HTTP acceptée");
    assert!(mailbox.iter().any(|l|l["kind"]=="request"&&l["by"]["kind"]=="human"),"enveloppe humaine native");
    assert!(question.is_some(),"premier maillon : AskNode du hook déclaré doit publier une vraie question dans la boîte de cette tâche ; voir preuve");
    let question=question.unwrap();
    assert!(other.mailbox().is_empty(),"the other task receives no question");
    // Deliberate synthetic human input, sent only AFTER the genuine graph question exists.
    let answer=post(json!({"backend":parent.id,"task":"project-graph","kind":"answer","reply_to":question["id"],"text":"Borealis fixture"}));
    let end=Instant::now()+Duration::from_secs(10);
    while host.teammates.lock().unwrap().contains(&format!("{}/project-graph",parent.id))&&Instant::now()<end {std::thread::sleep(Duration::from_millis(20));}
    let after=files.mailbox();let observations=seen.lock().unwrap().clone();
    let result_seen=observations.iter().any(|o|o["turns"].as_array().unwrap().iter().any(|t|t["content"].as_str().is_some_and(|text|text.contains("\nBorealis fixture\n"))));
    let proof=json!({"stage":"after_real_human_answer","question":question,"answer_response":answer,"mailbox":after,"other_task_mailbox":other.mailbox(),"model_observations":observations,"listen_result_seen_as_block":result_seen,"selected_project":host.tache(&parent.id,"project-graph").unwrap().project,"question_service_added_by_judge":false,"default_supplied":false});
    std::fs::write(dir.join("cycle-proof.json"),serde_json::to_vec_pretty(&proof).unwrap()).unwrap();
    assert_eq!(answer["ok"],true,"the existing answer route resolves the graph handle: {proof}");
    assert!(after.iter().any(|l|l["kind"]=="answer"&&l["reply_to"]==question["id"]&&l["by"]["kind"]=="human"),"real human answer persisted: {proof}");
    assert!(result_seen,"ListenNode result returned to the calling turn: {proof}");
    assert!(other.mailbox().is_empty(),"no foreign task mailbox opened by the bridge");
    assert_eq!(after.iter().filter(|l|l["kind"]=="question"&&l["from"]=="graph").count(),1,"no repeated question after the answer was consumed: {proof}");

}
