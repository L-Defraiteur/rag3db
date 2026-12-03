//! Real chat witnesses of the board's columns and the common ticket search; no paid model.
use super::atelier_fichiers::tests::{Atelier, atelier_avec_configuration};
use super::chat::ChatModel;
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::{Arc, Mutex};

struct Rig { a: Atelier, request: Arc<Mutex<(String, Value)>>, receipt: Arc<Mutex<Option<Value>>> }
impl Rig {
    fn new(root: &Path) -> Self {
        let request: Arc<Mutex<(String, Value)>> = Arc::new(Mutex::new(("list_tickets".into(), json!({}))));
        let receipt: Arc<Mutex<Option<Value>>> = Arc::new(Mutex::new(None));
        let (q, r) = (request.clone(), receipt.clone());
        let model: ChatModel = Arc::new(move |_| -> Result<Arc<dyn Llm>, String> {
            let (q, r) = (q.clone(), r.clone());
            Ok(Arc::new(CallbackLlm::new("scripted-ticket-board-search", 32768, move |turns, opts, sink| {
                if let Some(t) = turns.last().filter(|t| t.role == "tool") {
                    *r.lock().unwrap() = Some(serde_json::from_str(&t.content).unwrap_or_else(|_| json!({"error":t.content})));
                    return MockLlm::new("Observation reçue, aucune conclusion de déploiement.").generate(turns, opts, sink);
                }
                let (name, args) = q.lock().unwrap().clone();
                let args = args.to_string();
                MockLlm::new("").with_tool_calls(vec![(name.as_str(), args.as_str())]).generate(turns, opts, sink)
            })))
        });
        let a = atelier_avec_configuration(root, model, |m| {
            m["kind"] = json!("code");
            m["workspace"]["read_only"] = json!(true);
            m["workspace"]["task_writes"] = json!(false);
            m["workspace"]["writes_outside_tasks"] = json!(false);
            m["workspace"]["commands"] = json!("off");
            m["tools"].as_object_mut().unwrap().retain(|_, t| t["policy"]["write_files"] != true && t["policy"]["run_commands"] != true);
        });
        Self {a, request, receipt}
    }
    fn call(&self, name: &str, args: Value) -> Value {
        *self.request.lock().unwrap() = (name.into(), args);
        *self.receipt.lock().unwrap() = None;
        self.a.host.chat_turn(&self.a.h.id, "Lis les tickets de ce projet avec l'outil demandé, sans écrire.").unwrap();
        self.receipt.lock().unwrap().clone().expect("a real tool receipt")
    }
    fn write(&self, path: &str, state: &str, body: &str) {
        let p = self.a.racine.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, format!("# Ticket témoin\n\n- **État** : {state}\n- **Famille** : produit\n- **Gravité** : gêne\n- **Atteignable en service** : oui\n- **Touche rag3weaver** : oui\n- **Ouvert le** : 2026-12-03\n\n## Preuve\n\n{body}\n")).unwrap();
    }
}
impl Drop for Rig { fn drop(&mut self) { let _ = self.a.host.shutdown(); } }

