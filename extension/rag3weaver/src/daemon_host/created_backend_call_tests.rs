//! The actual teammate ToolBox entry, not a direct call of the routing helper.
use super::*;
use crate::agent::RunScope;
use crate::daemon_host::atelier_fichiers::tests::atelier;
use crate::daemon_host::created_backend_tools_tests::{a_created_backend, VALUE};

struct CloseHost(Arc<DaemonHost>);

impl Drop for CloseHost {
    fn drop(&mut self) {
        for error in self.0.shutdown() {
            eprintln!("created-backend witness cleanup: {error}");
        }
    }
}

#[test]
fn a_teammates_invocation_reaches_only_the_backend_its_task_created() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let _close = CloseHost(a.host.clone());
    let files = TeammateFiles::new(d.path().join("task"), "parent/task");
    a_created_backend(d.path(), &files, "magasin");
    // The parent does not serve arbitrary graphs. Falling back to it cannot
    // accidentally satisfy the witness by returning the same constant.
    assert!(!a.host.with_backend(&a.h, |b| b.prepared().manifest.graph_runs.is_some()).unwrap());
    let mut defs = Vec::new();
    a.host.defs_with_created_backends(&files, &mut defs);
    let tools = Etanche {
        host: &a.host, hosted: a.h.clone(), defs, files: None, hors_ligne: None,
        notice: Duration::from_secs(60), boite: files, repli: Mutex::new(Vec::new()),
        empreinte: (Arc::new(Mutex::new(Default::default())), 0), bus: None, run: "parent-run".into(),
    };
    let inv = ToolInvocation {
        handle: "#run_graph-1".into(), bus: None, inbox: "parent/task".into(),
        scope: Arc::new(RunScope::default()), directory: None,
    };
    let call = |backend: Option<&str>| {
        let mut args = json!({"mermaid": VALUE, "arguments": {}, "dry_run": false});
        if let Some(name) = backend { args["backend"] = json!(name); }
        ToolCall::new("created-call", "run_graph", args.to_string())
    };
    let played = tools.call_with(&call(Some("magasin")), "parent-run", &inv);
    assert_eq!(played.tool_call_id.as_deref(), Some("created-call"));
    let value: Value = serde_json::from_str(&played.content).expect("a structured tool result");
    assert_eq!(value["result"], json!(4242), "call_with must route to magasin: {value}");
    let refused = tools.call_with(&call(Some("voisin")), "parent-run", &inv);
    let refused: Value = serde_json::from_str(&refused.content).unwrap();
    assert_eq!(refused["ok"], false, "{refused}");
    let error = refused["error"].as_str().unwrap();
    assert!(error.contains("voisin") && error.contains("magasin"), "{error}");
    let own = tools.call_with(&call(None), "parent-run", &inv);
    let own: Value = serde_json::from_str(&own.content).unwrap();
    assert!(own["error"].is_string(), "without backend, the parent's refusal is preserved: {own}");
    assert!(a.host.shutdown().is_empty(), "the witness closes its own host");
}

/// The same ToolBox lives across create_backend and the next generation. Neither
/// the model nor the caller has to rebuild a step or guess an absolute path.
#[test]
fn a_steps_catalogue_reveals_its_new_backend_and_reads_only_its_contract() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let _close = CloseHost(a.host.clone());
    let files = TeammateFiles::new(d.path().join("task"), "parent/task");
    let defs = a.host.with_backend(&a.h, |b| {
        let inner = crate::backend_tools::BackendTools { backend: b };
        crate::agent::ToolBox::tool_defs(&crate::declare::DeclarationTools { backend: b, inner: &inner })
    }).unwrap();
    let tools = Etanche {
        host: &a.host, hosted: a.h.clone(), defs, files: None, hors_ligne: None,
        notice: Duration::from_secs(60), boite: files, repli: Mutex::new(Vec::new()),
        empreinte: (Arc::new(Mutex::new(Default::default())), 0), bus: None, run: "same-step".into(),
    };
    let schema = |defs: Vec<crate::tools::ToolDef>| {
        defs.into_iter().find(|t| t.name == "read_declaration").expect("existing declaration facade").parameters
    };
    let before = schema(tools.tool_defs());
    assert!(before["properties"].get("backend").is_none());
    let inv = ToolInvocation {
        handle: "#contract-1".into(), bus: None, inbox: "parent/task".into(),
        scope: Arc::new(RunScope::default()), directory: None,
    };
    let create = ToolCall::new("create", "create_backend", json!({"template":"notebook", "name":"owned-contract"}).to_string());
    let made: Value = serde_json::from_str(&tools.call_with(&create, "same-step", &inv).content).unwrap();
    assert_eq!(made["ok"], true, "real creation: {made}");
    let after = schema(tools.tool_defs());
    assert_eq!(after["properties"]["backend"]["enum"], json!(["owned-contract"]), "the next generation sees the new contract: {after}");
    assert_eq!(after, schema(tools.tool_defs()), "refresh is idempotent");
    assert!(!after["required"].as_array().unwrap().contains(&json!("backend")), "the origin remains addressable");
    let foreign_files = TeammateFiles::new(d.path().join("foreign-task"), "other/task");
    a.host.create_backend_for_task(&foreign_files, "notebook", "foreign-contract").unwrap();
    let read = |backend: Option<&str>, path: &str| {
        let mut args = json!({"path":path});
        if let Some(b) = backend { args["backend"] = json!(b); }
        ToolCall::new("read", "read_declaration", args.to_string())
    };
    let own = read(Some("owned-contract"), "backend.json");
    for result in [tools.call(&own), tools.call_in(&own, "same-step"), tools.call_with(&own, "same-step", &inv)] {
        let result: Value = serde_json::from_str(&result.content).unwrap();
        assert_eq!(result["ok"], true, "every entry reaches the owned contract: {result}");
        let manifest: Value = serde_json::from_str(result["content"].as_str().unwrap()).unwrap();
        assert_eq!(manifest["name"], "owned-contract");
        assert!(manifest["tools"]["put_note"].is_object(), "actual created schema, not a second catalog");
    }
    let list = ToolCall::new("list", "list_declarations", json!({"backend":"owned-contract"}).to_string());
    let listed: Value = serde_json::from_str(&tools.call_with(&list, "same-step", &inv).content).unwrap();
    assert_eq!(listed["ok"], true, "the same declared facade lists its relative paths: {listed}");
    assert!(listed["paths"].as_array().unwrap().contains(&json!("backend.json")));
    let origin: Value = serde_json::from_str(&tools.call(&read(None, "backend.json")).content).unwrap();
    assert_eq!(origin["ok"], true, "no backend still addresses the origin: {origin}");
    assert_ne!(serde_json::from_str::<Value>(origin["content"].as_str().unwrap()).unwrap()["name"], "owned-contract");
    for call in [read(Some("foreign-contract"), "backend.json"), read(Some("owned-contract"), "../backend.json"), read(Some("owned-contract"), made["result"]["manifest"].as_str().unwrap())] {
        let result: Value = serde_json::from_str(&tools.call_with(&call, "same-step", &inv).content).unwrap();
        assert_eq!(result["ok"], false, "foreign/escaping/absolute paths stay refused: {result}");
        assert!(result["error"].is_string());
        assert!(result.get("content").is_none());
    }
    assert_eq!(schema(tools.tool_defs())["properties"]["backend"]["enum"], json!(["owned-contract"]), "other task is never offered");
}
