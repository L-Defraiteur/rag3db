// Host-only lifecycle metadata. Never pass this recorder or its journal to a graph.
use serde_json::{json,Value};
use std::sync::{Arc,Mutex};
use super::super::{journal_des_runs::JournalDesRuns,teammate::TeammateFiles,taches::Tache};
#[derive(Clone)]
pub(super) struct Observation {id:String,backend:String,journal:Arc<JournalDesRuns>,state:Arc<Mutex<Value>>}
impl Observation {
    pub(super) fn new(journal:Arc<JournalDesRuns>,task:&Tache,interaction:&Value,graph:Value)->Self{
        let id=crate::events::new_run_id("turn-start");
        let state=json!({"version":1,"execution_id":id,"task":{"parent":task.parent,"task":task.nom,"backend":task.id},"interaction_id":interaction["id"],"graph":graph,"phase":"selected","lifecycle":[],"execution_status":"not_started","wait_status":"waiting","created_at":now()});
        Self{id,backend:task.id.clone(),journal,state:Arc::new(Mutex::new(state))}
    }
    pub(super) fn id(&self)->&str{&self.id}
    pub(super) fn note(&self,phase:&str,outcome:Option<&str>,reason:Option<&str>){
        let mut state=self.state.lock().unwrap_or_else(|p|p.into_inner());
        state["phase"]=json!(phase);state["lifecycle"].as_array_mut().unwrap().push(json!(phase));state["observed_at"]=json!(now());
        if let Some(value)=outcome{state["outcome"]=json!(value);}
        if let Some(value)=reason{let key=if matches!(phase,"wait_expired"|"stop_requested"){"wait_reason"}else{"reason"};state[key]=json!(value);}
        match phase {
            "started"=>state["execution_status"]=json!("running"),
            "finished"=>{state["execution_status"]=json!("finished");state["execution_finished_at"]=json!(now());},
            "failed_to_start"=>state["execution_status"]=json!("not_started"),
            "wait_expired"=>state["wait_status"]=json!("expired"),
            "stop_requested"=>{state["wait_status"]=json!("stop_requested");state["stop_confirmation"]=json!("unknown");},
            _=>{}
        }
        let terminal=state["execution_status"]=="finished"||matches!(phase,"skipped"|"failed_to_start");
        let record=json!({"debut":state["created_at"],"fin":if terminal{json!({"kind":"HostTurnStartObservation","at":state.get("execution_finished_at").cloned().unwrap_or_else(||json!(now())),"phase":if state["execution_status"]=="finished"{"execution_finished"}else{phase}})}else{Value::Null},"turn_start":state.clone()});
        if let Err(error)=self.journal.deposer(&self.backend,&self.id,record){eprintln!("[équipier] diagnostic at_turn_start non écrit : {error}");}
    }
    // Only the waiting host announces an id; a detached worker never creates a mailbox after cleanup.
    pub(super) fn announce(&self,files:&TeammateFiles){
        let state=self.state.lock().unwrap_or_else(|p|p.into_inner()).clone();
        if self.journal.fichier(&self.backend,&self.id).is_none(){return;}
        let text=format!("turn_start: {} {}",state["phase"].as_str().unwrap_or("unknown"),state["outcome"].as_str().or(state["reason"].as_str()).unwrap_or_default());
        if let Err(error)=files.append_with("host","turn_start",None,&text,&state){eprintln!("[équipier] reçu du diagnostic at_turn_start non écrit : {error}");}
    }
}
fn now()->u64{std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d|d.as_millis()as u64).unwrap_or(0)}
pub(super) fn has_block(text:&str)->bool{
    let value=serde_json::from_str::<Value>(text).unwrap_or_else(|_|Value::String(text.to_owned()));
    if let Some(map)=value.as_object(){["recall","scout"].iter().any(|key|!super::text_of(map.get(*key).unwrap_or(&Value::Null)).is_empty())}else{!super::text_of(&value).is_empty()}
}
