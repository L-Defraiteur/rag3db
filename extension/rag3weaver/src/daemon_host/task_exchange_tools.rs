//! Explicit local exchange declarations, distinct from project visibility and Pair transport.
use std::path::PathBuf;
use std::collections::BTreeSet;
use std::sync::{Arc,Weak};
use serde::Deserialize;
use serde_json::{json,Value};
use crate::agent::{ToolBox,ToolInvocation};
use crate::llm::{ToolCall,Turn};
use crate::tools::ToolDef;
use crate::dataflow::call_tool_node::ToolCaller;
use crate::dataflow::graph_tool::GraphTool;
use super::{DaemonHost,teammate::TeammateFiles,taches::Tache};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration{version:u32,exchanges:Vec<Exchange>}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Exchange{root:PathBuf,project:String,participants:BTreeSet<String>}
fn declarations(host:&DaemonHost)->Result<Vec<Exchange>,String>{
 let Some(path)=host.racines_de_code().ok().map(|r|r.config.join("teammate/task_exchanges.json")) else{return Ok(Vec::new());};
 let bytes=match std::fs::read(path){Ok(b)=>b,Err(e)if e.kind()==std::io::ErrorKind::NotFound=>return Ok(Vec::new()),Err(e)=>return Err(e.to_string())};
 let d:Declaration=serde_json::from_slice(&bytes).map_err(|e|format!("task exchange declaration: {e}"))?;
 if d.version!=1{return Err("unknown task exchange declaration version".into());}Ok(d.exchanges)
}
fn scope(host:&DaemonHost,t:&Tache)->Result<(String,PathBuf),String>{
 let c=host.task_project_context(t)?;
 if c["selected"]["declared"]!=true{return Err("task exchange requires an explicit declared project".into());}
 let project=c["selected"]["id"].as_str().ok_or("task project unknown")?;
 if t.project.as_deref()!=Some(project){return Err("task project changed".into());}
 Ok((project.into(),PathBuf::from(c["root"].as_str().ok_or("task root unknown")?)))
}
fn origin(host:&DaemonHost,key:&str)->Result<Tache,String>{let(p,t)=key.split_once('/').ok_or("task origin missing")?;host.tache(p,t).ok_or("calling task closed".into())}
fn participates(host:&DaemonHost,t:&Tache)->Result<bool,String>{
 let Ok((project,root))=scope(host,t)else{return Ok(false);};
 Ok(declarations(host)?.iter().any(|d|d.project==project&&d.root==root&&d.participants.contains(&t.nom)))
}
fn unique_participant(host:&DaemonHost,d:&Exchange,t:&Tache)->bool{
 let tasks:Vec<_>=host.taches.lock().unwrap_or_else(|p|p.into_inner()).values().filter(|o|o.nom==t.nom).cloned().collect();
 let matching:Vec<_>=tasks.iter().filter(|o|scope(host,o).is_ok_and(|(p,r)|p==d.project&&r==d.root)).collect();
 matching.len()==1&&matching[0].manifest==t.manifest
}
struct ExchangeCaller{host:Weak<DaemonHost>,origin:String}
impl ToolCaller for ExchangeCaller{
 fn call(&self,tool:&str,args:&Value)->Result<Value,String>{
  if tool!="post_message"||!args.as_object().is_some_and(|o|o.keys().all(|k|matches!(k.as_str(),"to"|"text"))){return Err("task exchange operation not offered".into());}
  let to=&args["to"];
  if to["kind"]!="agent"||!to.as_object().is_some_and(|o|o.keys().all(|k|matches!(k.as_str(),"kind"|"id"))){return Err("an agent reference is required".into());}
  let id=to["id"].as_str().ok_or("destination identity missing")?;
  let text=args["text"].as_str().filter(|s|!s.trim().is_empty()).ok_or("empty exchange message")?;
  let host=self.host.upgrade().ok_or("host closed")?;
  let sender=origin(&host,&self.origin)?;let from=sender.agent_key.as_deref().ok_or("sender identity unknown")?;
  if id==from{return Err("exchange destination must be another agent".into());}
  let candidates:Vec<_>=host.taches.lock().unwrap_or_else(|p|p.into_inner()).values().filter(|t|t.agent_key.as_deref()==Some(id)).cloned().collect();
  if candidates.len()!=1{return Err("unknown or ambiguous agent destination".into());}
  let target=&candidates[0];let (project,root)=scope(&host,&sender)?;let target_scope=scope(&host,target)?;
  if target_scope!=(project.clone(),root.clone()){return Err("destination is outside the declared exchange scope".into());}
  // Read the trusted declaration at the point of sending, not merely when the catalogue was built.
  let allowed=declarations(&host)?.into_iter().any(|d|d.project==project&&d.root==root&&d.participants.contains(&sender.nom)&&d.participants.contains(&target.nom)&&unique_participant(&host,&d,&sender)&&unique_participant(&host,&d,target));
  if !allowed{return Err("both tasks must explicitly participate in the exchange".into());}
  let result=host.post_to_teammate(&target.parent,&target.nom,from,"message",None,text,&json!({"to":format!("teammate:{}/{}",target.parent,target.nom),"by":{"kind":"agent","client":"task_exchange"}}))?;
  Ok(json!({"ok":true,"recipient":to,"delivery":{"id":result["line"]["id"],"entered":true},"started":result["started"],"consumption":"not_attested"}))
 }
}

