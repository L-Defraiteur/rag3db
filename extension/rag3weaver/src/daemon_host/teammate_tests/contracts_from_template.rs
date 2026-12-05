use super::*;

#[test]
fn the_agent_receives_its_declared_tool_contracts() {
    let d = tempfile::tempdir().unwrap();
    let (_repo, manifest) = depot_inscrit(d.path(), true);
    let path = d.path().join("code-roots/config/templates/teammate/prompts");
    std::fs::create_dir_all(&path).unwrap();
    let definition = |description: &str| json!({"description":description, "parameters":{"type":"object","properties":{"text":{"type":"string","description":"Le texte à transmettre."}},"required":["text"]}});
    std::fs::write(path.join("tools.json"), json!({"report":definition("CONTRAT PERSONNEL DU RAPPORT"),"send_to_session":definition("NE PAS OFFRIR")}).to_string()).unwrap();
    let observed = Arc::new(Mutex::new(Vec::new()));
    let record = observed.clone();
    let model: ChatModel = Arc::new(move |_| {
        let record = record.clone();
        Ok(Arc::new(CallbackLlm::new("local", 16384, move |turns, opts, sink| {
            *record.lock().unwrap() = opts.tools.clone();
            answer(turns, opts, sink, "Bonjour.", calls(&[("step_done",json!({"item":"","succeeded":true,"done":"salué","remaining":""}))]))
        })))
    });
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")));
    host.se_connaitre();
    let root = host.hosted(&manifest).unwrap();
    host.with_backend(&root, |_| ()).unwrap();
    host.post_to_teammate(&root.id, "doc", "supervisor", "request", None, "Bonjour", &json!({})).unwrap();
    let files = host.teammate_files(&root.id, "doc").unwrap();
    attendre_dans(&files, "fin du tour", &|lines| lines.iter().any(|l| l["kind"]=="ended"));
    let defs = observed.lock().unwrap();
    let report = defs.iter().find(|t| t.name == "report").expect("report offered");
    assert_eq!(report.description, "CONTRAT PERSONNEL DU RAPPORT");
    assert_eq!(report.parameters["properties"]["text"]["description"], "Le texte à transmettre.");
    assert!(!defs.iter().any(|d| d.name == "send_to_session" || d.name == "browser_tabs"));
    assert!(defs.iter().any(|d| d.name == "edit_plan"));
}
