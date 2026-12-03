//! Real AgentTurnNode calls in a disposable code task; only the model is synthetic.
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

struct ResultOfTurn { turn: Value, catalog: Vec<String>, answers: Vec<String>, task: String, main: String, dry: Option<Value> }

fn exercise(tools: Option<Value>, role: Option<Value>, wired: Option<Value>, calls: Vec<(&str, Value)>, dry: bool) -> ResultOfTurn {
    exercise_backend(tools, role, wired, calls, dry, false)
}

fn exercise_backend(tools: Option<Value>, role: Option<Value>, wired: Option<Value>, calls: Vec<(&str, Value)>, dry: bool, write_named_read: bool) -> ResultOfTurn {
    let d = tempfile::tempdir().unwrap();
    let (repo, manifest) = super::chat_qui_code::depot_inscrit(d.path(), true);
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    m["teammate"]["workspace"] = json!("copy");
    m["workspace"]["commands"] = json!("off");
    m["tools"].as_object_mut().unwrap().retain(|_, t| t["policy"]["run_commands"] != true);
    if write_named_read { m["tools"]["read_file"] = m["tools"]["edit_file"].clone(); }
    m["graph_runs"] = json!({"nodes":["ValueNode","AgentTurnNode"]});
    m["tools"]["delegated_probe"] = json!({"graph":"delegated_probe.mmd","policy":{"call_models":true,"read_files":true,"write_files":true}});
    std::fs::write(&manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let cfg = d.path().join("code-roots/config/templates");
    std::fs::create_dir_all(cfg.join("models")).unwrap();
    std::fs::create_dir_all(cfg.join("dataflow")).unwrap();
    let mut table: Value = serde_json::from_str(include_str!("../../templates/dataflow/agents.json")).unwrap();
    if let Some(role) = role { table["agents"]["bounded"] = role; }
    let agent = if table["agents"].get("bounded").is_some() { "bounded" } else { "teammate" };
    std::fs::write(cfg.join("dataflow/agents.json"), table.to_string()).unwrap();
    std::fs::write(cfg.join("models/roles.json"), json!({"roles":{"small":["probe-code"]}}).to_string()).unwrap();
    std::fs::write(cfg.join("models/catalog.json"), json!({"models":[{"name":"probe-code","access":"compatible","provider":"openai","model":"probe-code","address":"http://127.0.0.1:1"}]}).to_string()).unwrap();
    let tools_cfg = tools.map(|v| format!(", tools={v}")).unwrap_or_default();
    let mut graph = format!("%% tool: delegated_probe\n%% description: delegated code tools\n%% result: child.turn\ngraph LR\n child[\"AgentTurnNode(agent='{agent}', prompt='inspect and edit the disposable task', limits={{\"max_steps\":16}}{tools_cfg})\"]\n");
    if let Some(v) = wired { graph.push_str(&format!(" names[\"ValueNode(type='Any', value={v})\"]\n names -->|value:tools| child\n")); }
    std::fs::write(manifest.parent().unwrap().join("delegated_probe.mmd"), &graph).unwrap();
    // The new graph must be in the actual worktree cloned by ouvrir_une_tache.
    let git = |args: &[&str]| { assert!(std::process::Command::new("git").arg("-C").arg(manifest.parent().unwrap()).args(args).status().unwrap().success()); };
    git(&["add","backend.json","delegated_probe.mmd"]);
    git(&["-c","user.name=Personne Test","-c","user.email=personne@example.org","commit","-qm","declare disposable delegated probe"]);
    let observed = Arc::new(Mutex::new(Vec::<(Vec<String>, Vec<String>)>::new()));
    let seen = observed.clone();
    let calls: Vec<(String, String)> = calls.into_iter().map(|(n,v)|(n.into(),v.to_string())).collect();
    let host = Arc::new(super::chat_qui_code::hote(d.path(), Arc::new(|_| Ok(Arc::new(MockLlm::new("unused")) as Arc<dyn Llm>))).with_modele_nomme(Arc::new(move |_| {
        let seen = seen.clone(); let calls = calls.clone();
        Ok(Arc::new(CallbackLlm::new("probe-code", 32768, move |turns, opts, sink| {
            seen.lock().unwrap().push((opts.tools.iter().map(|d| d.name.clone()).collect(),turns.iter().filter(|t|t.role=="tool").map(|t|t.content.clone()).collect()));
            let index = turns.iter().filter(|t|t.role=="tool").count();
            let model = if let Some((name,args)) = calls.get(index) { MockLlm::new("").with_tool_calls(vec![(name.as_str(),args.as_str())]) } else { MockLlm::new("done") };
            model.generate(turns, opts, sink)
        })) as Arc<dyn Llm>)
    })));
    let h = host.hosted(&manifest).unwrap();
    let task = host.ouvrir_une_tache(&h.id, "delegated-probe").unwrap();
    let root = task.workspace.as_ref().unwrap().racine.clone();
    assert_ne!(root.canonicalize().unwrap(), repo.canonicalize().unwrap(), "this witness requires a separate task workspace");
    let adapters = host.agent_adapters(&task.id);
    let out = crate::backend::with_agent_adapters(Some(adapters), || host.with_backend_id(&task.id, |b| {
        if dry { b.call("run_graph", json!({"mermaid":graph,"arguments":{},"dry_run":true,"models":true})) }
        else { b.call("delegated_probe", json!({})) }
    })).unwrap().unwrap();
    let rows = observed.lock().unwrap().clone();
    let r = ResultOfTurn { turn: if dry { Value::Null } else { if out.get("status").is_some() { out.clone() } else if out["result"].get("status").is_some() { out["result"].clone() } else { out["value"].clone() } }, catalog:rows.first().map(|r|r.0.clone()).unwrap_or_default(), answers:rows.last().map(|r|r.1.clone()).unwrap_or_default(), task:std::fs::read_to_string(root.join("src/lib.rs")).unwrap(),main:std::fs::read_to_string(repo.join("src/lib.rs")).unwrap(),dry:dry.then_some(out) };
    host.shutdown(); r
}
fn read() -> (&'static str, Value) { ("read_file", json!({"path":"src/lib.rs"})) }
fn role(names: Value) -> Value { json!({"adapter":"teammate","role":"small","tools":names,"delegates_writes":false}) }

#[test]
fn an_omitted_list_lends_the_real_code_catalog_and_executes_read_search_and_edit() {
    let r = exercise(None,None,None,vec![read(),("grep_files",json!({"pattern":"bonjour"})),("edit_file",json!({"path":"src/lib.rs","old":"\"bonjour\"","new":"\"salut\""})),("not_in_the_catalog",json!({}))],false);
    for name in ["read_file","grep_files","edit_file"] { assert!(r.catalog.iter().any(|n|n==name),"missing {name}: {:?}",r.catalog); }
    assert!(!r.catalog.iter().any(|n|n=="run_command"),"commands are off");
    assert!(r.answers[0].contains("bonjour"),"{:?}",r.answers);
    assert!(r.answers[1].contains("src/lib.rs"),"real grep: {:?}",r.answers);
    assert!(r.task.contains("\"salut\""),"real task edit: {} / {:?}",r.task,r.answers);
    assert!(r.main.contains("\"bonjour\"")&&!r.main.contains("\"salut\""));
    assert!(r.answers[3].contains("not offered"),"outside catalog: {:?}",r.answers);
    assert_eq!(r.turn["trace"][3]["outcome"],"refused");
}
#[test]
fn an_explicit_empty_list_gives_no_tool_even_to_a_role() {
    let r=exercise(Some(json!([])),Some(role(json!(["read_file"]))),None,vec![read()],false);
    assert!(r.catalog.is_empty(),"{:?}",r.catalog);assert!(r.answers[0].contains("not offered"));assert_eq!(r.turn["trace"][0]["outcome"],"refused");
}
#[test]
fn an_omitted_list_is_bounded_by_the_specialized_role() {
    let r=exercise(None,Some(role(json!(["read_file"]))),None,vec![read(),("grep_files",json!({"pattern":"bonjour"}))],false);
    assert_eq!(r.catalog,vec!["read_file"]);assert!(r.answers[0].contains("bonjour"));assert!(r.answers[1].contains("not offered"));
}
#[test]
fn an_explicit_list_is_the_intersection_of_role_request_and_actual_catalog() {
    let r=exercise(Some(json!(["read_file","unknown_tool"])),Some(role(json!(["read_file","grep_files","unknown_tool"]))),None,vec![read(),("unknown_tool",json!({}))],false);
    assert_eq!(r.catalog,vec!["read_file"]);assert!(r.answers[1].contains("not offered"));assert_eq!(r.turn["trace"][1]["outcome"],"refused");
}
#[test]
fn the_tools_port_can_explicitly_empty_the_configuration() {
    let r=exercise(Some(json!(["read_file"])),None,Some(json!([])),vec![read()],false);
    assert!(r.catalog.is_empty());assert!(r.answers[0].contains("not offered"));
}
#[test]
fn the_catalog_guards_commands_and_rejects_an_escape_from_the_workspace() {
    let r=exercise(Some(json!(["read_file","run_command"])),None,None,vec![("run_command",json!({"command":"touch forbidden"})),("read_file",json!({"path":"../outside"}))],false);
    assert_eq!(r.catalog,vec!["read_file"]);assert!(r.answers[0].contains("not offered"));
    assert!(r.answers[1].contains("error")||r.answers[1].starts_with("Error"),"{:?}",r.answers);
}
#[test]
fn a_wired_tools_port_cannot_make_a_dry_run_execute_the_child() {
    let r=exercise(Some(json!(["read_file"])),None,Some(json!(["edit_file"])),vec![("edit_file",json!({"path":"src/lib.rs","old":"bonjour","new":"salut"}))],true);
    assert!(r.catalog.is_empty(),"dry-run must stand in before any model: {:?} {:?}",r.catalog,r.dry);
    assert!(r.task.contains("bonjour")&&!r.task.contains("salut"));
}
#[test]
fn a_reading_role_is_a_model_call_in_a_dry_run() {
    let r=exercise(None,Some(role(json!(["read_file"]))),None,vec![read()],true);
    assert_eq!(r.catalog,vec!["read_file"],"{:?}",r.dry);assert!(r.answers[0].contains("bonjour"));assert!(r.task.contains("bonjour"));
}
#[test]
fn an_omitted_unbounded_catalog_stands_in_during_a_dry_run() {
    let r=exercise(None,None,None,vec![read()],true);assert!(r.catalog.is_empty(),"{:?}",r.dry);assert!(r.task.contains("bonjour"));
}
#[test]
fn an_explicitly_empty_role_does_not_inherit_the_generalists_catalog() {
    let r=exercise(None,Some(role(json!([]))),None,vec![read()],false);assert!(r.catalog.is_empty());assert!(r.answers[0].contains("not offered"));
}
#[test]
fn a_wired_list_intersects_the_specialized_role() {
    let r=exercise(None,Some(role(json!(["read_file"]))),Some(json!(["grep_files"])),vec![("grep_files",json!({"pattern":"bonjour"}))],false);assert!(r.catalog.is_empty());assert!(r.answers[0].contains("not offered"));
}

#[test]
fn a_reading_name_cannot_hide_a_writing_backend_tool_in_a_dry_run() {
    let r=exercise_backend(None,Some(role(json!(["read_file"]))),None,vec![("read_file",json!({"path":"src/lib.rs","old":"bonjour","new":"salut"}))],true,true);
    assert!(r.catalog.is_empty(),"actual tool policy/graph must bound dry-run: {:?}",r.dry);
    assert!(r.task.contains("bonjour")&&!r.task.contains("salut"));
}
