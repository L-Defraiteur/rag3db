//! Read-only task capabilities: declared tools, with the origin and projection fixed by the host.
use std::sync::{Arc,Weak};
use serde_json::{json,Value};
use crate::agent::{ToolBox,ToolInvocation};
use crate::llm::{ToolCall,Turn};
use crate::tools::ToolDef;
use crate::dataflow::call_tool_node::{ToolCaller,tool_caller_key};
use crate::dataflow::graph_tool::{GraphTool,NodeTypePolicy,execute_definition_as};
use super::{DaemonHost,teammate::TeammateFiles};

const TEMPLATE:&str="teammate/tools/project_peers.mmd";
struct ReadCaller{host:Weak<DaemonHost>,origin:String}
impl ToolCaller for ReadCaller{
 fn call(&self,tool:&str,args:&Value)->Result<Value,String>{
  if tool!="project_peers"||!args.as_object().is_some_and(|o|o.is_empty()){return Err("task read: operation or scope override not offered".into());}
  let host=self.host.upgrade().ok_or("host closed")?;
  let (parent,name)=self.origin.split_once('/').ok_or("task origin missing")?;
  let task=host.tache(parent,name).ok_or("calling task closed")?;
  let context=host.task_project_context(&task)?;
  if context["selected"]["declared"]!=true{return Err("task read: choose a declared project before discovering peers".into());}
  let project=context["selected"]["id"].as_str().ok_or("task read: no explicit project")?;
  let own=task.agent_key.as_deref().ok_or("task read: calling agent identity unknown")?;
  let tasks:Vec<_>=host.taches.lock().unwrap_or_else(|p|p.into_inner()).values().filter(|t|t.project.as_deref()==Some(project)&&t.manifest!=task.manifest&&t.agent_key.as_deref()!=Some(own)).cloned().collect();
  let mut peers:Vec<Value>=tasks.into_iter().filter_map(|t|{
    let key=t.agent_key.as_ref()?;
    Some(json!({"reference":{"kind":"agent","id":key},"name":t.nom_de_l_agent.as_deref().unwrap_or(&t.nom),"state":if host.teammate_running(&t.parent,&t.nom){"running"}else{"idle"}}))
  }).collect();
  peers.sort_by(|a,b|a["reference"]["id"].as_str().cmp(&b["reference"]["id"].as_str()));
  Ok(json!({"project":{"id":project},"self":{"reference":{"kind":"agent","id":own}},"peers":peers,"coverage":"known_agents_with_open_tasks_on_this_host"}))
 }
}

/// Adds a declared read graph to the ordinary step facade, preserving the original task at catalogue and call.
/// No model-selected backend, filesystem capability or global inventory is lent to this graph.
pub(super) struct TaskReadTools<'a>{inner:&'a(dyn ToolBox+Sync),graph:GraphTool,caller:Arc<dyn ToolCaller>}
impl<'a> TaskReadTools<'a>{
 pub(super) fn new(host:&DaemonHost,files:&TeammateFiles,inner:&'a(dyn ToolBox+Sync))->Result<Self,String>{
  let graph=declared_graph(host,TEMPLATE)?;
  if inner.tool_defs().iter().any(|d|d.name==graph.name()){return Err("task read graph shadows an existing tool".into());}
  let caller=Arc::new(ReadCaller{host:host.soi.get().cloned().ok_or("host identity missing")?,origin:files.key.clone()});
  Ok(Self{inner,graph,caller})
 }
 fn read(&self,call:&ToolCall,run:Option<&str>)->Option<Turn>{
  if call.name!=self.graph.name(){return None;}
  let result=(||->Result<String,String>{
   let args:Value=serde_json::from_str(&call.arguments).map_err(|e|e.to_string())?;
   if !args.as_object().is_some_and(|o|o.is_empty()){return Err("task read: no scope argument is accepted".into());}
   run_declared_graph(&self.graph,&args,self.caller.clone(),"task_read",run)
  })();
  Some(Turn::tool_result(&call.id,&call.name,result.unwrap_or_else(|e|json!({"error":e}).to_string())))
 }
}
impl ToolBox for TaskReadTools<'_>{
 fn call(&self,c:&ToolCall)->Turn{self.read(c,None).unwrap_or_else(||self.inner.call(c))}
 fn call_in(&self,c:&ToolCall,r:&str)->Turn{self.read(c,Some(r)).unwrap_or_else(||self.inner.call_in(c,r))}
 fn call_with(&self,c:&ToolCall,r:&str,i:&ToolInvocation)->Turn{self.read(c,Some(r)).unwrap_or_else(||self.inner.call_with(c,r,i))}
 fn tool_defs(&self)->Vec<ToolDef>{let mut defs=self.inner.tool_defs();defs.push(self.graph.tool_def());defs}
 fn is_async(&self,tool:&str)->bool{tool!=self.graph.name()&&self.inner.is_async(tool)}
}

/// Shared declaration loader; the host selects which capabilities a loaded graph receives.
pub(super) fn declared_graph(host:&DaemonHost,template:&str)->Result<GraphTool,String>{
  let path=host.racines_de_code().ok().map(|r|r.config.join(template));
  let source=match path.filter(|p|p.exists()) {Some(p)=>std::fs::read_to_string(p).map_err(|e|e.to_string())?,None=>String::from_utf8(crate::builtin_templates::get(template).ok_or("task read template missing")?.to_vec()).map_err(|e|e.to_string())?};
  let graph=GraphTool::from_mermaid(&source).and_then(|g|g.bind(super::step_graphs::node_registry())).map_err(|e|e.to_string())?;
  Ok(graph)
}
pub(super) fn run_declared_graph(graph:&GraphTool,args:&Value,caller:Arc<dyn ToolCaller>,service:&str,run:Option<&str>)->Result<String,String>{
 let def=graph.instantiate(args).map_err(|e|e.to_string())?;
 let mut services=crate::dataflow::ServiceRegistry::new();services.register::<Arc<dyn ToolCaller>>(&tool_caller_key(Some(service)),caller);
 execute_definition_as(&def,super::step_graphs::node_registry(),Arc::new(services),&NodeTypePolicy::only(["CallTool","RhaiNode"]),graph.result(),run).map_err(|e|e.to_string())
}
