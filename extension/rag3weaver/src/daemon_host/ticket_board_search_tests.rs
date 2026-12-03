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
