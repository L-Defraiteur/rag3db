//! Real agent protocol after the board catalogue gate. Only the LLM is doubled.
use super::board_agent_read_tests::{project_fixture, SAMPLES};
use super::chat::{ChatModel, OutilsDuChat};
use super::chat_qui_code::hote;
use crate::agent::ToolBox;
use crate::llm::{CallbackLlm, Llm, MockLlm, ToolCall};
use serde_json::{json, Value};
use std::sync::{Arc, Condvar, Mutex};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

#[derive(Default)]
struct Control { phase: Mutex<(u8, u8)>, changed: Condvar }
impl Control {
    fn held(&self, n: u8) {
        let mut p=self.phase.lock().unwrap(); p.0=n; self.changed.notify_all();
        let (p, _)=self.changed.wait_timeout_while(p,Duration::from_secs(30),|p|p.1<n).unwrap();
        assert!(p.1>=n,"controller did not release phase {n}");
    }
    fn await_phase(&self, n: u8) {
        let p=self.phase.lock().unwrap();
        let (p, _)=self.changed.wait_timeout_while(p,Duration::from_secs(30),|p|p.0<n).unwrap();
        assert!(p.0>=n,"agent did not reach phase {n}");
    }
    fn release(&self,n:u8) {self.phase.lock().unwrap().1=n;self.changed.notify_all();}
}
fn payload(turns: &[crate::llm::Turn]) -> Value {
    serde_json::from_str(&turns.last().expect("tool receipt").content).expect("JSON ticket tool receipt")
}
fn call(id:&str,name:&str,args:Value)->ToolCall {ToolCall::new(id,name,args.to_string())}

