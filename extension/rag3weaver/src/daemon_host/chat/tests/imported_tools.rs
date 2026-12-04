//! **A tool of another backend, imported by the manifest, is offered to the agent and reaches that backend** (23 Nov
//! 2026: the agent of a code backend did not reach the long-term memory its manifest declares; the sessions did, by the
//! host's MCP, not the product's agent). A module of its own.

use super::*;

#[test]
fn an_imported_memory_tool_reaches_the_memory_the_manifest_names() {
    let m = tempfile::tempdir().unwrap();
    let gabarit = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/memory");
    let memoire = crate::gabarits::jouable::manifeste_jouable(&gabarit, m.path()).unwrap();
    let memoire_txt = memoire.to_string_lossy().to_string();
    let vus = Arc::new(Mutex::new(Vec::<String>::new()));
    let model: ChatModel = {
        let vus = vus.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let vus = vus.clone();
            Ok(Arc::new(CallbackLlm::new("faux-lecteur", 8192, move |turns, opts, sink| {
                let resultats: Vec<String> = turns.iter().filter(|t| t.role == "tool").map(|t| t.content.clone()).collect();
                vus.lock().unwrap().extend(resultats.iter().cloned());
                let modele = if resultats.is_empty() {
                    MockLlm::new("Je regarde la mémoire.").with_tool_calls(vec![("get_fiche", r#"{"record":{"name":"la fiche du témoin"}}"#)])
                } else {
                    MockLlm::new("Fini.")
                };
                modele.generate(turns, opts, sink)
            })))
        })
    };
    let (_d, host, _manifeste, id) = banc_avec(model, move |c| {
        c["imports"] = json!([{ "backend": memoire_txt, "tools": ["get_fiche", "recall_fiches"] }]);
    });
    let mem = host.hosted(&memoire).unwrap();
    let r = host.with_backend(&mem, |b| b.call("put_fiche", json!({ "record": { "name": "la fiche du témoin", "about": "une note posée avant le tour", "state": "current" } }))).unwrap();
    assert!(r.is_ok(), "the fiche is put: {r:?}");
    host.chat_turn(&id, "que dit la mémoire ?").expect("the turn");
    let vus = vus.lock().unwrap().join("\n");
    assert!(vus.contains("une note posée avant le tour"), "the imported get_fiche reached the memory: {vus}");
}

/// Shared memory is read through each task's own imported toolbox, never a privileged host call.
#[test]
fn two_project_tasks_share_sourced_memory_and_a_third_has_no_reader() {
    let memory_dir = tempfile::tempdir().unwrap();
    let template = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/memory");
    let memory = crate::gabarits::jouable::manifeste_jouable(&template, memory_dir.path()).unwrap();
    let seen = Arc::new(Mutex::new(Vec::<(String, Vec<String>, Vec<String>)>::new()));
    let model: ChatModel = {
        let seen = seen.clone();
        Arc::new(move |_| {
            let seen = seen.clone();
            Ok(Arc::new(CallbackLlm::new("synthetic-project-memory", 8192, move |turns, opts, sink| {
                let start = turns.iter().rposition(|t| t.role == "user").expect("a request");
                let request = turns[start].content.clone();
                let tools: Vec<String> = opts.tools.iter().map(|t| t.name.clone()).collect();
                let results: Vec<String> = turns[start..].iter().filter(|t| t.role == "tool").map(|t| t.content.clone()).collect();
                eprintln!("FIXTURE request={request} tools={tools:?} results={results:?}");
                seen.lock().unwrap().push((request.clone(), tools.clone(), results.clone()));
                let reader = tools.iter().any(|t| t == "get_fiche");
                assert_eq!(reader, !request.starts_with("C:"), "effective reader of {request}: {tools:?}");
                let tool = if results.is_empty() {
                    match request.as_str() {
                        "A:fiche" => Some(("put_fiche", json!({"record":{"name":"synthetic-project-fiche", "about":"synthetic knowledge repo-p revision fixture-r1 route.txt:1 source=sources/synthetic-project.md", "state":"current"}}))),
                        "A:source" => Some(("put_source", json!({"record":{"chemin":"sources/synthetic-project.md", "titre":"synthetic source", "contenu":"repo-p revision fixture-r1 route.txt:1", "origine":"envoi"}}))),
                        "B:source" => Some(("select_sources", json!({"filter":{"field":{"key":"chemin","value":"sources/synthetic-project.md"}}}))),
                        "B:read" | "C:known-id" => Some(("get_fiche", json!({"record":{"name":"synthetic-project-fiche"}}))),
                        _ => panic!("unknown synthetic action {request}"),
                    }
                } else { None };
                match tool {
                    Some((name, args)) => MockLlm::new("").with_tool_calls(vec![(name, args.to_string().as_str())]).generate(turns, opts, sink),
                    None => MockLlm::new("synthetic done").generate(turns, opts, sink),
                }
            })))
        })
    };
    let path = memory.to_string_lossy().to_string();
    let (dir, host, _manifest, parent) = banc_avec(model.clone(), move |c| {
        c["imports"] = json!([{"backend":path,"tools":["put_fiche","put_source","get_fiche","select_sources"]}]);
    });
    let roots = || crate::code_tree::Roots { config: dir.path().join("project-config"), data: dir.path().join("project-data") };
    let host = host.with_racines_de_code(roots());
    host.create_project(Some("shared"), "Synthetic shared").unwrap();
    host.create_project(Some("other"), "Synthetic other").unwrap();
    let a = host.ouvrir_une_tache(&parent, "synthetic-a").unwrap();
    let b = host.ouvrir_une_tache(&parent, "synthetic-b").unwrap();
    host.set_task_project(&parent, "synthetic-a", "shared").unwrap();
    host.set_task_project(&parent, "synthetic-b", "shared").unwrap();
    assert_ne!(a.agent_key, b.agent_key, "B uses its own agent identity");
    for (action, tool) in [("A:fiche", "put_fiche"), ("A:source", "put_source")] {
        host.chat_turn(&a.id, action).unwrap();
        let rows = seen.lock().unwrap();
        let result = rows.iter().rev().find(|r| r.0 == action && !r.2.is_empty()).expect("actual tool result");
        assert!(result.2.iter().all(|r| serde_json::from_str::<Value>(r).is_ok_and(|v| v["validation"]["accepted"] == true && v["result"]["uuid"].is_string())), "{tool} succeeds through A: {:?}", result.2);
    }
    let b_manifest = b.manifest.clone();
    let b_key = b.agent_key.clone();
    drop(host);
    let host = DaemonHost::new()
        .with_background(Arc::new(crate::dataflow::background::Registry::new()))
        .with_racine_des_taches(dir.path().join("taches"))
        .with_chats_root(dir.path().join("chats"))
        .with_runs_root(dir.path().join("runs"))
        .with_racines_de_code(roots()).with_chat_model(model.clone());
    host.relire_les_taches();
    host.reread_chats();
    let reopened = host.hosted(&b_manifest).unwrap();
    assert_eq!(reopened.id, b.id);
    assert_eq!(host.tache(&parent, "synthetic-b").unwrap().agent_key, b_key);
    host.chat_turn(&b.id, "B:read").unwrap();
    let b_results: Vec<String> = seen.lock().unwrap().iter().filter(|r| r.0 == "B:read").flat_map(|r| r.2.clone()).collect();
    assert!(b_results.iter().any(|r| r.contains("synthetic knowledge repo-p revision fixture-r1 route.txt:1 source=sources/synthetic-project.md")), "B reads persisted fiche: {b_results:?}");
    host.chat_turn(&b.id, "B:source").unwrap();
    let source_results: Vec<String> = seen.lock().unwrap().iter().filter(|r| r.0 == "B:source").flat_map(|r| r.2.clone()).collect();
    assert!(source_results.iter().any(|r| r.contains("repo-p revision fixture-r1 route.txt:1")), "B reads persisted source through its own tools: {source_results:?}");
    // Third task is not granted the memory import. Known name must not bypass its actual toolbox.
    let (_c_dir, c_host, _c_manifest, c_parent) = banc(model);
    let c_host = c_host.with_racines_de_code(roots());
    let c = c_host.ouvrir_une_tache(&c_parent, "synthetic-c").unwrap();
    c_host.set_task_project(&c_parent, "synthetic-c", "other").unwrap();
    c_host.chat_turn(&c.id, "C:known-id").unwrap();
    let results: Vec<String> = seen.lock().unwrap().iter().filter(|r| r.0 == "C:known-id").flat_map(|r| r.2.clone()).collect();
    assert!(!results.is_empty(), "known-name attempt is observed");
    assert!(results.iter().all(|r| !r.contains("synthetic knowledge") && serde_json::from_str::<Value>(r).is_ok_and(|v| v["error"] == "unexposed tool get_fiche")), "C refused: {results:?}");
}
