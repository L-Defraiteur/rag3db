//! Local LLM doubles for the business demo. They see only actual tool receipts, never the judge oracle.
use crate::daemon_host::chat::{ChatModel, ModeleNomme};
use crate::llm::{CallbackLlm, Llm, MockLlm, Turn};
use crate::model_source::ModelSource;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

pub(super) const QUESTION:&str="Que peut-on déployer ? Périmètre : dossiers techniques rag3db du 2–3 décembre 2026 dans cet instantané, capacité systemd du binaire avec feature code et outillage de livraison. Distingue intégration, pose attestée, blocage et preuve insuffisante ; cite tickets et pièces. Lecture seule.";
pub(super) const GRAPH:&str="%% tool: deployment_review\n%% description: Confier à l'analyste le recoupement en lecture seule des tickets du tableau et de leurs preuves de livraison.\n%% result: review.report\ngraph LR\n review[\"AgentTurnNode(agent='analyste_deploiement', prompt='Recoupe les tickets du tableau de ce projet et leurs preuves pour répondre à la déployabilité au point daté du snapshot. Sépare intégration, pose attestée, blocage et limites. Lecture seule.', tools=[\"list_tickets\",\"read_ticket\",\"list_files\",\"read_file\"], limits={\"max_steps\":24,\"max_depth\":1,\"max_usd\":0.05,\"timeout_s\":120})\"]\n";

pub(super) fn source(role:&str)->ModelSource {
    serde_json::from_value(json!({"name":format!("scripted-deploy-{role}"),"access":"compatible","provider":"openai","model":format!("scripted-deploy-{role}"),"address":"http://127.0.0.1:1","context_tokens":65536,"default":role=="orchestrator"})).unwrap()
}
#[derive(Default)]
pub(super) struct Hold {state:Mutex<(bool,bool)>,changed:Condvar}
impl Hold {
    pub fn pause(&self){let mut s=self.state.lock().unwrap();s.0=true;self.changed.notify_all();let (s,_)=self.changed.wait_timeout_while(s,Duration::from_secs(50),|s|!s.1).unwrap();assert!(s.1,"scripted child hold was not released");}
    pub fn held(&self)->bool{let s=self.state.lock().unwrap();s.0&&!s.1}
    pub fn release(&self){self.state.lock().unwrap_or_else(|p|p.into_inner()).1=true;self.changed.notify_all();}
}
pub(super) struct Release(pub Arc<Hold>);
impl Drop for Release {fn drop(&mut self){self.0.release();}}

#[derive(Default)]
pub(super) struct Seen {pub calls:Mutex<Vec<Value>>,pub final_analysis:Mutex<Option<Value>>}
fn note(seen:&Seen,role:&str,turns:&[Turn],opts:&crate::llm::GenOptions){
    seen.calls.lock().unwrap().push(json!({"actor":role,"catalogue":opts.tools.iter().map(|t|t.name.clone()).collect::<Vec<_>>(),"turns":turns}));
    if let Some(p)=std::env::var_os("RAG3WEAVER_DEPLOY_PROOF"){let p=PathBuf::from(p);std::fs::create_dir_all(&p).unwrap();std::fs::write(p.join("model-observations.json"),serde_json::to_vec_pretty(&*seen.calls.lock().unwrap()).unwrap()).unwrap();}
}
/// Decode JSON envelopes without mistaking a warning prefix for the result. Test-double parsing only.
pub(super) fn json_values(text:&str)->Vec<Value>{
    let mut out=Vec::new();
    for (i,c) in text.char_indices(){if c!='{' {continue;}if let Some(Ok(v))=serde_json::Deserializer::from_str(&text[i..]).into_iter::<Value>().next(){out.push(v);}}
    out
}
fn body(text:&str)->Option<String>{json_values(text).into_iter().find_map(|v|v.get("content").and_then(Value::as_str).map(str::to_string))}
pub(super) fn analysis_in(text:&str)->Option<Value>{
    for v in json_values(text){if v["rows"].is_array(){return Some(v)}for k in ["result","value","report"]{if let Some(s)=v[k].as_str(){if let Some(v)=analysis_in(s){return Some(v)}}}}
    None
}
fn emit(turns:&[Turn],opts:&crate::llm::GenOptions,sink:&mut dyn crate::llm::TokenSink,text:&str,call:Option<(&str,Value)>)->Result<(crate::llm::Finish,crate::llm::Usage),crate::llm::LlmError>{
    let model=MockLlm::new(text).with_context_len(65536);
    if let Some((name,args))=call{model.with_tool_calls(vec![(name,&args.to_string())]).generate(turns,opts,sink)}else{model.generate(turns,opts,sink)}
}

