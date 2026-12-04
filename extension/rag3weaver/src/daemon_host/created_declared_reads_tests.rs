//! The task's actual toolbox; no direct invocation used as the model's path.
use super::*;
use crate::agent::RunScope;
use crate::daemon_host::atelier_fichiers::tests::atelier;

struct Close(Arc<DaemonHost>);
impl Drop for Close { fn drop(&mut self) { for e in self.0.shutdown() { eprintln!("declared-read cleanup: {e}"); } } }
fn box_for(host: &DaemonHost, hosted: Arc<Hosted>, files: TeammateFiles) -> Etanche<'_> {
    let defs = host.with_backend(&hosted, |b| {
        let inner = crate::backend_tools::BackendTools { backend:b };
        crate::agent::ToolBox::tool_defs(&crate::declare::DeclarationTools {backend:b,inner:&inner})
    }).unwrap();
    Etanche { host,hosted,defs,files:None,hors_ligne:None,notice:Duration::from_secs(60),boite:files,repli:Mutex::new(Vec::new()),empreinte:(Arc::new(Mutex::new(Default::default())),0),bus:None,run:"declared-read".into() }
}
fn play(tools: &Etanche<'_>, name: &str, args: Value) -> Value {
    let inv = ToolInvocation {handle:"#declared".into(),bus:None,inbox:"parent/task".into(),scope:Arc::new(RunScope::default()),directory:None};
    let t = tools.call_with(&ToolCall::new("declared",name,args.to_string()),"declared-read",&inv);
    let text = if let Some(invocation) = t.metadata.as_ref().and_then(|m|m.get("invocation")) {
        assert_eq!(invocation["operation"],args["operation"],"actual operation receipt");
        assert_eq!(invocation["target"]["label"],args["backend"],"actual target receipt");
        assert_eq!(invocation["target"]["kind"],"backend");
        assert_eq!(invocation["parent_run"],"declared-read");
        assert!(invocation["run"].as_str().is_some_and(|s|!s.is_empty()));
        assert!(invocation["target"]["id"].as_str().is_some_and(|s|!s.is_empty()));
        let (body,metadata)=t.content.rsplit_once("\nMetadata: ").expect("common renderer retains invocation metadata");
        let metadata:Value=serde_json::from_str(metadata).unwrap();
        assert_eq!(metadata["invocation"],*invocation,"model text and host receipt agree");
        body.to_string()
    } else { t.content };
    serde_json::from_str(&text).unwrap_or(Value::String(text))
}
fn make(tools: &Etanche<'_>, name: &str) {
    let r=play(tools,"create_backend",json!({"template":"donnees","name":name}));assert_eq!(r["ok"],true,"{r}");
}
fn attach(tools: &Etanche<'_>, backend: &str, op: &str, graph: &str, policy: Value) {
    let path=format!("graphs/{op}.mmd");
    let r=play(tools,"declare",json!({"backend":backend,"path":path,"content":graph,"reason":"declare the witness operation"}));assert_eq!(r["ok"],true,"graph: {r}");
    let r=play(tools,"read_declaration",json!({"backend":backend,"path":"backend.json"}));assert_eq!(r["ok"],true,"{r}");
    let mut m:Value=serde_json::from_str(r["content"].as_str().unwrap()).unwrap();
    m["tools"][op]=json!({"graph":path,"policy":policy});
    let r=play(tools,"declare",json!({"backend":backend,"path":"backend.json","content":m.to_string(),"reason":"attach the witness operation"}));assert_eq!(r["ok"],true,"attachment: {r}");
}
const ECHO: &str="%% tool: echo\n%% description: renders the current schema with its display argument\n%% param: backend string! -- Domain value, not a routing argument.\n%% result: v.result\ngraph LR\n v[\"SchemaNode(template=$backend)\"]\n";
const NUMBER: &str="%% tool: number\n%% description: renders the current schema with the renamed argument\n%% param: number string! -- A display template.\n%% result: v.result\ngraph LR\n v[\"SchemaNode(template=$number)\"]\n";
fn request(backend:&str,op:&str,args:Value)->Value {json!({"backend":backend,"operation":op,"arguments":args})}