#[test]
fn a_real_chat_reads_effective_columns_and_keeps_closed_state_independent() {
    let d = tempfile::tempdir().unwrap();
    let r = Rig::new(d.path());
    r.write("docs/tickets/open.md", "ouvert", "Le ticket ouvert.");
    r.write("docs/tickets/closed/closed.md", "corrigé", "Le ticket clos reste lisible.");
    let copy = d.path().join("board.json");
    r.a.host.set_board_copy(copy.clone());
    std::fs::write(&copy, json!({"columns":[
        {"id":"stable","title":"Titre initial","takes":[{"kind":"ticket"}]},
        {"id":"vide","title":"Autre","takes":[]}
    ]}).to_string()).unwrap();
    let first = r.call("list_tickets", json!({"state":"all"}));
    assert_eq!(first["board"]["columns"].as_array().map(Vec::len), Some(2), "actual IDE board columns must be discovered: {first}");
    let rows = first["tickets"].as_array().unwrap();
    assert_eq!(rows.iter().find(|t|t["closed"] == false).unwrap()["column"]["id"], "stable");
    let closed = rows.iter().find(|t|t["closed"] == true).unwrap();
    assert!(closed.get("column").is_some_and(Value::is_null));
    let closed_id = closed["id"].clone();
    assert!(r.call("read_ticket", json!({"id":closed_id}))["content"].as_str().unwrap().contains("clos reste lisible"));

    let columns = json!([
        {"id":"libre 9","title":"Nouveau","takes":[]},
        {"id":"stable","title":"Renommé sans changer l’ID","takes":[]},
        {"id":"🦋","title":"Papillon","takes":[]},
        {"id":"vide","title":"Autre","takes":[]},
        {"id":"arrivée","title":"Travail ailleurs","takes":[{"kind":"ticket"}]}
    ]);
    std::fs::write(&copy, json!({"columns":columns}).to_string()).unwrap();
    let second = r.call("list_tickets", json!({"state":"open","column":"arrivée"}));
    assert_eq!(second["board"]["columns"].as_array().unwrap().len(), 5);
    assert_eq!(second["board"]["columns"][1]["title"], "Renommé sans changer l’ID");
    assert_eq!(second["tickets"].as_array().unwrap().len(), 1, "{second}");
    assert_eq!(second["tickets"][0]["column"]["id"], "arrivée");
    assert_eq!(second["tickets"][0]["closed"], false);
    let off = r.call("list_tickets", json!({"state":"closed","column":null}));
    assert_eq!(off["tickets"][0]["id"], closed_id);
    let absent = r.call("list_tickets", json!({"column":"a-column-not-declared"}));
    assert!(absent["error"].is_string());
    std::fs::write(&copy, json!({"columns":[{"id":"stable","title":"Aucune carte","takes":[]}]}).to_string()).unwrap();
    let open_off = r.call("list_tickets", json!({"state":"open","column":null}));
    assert_eq!(open_off["tickets"].as_array().unwrap().len(), 1, "open does not imply a column: {open_off}");
    assert!(open_off["tickets"][0]["column"].is_null());
}

#[test]
fn a_real_chat_searches_body_passages_and_opens_the_same_current_source() {
    let d = tempfile::tempdir().unwrap();
    let r = Rig::new(d.path());
    let marker = "sismographe_univoque_20261203";
    r.write("docs/tickets/body.md", "ouvert", marker);
    let found = r.call("search_tickets", json!({"query":marker,"limit":1}));
    assert!(found.get("error").is_none(), "the hybrid entry must be exposed, not metadata contains: {found}");
    let passage = &found["search"]["passages"][0];
    assert!(passage["text"].as_str().is_some_and(|s|s.contains(marker)), "{found}");
    assert_eq!(passage["path"], "docs/tickets/body.md");
    assert!(passage["source_hash"].as_str().is_some_and(|s|s.len() == 64));
    let read = r.call("read_ticket", json!({"id":passage["id"]}));
    assert_eq!(read["source_hash"], passage["source_hash"]);
    assert!(read["content"].as_str().unwrap().contains(marker));
    r.write("docs/tickets/body.md", "ouvert", "Version actuelle changée.");
    let current = r.call("read_ticket", json!({"id":passage["id"]}));
    assert_ne!(current["source_hash"], passage["source_hash"]);
    assert!(current["content"].as_str().unwrap().contains("actuelle changée"));
}

fn direct(tools: &super::ticket_tools::TicketTools<'_>, name: &str, args: Value) -> Value {
    let turn = tools.call(&crate::llm::ToolCall::new("ticket-probe", name, args.to_string())).unwrap();
    serde_json::from_str(&turn.content).unwrap()
}

struct SearchAudit {
    inner: Arc<dyn crate::tool_outputs::OutputSearch>,
    corpora: Mutex<Vec<Vec<String>>>,
}
impl crate::tool_outputs::OutputSearch for SearchAudit {
    fn search(&self, sources: &[(String,String)], args: &Value) -> Result<String,String> {
        self.corpora.lock().unwrap().push(sources.iter().map(|(p,_)|p.clone()).collect());
        self.inner.search(sources,args)
    }
}