pub(super) fn parent(seen:Arc<Seen>)->ChatModel { Arc::new(move |_|Ok(parent_model(seen.clone()))) }
fn parent_model(seen:Arc<Seen>)->Arc<dyn Llm> {
    Arc::new(CallbackLlm::new("scripted-deploy-orchestrator",65536,move|turns,opts,sink|{
        note(&seen,"orchestrator",turns,opts);std::thread::sleep(Duration::from_secs(2));
        let task=opts.tools.iter().any(|t|t.name=="step_done");let last=turns.iter().rev().find(|t|t.role=="tool");
        if !task {
            if last.is_none(){return emit(turns,opts,sink,"Je lance une lecture du projet, sans modifier ses sources.",Some(("open_code_task",json!({"name":"deploiement-instantane"}))))}
            return emit(turns,opts,sink,"La lecture continue dans la tâche.",None)
        }
        if last.is_none(){return emit(turns,opts,sink,"Je confie le recoupement des tickets et de leurs preuves à l’analyste. La fusion seule ne prouve pas une pose.",Some(("deployment_review",json!({}))))}
        let data=last.and_then(|t|analysis_in(&t.content));
        let ok=data.as_ref().is_some_and(|v|v["rows"].as_array().is_some_and(|r|!r.is_empty()));
        let text=data.as_ref().and_then(|v|v["markdown"].as_str()).unwrap_or("Le recoupement a échoué ; aucune décision de déploiement n’est qualifiée.");
        if let Some(v)=&data{*seen.final_analysis.lock().unwrap()=Some(v.clone());}
        emit(turns,opts,sink,text,Some(("step_done",json!({"item":"","succeeded":ok,"done":if ok{"Instantané recoupé : tickets, preuves et limites ci-dessus."}else{"Lecture non qualifiée."},"remaining":""}))))
    })) as Arc<dyn Llm>
}

#[derive(Default)]
struct Child {ids:Vec<String>,tickets:Vec<Value>,catalog:Option<Value>,paths:Vec<String>,proofs:BTreeMap<String,String>,phase:usize}
fn interpret(c:&Child)->Value{
    let refs:Value=serde_json::from_str(c.proofs.get("evidence/git-refs.json").expect("read refs")).unwrap();
    let ancestor=|hash:&str|refs["results"].as_array().unwrap().iter().any(|r|r["commit"].as_str().is_some_and(|s|s.starts_with(hash))&&r["merge_base_exit_code"]==0);
    let contains=|path:&str,text:&str|c.proofs.get(path).is_some_and(|s|s.contains(text));
    let recopy=contains("evidence/pusher-recopy.log","\trecopié\tpusher.sh 46ad89137ba979ce")&&contains("evidence/pusher-artifact.sha256","46ad89137ba979cefc7670d599972d206e0c33fa9a25c3c1a9fa35b3f0e63b17");
    let p0=ancestor("0470610")&&contains("evidence/p0-pass.log","CHECK_FEATURES VERT 9/9")&&contains("evidence/p0-landed.tsv","t0w3r-p0-systemd-node-r4");
    let board=!ancestor("391aa573")&&contains("evidence/board-pass.log","4 passed; 0 failed; 0 ignored");
    assert!(recopy&&p0&&board,"the scripted analyst must really reconcile all source evidence");
    let mut rows=Vec::new();
    for t in &c.tickets {let path=t["path"].as_str().unwrap();let content=t["content"].as_str().unwrap();
        let (status,label,why,proofs)=if content.contains("PR1209") {
            ("already_recopied","Pousseur : déjà recopié","Pose historique attestée à 01:41 le 3 décembre, empreinte concordante ; ce n’est pas une attestation du processus actif maintenant.",vec!["evidence/pusher-recopy.log","evidence/pusher-artifact.sha256"])
        }else if content.contains("SystemdReadNode")&&path.contains("p0-systemdreadnode") {
            ("candidate_feature_code","P0 systemd : candidat pour le binaire avec feature code","Code intégré et qualification recoupée. Préparer une pose du binaire compatible ; aucune pose d’un binaire contenant P0 n’est attestée par ces pièces.",vec!["evidence/p0-pass.log","evidence/p0-landed.tsv","evidence/git-refs.json"])
        }else{
            ("not_integrated","Lecture board : bloquée pour une livraison intégrée","La branche a quatre tests verts, mais le raccord391 n’est pas ancêtre de la référence produit d81 examinée. Ne pas confondre preuve sur branche et livraison.",vec!["evidence/board-pass.log","evidence/git-refs.json"])
        };
        rows.push(json!({"id":t["id"],"path":path,"status":status,"label":label,"reason":why,"evidence":proofs}));
    }
    let mut md=String::from("### Que peut-on déployer ?\n\nInstantané du 3 décembre 2026, référence produit **d81e1f10aa**.\n\n");
    for row in &rows{md.push_str(&format!("**{}** — {}\n[Ticket](../fichier/{}) · ",row["label"].as_str().unwrap(),row["reason"].as_str().unwrap(),row["path"].as_str().unwrap()));
        for (i,p) in row["evidence"].as_array().unwrap().iter().enumerate(){md.push_str(&format!("[preuve {}](../fichier/{}) ",i+1,p.as_str().unwrap()));}md.push_str("\n\n");}
    md.push_str("**Preuve insuffisante :** aucune pièce fournie n’atteste la pose du binaire contenant P0.\n\n**Limites :** vue figée des preuves aux dates indiquées, pas un relevé temps réel. Fusion et ticket clos ne prouvent pas une pose. La passe P0 comporte des tests ignorés dans l’étape lib ; pas de « tout testé » global. Aucun déploiement ni fichier source modifié.");
    json!({"rows":rows,"markdown":md,"reference":refs["target"]})
}

