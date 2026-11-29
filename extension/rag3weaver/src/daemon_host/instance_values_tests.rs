//! The witness of the lot `instance-save` (29 November 2026, lot 2 of the framing of the instance): « Enregistrer les
//! réglages » in the workflow editor writes the values into the instance's file, `instances/<id>.json`, checked against
//! the tool's settings; the host rereads the backend, so the next look and the next call take them.

use serde_json::{json, Value};

fn get(root: &str, path: &str) -> Value {
    let mut r = crate::daemon::agent_de_temoin().get(format!("{root}{path}")).header("Cookie", "rag3weaver_ide=j").call().unwrap();
    serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
}

fn post(root: &str, path: &str, body: Value) -> Value {
    let q = crate::daemon::agent_de_temoin().post(format!("{root}{path}")).header("content-type", "application/json");
    let mut r = q.header("Cookie", "rag3weaver_ide=j").header("X-Rag3weaver-User", "j").config().http_status_as_error(false).build().send(body.to_string()).unwrap();
    serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
}

/// **The editor's settings are written into the instance**: `candidates` 8 becomes 3 in `instances/<id>.json` (its
/// other fields kept), and the graph then shows 3 as its default; a value of the wrong type, a setting the template does
/// not have, and a tool attached to a file are refused, and nothing is written.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn the_editors_settings_are_written_into_the_instance() {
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
    let file = dir.join("instances/inst-archive.json");
    std::fs::write(&file, json!({ "id": "inst-archive", "template": { "graph": graph }, "values": { "candidates": 8 }, "owner": "agent:archiviste" }).to_string()).unwrap();
    let manifest = manifest_path.to_string_lossy().to_string();
    let read = || -> Value { serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap() };

    let (tasks, chats) = (d.path().join("tasks"), d.path().join("chats"));
    let (address, thread) = super::tests::hote_garde_avec("j", |h| h.with_racine_des_taches(tasks).with_chats_root(chats));
    let root = format!("http://{address}");
    assert_eq!(post(&root, "/ide/describe", json!({ "manifest": manifest }))["ok"], json!(true));
    let listed = get(&root, "/ide/instances");
    let id = listed["result"][0]["backend"].as_str().unwrap_or_else(|| panic!("{listed}")).to_string();
    let default = |root: &str| get(root, &format!("/ide/graphe?backend={id}&tool=archive_eight"))["result"]["inputSchema"]["properties"]["candidates"]["default"].clone();
    assert_eq!(default(&root), json!(8));

    let saved = post(&root, "/ide/instances/values", json!({ "backend": id, "tool": "archive_eight", "values": { "candidates": 3 } }));
    assert_eq!((&saved["ok"], &saved["reread"]), (&json!(true), &json!(true)), "written and reread: {saved}");
    assert_eq!((read()["values"].clone(), read()["owner"].clone()), (json!({ "candidates": 3 }), json!("agent:archiviste")), "the value is written, the rest kept");
    assert_eq!(default(&root), json!(3), "the host reread the backend: the graph shows the saved value");

    for (tool, values, says) in [
        ("archive_eight", json!({ "candidates": "trois" }), "candidates"),
        ("archive_eight", json!({ "nope": 1 }), "nope"),
        ("archive", json!({ "candidates": 4 }), "fichier"),
    ] {
        let refused = post(&root, "/ide/instances/values", json!({ "backend": id, "tool": tool, "values": values }));
        assert!(refused["ok"] == json!(false) && refused["error"].as_str().is_some_and(|e| e.contains(says)), "{tool} {values} refused, saying « {says} »: {refused}");
    }
    assert_eq!(read()["values"], json!({ "candidates": 3 }), "nothing written by a refusal");
    let (status, _) = super::tests::demander("POST", &format!("{root}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}

/// **A saved setting is a declaration**: written by the backend's one checked writer (`declare_set`), so it is
/// committed in the backend's repository with its reason, and served at once, the backend not closed and opened again.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn a_saved_setting_is_committed_with_the_backend_and_served_without_reopening() {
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
    std::fs::write(dir.join("instances/inst-archive.json"), json!({ "id": "inst-archive", "template": { "graph": graph }, "values": { "candidates": 8 } }).to_string()).unwrap();
    let manifest = manifest_path.to_string_lossy().to_string();
    let (tasks, chats) = (d.path().join("tasks"), d.path().join("chats"));
    let (address, thread) = super::tests::hote_garde_avec("j", |h| h.with_racine_des_taches(tasks).with_chats_root(chats));
    let root = format!("http://{address}");
    assert_eq!(post(&root, "/ide/describe", json!({ "manifest": manifest }))["ok"], json!(true));
    let id = get(&root, "/ide/instances")["result"][0]["backend"].as_str().unwrap().to_string();
    let saved = post(&root, "/ide/instances/values", json!({ "backend": id, "tool": "archive_eight", "values": { "candidates": 5 } }));
    assert_eq!(saved["ok"], json!(true), "{saved}");
    let commit = saved["result"]["commit"].as_str().unwrap_or_else(|| panic!("committed: {saved}")).to_string();
    let git = |args: &[&str]| String::from_utf8(std::process::Command::new("git").args(args).current_dir(&dir).output().unwrap().stdout).unwrap();
    assert!(git(&["show", "--name-only", "--format=%s", &commit]).contains("instances/inst-archive.json"), "the instance's file in the commit");
    let default = get(&root, &format!("/ide/graphe?backend={id}&tool=archive_eight"))["result"]["inputSchema"]["properties"]["candidates"]["default"].clone();
    assert_eq!(default, json!(5), "served at once");
    let (status, _) = super::tests::demander("POST", &format!("{root}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}

/// **« Enregistrer les réglages » in the editor**, the whole path in a page: the form of a tool attached to an
/// instance is editable, `candidates` typed 3 and saved writes the instance's file and says where; « trois » is refused
/// with the host's reason, in the page, and nothing is written.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
#[test]
fn the_editor_saves_its_settings_into_the_instance() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("the_editor_saves_its_settings_into_the_instance") else {
        return;
    };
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
    let file = dir.join("instances/inst-archive.json");
    std::fs::write(&file, json!({ "id": "inst-archive", "template": { "graph": graph }, "values": { "candidates": 8 } }).to_string()).unwrap();
    let read = || -> Value { serde_json::from_slice::<Value>(&std::fs::read(&file).unwrap()).unwrap()["values"].clone() };
    let (tasks, chats) = (d.path().join("tasks"), d.path().join("chats"));
    let (address, thread) = super::tests::hote_garde_avec("j", |h| h.with_racine_des_taches(tasks).with_chats_root(chats));
    let root = format!("http://{address}");
    assert_eq!(post(&root, "/ide/describe", json!({ "manifest": manifest_path.to_string_lossy() }))["ok"], json!(true));
    let id = get(&root, "/ide/instances")["result"][0]["backend"].as_str().unwrap().to_string();

    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("{root}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    n.aller(&format!("{root}/ide/code/{id}/workflow/tool/archive_eight"), "!!document.querySelector('#workflow [data-setting=\"candidates\"]')");
    assert_eq!(n.evaluer("document.querySelector('#workflow [data-setting=\"candidates\"]').value"), json!("8"), "the instance's value in the form");
    assert_eq!(n.evaluer("document.querySelector('#workflow [data-save-settings]').disabled"), json!(true), "nothing to save yet");
    let type_in = |n: &mut Navigateur, text: &str| {
        n.evaluer(&format!(
            "(() => {{ const i = document.querySelector('#workflow [data-setting=\"candidates\"]'); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, '{text}'); i.dispatchEvent(new Event('input', {{ bubbles: true }})); return true; }})()"
        ));
    };
    type_in(&mut n, "3");
    n.cliquer("#workflow [data-save-settings]");
    n.attendre("!!document.querySelector('#workflow [data-settings-note=\"ok\"]')", "the save said");
    let said = n.evaluer("document.querySelector('#workflow [data-settings-note]').textContent");
    assert!(said.as_str().unwrap_or_default().contains("instances/inst-archive.json"), "it says where: {said}");
    assert_eq!(read(), json!({ "candidates": 3 }), "the file holds the value");

    type_in(&mut n, "trois");
    n.cliquer("#workflow [data-save-settings]");
    n.attendre("!!document.querySelector('#workflow [data-settings-note=\"refused\"]')", "the refusal said");
    let refused = n.evaluer("document.querySelector('#workflow [data-settings-note]').textContent");
    assert!(refused.as_str().unwrap_or_default().contains("candidates"), "the host's reason, in the page: {refused}");
    assert_eq!(read(), json!({ "candidates": 3 }), "nothing written by the refusal");
    drop(n);
    let (status, _) = super::tests::demander("POST", &format!("{root}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
