//! **A result that gives a reference proposes its probable actions** (the catalog's rule, 5 December 2026: « un résultat
//! qui rend une référence propose déjà ses une ou deux actions probables, en une ligne »). The step's façade completes a
//! tool result `{ref, format}` with a `hint` composed from the declared menu of its kind (`teammate/menus/<genre>.json`, archi's form, the format as the object's state)
//! and the declared hint text (`teammate/reference_hint.json`): the reference, one or two probable actions with their
//! arguments, and the generic menu tool for the rest. No menu for the kind: no hint, nothing invented. By the host's own
//! path for a teammate's `read_file` of a verified XLSX; and a person's copy of the hint text changes the hint.

use crate::daemon_host::chat::ChatModel;
use crate::daemon_host::atelier_fichiers::tests::atelier_avec;
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const STOCK: &[u8] = include_bytes!("../../tests/fixtures/read_file_attachment/stock.xlsx");
const MENU: &str = r#"{"genre": "file", "resolver": "file", "states": ["xlsx", "pdf"], "actions": {
  "read_pages": {"label": "read its pages", "tool": "read_file", "bind": {"path": "$ref"}, "when": ["pdf"]},
  "read_doc": {"label": "read the document", "tool": "read_document", "bind": {"ref": "$ref"}},
  "search_here": {"label": "search in it", "tool": "grep_files", "bind": {"path_prefix": "$ref"}, "when": ["xlsx"]},
  "read_whole": {"label": "read it", "tool": "read_file", "bind": {"path": "$ref"}, "when": ["xlsx"]}
}, "probable": ["read_pages", "read_doc", "search_here", "read_whole"]}"#;

/// The teammate reads `stock.xlsx`, then ends; the witness keeps the read's result as the model received it.
fn reads_the_workbook(seen: Arc<Mutex<Option<String>>>) -> ChatModel {
    Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        let seen = seen.clone();
        Ok(Arc::new(CallbackLlm::new("faux-lecteur", 16384, move |turns, opts, sink| {
            let since = turns.iter().rposition(|t| t.role == "user").unwrap_or(0);
            if let Some(t) = turns[since..].iter().find(|t| t.role == "tool") {
                *seen.lock().unwrap() = Some(t.content.clone());
                return MockLlm::new("Lu.")
                    .with_context_len(16384)
                    .with_tool_calls(vec![("step_done", &json!({ "item": "", "succeeded": true, "done": "lu", "remaining": "" }).to_string())])
                    .generate(turns, opts, sink);
            }
            MockLlm::new("Je lis le classeur.").with_context_len(16384).with_tool_calls(vec![("read_file", &json!({ "path": "stock.xlsx" }).to_string())]).generate(turns, opts, sink)
        })))
    })
}

fn read_by_a_teammate(menu: Option<&str>, hint_text: Option<&str>) -> Value {
    let d = tempfile::tempdir().unwrap();
    let seen = Arc::new(Mutex::new(None));
    let a = atelier_avec(d.path(), reads_the_workbook(seen.clone()));
    std::fs::write(a.racine.join("stock.xlsx"), STOCK).unwrap();
    for args in [vec!["add", "stock.xlsx"], vec!["commit", "-qm", "le classeur du témoin"]] {
        assert!(std::process::Command::new("git").args(&args).current_dir(&a.racine).status().unwrap().success());
    }
    let config = a.host.racines_de_code().unwrap().config;
    assert!(config.starts_with(d.path()), "the witness's own configuration, never the person's: {}", config.display());
    if let Some(m) = menu {
        std::fs::create_dir_all(config.join("templates/teammate/menus")).unwrap();
        std::fs::write(config.join("templates/teammate/menus/file.json"), m).unwrap();
    }
    if let Some(h) = hint_text {
        std::fs::create_dir_all(config.join("templates/teammate")).unwrap();
        std::fs::write(config.join("templates/teammate/reference_hint.json"), h).unwrap();
    }
    a.host.post_to_teammate(&a.h.id, "t", "lucie", "request", None, "Lis le classeur.", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    loop {
        if let Some(c) = seen.lock().unwrap().clone() {
            return serde_json::from_str(&c).unwrap_or_else(|_| panic!("the read's result is JSON: {c}"));
        }
        assert!(Instant::now() < fin, "the read's result never came back to the model");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_reference_result_proposes_its_probable_actions_from_the_declared_menu() {
    let r = read_by_a_teammate(Some(MENU), None);
    let reference = r["ref"].as_str().unwrap_or_else(|| panic!("a reference: {r}")).to_string();
    let hint = r["hint"].as_str().unwrap_or_else(|| panic!("a hint: {r}"));
    assert!(!hint.contains('\n') && hint.contains(&reference), "one line, naming the reference: {hint}");
    // Offered in the object's state (xlsx), with a tool of the catalog, two at most, in their order.
    assert!(hint.contains("act(") && hint.contains("\"search_here\"") && hint.contains("\"pattern\": \"…\""), "the first probable action, its unbound arguments: {hint}");
    assert!(hint.contains("\"read_whole\"") && hint.contains("\"args\": {}"), "the second, its only parameter bound by the reference: {hint}");
    assert!(!hint.contains("read_pages") && !hint.contains("read_doc"), "not offered for an xlsx, or a tool out of the catalog: {hint}");
    assert!(hint.contains("show_menu("), "the menu for the rest: {hint}");
    assert_eq!(r["ok"], true, "{r}");

    // No menu declared for the kind: no hint, nothing invented.
    let r = read_by_a_teammate(None, None);
    assert!(r["ref"].is_string() && r.get("hint").is_none(), "no menu, no hint: {r}");

    // A person's copy of the hint text changes the hint.
    let personal = r#"{"tools": {"show_menu": "show_menu", "act": "act"}, "line": "PERSONAL {ref}: {actions}", "action": "{act} {name}", "separator": " / "}"#;
    let r = read_by_a_teammate(Some(MENU), Some(personal));
    assert!(r["hint"].as_str().is_some_and(|h| h.starts_with("PERSONAL ") && h.contains("act search_here")), "the person's hint text: {r}");
}
