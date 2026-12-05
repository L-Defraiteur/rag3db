//! A narrow host capability, lent only to an explicitly declared turn graph.
//! Choice and presentation stay in the graph; identity and accepted human evidence come from the host.
use super::*;
use std::sync::Mutex;
use crate::dataflow::background::Launcher;

pub(super) struct TaskCaller {
    pub host: Weak<DaemonHost>,
    pub parent: String,
    pub task: String,
    pub target: Value,
    pub execution: String,
    pub until: std::time::Instant,
    pub applied: Mutex<Option<Value>>,
}
impl ToolCaller for TaskCaller {
    fn call(&self, tool:&str, args:&Value)->Result<Value,String>{
        if tool!="associate_project" {return Err("task capability: operation not offered".into());}
        let map=args.as_object().ok_or("task effect requires a map")?;
        if map.keys().any(|key|!matches!(key.as_str(),"project_id"|"answer"|"task")) {return Err("task effect: unexpected argument".into());}
        if args["task"]!=self.target {return Err("task effect: substituted calling task".into());}
        let project=args["project_id"].as_str().ok_or("task effect: project_id missing")?;
        let answer=args["answer"].as_str().ok_or("task effect: answer missing")?;
        let mut applied=self.applied.lock().unwrap_or_else(|p|p.into_inner());
        if let Some(receipt)=applied.as_ref(){
            return if receipt["project"]==project&&receipt["answer"]==answer {Ok(receipt.clone())} else {Err("task effect already applied with another choice".into())};
        }
        if std::time::Instant::now()>=self.until{return Err("task effect: turn graph wait expired".into());}
        let host=self.host.upgrade().ok_or("host is gone")?;
        let task=host.tache(&self.parent,&self.task).ok_or("calling task closed")?;
        if self.target["backend"]!=task.id {return Err("calling task identity changed".into());}
        let files=host.teammate_files(&self.parent,&self.task)?;
        let lines=files.mailbox();
        // Only a question of THIS execution can justify the effect. A result/default alone grants nothing.
        let evidence:Vec<_>=lines.iter().filter(|q|q["from"]=="graph"&&q["kind"]=="question").filter_map(|q|{
            let handle=q["handle"].as_str()?;
            if host.background.launcher_of(handle)!=Launcher::Run(Some(self.execution.clone())) {return None;}
            let end=host.background.end_of(handle)?;
            if end["statut"]!="terminé"||end["défaut"]==true||end["résultat"]!=answer {return None;}
            if !q["choices"].as_array()?.iter().any(|v|v==answer) {return None;}
            let accepted:Vec<_>=lines.iter().filter(|a|a["kind"]=="answer"&&a["reply_to"]==q["id"]&&a["by"]["kind"]=="human"&&a.get("value").filter(|v|!v.is_null()).unwrap_or(&a["text"])==&end["résultat"]).collect();
            (accepted.len()==1).then(||(q,accepted[0]))
        }).collect();
        if evidence.len()!=1 {return Err("task effect: no unique persisted human answer for this execution".into());}
        let (question,human)=evidence[0];
        let after_question=lines.iter().position(|q|q["id"]==question["id"]).unwrap();
        if lines[after_question..].iter().any(|l|l["kind"]=="stop"&&!matches!(l["from"].as_str(),Some("host"|"teammate"))){return Err("task effect: user stopped this turn".into());}
        // Reuse declared membership and canonical IDs/names; the graph cannot relabel a different project as the answer.
        let context=host.task_project_context(&task)?;
        let candidates:Vec<_>=context["candidates"].as_array().into_iter().flatten().filter(|p|p["id"]==project&&(p["id"]==answer||p["name"]==answer)).collect();
        if candidates.len()!=1 {return Err("task effect: substituted value or project not among the calling root's proposed candidates".into());}
        if std::time::Instant::now()>=self.until{return Err("task effect: turn graph wait expired".into());}
        let mut receipt=host.set_task_project(&self.parent,&self.task,project)?;
        receipt["task"]=self.target.clone();receipt["answer"]=json!(answer);
        receipt["question_id"]=question["id"].clone();receipt["answer_id"]=human["id"].clone();receipt["execution_id"]=json!(self.execution);
        *applied=Some(receipt.clone());Ok(receipt)
    }
}