#[test]
fn a_declared_read_is_offered_and_invoked_without_stealing_origin_names() {
    let d=tempfile::tempdir().unwrap();let a=atelier(d.path());let _close=Close(a.host.clone());
    let tools=box_for(&a.host,a.h.clone(),TeammateFiles::new(d.path().join("task"),"parent/task"));
    let origin=tools.tool_defs().into_iter().find(|t|t.name=="read_file").unwrap().parameters;
    make(&tools,"mine");attach(&tools,"mine","read_file",ECHO,json!({}));
    let defs=tools.tool_defs();
    let def=defs.iter().find(|t|t.name=="invoke_created_tool").expect("the declared operation must have a public authorized invocation");
    assert!(def.parameters.to_string().contains("read_file"));
    assert_eq!(defs.iter().find(|t|t.name=="read_file").unwrap().parameters,origin,"origin name/schema preserved");
    let result=play(&tools,"invoke_created_tool",request("mine","read_file",json!({"backend":"domain-value{{targets|length}}"})));
    assert_eq!(result,json!("domain-value0"),"routing backend and operation's backend argument differ: {result}");
    make(&tools,"second");attach(&tools,"second","read_file",NUMBER,json!({}));
    let r=play(&tools,"invoke_created_tool",request("second","read_file",json!({"number":"second-{{targets|length}}"})));
    assert_eq!(r,json!("second-0"),"same operation name on a different owned backend: {r}");
    assert_eq!(play(&tools,"invoke_created_tool",request("mine","read_file",json!({"backend":"still-first{{targets|length}}"}))),json!("still-first0"));
}

#[test]
fn a_declared_capability_never_grants_itself_execution_or_a_foreign_backend() {
    let d=tempfile::tempdir().unwrap();let a=atelier(d.path());let _close=Close(a.host.clone());
    let tools=box_for(&a.host,a.h.clone(),TeammateFiles::new(d.path().join("task"),"parent/task"));
    let foreign=box_for(&a.host,a.h.clone(),TeammateFiles::new(d.path().join("other"),"other/task"));
    make(&tools,"mine");attach(&tools,"mine","read",ECHO,json!({}));
    make(&foreign,"foreign");attach(&foreign,"foreign","read",ECHO,json!({}));
    attach(&tools,"mine","not_granted",ECHO,json!({"call_models":true}));
    for (backend,op) in [("foreign","read"),("mine","not_granted"),("mine","missing")] {
        let r=play(&tools,"invoke_created_tool",request(backend,op,json!({"backend":"must-not-run"})));
        assert_eq!(r["ok"],false,"{r}");assert!(r["error"].is_string());
    }
    let stale=tools.tool_defs().into_iter().find(|t|t.name=="invoke_created_tool").unwrap().parameters;
    assert!(!stale.to_string().contains("not_granted"));
    attach(&tools,"mine","read",NUMBER,json!({}));
    let fresh=tools.tool_defs().into_iter().find(|t|t.name=="invoke_created_tool").unwrap().parameters;
    assert_ne!(fresh,stale,"declaration changes are visible");
    let wrong=play(&tools,"invoke_created_tool",request("mine","read",json!({"backend":"old-schema"})));
    assert_eq!(wrong["ok"],false,"old schema cannot execute: {wrong}");
    assert_eq!(play(&tools,"invoke_created_tool",request("mine","read",json!({"number":"new-{{targets|length}}"}))),json!("new-0"));
    attach(&tools,"mine","read",NUMBER,json!({"call_models":true}));
    let revoked=play(&tools,"invoke_created_tool",request("mine","read",json!({"number":"revoked-{{targets|length}}"})));
    assert_eq!(revoked["ok"],false,"policy changed since the old catalog: {revoked}");
}