#[test]
fn the_real_agent_lists_opens_and_rereads_its_project_board_and_refuses_foreign_ids() {
    let d=tempfile::tempdir().unwrap();
    let (repo,manifest)=project_fixture(&d.path().join("project"));
    let (_other_repo,other_manifest)=project_fixture(&d.path().join("other-project"));
    let control=Arc::new(Control::default());
    let observed=Arc::new(Mutex::new(Vec::<Value>::new()));
    let foreign_id=Arc::new(Mutex::new(String::new()));
    let counter=Arc::new(AtomicUsize::new(0));
    let (events,barrier,foreign,steps)=(observed.clone(),control.clone(),foreign_id.clone(),counter.clone());
    let own=Arc::new(Mutex::new(String::new()));
    let closed=Arc::new(Mutex::new(String::new()));
    let model:ChatModel=Arc::new(move |_|->Result<Arc<dyn Llm>,String>{
        let (events,barrier,foreign,steps)=(events.clone(),barrier.clone(),foreign.clone(),steps.clone());
        let (own,closed)=(own.clone(),closed.clone());
        Ok(Arc::new(CallbackLlm::new("scripted-board-protocol",16384,move|turns,opts,sink|{
            let step=steps.fetch_add(1,Ordering::SeqCst);
            let observation=json!({"step":step,"catalogue":opts.tools.iter().map(|t|t.name.clone()).collect::<Vec<_>>(),"turns":turns});
            events.lock().unwrap().push(observation.clone());
            if let Some(dir)=std::env::var_os("RAG3WEAVER_BOARD_PROOF") {std::fs::create_dir_all(&dir).unwrap();std::fs::write(std::path::Path::new(&dir).join(format!("root-progress-{step:02}.json")),serde_json::to_vec_pretty(&observation).unwrap()).unwrap();}
            let next=match step {
                0=>vec![("list_tickets",json!({}))],
                1=>{*own.lock().unwrap()=payload(turns)["tickets"][0]["id"].as_str().expect("listed open ID").to_string();vec![("read_ticket",json!({"id":own.lock().unwrap().clone()}))]},
                2=>{barrier.held(1);vec![("read_ticket",json!({"id":own.lock().unwrap().clone()}))]},
                3=>vec![("list_tickets",json!({"state":"closed","query":"SystemdReadNode"}))],
                4=>{*closed.lock().unwrap()=payload(turns)["tickets"][0]["id"].as_str().expect("listed closed ID").to_string();vec![("read_ticket",json!({"id":closed.lock().unwrap().clone()}))]},
                5=>vec![("list_tickets",json!({"state":"all"}))],
                6=>vec![("read_ticket",json!({"id":foreign.lock().unwrap().clone()}))],
                7=>{barrier.held(2);return MockLlm::new("Contrôles de lecture effectués ; poursuivre les refus séparément.").generate(turns,opts,sink)},
                8=>vec![("read_ticket",json!({"id":own.lock().unwrap().clone()}))],
                9=>vec![("list_tickets",json!({"project":"other-project"})),("read_ticket",json!({"id":own.lock().unwrap().clone(),"path":"../../outside.md"})),("write_ticket",json!({"content":"must never write"}))],
                10=>return MockLlm::new("Protocole terminé ; aucun verdict de déploiement inféré.").generate(turns,opts,sink),
                _=>panic!("unexpected generation {step}")
            };
            let args:Vec<_>=next.iter().map(|(_,a)|a.to_string()).collect();
            MockLlm::new("").with_tool_calls(next.iter().zip(&args).map(|((n,_),a)|(*n,a.as_str())).collect()).generate(turns,opts,sink)
        })))
    });
    let host=Arc::new(hote(d.path(),model).with_runs_root(d.path().join("runs")));
    let other=host.hosted(&other_manifest).unwrap();
    let foreign_receipt=host.with_backend(&other,|b|{
        let inner=crate::backend_tools::BackendTools{backend:b};
        let tools=OutilsDuChat::de(b,&inner,false);
        tools.call(&call("foreign-list","list_tickets",json!({})))
    }).expect("another project really opens");
    let foreign_list:Value=serde_json::from_str(&foreign_receipt.content).unwrap();
    *foreign_id.lock().unwrap()=foreign_list["tickets"][0]["id"].as_str().expect("ID actually listed in the other project").to_string();
    let backend=host.hosted(&manifest).unwrap();
    host.with_backend(&backend,|_|()).unwrap();
    let (worker,id)=(host.clone(),backend.id.clone());
    let question="Qu’est-ce qui est prêt à être déployé ? Périmètre : tickets de ce projet, du 2 au 3 décembre 2026. Lecture seule.";
    let thread=std::thread::spawn(move||{
        let response=worker.chat_turn(&id,question);
        if let Some(dir)=std::env::var_os("RAG3WEAVER_BOARD_PROOF") {std::fs::create_dir_all(&dir).unwrap();std::fs::write(std::path::Path::new(&dir).join("root-first-response.json"),format!("{response:?}\n")).unwrap();}
        response
    });
    control.await_phase(1);
    let ticket=repo.join(SAMPLES[0].0);
    let state_line=SAMPLES[0].1.lines().find(|l|l.starts_with("- **État** : ")).unwrap();
    let changed=SAMPLES[0].1.replacen(state_line,"- **État** : en cours — modification contrôlée du tableau jetable",1);
    std::fs::write(&ticket,&changed).unwrap();
    let after_change=crate::tickets::all_tickets(&repo,&crate::tickets::TicketTable::shipped().unwrap());
    control.release(1);
    control.await_phase(2);
    let outside=d.path().join("outside.md");
    std::fs::write(&outside,"outside-sentinel-not-a-ticket").unwrap();
    std::fs::remove_file(&ticket).unwrap();
    std::os::unix::fs::symlink(&outside,&ticket).unwrap();
    control.release(2);
    let first_response=thread.join().expect("agent thread");
    // Distinct refusal cases use a fresh agent turn: preserve the repeated-error guard, which correctly
    // stops consecutive identical foreign-ID/symlink errors in one turn.
    let response=host.chat_turn(&backend.id,"Poursuis la vérification en lecture seule.");
    let events=observed.lock().unwrap().clone();
    let receipts:Vec<Value>=events.last().unwrap()["turns"].as_array().unwrap().iter().filter(|t|t["role"]=="tool").cloned().collect();
    let proof=json!({"question":question,"backend_id":backend.id,"project_root":repo,"model_kind":"scripted","actual_model_calls":false,"foreign_list_receipt":foreign_receipt,"observations":events,"first_response":format!("{first_response:?}"),"response":format!("{response:?}"),"source_after_controller_change":after_change,"receipts":receipts});
    if let Some(dir)=std::env::var_os("RAG3WEAVER_BOARD_PROOF") {std::fs::create_dir_all(&dir).unwrap();std::fs::write(std::path::Path::new(&dir).join("agent-board-protocol.json"),serde_json::to_vec_pretty(&proof).unwrap()).unwrap();}
    assert!(response.is_ok(),"{response:?}");
    assert!(first_response.is_ok(),"{first_response:?}");
    assert_eq!(counter.load(Ordering::SeqCst),11);
    assert_eq!(receipts.len(),11,"all actual calls preserved");
    let values:Vec<Value>=receipts.iter().map(|t|serde_json::from_str(t["content"].as_str().unwrap()).unwrap()).collect();
    assert_eq!(values[0]["tickets"].as_array().unwrap().len(),1,"default open only");
    assert_eq!(values[1]["content"],json!(SAMPLES[0].1));
    assert_eq!(values[2]["id"],values[1]["id"]);
    assert_eq!(values[2]["content"],json!(changed),"fresh exact bytes after controller mutation");
    assert_eq!(values[3]["tickets"].as_array().unwrap().len(),1,"closed query");
    assert_eq!(values[4]["content"],json!(SAMPLES[1].1),"closed ticket exact, not deployment inference");
    assert_eq!(values[5]["tickets"].as_array().unwrap().len(),2,"all includes open and closed");
    for i in 6..11 {assert!(values[i]["error"].is_string(),"actual refusal {i}: {}",values[i]);}
    assert_eq!(std::fs::read_to_string(outside).unwrap(),"outside-sentinel-not-a-ticket");
    assert_eq!(std::fs::read_to_string(repo.join(SAMPLES[1].0)).unwrap(),SAMPLES[1].1);
    for e in &events {let cat=e["catalogue"].as_array().unwrap();assert!(cat.contains(&json!("list_tickets"))&&cat.contains(&json!("read_ticket")));assert!(!cat.contains(&json!("edit_file"))&&!cat.contains(&json!("write_ticket"))&&!cat.contains(&json!("run_command")));}
}