#[test]
fn a_sparse_reformulation_finds_a_current_passage_without_lexical_overlap() {
    use crate::embedder::CallbackSparseEmbedder;
    use crate::sparse_index::SparseVector;
    let d = tempfile::tempdir().unwrap();
    let r = Rig::new(d.path());
    r.write("docs/tickets/slow.md", "ouvert", "Le traitement est ralenti sans panne.");
    let sparse = Arc::new(CallbackSparseEmbedder::new(|texts| Ok(texts.iter().map(|t| {
        let token = if t.contains("latence exploratoire") || t.contains("traitement est ralenti") { 73 } else { 92 };
        SparseVector::new(vec![token],vec![1.0])
    }).collect())));
    let searcher = Arc::new(crate::tool_outputs::HybridOutputSearch {sparse:Some(sparse)});
    let tools = super::ticket_tools::TicketTools::capture(Some(r.a.racine.clone())).unwrap().with_host(&r.a.host).with_searcher(Some(searcher));
    let result = direct(&tools,"search_tickets",json!({"query":"latence exploratoire","limit":1,"deadline_ms":2000}));
    assert!(result.get("error").is_none(),"{result}");
    assert_eq!(result["search"]["sparse"],true);
    let passage = &result["search"]["passages"][0];
    assert!(passage["text"].as_str().is_some_and(|s|s.contains("traitement est ralenti")),"{result}");
    assert_eq!(result["tickets"][0]["id"],passage["id"]);
    let current = direct(&tools,"read_ticket",json!({"id":passage["id"]}));
    assert_eq!(current["source_hash"],passage["source_hash"]);
}

#[test]
fn the_global_best_outside_filters_is_excluded_before_the_common_limit_one() {
    use crate::embedder::CallbackSparseEmbedder;
    use crate::sparse_index::SparseVector;
    use crate::tool_outputs::OutputSearch;
    let d = tempfile::tempdir().unwrap();
    let r = Rig::new(d.path());
    let term = "aiguillage_unique_20261203";
    r.write("docs/tickets/allowed.md","ouvert",&format!("{term} ALLOWED {}", "bruit ".repeat(300)));
    r.write("docs/tickets/wrong-column.md","en cours",&format!("{} WRONG_COLUMN",format!("{term} ").repeat(20)));
    r.write("docs/tickets/wrong-date.md","ouvert",&format!("{} WRONG_DATE",format!("{term} ").repeat(20)));
    r.write("docs/tickets/closed/closed.md","corrigé",&format!("{} CLOSED",format!("{term} ").repeat(20)));
    let wrong_date = r.a.racine.join("docs/tickets/wrong-date.md");
    std::fs::write(&wrong_date,std::fs::read_to_string(&wrong_date).unwrap().replace("2026-12-03","2026-12-04")).unwrap();
    // A real, distinct project is held by the same host, with the same workspace basename.
    let foreign_templates = d.path().join("foreign/templates");
    std::fs::create_dir_all(foreign_templates.parent().unwrap()).unwrap();
    crate::code_tree::copy(&r.a.h.manifest.parent().unwrap().parent().unwrap().parent().unwrap(),&foreign_templates,false).unwrap();
    let foreign_manifest = foreign_templates.join("backends/atelier/backend.json");
    let foreign_root = d.path().join("foreign/rw");
    std::fs::create_dir_all(foreign_root.join("docs/tickets")).unwrap();
    let foreign_path = foreign_root.join("docs/tickets/foreign.md");
    let foreign_text = std::fs::read_to_string(r.a.racine.join("docs/tickets/closed/closed.md")).unwrap().replace("CLOSED","FOREIGN_BEST").replace("corrigé","ouvert");
    std::fs::write(&foreign_path,&foreign_text).unwrap();
    let mut m: Value = serde_json::from_slice(&std::fs::read(&foreign_manifest).unwrap()).unwrap();
    m["workspace"]["root"] = json!(foreign_root);
    std::fs::write(&foreign_manifest,m.to_string()).unwrap();
    let foreign_hosted = r.a.host.hosted(&foreign_manifest).unwrap();
    r.a.host.with_backend(&foreign_hosted, |_| ()).unwrap();
    let copy = d.path().join("board.json");
    std::fs::write(&copy,json!({"columns":[
        {"id":"only","title":"Colonne libre","takes":[{"kind":"ticket","state":["ouvert"]}]},
        {"id":"other","title":"Autre colonne","takes":[{"kind":"ticket"}]}
    ]}).to_string()).unwrap();
    r.a.host.set_board_copy(copy);
    let sparse = Arc::new(CallbackSparseEmbedder::new(|texts| Ok(texts.iter().map(|t| {
        let weight = if t.contains("FOREIGN_BEST") {1000.0} else if t.contains("WRONG_COLUMN") {800.0} else if t.contains("WRONG_DATE") {600.0} else if t.contains("CLOSED") {400.0} else {1.0};
        SparseVector::new(vec![41],vec![weight])
    }).collect())));
    let common: Arc<dyn OutputSearch> = Arc::new(crate::tool_outputs::HybridOutputSearch{sparse:Some(sparse)});
    let options = json!({"query":term,"limit":1,"deadline_ms":2000,"format":"json"});
    let mut global = vec![(foreign_path.display().to_string(),foreign_text)];
    for path in ["docs/tickets/wrong-column.md","docs/tickets/wrong-date.md","docs/tickets/closed/closed.md","docs/tickets/allowed.md"] {
        global.push((path.to_string(),std::fs::read_to_string(r.a.racine.join(path)).unwrap()));
    }
    let oracle: Value = serde_json::from_str(&common.search(&global,&options).unwrap()).unwrap();
    assert_eq!(oracle["passages"][0]["path"],foreign_path.display().to_string(),"the oracle must really prefer the foreign source: {oracle}");
    let audit = Arc::new(SearchAudit{inner:common,corpora:Mutex::new(Vec::new())});
    let tools = super::ticket_tools::TicketTools::capture(Some(r.a.racine.clone())).unwrap().with_host(&r.a.host).with_searcher(Some(audit.clone()));
    let result = direct(&tools,"search_tickets",json!({"query":term,"state":"open","column":"only","filters":[{"kind":"creation","from":"2026-12-03","to":"2026-12-03"}],"limit":1,"deadline_ms":2000}));
    assert!(result.get("error").is_none(),"{result}");
    assert_eq!(*audit.corpora.lock().unwrap(),vec![vec!["docs/tickets/allowed.md".to_string()]],"all eligibility constraints must precede the common engine, not merely postfilter top-k");
    assert_eq!(result["search"]["passages"][0]["path"],"docs/tickets/allowed.md");
    assert_eq!(result["search"]["returned"],1);
    assert_eq!(result["search"]["unit"],"passages");
    let refused = direct(&tools,"search_tickets",json!({"query":term,"filters":[{"kind":"comment","actor":"person:alice","from":"2026-12-03"}]}));
    assert_eq!(refused["code"],"unsupported_filter");
    assert_eq!(audit.corpora.lock().unwrap().len(),1,"an unavailable actor filter must not start a broader search");
}