pub(super) fn named(seen:Arc<Seen>,held:Arc<Hold>)->ModeleNomme{
    Arc::new(move |source|{
        if source.model=="scripted-deploy-auxiliary"{return Ok(Arc::new(CallbackLlm::new(source.model.clone(),65536,|t,o,s|MockLlm::new(r#"{"knows":1,"queries":[],"usages":""}"#).generate(t,o,s))) as Arc<dyn Llm>)}
        if source.model=="scripted-deploy-orchestrator"{return Ok(parent_model(seen.clone()))}
        if source.model!="scripted-deploy-analyst"{return Err("unexpected synthetic model role".into())}
        let state=Arc::new(Mutex::new(Child::default()));let seen=seen.clone();let held=held.clone();
        Ok(Arc::new(CallbackLlm::new(source.model.clone(),65536,move|turns,opts,sink|{
            note(&seen,"analyst",turns,opts);std::thread::sleep(Duration::from_secs(1));
            let mut c=state.lock().unwrap();let last=turns.iter().rev().find(|t|t.role=="tool");
            if c.phase==0 {c.phase=1;return emit(turns,opts,sink,"Je liste les tickets de ce tableau, ouverts et clos.",Some(("list_tickets",json!({"state":"all"}))))}
            if c.phase==1 {
                let list=json_values(&last.unwrap().content).into_iter().find(|v|v["tickets"].is_array()).expect("actual ticket listing");
                c.ids=list["tickets"].as_array().unwrap().iter().map(|t|t["id"].as_str().unwrap().to_string()).collect();assert!(!c.ids.is_empty());c.phase=2;
                return emit(turns,opts,sink,"J’ouvre les tickets découverts.",Some(("read_ticket",json!({"id":c.ids[0]}))))
            }
            if c.phase==2 {
                let ticket=json_values(&last.unwrap().content).into_iter().find(|v|v["content"].is_string()&&v["ticket"].is_object()).expect("actual read_ticket");c.tickets.push(ticket);
                if c.tickets.len()<c.ids.len(){return emit(turns,opts,sink,"",Some(("read_ticket",json!({"id":c.ids[c.tickets.len()]}))))}
                c.phase=3;return emit(turns,opts,sink,"Je cherche les pièces référencées dans l’instantané, sans remplacer la lecture du tableau.",Some(("list_files",json!({"depth":"all","format":"json"}))))
            }
            if c.phase==3 {
                let re=regex::Regex::new(r"evidence/[A-Za-z0-9._/-]*catalog\.json").unwrap();let path=re.find(&last.unwrap().content).expect("provenance discovered by real list_files").as_str().to_string();c.phase=4;
                return emit(turns,opts,sink,"",Some(("read_file",json!({"path":path,"format":"brut"}))))
            }
            if c.phase==4 {
                let text=body(&last.unwrap().content).expect("actual raw read of provenance");let v:Value=serde_json::from_str(&text).unwrap();c.paths=v["files"].as_array().unwrap().iter().map(|f|f["snapshot_path"].as_str().unwrap().to_string()).collect();c.catalog=Some(v);c.phase=5;
                return emit(turns,opts,sink,"Je recoupe les tests, les refs et les traces de pose.",Some(("read_file",json!({"path":c.paths[0],"format":"brut"}))))
            }
            if c.phase==5 {
                let text=body(&last.unwrap().content).expect("actual raw proof read");let path=c.paths[c.proofs.len()].clone();c.proofs.insert(path,text);
                if c.proofs.len()<c.paths.len(){return emit(turns,opts,sink,"",Some(("read_file",json!({"path":c.paths[c.proofs.len()],"format":"brut"}))))}
                let report=interpret(&c);drop(c);held.pause();return emit(turns,opts,sink,&report.to_string(),None)
            }
            unreachable!()
        })) as Arc<dyn Llm>)
    })
}
