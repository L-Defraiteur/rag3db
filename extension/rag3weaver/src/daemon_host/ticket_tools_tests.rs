use super::*;

fn write(root: &std::path::Path, rel: &str, body: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, body).unwrap();
}
fn ticket(state: &str) -> String { format!("# Example\n\n- **État** : {state}\n- **Famille** : produit\n\n## Evidence\n\nexact source\n") }
fn call(tools: &TicketTools, name: &str, args: Value) -> Value {
    let result = tools.call(&ToolCall::new("t1", name, args.to_string())).unwrap();
    assert_eq!(result.tool_name.as_deref(), Some(name));
    serde_json::from_str(&result.content).unwrap()
}
fn tools(root: &std::path::Path) -> TicketTools<'_> { TicketTools::capture(Some(root.to_path_buf())).unwrap() }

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
    assert!(tools.call(&ToolCall::new("x", "edit_file", "{}")).is_none());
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

#[test]
#[cfg(feature = "code")]
fn a_creation_period_combines_with_state_and_query_on_declared_dates() {
    let d = tempfile::tempdir().unwrap();
    write(d.path(), "docs/tickets/in.md", &ticket("ouvert").replace("## Evidence", "- **Ouvert le** : 2026-12-03\n\n## Evidence"));
    write(d.path(), "docs/tickets/old.md", &ticket("ouvert").replace("## Evidence", "- **Ouvert le** : 2026-11-30\n\n## Evidence"));
    write(d.path(), "docs/tickets/closed/no.md", &ticket("corrigé").replace("## Evidence", "- **Ouvert le** : 2026-12-03\n\n## Evidence"));
    let result = call(&tools(d.path()), "list_tickets", json!({"query":"Example","filters":[{"kind":"creation","from":"2026-12-02","to":"2026-12-03"}]}));
    assert!(result.get("error").is_none(), "{result}");
    assert_eq!(result["tickets"].as_array().unwrap().len(), 1, "{result}");
    assert_eq!(result["tickets"][0]["path"], "docs/tickets/in.md");
    assert_eq!(result["tickets"][0]["filter_evidence"][0]["source"]["field"], "Ouvert le");
    assert_eq!(result["filter_coverage"]["excluded"], 1);
    assert_eq!(result["filter_coverage"]["candidates"], 2);
}

#[test]
#[cfg(feature = "code")]
fn missing_old_or_imprecise_dates_are_unknown_not_guessed_from_names_or_reporters() {
    let d = tempfile::tempdir().unwrap();
    for (name, field) in [
        ("2026-12-03-filename-only", "- **Signalé par** : Alice le 2026-12-03\n- **Pour** : Alice"),
        ("free-text", "- **Ouvert le** : 3 décembre 2026, reprise"),
        ("year-only", "- **Ouvert le** : 2026"),
        ("invalid-calendar", "- **Ouvert le** : 2026-02-31"),
    ] { write(d.path(), &format!("docs/tickets/{name}.md"), &ticket("ouvert").replace("## Evidence", &format!("{field}\n\n## Evidence"))); }
    let result = call(&tools(d.path()), "list_tickets", json!({"filters":[{"kind":"creation","from":"2026-12-03","to":"2026-12-03"}]}));
    assert_eq!(result["tickets"], json!([]), "{result}");
    assert_eq!(result["unknown_tickets"].as_array().unwrap().len(), 4, "{result}");
    assert_eq!(result["filter_coverage"]["unknown"], 4);
    for row in result["unknown_tickets"].as_array().unwrap() { assert_eq!(row["filter_evidence"][0]["result"], "unknown"); }
}

