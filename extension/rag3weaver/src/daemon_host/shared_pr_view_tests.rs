//! First link of a shared-PR-view review: native catalogue, not a privileged host-side shortcut.
use super::atelier_fichiers::tests::{atelier_avec_configuration,attendre_l_index,git,petit_depot};
use super::chat::ChatModel;
use crate::llm::{CallbackLlm,Llm,MockLlm};
use serde_json::{json,Value};
use std::{path::Path,sync::{Arc,Mutex},sync::atomic::{AtomicUsize,AtomicBool,Ordering},time::Duration};
fn git_text(root:&Path,args:&[&str])->String {
    let o=std::process::Command::new("git").arg("-C").arg(root).args(args).output().unwrap();assert!(o.status.success());String::from_utf8(o.stdout).unwrap().trim().into()
}
fn save(e:&Value){let p=std::env::var("RECHERCHE_PR_VIEW_EVIDENCE").unwrap();let p=if e["probe"]=="diff"{format!("{p}.diff.json")}else{p};std::fs::write(p,serde_json::to_vec_pretty(e).unwrap()).unwrap();eprintln!("SHARED_PR_VIEW_OBSERVED {e}");}
/// **B's ideal path, declared beside the test** (`tests/agent-paths/<test>.json`): the scripted B plays its steps, one
/// call a model turn, from the current user message on; it stops at the first refusal. `{"$discovered": "views"}` is the
/// one non-backend view the previous `views` call of the turn returned: B names what it found, never what the test knows.
fn ideal() -> Value {
    let p=Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/agent-paths/a_parent_agent_discovers_an_existing_authorized_pr_view_before_diff_search.json");
    serde_json::from_slice(&std::fs::read(&p).unwrap_or_else(|e|panic!("{}: {e}",p.display()))).unwrap()
}
fn the_path()->Vec<(String,Value)> {
    ideal()["steps"].as_array().unwrap().iter().filter(|s|s["phase"]!="answer").map(|s|(s["tool"].as_str().unwrap().to_string(),s["args"].clone())).collect()
}
fn discovered(results:&[Value])->Value {
    let views=results.iter().rev().find(|r|r["tool_name"]=="views").and_then(|r|r["content"].as_str()).and_then(|c|serde_json::from_str::<Value>(c).ok()).unwrap_or(Value::Null);
    let found:Vec<&Value>=views["views"].as_array().into_iter().flatten().filter(|v|v["name"]!="backend").map(|v|&v["name"]).collect();
    if found.len()==1 {found[0].clone()} else {Value::Null}
}
fn bind(v:&Value,results:&[Value])->Value {
    match v {
        Value::Object(m) if m.len()==1 && m.get("$discovered")==Some(&json!("views")) => discovered(results),
        Value::Object(m) => Value::Object(m.iter().map(|(k,v)|(k.clone(),bind(v,results))).collect()),
        Value::Array(a) => Value::Array(a.iter().map(|x|bind(x,results)).collect()),
        other => other.clone(),
    }
}
fn current_results(turns:&Value)->Vec<Value> {
    let t=turns.as_array().unwrap();let start=t.iter().rposition(|x|x["role"]=="user").unwrap_or(0);
    t[start..].iter().filter(|x|x["role"]=="tool").cloned().collect()
}
/// The numbered line `n` of a read_file output, as the model reads it.
fn numbered_line(output:&str,n:usize)->Option<String> {
    output.lines().find_map(|l|{let t=l.trim_start();let digits:String=t.chars().take_while(|c|c.is_ascii_digit()).collect();
        if digits.is_empty()||digits.parse::<usize>().ok()!=Some(n){return None;}
        // The separator after the number: a tab, or `|`, `│`, `:` with the one space that follows it (`00007| text`).
        let rest=&t[digits.len()..];let rest=rest.trim_start_matches(' ');
        let rest=rest.strip_prefix('\t').or_else(||rest.strip_prefix(['|','│',':']).map(|r|r.strip_prefix(' ').unwrap_or(r))).unwrap_or(rest);Some(rest.to_string())})
}
// Only results paired with views calls AFTER the latest user message belong to this measured turn.
fn current_views_receipts(observations:&[Value])->Vec<Value> {current_receipts(observations,"views")}
fn current_receipts(observations:&[Value],tool:&str)->Vec<Value> {
    observations.iter().flat_map(|o| {
        let turns=o["turns"].as_array().unwrap();
        let start=turns.iter().rposition(|t|t["role"]=="user").expect("current user turn");
        let current=&turns[start..];
        let calls:Vec<&str>=current.iter().filter(|t|t["role"]=="assistant").flat_map(|t|t["tool_calls"].as_array().into_iter().flatten()).filter(|c|c["name"]==tool).filter_map(|c|c["id"].as_str()).collect();
        current.iter().filter(|t|t["role"]=="tool"&&t["tool_name"]==tool&&t["tool_call_id"].as_str().is_some_and(|id|calls.contains(&id))).cloned().collect::<Vec<_>>()
    }).collect()
}
/// Whether a tool's parameters take two explicit revisions or a diff restriction, at any depth.
fn takes_revisions(schema:&Value)->bool {
    match schema {
        Value::Object(m)=>m.get("properties").and_then(|p|p.as_object()).is_some_and(|p|p.keys().any(|k|["base","head","revisions","diff","changed_lines","since"].contains(&k.as_str())))||m.values().any(takes_revisions),
        Value::Array(a)=>a.iter().any(takes_revisions),
        _=>false,
    }
}
/// The head lines a `--unified=0` patch adds or changes.
fn changed_head_lines(patch:&str)->Vec<usize> {
    patch.lines().filter_map(|l|l.strip_prefix("@@ ")).filter_map(|h|h.split(' ').find(|p|p.starts_with('+'))).flat_map(|p|{
        let mut it=p[1..].split(',');let start:usize=it.next().unwrap().parse().unwrap();let count:usize=it.next().map_or(1,|c|c.parse().unwrap());start..start+count
    }).collect()
}
#[test]
fn a_parent_agent_discovers_an_existing_authorized_pr_view_before_diff_search() { shared_pr_review(false) }
/// Third link: B's search limited to the lines changed between base and A's head must give the changed line only,
/// never the out-of-diff line holding the same term — by a restriction the product offers, not a filter after top-k.
#[test]
fn a_parent_agent_restricts_a_search_to_the_lines_changed_between_base_and_head() { shared_pr_review(true) }
fn shared_pr_review(diff_probe:bool) {
    let d=tempfile::tempdir().unwrap();let seen=Arc::new(Mutex::new(Vec::<Value>::new()));let phase=Arc::new(AtomicUsize::new(0));let observing_b=Arc::new(AtomicBool::new(false));
    let model:ChatModel={let (seen,phase,observing_b)=(seen.clone(),phase.clone(),observing_b.clone());Arc::new(move |_|->Result<Arc<dyn Llm>,String>{
        let(seen,phase,observing_b)=(seen.clone(),phase.clone(),observing_b.clone());Ok(Arc::new(CallbackLlm::new("shared-pr-fixture",32768,move|turns,opts,sink|{
            if !observing_b.load(Ordering::SeqCst) { return MockLlm::new("Synthetic setup only, no provider.").generate(turns,opts,sink); }
            seen.lock().unwrap().push(json!({"tools":opts.tools.iter().map(|t|json!({"name":t.name,"description":t.description,"parameters":t.parameters})).collect::<Vec<_>>(),"turns":turns}));
            // Never fabricate a tool which is not offered, nor inject A's opaque view into the request: B plays its declared
            // path, binding only what its own previous calls returned.
            phase.fetch_add(1,Ordering::SeqCst);
            let results=current_results(&serde_json::to_value(turns).unwrap());let path=the_path();let n=results.len();
            let refused=results.iter().any(|r|r["content"].as_str().map_or(true,|c|c.contains("\"ok\":false")||c.starts_with("Error")||c.contains("unknown tool")));
            if n<path.len() && !refused && opts.tools.iter().any(|t|t.name==path[n].0) {
                MockLlm::new("").with_tool_calls(vec![(path[n].0.clone(),bind(&path[n].1,&results).to_string())]).generate(turns,opts,sink)
            }else{MockLlm::new("Je conserve l'incertitude sur le catalogue des vues ; aucune recherche ni nouvel arbre.").generate(turns,opts,sink)}
        })))})};
    let a=atelier_avec_configuration(d.path(),model,|m|{m["embeddings"]=json!({"model":"fixture","dimensions":8});m["models"]=json!({});m["workspace"]["sandbox"]["network"]=json!(false);});
    let repo=petit_depot(&d.path().join("project-member"));
    let base_text="pub fn outside_diff() -> u32 {\n    let common_review_marker = 1;\n    common_review_marker\n}\n\npub fn inside_diff() -> u32 {\n    0\n}\n";
    std::fs::write(repo.join("src/lib.rs"),base_text).unwrap();git(&repo,&["add","src/lib.rs"]);git(&repo,&["commit","-q","-m","fixture base"]);let base=git_text(&repo,&["rev-parse","HEAD"]);
    git(&repo,&["checkout","-q","-b","fixture-pr"]);std::fs::write(repo.join("src/lib.rs"),base_text.replace("    0\n","    let common_review_marker = 2;\n    common_review_marker\n")).unwrap();git(&repo,&["add","src/lib.rs"]);git(&repo,&["commit","-q","-m","fixture PR"]);let head=git_text(&repo,&["rev-parse","HEAD"]);
    let patch=git_text(&repo,&["diff","--unified=0",&base,&head,"--","src/lib.rs"]);
    let templates=d.path().join("fixture-source/templates");std::fs::create_dir_all(templates.parent().unwrap()).unwrap();crate::code_tree::copy(&crate::builtin_templates::root().unwrap(),&templates,false).unwrap();
    let source=templates.join("backends/code/backend.json");let mut m:Value=serde_json::from_slice(&std::fs::read(&source).unwrap()).unwrap();m["embeddings"]=json!({"model":"fixture","dimensions":8});m["models"]=json!({});m["watches"]=json!({});std::fs::write(&source,serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let roots=a.host.racines_de_code().unwrap();let reg=crate::code_tree::add_files(&roots,&repo,source.to_str().unwrap(),None).unwrap();let manifest=reg.manifest;
    let prepared=crate::backend::PreparedBackend::load(&manifest).expect("registered synthetic code manifest must validate before attach");
    assert_eq!(prepared.workspace_root().unwrap().canonicalize().unwrap(),repo.canonicalize().unwrap(),"registered manifest must resolve the actual canonical repository");
    a.appeler("attach_worktree",json!({"path":repo})).unwrap();attendre_l_index(&a,&repo);
    let space=d.path().join("session-space");let owner_a=format!("pr-a-{}",std::process::id());let owner_b=format!("pr-b-{}",std::process::id());std::fs::create_dir_all(space.join(&owner_a)).unwrap();std::fs::create_dir_all(space.join(&owner_b)).unwrap();let table=d.path().join("session-table.json");
    std::fs::write(&table,json!({owner_a.clone():owner_a,owner_b.clone():owner_b}).to_string()).unwrap();a.host.set_espace(space,table);a.host.set_vues_dir(d.path().join("session-views"));a.host.set_views_target_root(Some(d.path().join("view-targets")));
    let session=|owner:&str|{let(_,v)=a.host.handle("POST","/session",None,json!({"client":"synthetic review","claude":{"session_id":owner,"name":owner}}).to_string().as_bytes());v["session"].as_str().unwrap().to_string()};
    let sa=session(&owner_a);let sb=session(&owner_b);assert_ne!(sa,sb);
    let view=a.host.open_view(Some(&sa),&manifest,"pr-review",Some(&owner_a));let mut e=json!({"probe":if diff_probe{"diff"}else{"read"},"stage":"A_view_setup","base":base,"head":head,"patch":patch,"A_view":view});save(&e);assert_eq!(view["ok"],true,"A must already have a valid PR view: {view}");
    let ready=a.host.attendre_l_ecriture_des_vues(Duration::from_secs(120));e["A_ready"]=json!(ready);save(&e);assert!(ready);
    let layer=view["layer"].as_str().unwrap().to_string();let path=view["path"].as_str().unwrap().to_string();assert_eq!(git_text(Path::new(&path),&["rev-parse","HEAD"]),head);
    let before=git_text(&repo,&["worktree","list","--porcelain"]);
    std::fs::write(roots.config.join("projects.json"),json!({"projects":[{"id":"shared-pr-fixture","name":"Synthetic review project","repos":[a.racine,repo],"backends":[manifest]}]}).to_string()).unwrap();
    let b=a.host.ouvrir_une_tache(&a.h.id,"review-b").unwrap();a.host.set_task_project(&a.h.id,"review-b","shared-pr-fixture").unwrap();a.host.donner_les_vues(&a.h.id,"review-b",&sb,vec!["backend".into(),layer.clone()],Some("backend".into())).unwrap();
    a.host.attribuer_source_de_vue(&a.h.id,"review-b",&sa,view["name"].as_str().unwrap()).unwrap();
    let mut preparation_states=Vec::new();
    for root in [repo.as_path(),Path::new(&path)] {
        let requested=a.host.atelier_demander(None,root.to_str().unwrap(),"read","owner-authorized synthetic PR review",Some(&b.id)).unwrap();
        let granted=a.host.decider_accord(requested.ui[0]["id"].as_str().unwrap(),true,"synthetic owner").unwrap();
        assert_eq!(granted["relance"],true,"fixture must await the actual automatic preparation turn");
        let expected=format!("(carte d'accord) L'accès en lecture à `{}` est accordé : réessaie.",root.display());
        let start=std::time::Instant::now();
        loop {
            let state=a.host.chat_state(&b.id).unwrap();
            let delivered=state["turns"].as_array().unwrap().iter().any(|t|t["role"]=="user"&&t["content"]==expected);
            if delivered && state["run"].is_null() {preparation_states.push(state);break;}
            assert!(start.elapsed()<Duration::from_secs(30),"preparation turn not finished for {expected}: {state}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    e["B_completed_preparation_turns"]=json!(preparation_states);save(&e);
    let host_catalogue=a.host.views(Some(&sb),&manifest);e["B_host_catalogue_control"]=host_catalogue.clone();e["stage"]=json!("B_authorized_before_native_catalogue");save(&e);
    assert_eq!(host_catalogue["ok"],true);let known=host_catalogue["views"].as_array().unwrap().iter().any(|v|v["name"]==json!(layer)||v["name"]==view["name"]||v["name"]==json!(format!("worktree:{path}")));assert!(known,"existing view must be visible to the authorized host API before judging native exposure");
    observing_b.store(true,Ordering::SeqCst);
    let answer=a.host.chat_turn(&b.id,"Depuis la racine du projet, retrouve la vue de PR déjà préparée par A, sans créer de worktree, et lis par elle la ligne 7 de src/lib.rs telle que A l'a modifiée. Commence par les vues réellement accessibles ; ne cherche pas encore dans les fichiers.");
    let offered=seen.lock().unwrap().clone();let after=git_text(&repo,&["worktree","list","--porcelain"]);e["stage"]=json!("native_B_catalogue_before_assertion");e["observations"]=json!(offered);e["B_turn"]=json!(format!("{answer:?}"));e["worktrees_before"]=json!(before);e["worktrees_after"]=json!(after);e["MCP_views_definitions_control"]=json!(crate::daemon_client::outils_des_vues());save(&e);
    assert!(answer.is_ok());assert_eq!(before,after,"B must not recreate A's PR worktree");
    let tools=offered.first().unwrap()["tools"].as_array().unwrap();assert!(tools.iter().any(|t|t["name"]=="views"),"[first link: native view catalogue] existing MCP views primitive is not offered to the parent agent; HTTP control is not agent access");
    let received=current_views_receipts(&offered);
    let returned=received.iter().find_map(|t|t["content"].as_str().and_then(|text|serde_json::from_str::<Value>(text).ok())).unwrap_or(Value::Null);
    e["B_actual_views_receipts"]=json!(received);e["B_actual_views_result"]=returned.clone();e["B_scope_after"]=json!(a.host.vues_de(&b.id));save(&e);
    assert!(!received.is_empty(),"catalogue alone is not model invocation");
    assert_eq!(returned["ok"],true,"actual native call must retain session controls: {returned}");
    assert!(returned["views"].as_array().is_some_and(|v|v.iter().any(|r|r["name"]==json!(layer)||r["name"]==view["name"])),"actual B invocation must return the expected authorized reference, not a prompt injection: {returned}");
    assert!(returned["views"].as_array().unwrap().iter().all(|v|v["name"]=="backend"||v["name"]==json!(layer)),"outside B assigned views: {returned}");
    assert_eq!(a.host.vues_de(&b.id),Some((vec!["backend".into(),layer.clone()],"backend".into())),"no selection or rights changed");
    // Third link before the read: its catalogue verdict must not hang on the second link's outcome.
    if diff_probe {
        let head_text=base_text.replace("    0\n","    let common_review_marker = 2;\n    common_review_marker\n");
        let changed=changed_head_lines(&patch);
        let outside:Vec<usize>=head_text.lines().enumerate().filter(|(i,l)|l.contains("common_review_marker")&&!changed.contains(&(i+1))).map(|(i,_)|i+1).collect();
        let inside:Vec<usize>=head_text.lines().enumerate().filter(|(i,l)|l.contains("common_review_marker")&&changed.contains(&(i+1))).map(|(i,_)|i+1).collect();
        let restricting:Vec<Value>=tools.iter().filter(|t|takes_revisions(&t["parameters"])).map(|t|t["name"].clone()).collect();
        e["stage"]=json!("B_diff_restricted_search");e["diff_changed_head_lines"]=json!(changed);e["marker_lines_inside_diff"]=json!(inside);e["marker_lines_outside_diff"]=json!(outside);
        e["B_offered_tools"]=json!(tools.iter().map(|t|t["name"].clone()).collect::<Vec<_>>());e["B_diff_restricting_tools"]=json!(restricting);save(&e);
        assert!(!inside.is_empty()&&!outside.is_empty(),"the fixture must hold the term inside and outside the diff: {changed:?}");
        assert!(!restricting.is_empty(),"[third link] no tool offered to B restricts a search to the lines changed between two explicit revisions (base {base}, head {head}); the term is on head lines {inside:?} (changed) and {outside:?} (outside the diff), and no diff restriction may be invented nor applied after top-k");
        // The diff-restricted search step of B's ideal path is declared once the product offers it.
        return;
    }
    // Second link: B reads, through the view it discovered, a line A changed in its PR (head text, not base text).
    let reads=current_receipts(&offered,"read_file");
    let read_calls:Vec<Value>=offered.iter().flat_map(|o|o["turns"].as_array().unwrap().iter().filter(|t|t["role"]=="assistant").flat_map(|t|t["tool_calls"].as_array().into_iter().flatten()).filter(|c|c["name"]=="read_file").cloned().collect::<Vec<_>>()).collect();
    let read_output=reads.last().and_then(|t|t["content"].as_str()).unwrap_or_default().to_string();
    let read_args=reads.last().and_then(|t|read_calls.iter().find(|c|c["id"]==t["tool_call_id"])).and_then(|c|c["arguments"].as_str().and_then(|a|serde_json::from_str::<Value>(a).ok())).unwrap_or(Value::Null);
    let worktrees_after_read=git_text(&repo,&["worktree","list","--porcelain"]);
    e["B_read_receipts"]=json!(reads);e["B_read_arguments"]=read_args.clone();e["B_read_line_7"]=json!(numbered_line(&read_output,7));e["B_scope_after_read"]=json!(a.host.vues_de(&b.id));e["worktrees_after_read"]=json!(worktrees_after_read);save(&e);
    assert!(tools.iter().any(|t|t["name"]=="read_file"&&t["parameters"]["properties"]["view"].is_object()),"[second link] read_file with a view is not offered to B");
    assert!(!reads.is_empty(),"[second link] B never read through the discovered view: {offered:?}");
    assert_eq!(read_args["path"],"src/lib.rs","the path read");
    assert!(read_args["view"]["layer"]==returned["views"].as_array().unwrap().iter().find(|v|v["name"]!="backend").unwrap()["name"],"B reads by the view views returned: {read_args}");
    assert!(!read_output.contains("`view`"),"the read through the discovered view must be neither refused nor replayed without it: {read_output}");
    assert_eq!(numbered_line(&read_output,7).as_deref(),Some("    let common_review_marker = 2;"),"line 7 of src/lib.rs must be A's head text, not base `    0`: {read_output}");
    assert_eq!(before,worktrees_after_read,"reading must not create a worktree");
    assert_eq!(a.host.vues_de(&b.id),Some((vec!["backend".into(),layer.clone()],"backend".into())),"B's active selection unchanged by the read");
    // Discriminant: a legacy assignment without source must not guess A's backend.
    { let mut tasks=a.host.taches.lock().unwrap();let task=tasks.get_mut(&b.manifest).unwrap();
      let mut legacy=serde_json::to_value(&*task).unwrap();legacy.as_object_mut().unwrap().remove("sources_de_vues");
      *task=serde_json::from_value(legacy).unwrap(); }
    phase.store(0,Ordering::SeqCst);seen.lock().unwrap().clear();
    let denied=a.host.chat_turn(&b.id,"Liste uniquement les vues accessibles, sans ouvrir de cible ni chercher dans les fichiers.");
    let denied_observations=seen.lock().unwrap().clone();
    let denied_receipts=current_views_receipts(&denied_observations);
    let denied_result=denied_receipts.iter().find_map(|t|t["content"].as_str().and_then(|s|serde_json::from_str::<Value>(s).ok())).unwrap_or(Value::Null);
    e["B_without_source_receipts"]=json!(denied_receipts);
    e["B_without_source_turn"]=json!(format!("{denied:?}"));e["B_without_source_observations"]=json!(denied_observations);e["B_without_source_result"]=denied_result.clone();save(&e);
    assert!(denied.is_ok());assert_eq!(denied_result["ok"],false,"missing source must not become a guessed catalogue");
    assert!(denied_result["error"].as_str().is_some_and(|s|s.contains("source")),"explicit source refusal required: {denied_result}");
    assert_eq!(a.host.vues_de(&b.id),Some((vec!["backend".into(),layer.clone()],"backend".into())));
    assert_eq!(before,git_text(&repo,&["worktree","list","--porcelain"]));
    // View reuse, content search and exact diff-line restriction remain downstream.
}
