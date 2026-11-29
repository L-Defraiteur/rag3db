//! **A role that names no model that resolves waits in « À intervenir », with its choice** (29 Nov 2026: a slip in
//! `roles.json` must never pass in silence). The host's state lists it under `roles.unresolved`, with the models that
//! do resolve; the user sets the role by `set_role` (`POST /ide/roles`), which writes her own `roles.json` on her yes
//! only, the rest of the file kept. A module of its own.

use crate::daemon_host::DaemonHost;
use serde_json::{json, Value};

fn host_in(d: &std::path::Path) -> DaemonHost {
    DaemonHost::new().with_racines_de_code(crate::code_tree::Roots { config: d.join("config"), data: d.join("data") })
}

fn roles_file(d: &std::path::Path) -> std::path::PathBuf {
    d.join("config/templates/models/roles.json")
}

#[test]
fn a_large_that_does_not_resolve_waits_with_the_models_that_do() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(roles_file(d.path()).parent().unwrap()).unwrap();
    std::fs::write(roles_file(d.path()), json!({ "roles": { "large": ["gemini-3.1-flash-lyte"] } }).to_string()).unwrap();
    let state = host_in(d.path()).state();
    let unresolved = state["roles"]["unresolved"].as_array().cloned().unwrap_or_default();
    let large = unresolved.iter().find(|r| r["role"] == "large").unwrap_or_else(|| panic!("the role large waits: {}", state["roles"]));
    assert_eq!(large["names"], json!(["gemini-3.1-flash-lyte"]), "{large}");
    assert!(large["resolvable"].as_array().is_some_and(|a| a.contains(&json!("gemini-3.1-flash-lite"))), "with the models that do resolve: {large}");
}

#[test]
fn the_role_is_set_on_the_users_yes_only_the_rest_of_her_file_kept() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(roles_file(d.path()).parent().unwrap()).unwrap();
    std::fs::write(roles_file(d.path()), json!({ "about": "les miens", "roles": { "large": ["gemini-3.1-flash-lyte"], "small": ["a"] } }).to_string()).unwrap();
    let host = host_in(d.path());
    let body = json!({ "role": "large", "models": ["gemini-3.1-flash-lite"] });
    let refused = host.set_role(&json!({ "kind": "agent", "client": "mcp" }), &body);
    assert!(refused.is_err(), "an agent's call sets nothing: {refused:?}");
    let set = host.set_role(&json!({ "kind": "human", "client": "ide" }), &body);
    assert!(set.is_ok(), "the user's own call sets the role: {set:?}");
    let written: Value = serde_json::from_str(&std::fs::read_to_string(roles_file(d.path())).unwrap()).unwrap();
    assert_eq!(written["roles"]["large"], json!(["gemini-3.1-flash-lite"]), "{written}");
    assert_eq!((written["about"].clone(), written["roles"]["small"].clone()), (json!("les miens"), json!(["a"])), "the rest of her file kept: {written}");
    // `small → a` of her file does not resolve either, and still waits: only large is settled.
    let waiting = host.state()["roles"]["unresolved"].clone();
    assert!(!waiting.as_array().is_some_and(|a| a.iter().any(|r| r["role"] == "large")), "the role large no longer waits: {waiting}");
    assert!(waiting.as_array().is_some_and(|a| a.iter().any(|r| r["role"] == "small")), "her other slip still waits: {waiting}");
}

/// **The welcome's « À intervenir » offers the role's choice, and the choice clears the line**: the line of the role
/// carries its action; choosing a model that resolves writes her `roles.json`, and after the page reloads nothing waits.
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn the_attention_list_offers_the_roles_choice_and_the_choice_clears_it() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("the_attention_list_offers_the_roles_choice_and_the_choice_clears_it") else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(roles_file(d.path()).parent().unwrap()).unwrap();
    std::fs::write(roles_file(d.path()), json!({ "roles": { "large": ["gemini-3.1-flash-lyte"] } }).to_string()).unwrap();
    let roots = crate::code_tree::Roots { config: d.path().join("config"), data: d.path().join("data") };
    let (address, thread) = super::hote_garde_avec("j", move |h| h.with_racines_de_code(roots));
    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("http://{address}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    let line = "#needs-attention [data-waiting=\"role:large\"] [data-action=\"role\"][data-role=\"large\"] select";
    n.attendre(&format!("!!document.querySelector('{line}')"), "the role's line in « À intervenir », with its choice");
    n.evaluer(&format!(
        "(() => {{ const s = document.querySelector('{line}'); Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set.call(s, 'gemini-3.1-flash-lite'); s.dispatchEvent(new Event('change', {{ bubbles: true }})); }})()"
    ));
    n.evaluer("document.querySelector('[data-action=\"role\"][data-role=\"large\"] button').click()");
    n.attendre("!document.querySelector('[data-waiting=\"role:large\"]')", "after the choice and the reload, nothing waits for the role");
    let written: Value = serde_json::from_str(&std::fs::read_to_string(roles_file(d.path())).unwrap()).unwrap();
    assert_eq!(written["roles"]["large"], json!(["gemini-3.1-flash-lite"]), "{written}");
    drop(n);
    let (status, _) = super::demander("POST", &format!("http://{address}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
