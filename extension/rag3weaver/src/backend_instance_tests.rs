//! The witnesses of the lot `instance-1` (28 November 2026, the framing of the instance and Lucie's answers): a tool
//! is attached to an instance of a template — `instances/<id>.json`, its template and its values — and its values are
//! the defaults of the template's `%% param`; a call's arguments still win for one run.
use super::*;
use super::reload_tests::toy_from;

const GRAPH: &str = "%% tool: echo
%% description: gives back its setting
%% param: n int = 1 -- how many
%% result: read.result
graph LR
    read[\"RhaiNode(script='input', inputs='n', n=$n)\"]
";

fn manifest(tools: &str) -> String {
    format!(r#"{{"version": 1, "name": "toy", "database": "data/toy.rag3db",
  "embeddings": {{ "address": "127.0.0.1:1", "model": "toy", "dimensions": 8 }},
  "vector_extension": "vector.rag3db_extension", "entities": {{}}, "tools": {tools} }}"#)
}

fn instance(id: &str, values: &str) -> String {
    format!(r#"{{"id": "{id}", "template": {{"graph": "echo.mmd"}}, "values": {values}}}"#)
}

/// A folder with the manifest, the template and the instances given.
fn folder(tools: &str, instances: &[(&str, String)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("backend.json"), manifest(tools)).unwrap();
    std::fs::write(dir.path().join("echo.mmd"), GRAPH).unwrap();
    std::fs::create_dir_all(dir.path().join("instances")).unwrap();
    for (id, text) in instances {
        std::fs::write(dir.path().join("instances").join(format!("{id}.json")), text).unwrap();
    }
    dir
}

fn n(backend: &Backend, tool: &str, args: Value) -> Value {
    backend.call(tool, args).unwrap_or_else(|e| panic!("{tool}: {e}"))["result"]["n"].clone()
}

/// **Two instances of one template, two settings, two results**; a tool attached to the file is an instance at the
/// template's defaults; a call's argument wins for its run.
#[test]
fn two_instances_of_one_template_give_their_own_settings() {
    let dir = folder(
        r#"{"a": {"instance": "inst-a"}, "b": {"instance": "inst-b"}, "file": {"graph": "echo.mmd"}}"#,
        &[("inst-a", instance("inst-a", r#"{"n": 2}"#)), ("inst-b", instance("inst-b", r#"{"n": 5}"#))],
    );
    let backend = toy_from(dir.path());
    assert_eq!((n(&backend, "a", json!({})), n(&backend, "b", json!({})), n(&backend, "file", json!({}))), (json!(2), json!(5), json!(1)));
    assert_eq!(n(&backend, "a", json!({ "n": 9 })), json!(9), "the run's argument wins");
}

/// **What an instance cannot say is refused at load, by name**: a value of a sub-graph (the next lot), a setting the
/// template does not declare, a value of the wrong type, `graph` and `instance` together, a file that is not there, an
/// `id` that is not its file's.
#[test]
fn what_an_instance_cannot_say_is_refused_by_name() {
    let refused = |tools: &str, instances: &[(&str, String)], said: &str| {
        let dir = folder(tools, instances);
        let e = PreparedBackend::load(&dir.path().join("backend.json")).err().unwrap_or_default();
        assert!(e.contains(said), "refused with « {said} »: {e}");
    };
    let one = r#"{"a": {"instance": "inst-a"}}"#;
    refused(one, &[("inst-a", instance("inst-a", r#"{"decide.n": 3}"#))], "decide.n");
    refused(one, &[("inst-a", instance("inst-a", r#"{"m": 3}"#))], "« m »");
    refused(one, &[("inst-a", instance("inst-a", r#"{"n": "three"}"#))], "« n »");
    refused(r#"{"a": {"instance": "inst-a", "graph": "echo.mmd"}}"#, &[("inst-a", instance("inst-a", "{}"))], "graph");
    refused(one, &[], "instances/inst-a.json");
    refused(one, &[("inst-a", instance("inst-z", "{}"))], "inst-z");
}