pub(super) struct TaskExchangeTools<'a>{inner:&'a(dyn ToolBox+Sync),graph:Option<GraphTool>,caller:Arc<dyn ToolCaller>}
impl<'a> TaskExchangeTools<'a>{
 pub(super) fn new(host:&DaemonHost,files:&TeammateFiles,inner:&'a(dyn ToolBox+Sync))->Result<Self,String>{
  let task=origin(host,&files.key)?;
  let graph=if participates(host,&task)?{Some(super::task_read_tools::declared_graph(host,"teammate/tools/task_message.mmd")?)}else{None};
  if graph.as_ref().is_some_and(|g|inner.tool_defs().iter().any(|d|d.name==g.name())){return Err("exchange graph shadows existing tool".into());}
  Ok(Self{inner,graph,caller:Arc::new(ExchangeCaller{host:host.soi.get().cloned().ok_or("host identity missing")?,origin:files.key.clone()})})
 }
 fn send(&self,c:&ToolCall,run:Option<&str>)->Option<Turn>{
  let graph=self.graph.as_ref().filter(|g|g.name()==c.name)?;
  let result=(||->Result<String,String>{let args:Value=serde_json::from_str(&c.arguments).map_err(|e|e.to_string())?;if !args.as_object().is_some_and(|o|o.keys().all(|k|matches!(k.as_str(),"to"|"text"))){return Err("exchange scope and sender cannot be supplied by the model".into());}super::task_read_tools::run_declared_graph(graph,&args,self.caller.clone(),"task_exchange",run)})();
  Some(Turn::tool_result(&c.id,&c.name,result.unwrap_or_else(|e|json!({"ok":false,"error":e}).to_string())))
 }
}
impl ToolBox for TaskExchangeTools<'_>{
 fn call(&self,c:&ToolCall)->Turn{self.send(c,None).unwrap_or_else(||self.inner.call(c))}
 fn call_in(&self,c:&ToolCall,r:&str)->Turn{self.send(c,Some(r)).unwrap_or_else(||self.inner.call_in(c,r))}
 fn call_with(&self,c:&ToolCall,r:&str,i:&ToolInvocation)->Turn{self.send(c,Some(r)).unwrap_or_else(||self.inner.call_with(c,r,i))}
 fn tool_defs(&self)->Vec<ToolDef>{let mut defs=self.inner.tool_defs();if let Some(g)=&self.graph{defs.push(g.tool_def());}defs}
 fn is_async(&self,t:&str)->bool{!self.graph.as_ref().is_some_and(|g|g.name()==t)&&self.inner.is_async(t)}
}