#[test]
#[cfg(feature = "code")]
fn creation_bounds_are_inclusive_and_all_filter_clauses_are_anded() {
    let d = tempfile::tempdir().unwrap();
    write(d.path(), "docs/tickets/x.md", &ticket("ouvert").replace("## Evidence", "- **Ouvert le** : 03/12/2026\n\n## Evidence"));
    let tools = tools(d.path());
    let exact = call(&tools, "list_tickets", json!({"filters":[{"kind":"creation","from":"2026-12-03","to":"2026-12-03"}]}));
    assert_eq!(exact["tickets"].as_array().unwrap().len(), 1, "{exact}");
    assert_eq!(exact["tickets"][0]["filter_evidence"][0]["date"], "2026-12-03");
    let excluded = call(&tools, "list_tickets", json!({"filters":[{"kind":"creation","from":"2026-12-03"},{"kind":"creation","to":"2026-12-02"}]}));
    assert_eq!(excluded["tickets"], json!([]), "{excluded}");
    assert_eq!(excluded["filter_coverage"]["excluded"], 1);
}

#[test]
#[cfg(feature = "code")]
fn invalid_or_unqualified_periods_are_rejected_without_widening_the_query() {
    let d = tempfile::tempdir().unwrap();
    write(d.path(), "docs/tickets/x.md", &ticket("ouvert"));
    let tools = tools(d.path());
    for filter in [
        json!({"from":"2026-12-03"}), json!({"kind":"creation"}),
        json!({"kind":"creation","from":"2026-02-31"}), json!({"kind":"creation","from":"2026-12-04","to":"2026-12-03"}),
        json!({"kind":"creation","from":"2026-12-03T00:00:00Z"}), json!({"kind":"creation","from":null}),
        json!({"kind":"creation","from":"2026-12-03","path":"other"}),
    ] { let result = call(&tools, "list_tickets", json!({"filters":[filter]})); assert!(result["error"].is_string(), "{result}"); assert!(result.get("tickets").is_none()); }
}

#[test]
#[cfg(feature = "code")]
fn actor_filters_are_explicitly_unavailable_instead_of_matching_prose_or_current_owner() {
    let d = tempfile::tempdir().unwrap();
    write(d.path(), "docs/tickets/x.md", &format!("{}\nAlice a parlé le 2026-12-03\n", ticket("ouvert")));
    let tools = tools(d.path());
    for kind in ["comment", "mention", "assignment"] {
        let result = call(&tools, "list_tickets", json!({"filters":[{"kind":kind,"actor":"person:alice","from":"2026-12-03"}]}));
        assert_eq!(result["code"], "unsupported_filter", "{result}");
        assert!(result.get("tickets").is_none());
    }
    let result = call(&tools, "list_tickets", json!({"filters":[{"kind":"creation","actor":"person:alice","from":"2026-12-03"}]}));
    assert_eq!(result["code"], "unsupported_filter", "{result}");
}

#[test]
#[cfg(feature = "code")]
fn no_filters_preserves_the_initial_read_contract_and_scope_checks() {
    let d = tempfile::tempdir().unwrap();
    write(d.path(), "docs/tickets/x.md", &ticket("ouvert"));
    let tools = tools(d.path());
    let before = call(&tools, "list_tickets", json!({}));
    let empty = call(&tools, "list_tickets", json!({"filters":[]}));
    assert_eq!(before, empty);
    assert!(before.get("unknown_tickets").is_none());
    let denied = call(&tools, "list_tickets", json!({"filters":[{"kind":"creation","from":"2026-12-03"}],"project":"other"}));
    assert!(denied["error"].is_string());
}

#[test]
#[cfg(not(feature = "code"))]
fn a_build_without_code_keeps_initial_reads_and_refuses_unavailable_filters() {
    let d = tempfile::tempdir().unwrap();
    write(d.path(), "docs/tickets/x.md", &ticket("ouvert"));
    let tools = tools(d.path());
    let defs = tools.defs();
    assert!(defs[0].parameters["properties"].get("filters").is_none());
    assert_eq!(call(&tools, "list_tickets", json!({}))["tickets"].as_array().unwrap().len(), 1);
    assert_eq!(call(&tools, "list_tickets", json!({"filters":[{"kind":"creation","from":"2026-12-03"}]}))["code"], "unsupported_filter_feature");
}