#[test]
fn a_source_changed_during_ranking_never_relabels_an_old_passage_with_a_new_hash() {
    use crate::embedder::CallbackSparseEmbedder;
    use crate::sparse_index::SparseVector;
    use std::sync::atomic::{AtomicBool, Ordering};
    let d = tempfile::tempdir().unwrap();
    let r = Rig::new(d.path());
    r.write("docs/tickets/changing.md","ouvert","revalidation_ticket_avant");
    let path = r.a.racine.join("docs/tickets/changing.md");
    let after = std::fs::read_to_string(&path).unwrap().replace("revalidation_ticket_avant","revalidation_ticket_apres");
    let once = AtomicBool::new(false);
    let sparse = Arc::new(CallbackSparseEmbedder::new(move |texts| {
        if !once.swap(true,Ordering::SeqCst) { std::fs::write(&path,&after).unwrap(); }
        Ok(texts.iter().map(|_|SparseVector::new(vec![88],vec![1.0])).collect())
    }));
    let tools = super::ticket_tools::TicketTools::capture(Some(r.a.racine.clone())).unwrap().with_host(&r.a.host).with_searcher(Some(Arc::new(crate::tool_outputs::HybridOutputSearch{sparse:Some(sparse)})));
    let before = direct(&tools,"list_tickets",json!({}));
    let id = before["tickets"][0]["id"].clone();
    let result = direct(&tools,"search_tickets",json!({"query":"revalidation_ticket_avant","limit":1,"deadline_ms":2000}));
    assert_eq!(result["code"],"ticket_sources_changed","{result}");
    assert!(result.get("search").is_none());
    let read = direct(&tools,"read_ticket",json!({"id":id}));
    assert!(read["content"].as_str().unwrap().contains("revalidation_ticket_apres"));
    assert_ne!(before["tickets"][0]["source_hash"],read["source_hash"]);
}
