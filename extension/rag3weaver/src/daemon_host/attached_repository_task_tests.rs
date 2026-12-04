//! A real task of an unindexed parent uses only its offered tools on two private indexes.
use super::atelier_fichiers::tests::{atelier_avec_configuration, attendre_l_index, git, petit_depot};
use super::chat::ChatModel;
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicUsize, Ordering};

fn text(content: &str) -> String {
    match serde_json::from_str::<Value>(content) {
        Ok(Value::String(s)) => s,
        Ok(v) => v["result"].as_str().or_else(|| v["presentation"].as_str()).unwrap_or(content).to_string(),
        Err(_) => content.to_string(),
    }
}

#[test]
fn a_parent_task_searches_the_returned_attached_target_and_opens_its_passage() {
    let d = tempfile::tempdir().unwrap();
    let observations = Arc::new(Mutex::new(Vec::<Value>::new()));
    let chosen = Arc::new(Mutex::new(Vec::<(Value, String)>::new()));
    let phase = Arc::new(AtomicUsize::new(0));
    let model: ChatModel = {
        let (observations, chosen, phase) = (observations.clone(), chosen.clone(), phase.clone());
        Arc::new(move |_| -> Result<Arc<dyn Llm>, String> {
            let (observations, chosen, phase) = (observations.clone(), chosen.clone(), phase.clone());
            Ok(Arc::new(CallbackLlm::new("fixture-attached-routing", 16384, move |turns, opts, sink| {
                let last = turns.iter().rev().find(|t| t.role == "tool");
                observations.lock().unwrap().push(json!({
                    "tools": opts.tools.iter().map(|t| json!({"name":t.name,"parameters":t.parameters})).collect::<Vec<_>>(),
                    "tool": last.and_then(|t| t.tool_name.as_deref()),
                    "content": last.map(|t| t.content.clone()),
                    "metadata": last.and_then(|t| t.metadata.clone()),
                }));
                let n = phase.fetch_add(1, Ordering::SeqCst);
                let call = match n {
                    0 => Some(("list_worktrees", json!({}))),
                    1 | 4 => {
                        let body = last.map(|t| text(&t.content)).unwrap_or_default();
                        let suffix = if n == 1 { "/A/rag3db-essai" } else { "/B/rag3db-essai" };
                        let entry = body.lines().find(|l| l.contains(suffix));
                        let target = entry.and_then(|l| l.split("contexte : ").nth(1))
                            .and_then(|s| serde_json::from_str::<Value>(s).ok());
                        match (entry, target) {
                            (Some(line), Some(context)) => {
                                let root = line.trim_start_matches("- ").split(" — ").next().unwrap().to_string();
                                chosen.lock().unwrap().push((context.clone(), root));
                                Some(("search_code", json!({"context":context,"query":if n == 1 {"route_alpha_marker"} else {"route_beta_marker"},"mode":"indexed","options":{"limit":5}})))
                            }
                            _ => None,
                        }
                    }
                    2 | 5 => chosen.lock().unwrap().last().map(|(_, root)|
                        ("read_file", json!({"path":format!("{root}/src/lib.rs"),"offset":3,"length":3}))),
                    3 => Some(("list_worktrees", json!({}))),
                    6 => Some(("search_code", json!({"context":{"target":{"kind":"backend","id":"fixture-foreign-target"}},"query":"route_alpha_marker","mode":"indexed"}))),
                    _ => None,
                };
                match call {
                    Some((name, args)) => MockLlm::new("").with_tool_calls(vec![(name.to_string(), args.to_string())]).generate(turns, opts, sink),
                    None => MockLlm::new("Fixture routing finished.").generate(turns, opts, sink),
                }
            })))
        })
    };
    let a = atelier_avec_configuration(d.path(), model, |m| {
        m["embeddings"] = json!({"model":"fixture","dimensions":8});
        m["workspace"]["sandbox"]["network"] = json!(false);
    });
    assert!(!a.host.with_backend(&a.h, |b| b.prepared().manifest.entities.contains_key("Scope")).unwrap(), "parent must have no code index");
    let session = a.host.open_session("fixture-attached-routing", None, Vec::new(), None);
    let alpha = petit_depot(&d.path().join("A"));
    let beta = petit_depot(&d.path().join("B"));
    let mut receipts = Vec::new();
    for (repo, marker, value) in [(&alpha, "route_alpha_marker", 11), (&beta, "route_beta_marker", 22)] {
        std::fs::write(repo.join("src/lib.rs"), format!("// private fixture\n\npub fn {marker}() -> u32 {{\n    {value}\n}}\n")).unwrap();
        git(repo, &["add", "src/lib.rs"]);
        git(repo, &["commit", "-q", "-m", "fixture marker"]);
        let receipt = a.appeler("attach_worktree", json!({"path":repo})).expect("attach only the private fixture");
        eprintln!("ATTACH {}: {receipt}", repo.display());
        let body = receipt["result"].as_str().expect("tool receipt is text");
        let identity: Value = serde_json::from_str(body.lines().find_map(|l| l.strip_prefix("Reçu : ")).expect("immediate actionable receipt")).unwrap();
        assert_eq!(identity["root"], repo.canonicalize().unwrap().to_str().unwrap());
        assert!(identity["context"]["target"]["id"].as_str().is_some_and(|s| !s.is_empty()));
        assert!(identity["index"].as_str().is_some_and(|s| !s.is_empty()));
        assert_eq!(identity["git"]["branch"], "essai");
        assert_eq!(identity["git"]["commit"].as_str().unwrap().len(), 40);
        assert!(identity["git"]["remote"].is_null(), "local git without remote is valid");
        receipts.push(identity);
        attendre_l_index(&a, repo);
        let repeated = a.appeler("attach_worktree", json!({"path":repo})).unwrap();
        let repeated: Value = serde_json::from_str(repeated["result"].as_str().unwrap().lines().find_map(|l| l.strip_prefix("Reçu : ")).unwrap()).unwrap();
        assert_eq!(repeated["context"], receipts.last().unwrap()["context"]);
        assert_eq!(repeated["label"], receipts.last().unwrap()["label"]);
        let m = a.host.racines_de_code().unwrap().manifest_for_tree(repo).unwrap().unwrap();
        let before = std::fs::read(&m).unwrap();
        let closed = a.host.close(Some(&session), &m);
        assert_eq!(closed["result"]["closed"], true, "fixture backend must close: {closed}");
        let reopened = a.appeler("attach_worktree", json!({"path":repo})).unwrap();
        let reopened: Value = serde_json::from_str(reopened["result"].as_str().unwrap().lines().find_map(|l| l.strip_prefix("Reçu : ")).unwrap()).unwrap();
        assert_eq!(reopened["context"], receipts.last().unwrap()["context"]);
        assert_eq!(reopened["label"], receipts.last().unwrap()["label"]);
        attendre_l_index(&a, repo);
        assert_eq!(std::fs::read(m).unwrap(), before, "reattach never rewrites an existing manifest");
    }
    assert_eq!(receipts[0]["label"], "rag3db-essai");
    assert_eq!(receipts[1]["label"], "rag3db-essai (1)");
    assert_ne!(receipts[0]["context"], receipts[1]["context"]);
    let task = a.host.ouvrir_une_tache(&a.h.id, "attached-routing").expect("real parent task opens");
    assert_eq!(task.parent, a.h.id);
    assert!(!task.workspace.as_ref().unwrap().racine.join("src/lib.rs").exists(), "the parent/task must not contain a fixture code copy");
    for repo in [&alpha, &beta] {
        let requested = a.host.atelier_demander(None, repo.to_str().unwrap(), "read", "private fixture content routing", Some(&task.id)).unwrap();
        let id = requested.ui[0]["id"].as_str().unwrap();
        a.host.decider_accord(id, true, "fixture user").unwrap();
    }
    let answer = a.host.chat_turn(&task.id, "List the attached targets. Search route_alpha_marker in A with its returned context, open its three lines, and refuse a foreign target.");
    let seen = observations.lock().unwrap().clone();
    eprintln!("TASK_RESULT {answer:?}\nOFFERED_AND_RETURNED {}", serde_json::to_string_pretty(&seen).unwrap());
    assert!(answer.is_ok(), "real task failed: {answer:?}");
    let tools = seen.first().and_then(|s| s["tools"].as_array()).expect("model actually called");
    for name in ["list_worktrees", "search_code", "read_file"] {
        assert!(tools.iter().any(|t| t["name"] == name), "missing offered tool {name}: {tools:?}");
    }
    let search_def = tools.iter().find(|t| t["name"] == "search_code").unwrap();
    assert!(search_def["parameters"]["properties"].get("context").is_some(), "offered search_code cannot name its target: {search_def}");
    let inventory = seen.iter().find(|s| s["tool"] == "list_worktrees").expect("inventory returned to the task");
    let inventory_text = text(inventory["content"].as_str().unwrap_or(""));
    let contexts: Vec<Value> = inventory_text.lines().filter_map(|line| line.split("contexte : ").nth(1))
        .map(|raw| serde_json::from_str(raw).expect("returned context is JSON")).collect();
    assert_eq!(contexts.len(), 2, "[check: two-distinct-attached-targets] both private repositories must really be attached: {inventory_text}");
    assert!(inventory_text.contains(alpha.to_str().unwrap()) && inventory_text.contains(beta.to_str().unwrap()), "both source paths must be discoverable: {inventory_text}");
    assert_ne!(contexts[0]["target"]["id"], contexts[1]["target"]["id"], "homonymous roots must not share a target identity");
    let selected = chosen.lock().unwrap().clone();
    assert_eq!(selected.len(), 2);
    let roots = a.host.racines_de_code().unwrap();
    let expected = a.host.hosted(&roots.manifest_for_tree(&alpha).unwrap().unwrap()).unwrap();
    assert_eq!(selected[0].0, receipts[0]["context"]);
    assert_eq!(selected[1].0, receipts[1]["context"]);
    let searches: Vec<_> = seen.iter().filter(|s| s["tool"] == "search_code").collect();
    assert_eq!(searches.len(), 3, "targeted and foreign searches both return: {seen:?}");
    let found = searches[0];
    let body = text(found["content"].as_str().unwrap_or(""));
    assert!(body.contains("route_alpha_marker") && body.contains("src/lib.rs"), "no indexed passage: {found}");
    assert!(!body.contains("route_beta_marker"), "foreign repository leaked: {found}");
    assert_eq!(found["metadata"]["invocation"]["target"]["id"], expected.id, "search receipt must name the actual target: {found}");
    assert!(!found["metadata"].to_string().contains("\"scan\""), "indexed mode fell back to a scan: {found}");
    let read = seen.iter().find(|s| s["tool"] == "read_file").expect("passage opened through an offered tool");
    let read_body = text(read["content"].as_str().unwrap_or(""));
    assert!(read_body.contains("route_alpha_marker") && read_body.contains("11") && !read_body.contains("route_beta_marker"), "wrong opened passage: {read}");
    let beta_found = searches[1];
    let beta_body = text(beta_found["content"].as_str().unwrap_or(""));
    assert!(beta_body.contains("route_beta_marker") && !beta_body.contains("route_alpha_marker"), "wrong B index: {beta_found}");
    assert_eq!(beta_found["metadata"]["invocation"]["target"]["id"], receipts[1]["context"]["target"]["id"]);
    let reads: Vec<_> = seen.iter().filter(|s| s["tool"] == "read_file").collect();
    assert_eq!(reads.len(), 2);
    let beta_read = text(reads[1]["content"].as_str().unwrap_or(""));
    assert!(beta_read.contains("route_beta_marker") && beta_read.contains("22") && !beta_read.contains("route_alpha_marker"));
    let refused = text(searches[2]["content"].as_str().unwrap_or(""));
    assert!(refused.contains("fixture-foreign-target") && (refused.contains("inconnu") || refused.contains("refus")), "foreign target not refused by name: {refused}");
    assert!(!refused.contains("pub fn"), "foreign refusal leaked indexed content");
}
