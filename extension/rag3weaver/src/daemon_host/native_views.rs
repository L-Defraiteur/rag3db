//! Read-only native exposure of the canonical session view catalogue.
use serde_json::{json,Value};
use super::{DaemonHost,chat::ImportedTools};

impl DaemonHost {
 pub(super) fn native_view_tools<'a>(&'a self,b:&'a crate::backend::Backend,backend_id:&str)->ImportedTools<'a>{
  let task=self.taches.lock().unwrap_or_else(|p|p.into_inner()).values().find(|t|t.id==backend_id).cloned();
  if !task.is_some_and(|t|t.parent_session.is_some()&&t.vues.is_some()){return ImportedTools::new(Vec::new(), |_|None);}
  let definition=crate::daemon_client::outils_des_vues().into_iter().find(|d|d["name"]=="views").expect("canonical views definition");
  let def=crate::tools::ToolDef{name:definition["name"].as_str().unwrap().into(),description:definition["description"].as_str().unwrap().into(),parameters:definition["inputSchema"].clone()};
  let backend_id=backend_id.to_string();
  ImportedTools::new(vec![def],move|call|{
    if call.name!="views"{return None;}
    let result=(||->Result<Value,String>{
      let args:Value=serde_json::from_str(&call.arguments).map_err(|e|e.to_string())?;
      if !args.as_object().is_some_and(|o|o.is_empty()){return Err("views: session, target and scope are fixed by the host; no arguments accepted".into());}
      let task=self.taches.lock().unwrap_or_else(|p|p.into_inner()).values().find(|t|t.id==backend_id).cloned().ok_or("views: calling task closed")?;
      if task.manifest!=b.prepared().manifest_path(){return Err("views: backend context changed".into());}
      let session=task.parent_session.as_deref().ok_or("views: no verified parent session")?;
      let allowed=task.vues.as_ref().filter(|v|!v.is_empty()).ok_or("views: no assigned view scope")?;
      let active=task.vue_active.as_deref().unwrap_or(&allowed[0]);
      if !allowed.iter().any(|v|v==active){return Err("views: active view outside assigned scope".into());}
      // Same canonical primitive as the MCP route, using the backend already held by this native turn.
      // Do not re-open it under the host lock; filter before serializing session-facing names.
      let mut value=self.views_from_names(Some(session),||{
        let local=b.view_names()?;
        let mut names=Vec::new();
        for layer in allowed {
          if let Some(manifest)=task.sources_de_vues.get(layer) {
            let canonical=manifest.canonicalize().map_err(|e|format!("views: source unavailable: {e}"))?;
            if &canonical!=manifest {return Err("views: source identity changed".into());}
            let present=if canonical==b.prepared().manifest_path() {local.contains(layer)} else {
              let hosted=self.hosted_existing(&canonical).ok_or("views: source not hosted")?;
              let slot=self.lire_le_slot(&hosted)?;
              slot.as_ref().ok_or("views: source closed")?.view_names()?.contains(layer)
            };
            if !present {return Err("views: assigned layer absent from source catalogue".into());}
            names.push(layer.clone());
          } else if local.contains(layer) {names.push(layer.clone());}
          else {return Err("views: assigned foreign layer has no verified source".into());}
        }
        Ok(names)
      });
      if value["ok"]==true{
        let checked=self.check_session(Some(session))?;
        let opened=self.vues_ouvertes_de(checked.claude_session.as_deref());
        value["active"]=json!({"name":Self::nom_pour_la_session(&opened,active),"source":"task"});
      }
      Ok(value)
    })().unwrap_or_else(|error|json!({"ok":false,"error":error}));
    Some(crate::llm::Turn::tool_result(&call.id,&call.name,result.to_string()))
  })
 }
}
