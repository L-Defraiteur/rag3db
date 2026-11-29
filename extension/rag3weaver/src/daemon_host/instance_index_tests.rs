//! The witness of the lot `instance-index` (29 November 2026, the choice (b) of the framing): the host keeps an index
//! of the instances, rebuilt from the files — the JSON is the truth — served by `GET /ide/instances` and `POST
//! /instances` (the MCP tool `list_instances`), each record shaped as an entity so that a base can take it over.

use serde_json::{json, Value};

fn get(root: &str, path: &str) -> Value {
    let mut r = crate::daemon::agent_de_temoin().get(format!("{root}{path}")).header("Cookie", "rag3weaver_ide=j").call().unwrap();
    serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
}

fn post(root: &str, path: &str, body: Value, ide: bool) -> Value {
    let mut q = crate::daemon::agent_de_temoin().post(format!("{root}{path}")).header("content-type", "application/json");
    q = if ide { q.header("Cookie", "rag3weaver_ide=j").header("X-Rag3weaver-User", "j") } else { q.header("Authorization", "Bearer j") };
    let mut r = q.send(body.to_string()).unwrap();
    serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
}

/// **The host lists the instances of its backends, from their files**: a memory backend with a tool attached to an
/// instance of its `archive` template (`candidates: 8`) is listed with its id, its backend, its tool, its template, its
/// values and its template's version; both routes give the same record.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn the_host_lists_the_instances_of_its_backends_from_their_files() {
    let d = tempfile::tempdir().unwrap();
    let base = d.path().join("memory");
    std::fs::create_dir_all(&base).unwrap();
    let template = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/memory");
    let manifest_path = crate::gabarits::jouable::manifeste_jouable(&template, &base).unwrap();
    let dir = manifest_path.parent().unwrap().to_path_buf();
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
    let graph = m["tools"]["archive"]["graph"].clone();
    let policy = m["tools"]["archive"]["policy"].clone();
    m["tools"]["archive_eight"] = json!({ "instance": "inst-archive", "policy": policy });
    std::fs::write(&manifest_path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    std::fs::create_dir_all(dir.join("instances")).unwrap();
    std::fs::write(dir.join("instances/inst-archive.json"), json!({ "id": "inst-archive", "template": { "graph": graph }, "values": { "candidates": 8 }, "owner": "agent:archiviste" }).to_string()).unwrap();
    let manifest = manifest_path.to_string_lossy().to_string();

    let (tasks, chats) = (d.path().join("tasks"), d.path().join("chats"));
    let (address, thread) = super::tests::hote_garde_avec("j", |h| h.with_racine_des_taches(tasks).with_chats_root(chats));
    let root = format!("http://{address}");
    let described = post(&root, "/ide/describe", json!({ "manifest": manifest }), true);
    assert_eq!(described["ok"], json!(true), "{described}");

    let listed = get(&root, "/ide/instances");
    let all = listed["result"].as_array().unwrap_or_else(|| panic!("{listed}"));
    let one = all.iter().find(|i| i["id"] == "inst-archive").unwrap_or_else(|| panic!("the instance is listed: {listed}"));
    assert_eq!(one["entity"], json!("Instance"));
    assert_eq!((one["tool"].as_str(), &one["values"]["candidates"], one["owner"].as_str()), (Some("archive_eight"), &json!(8), Some("agent:archiviste")), "{one}");
    assert_eq!(one["template"]["graph"], graph, "{one}");
    assert!(one["backend"].is_string() && one["version"]["imprint"].as_str().is_some_and(|h| h.len() == 40), "its backend and its version: {one}");

    let by_tool = post(&root, "/instances", json!({ "manifest": manifest }), false);
    assert_eq!(by_tool["result"], json!([one]), "the MCP route gives the same record: {by_tool}");
    let (status, _) = super::tests::demander("POST", &format!("{root}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
