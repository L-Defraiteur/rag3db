use super::*;

fn write(root: &std::path::Path, rel: &str, body: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, body).unwrap();
}
fn ticket(state: &str) -> String { format!("# Example\n\n- **État** : {state}\n- **Famille** : produit\n\n## Evidence\n\nexact source\n") }
fn call(tools: &TicketTools, name: &str, args: Value) -> Value {
    let result = tools.call(&ToolCall { id:"t1".into(), name:name.into(), arguments:args.to_string() }).unwrap();
    assert_eq!(result.tool_name.as_deref(), Some(name));
    serde_json::from_str(&result.content).unwrap()
}
fn tools(root: &std::path::Path) -> TicketTools { TicketTools::capture(Some(root.to_path_buf())).unwrap() }

#[test]
fn list_and_read_share_the_exact_source_and_reread_after_mutation() {
    let d = tempfile::tempdir().unwrap();
    let path = "docs/session/tickets/example.md";
    write(d.path(), path, &ticket("ouvert"));
    let tools = tools(d.path());
    assert_eq!(tools.defs().iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["list_tickets", "read_ticket"]);
    let list = call(&tools, "list_tickets", json!({}));
    assert_eq!(list["tickets"].as_array().unwrap().len(), 1);
    let id = list["tickets"][0]["id"].clone();
    assert_eq!(call(&tools, "read_ticket", json!({"id":id}))["content"], ticket("ouvert"));
    let changed = ticket("en cours après mutation");
    write(d.path(), path, &changed);
    assert_eq!(call(&tools, "read_ticket", json!({"id":id}))["content"], changed);
    assert_eq!(call(&tools, "list_tickets", json!({"query":"après mutation"}))["tickets"][0]["id"], id);
}

#[test]
fn closed_sources_require_an_explicit_listing_and_keep_their_raw_state() {
    let d = tempfile::tempdir().unwrap();
    write(d.path(), "docs/tickets/open.md", &ticket("ouvert"));
    write(d.path(), "docs/tickets/closed/closed.md", &ticket("corrigé PR1231"));
    write(d.path(), "docs/tickets/misfiled.md", &ticket("fermé mais pas déplacé"));
    let tools = tools(d.path());
    assert_eq!(call(&tools, "list_tickets", json!({}))["tickets"].as_array().unwrap().len(), 1);
    let closed = call(&tools, "list_tickets", json!({"state":"closed"}));
    assert_eq!(closed["tickets"].as_array().unwrap().len(), 2);
    let row = closed["tickets"].as_array().unwrap().iter().find(|t| t["path"] == "docs/tickets/closed/closed.md").unwrap();
    let read = call(&tools, "read_ticket", json!({"id":row["id"]}));
    assert_eq!(read["content"], ticket("corrigé PR1231"));
    assert!(read.get("deployed").is_none());
    assert_eq!(call(&tools, "list_tickets", json!({"state":"all"}))["tickets"].as_array().unwrap().len(), 3);
}

#[test]
fn an_id_from_another_existing_project_cannot_select_its_ticket() {
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    write(a.path(), "docs/tickets/x.md", &ticket("ouvert A"));
    write(b.path(), "docs/tickets/x.md", "FOREIGN SECRET");
    let foreign = call(&tools(b.path()), "list_tickets", json!({}))["tickets"][0]["id"].clone();
    let rejected = call(&tools(a.path()), "read_ticket", json!({"id":foreign}));
    assert!(rejected["error"].is_string(), "{rejected}");
    assert!(!rejected.to_string().contains("FOREIGN SECRET"));
}

#[test]
fn paths_project_overrides_and_malformed_filters_are_refused() {
    let d = tempfile::tempdir().unwrap();
    write(d.path(), "docs/tickets/a.md", &ticket("ouvert"));
    let tools = tools(d.path());
    for (name, args) in [
        ("list_tickets", json!({"project":"other"})), ("list_tickets", json!({"state":"bogus"})),
        ("list_tickets", json!({"query":null})), ("list_tickets", json!([])),
        ("read_ticket", json!({"path":"docs/tickets/a.md"})),
        ("read_ticket", json!({"id":format!("{}:../secret", tools.namespace)})),
        ("read_ticket", json!({"id":"/etc/passwd"})),
    ] { assert!(call(&tools, name, args)["error"].is_string()); }
    assert!(tools.call(&ToolCall {id:"x".into(),name:"edit_file".into(),arguments:"{}".into()}).is_none());
}

#[test]
#[cfg(unix)]
fn neither_a_linked_file_nor_a_linked_session_can_escape_the_project() {
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    write(a.path(), "docs/tickets/local.md", &ticket("ouvert"));
    write(b.path(), "tickets/secret.md", "FOREIGN SECRET");
    std::os::unix::fs::symlink(b.path().join("tickets/secret.md"), a.path().join("docs/tickets/leak.md")).unwrap();
    std::os::unix::fs::symlink(b.path(), a.path().join("docs/foreign")).unwrap();
    let tools = tools(a.path());
    let list = call(&tools, "list_tickets", json!({"state":"all"}));
    assert_eq!(list["tickets"].as_array().unwrap().len(), 1, "{list}");
    assert!(!list.to_string().contains("FOREIGN SECRET"));
    for rel in ["docs/tickets/leak.md", "docs/foreign/tickets/secret.md"] {
        let denied = call(&tools, "read_ticket", json!({"id":format!("{}:{rel}",tools.namespace)}));
        assert!(denied["error"].is_string());
    }
}

#[test]
#[cfg(unix)]
fn replacing_the_workspace_path_does_not_change_the_captured_authority() {
    let d = tempfile::tempdir().unwrap();
    let a = d.path().join("a"); let b = d.path().join("b");
    write(&a, "docs/tickets/a.md", &ticket("ouvert A"));
    write(&b, "docs/tickets/b.md", "FOREIGN SECRET");
    let tools = tools(&a);
    std::fs::rename(&a, d.path().join("old-a")).unwrap();
    std::os::unix::fs::symlink(&b, &a).unwrap();
    let result = call(&tools, "list_tickets", json!({}));
    assert!(result["error"].is_string());
    assert!(!result.to_string().contains("FOREIGN SECRET"));
}