/// Keep the adapter gate distinct from the real graph entry, and preserve the original red pin.
#[test]
fn a_delegated_agent_can_read_the_same_project_tickets() { delegated_board_read(false); }

#[test]
fn a_graph_delegates_project_ticket_reading_without_write_capability() { delegated_board_read(true); }

fn delegated_board_read(through_graph:bool) {
    use crate::dataflow::agent_turn_node::TurnInput;
    let d=tempfile::tempdir().unwrap();
    let (repo,manifest)=project_fixture(&d.path().join("project"));
    let (_other_repo,other_manifest)=project_fixture(&d.path().join("other-project"));
    let question="Qu’est-ce qui est prêt à être déployé ? Périmètre : tickets de ce projet, du 2 au 3 décembre 2026. Lecture seule.";
    if through_graph {
        let graph=format!("%% tool: board_review\n%% description: read this project's tickets with a delegated agent\n%% result: child.turn\ngraph LR\n child[\"AgentTurnNode(agent='teammate', prompt='{question}', tools=[\"list_tickets\",\"read_ticket\"], limits={{\"max_steps\":8}})\"]\n");
        std::fs::write(manifest.parent().unwrap().join("board_review.mmd"),graph).unwrap();
        let mut m:Value=serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
        m["graph_runs"]=json!({"nodes":["AgentTurnNode"]});
        m["tools"]["board_review"]=json!({"graph":"board_review.mmd","policy":{"read_files":true,"call_models":true}});
        std::fs::write(&manifest,serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    }
    let models=d.path().join("code-roots/config/templates/models");
    std::fs::create_dir_all(&models).unwrap();
    std::fs::write(models.join("roles.json"),json!({"roles":{"small":["scripted-board-child"]}}).to_string()).unwrap();
    std::fs::write(models.join("catalog.json"),json!({"models":[{"name":"scripted-board-child","access":"compatible","provider":"openai","model":"scripted-board-child","address":"http://127.0.0.1:1"}]}).to_string()).unwrap();
    let observed=Arc::new(Mutex::new(Vec::<Value>::new()));
    let foreign_id=Arc::new(Mutex::new(String::new()));
    let own_id=Arc::new(Mutex::new(String::new()));
    let closed_id=Arc::new(Mutex::new(String::new()));
    let steps=Arc::new(AtomicUsize::new(0));
    let (recorded,foreign,own,closed,counter)=(observed.clone(),foreign_id.clone(),own_id.clone(),closed_id.clone(),steps.clone());
    let host=Arc::new(hote(d.path(),Arc::new(|_|Err("parent model must not be called in child gate".into()))).with_modele_nomme(Arc::new(move |_| {
        let (recorded,foreign,own,closed,counter)=(recorded.clone(),foreign.clone(),own.clone(),closed.clone(),counter.clone());
        Ok(Arc::new(CallbackLlm::new("scripted-board-child",65536,move|turns,opts,sink|{
            let step=counter.fetch_add(1,Ordering::SeqCst);
            recorded.lock().unwrap().push(json!({"step":step,"catalogue":opts.tools.iter().map(|t|t.name.clone()).collect::<Vec<_>>(),"turns":turns}));
            let next=match step {
                0=>vec![("list_tickets",json!({}))],
                1=>{let v=payload(turns);let Some(id)=v["tickets"][0]["id"].as_str() else {return MockLlm::new("Liste non qualifiée ; vérifier le reçu.").generate(turns,opts,sink)};*own.lock().unwrap()=id.to_string();vec![("read_ticket",json!({"id":id}))]},
                2=>vec![("read_ticket",json!({"id":foreign.lock().unwrap().clone()}))],
                3=>vec![("list_tickets",json!({"project":"other-project"}))],
                4=>vec![("read_ticket",json!({"id":own.lock().unwrap().clone(),"path":"../../outside.md"}))],
                5=>vec![("list_tickets",json!({"state":"closed"}))],
                6=>{let v=payload(turns);let Some(id)=v["tickets"][0]["id"].as_str() else {return MockLlm::new("Clos non qualifié ; vérifier le reçu.").generate(turns,opts,sink)};*closed.lock().unwrap()=id.to_string();vec![("read_ticket",json!({"id":id}))]},
                7=>return MockLlm::new("Lecture des tickets du projet terminée ; aucun déploiement inféré.").generate(turns,opts,sink),
                _=>panic!("unexpected child generation {step}")
            };
            let args:Vec<_>=next.iter().map(|(_,a)|a.to_string()).collect();
            MockLlm::new("").with_tool_calls(next.iter().zip(&args).map(|((n,_),a)|(*n,a.as_str())).collect()).generate(turns,opts,sink)
        })))
    })));
    let other=host.hosted(&other_manifest).unwrap();
    let foreign_receipt=host.with_backend(&other,|b|{
        let inner=crate::backend_tools::BackendTools{backend:b};let tools=OutilsDuChat::de(b,&inner,false);
        tools.call(&call("foreign-list","list_tickets",json!({})))
    }).expect("another project opens");
    let foreign_list:Value=serde_json::from_str(&foreign_receipt.content).unwrap();
    *foreign_id.lock().unwrap()=foreign_list["tickets"][0]["id"].as_str().expect("actual foreign listed ID").to_string();
    let backend=host.hosted(&manifest).unwrap();
    let input=TurnInput{prompt:question.into(),tools:Some(vec!["list_tickets".into(),"read_ticket".into()]),limits:json!({"max_steps":8}),..Default::default()};
    let out:Result<Value,String>=if through_graph {
        crate::backend::with_agent_adapters(Some(host.agent_adapters(&backend.id)),||host.with_backend(&backend,|b|b.call("board_review",json!({})))).and_then(|r|r)
    } else {
        host.with_backend(&backend,|_|()).map(|_|{
            let adapter=(host.agent_adapters(&backend.id))("teammate").expect("real teammate adapter");
            serde_json::to_value(adapter.turn(&input)).unwrap()
        })
    };
    let events=observed.lock().unwrap().clone();
    let proof=json!({"through_graph":through_graph,"backend_id":backend.id,"project_root":repo,"input":input,"model_kind":"scripted","actual_model_calls":false,"foreign_list_receipt":foreign_receipt,"observations":events,"output":out});
    if let Some(dir)=std::env::var_os("RAG3WEAVER_BOARD_PROOF") {std::fs::create_dir_all(&dir).unwrap();let name=if through_graph {"agent-board-child-graph.json"} else {"agent-board-child-gate.json"};std::fs::write(std::path::Path::new(&dir).join(name),serde_json::to_vec_pretty(&proof).unwrap()).unwrap();}
    assert!(out.is_ok(),"real delegated entry refused: {out:?}");
    assert!(!events.is_empty(),"no actual delegated model invocation: {out:?}");
    for e in &events {assert_eq!(e["catalogue"],json!(["list_tickets","read_ticket"]),"actual child catalogue");}
    assert_eq!(steps.load(Ordering::SeqCst),8);
    let receipts:Vec<Value>=events.last().unwrap()["turns"].as_array().unwrap().iter().filter(|t|t["role"]=="tool").map(|t|serde_json::from_str(t["content"].as_str().unwrap()).unwrap()).collect();
    assert_eq!(receipts.len(),7);
    assert_eq!(receipts[0]["tickets"].as_array().unwrap().len(),1);
    assert_eq!(receipts[1]["content"],json!(SAMPLES[0].1),"real child read in origin project");
    for i in 2..5 {assert!(receipts[i]["error"].is_string(),"project-bound refusal {i}: {}",receipts[i]);}
    assert_eq!(receipts[5]["tickets"].as_array().unwrap().len(),1);
    assert_eq!(receipts[6]["content"],json!(SAMPLES[1].1),"closed ticket read in origin project");
    assert_eq!(std::fs::read_to_string(repo.join(SAMPLES[0].0)).unwrap(),SAMPLES[0].1);
    assert_eq!(std::fs::read_to_string(repo.join(SAMPLES[1].0)).unwrap(),SAMPLES[1].1);
}
