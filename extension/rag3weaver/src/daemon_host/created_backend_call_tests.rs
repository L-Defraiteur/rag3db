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