#[test]
fn a_real_origin_tool_named_like_the_host_facade_is_never_replaced() {
    let d=tempfile::tempdir().unwrap();let a=atelier(d.path());let _close=Close(a.host.clone());
    let files=TeammateFiles::new(d.path().join("task"),"parent/task");let tools=box_for(&a.host,a.h.clone(),files.clone());
    make(&tools,"mine");
    let path=DaemonHost::backends_created_by(&files).into_iter().find(|(n,_)|n=="mine").unwrap().1;
    let stale=box_for(&a.host,a.host.hosted(&path).unwrap(),files.clone());
    attach(&tools,"mine","invoke_created_tool",NUMBER,json!({}));
    assert_eq!(play(&stale,"invoke_created_tool",json!({"number":"late-origin-{{targets|length}}"})),json!("late-origin-0"),"a new origin declaration must not be stolen by the host facade");
    let path=DaemonHost::backends_created_by(&files).into_iter().find(|(n,_)|n=="mine").unwrap().1;
    let nested=box_for(&a.host,a.host.hosted(&path).unwrap(),files);
    let def=nested.tool_defs().into_iter().find(|t|t.name=="invoke_created_tool").unwrap();
    assert!(def.parameters["properties"]["number"].is_object());
    assert!(def.parameters["properties"].get("operation").is_none());
    assert_eq!(play(&nested,"invoke_created_tool",json!({"number":"origin-{{targets|length}}"})),json!("origin-0"),"actual origin operation, not the host facade");
}

#[test]
fn a_shipped_search_is_readable_without_changing_the_free_graph_policy() {
    let d=tempfile::tempdir().unwrap();let a=atelier(d.path());let _close=Close(a.host.clone());
    let tools=box_for(&a.host,a.h.clone(),TeammateFiles::new(d.path().join("task"),"parent/task"));
    let made=play(&tools,"create_backend",json!({"template":"notebook","name":"notes"}));assert_eq!(made["ok"],true,"{made}");
    let def=tools.tool_defs().into_iter().find(|t|t.name=="invoke_created_tool").expect("read-only search in the actual catalog");
    assert!(def.parameters.to_string().contains("search_notes"),"common declared search: {}",def.parameters);
    let call=ToolCall::new("search","invoke_created_tool",request("notes","search_notes",json!({"query":"no matching note","options":{"signals":["bm25"]}})).to_string());
    let result=tools.call(&call);
    let content:Value=serde_json::from_str(&result.content).unwrap_or(Value::String(result.content));
    assert!(content.get("error").is_none() && content["ok"]!=false,"{content}");
    assert_eq!(result.metadata.unwrap()["invocation"]["operation"],"search_notes");
    make(&tools,"free");
    let schema=json!({"type":"object","properties":{"label":{"type":"string"}}});
    let entity=json!({"schema":"schemas/ReadTarget.json","config":{"fields":{"label":{"type":"string","isTitle":true,"isContent":true}},"hashsafe":["label"],"signals":["bm25"]}});
    for (path,value) in [("schemas/ReadTarget.json",schema),("entities/ReadTarget.json",entity)] {
        let declared=play(&tools,"declare",json!({"backend":"free","path":path,"content":value.to_string(),"reason":"prepare a valid read target for the policy witness"}));
        assert_eq!(declared["ok"],true,"actual public declaration: {declared}");
    }
    let read=play(&tools,"read_declaration",json!({"backend":"free","path":"entities/ReadTarget.json"}));
    let entity:Value=serde_json::from_str(read["content"].as_str().unwrap()).unwrap();
    assert_eq!(entity["schema"],"schemas/ReadTarget.json");
    let graph=std::str::from_utf8(crate::builtin_templates::get("tools/search_structured.mmd").unwrap()).unwrap();
    let refused=play(&tools,"run_graph",json!({"backend":"free","mermaid":graph,"arguments":{"target":"ReadTarget","query":"x","options":{"signals":["bm25"]}},"dry_run":false}));
    assert!(refused.to_string().contains("forbidden_node_type"),"the free graph is still bounded: {refused}");
}
