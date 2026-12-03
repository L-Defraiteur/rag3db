//! One-shot A17 recipe: same real IDE/tools and oracle for local doubles and explicit paid launch.
use super::*;
use super::campaign::{Campaign, Opening, MODEL, REAL_BASE};
use crate::daemon_host::navigateur::Navigateur;
use std::path::Path;

const GOAL: &str = "As a team, produce a sourced report in reports/dispatch.md answering which orders are ready on Wednesday. Conclude with the result in the task thread.";

fn clear_raw_llm(m:&mut Value) {
    if let Some(models)=m["models"].as_object_mut(){models.remove("llm");}else{m["models"]=json!({});}
}

fn role_source(role: &str) -> ModelSource {
    serde_json::from_value(json!({"access":"compatible","provider":"vertex","name":format!("demo-deepseek-{role}"),"model":MODEL,"default":role=="orchestrator","params":{"project":"lr-hub-472010","location":"global"},"reasoning":"medium","reasoning_param":"reasoning_effort","request_extras":[],"context_tokens":32768})).unwrap()
}
fn sse(content: &str, tool: Option<(&str,Value)>) -> fake_sse::Reply {
    let has_tool=tool.is_some();
    let delta=match tool {Some((name,args))=>json!({"content":content,"tool_calls":[{"index":0,"id":format!("call-{name}"),"type":"function","function":{"name":name,"arguments":args.to_string()}}]}),None=>json!({"content":content})};
    fake_sse::Reply::Sse{frames:vec![json!({"choices":[{"index":0,"delta":delta,"finish_reason":null}]}).to_string(),json!({"choices":[{"index":0,"delta":{},"finish_reason":if has_tool{"tool_calls"}else{"stop"}}]}).to_string(),json!({"choices":[],"usage":{"prompt_tokens":100,"completion_tokens":10}}).to_string()]}
}

#[test]
#[cfg_attr(not(feature="navigateur"),ignore="requires browser, a skip is not green")]
fn a17_real_recipe_is_complete_with_local_doubles() { attempt(false); }

#[test]
#[ignore="paid one-shot: explicit launch after local recipe and preflight, never a smoke test"]
fn first_deepseek_a17_attempt() {
    assert_eq!(std::env::var("RAG3WEAVER_A17_PAID").as_deref(),Ok("one-shot-0.10"));
    attempt(true);
}

fn attempt(paid: bool) {
    let binary=crate::daemon_host::navigateur::navigateur_ou_saut("a17-real-recipe").expect("browser required");
    let d=tempfile::tempdir().unwrap();
    let proof_dir=std::env::var_os("RAG3WEAVER_TEAM_PROOF").map(std::path::PathBuf::from).unwrap_or_else(||d.path().join("proof"));
    let proof_dir=if paid {proof_dir}else{proof_dir.join("local-real-recipe")};
    std::fs::create_dir_all(&proof_dir).unwrap();
    let film=Film::new(&proof_dir.join("guarded-film"),"A17 first real recipe");
    let gates=Factories::new(film.gate(),["orchestrator","analyste","auxiliary"].into_iter().map(|r|(r.to_string(),role_source(r))).collect());
    let local_root=fake_sse::FakeServer::start_sequence(vec![
        sse("Je confie la vérification à l'analyste.",Some(("ask_delivery_analyst",json!({})))),
        sse("",Some(("edit_file",json!({"path":"reports/dispatch.md","content":"# Wednesday deliveries\n\nA17 — ready on Wednesday. Source: notes/deliveries.csv.\n"})))),
        sse("A17 — ready on Wednesday. Source: notes/deliveries.csv. Rapport : reports/dispatch.md.",Some(("step_done",json!({"item":"","succeeded":true,"done":"A17 — notes/deliveries.csv ; reports/dispatch.md","remaining":""}))))]);
    let local_analyst=fake_sse::FakeServer::start_sequence(analyst_replies());
    let local_aux=fake_sse::FakeServer::start_sequence(vec![sse(r#"{"knows":1,"queries":[],"usages":""}"#,None)]);
    let ledger_base=if paid {std::path::PathBuf::from(REAL_BASE)}else{proof_dir.join("local-campaign")};
    let campaign=if paid {
        let declared=std::fs::read(std::env::var_os("RAG3WEAVER_BANC_OPENING").expect("opening path required")).unwrap();
        let sha=std::env::var("RAG3WEAVER_BANC_OPENING_SHA256").expect("opening digest required");
        assert_eq!(std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap().trim().to_lowercase(),"luciepc");
        Campaign::from_banc_declaration(&ledger_base,&declared,&sha).unwrap()
    } else {
        std::fs::create_dir_all(&ledger_base).unwrap();
        std::fs::write(ledger_base.join("prices.json"),json!({"currency":"USD","monthly_cap":0.1,"daily_cap":10,"free_private_hosts":false,"prices":{MODEL:[{"from":"2026-01-01","input":0.3,"cache_write":0.3,"cache_read":0.03,"output":1.2}]}}).to_string()).unwrap();
        Campaign::new(&ledger_base,Some(Opening{day:campaign::day(),upper_spent:0.,upper_held:0.,exclusive:true}))
    };
    let ledger=campaign.ledger();
    let state=campaign.state().unwrap();
    assert!(state["remaining"].as_f64().unwrap()>=0.1);
    let prices=crate::usage_ledger::Prices::load(&ledger.prices_path).unwrap();
    assert!(prices.monthly_cap<=0.1 && prices.monthly_cap>0.);
    std::fs::write(proof_dir.join("budget-before.json"),serde_json::to_vec_pretty(&state).unwrap()).unwrap();
    let root_url=local_root.url.clone();let analyst_url=local_analyst.url.clone();let aux_url=local_aux.url.clone();
    let provider:campaign::Vertex=if paid {campaign::vertex_from_env()} else {Arc::new(move |source,_,_,model| {
        let url=match source.name.as_deref().unwrap(){"demo-deepseek-orchestrator"=>&root_url,"demo-deepseek-analyste"=>&analyst_url,"demo-deepseek-auxiliary"=>&aux_url,_=>panic!("unexpected role")};
        Ok(crate::openai_llm::OpenAiLlm::new(url.clone(),model))
    })};
    let host_gates=gates.clone();let host_campaign=campaign.clone();
    let workshop=atelier_avec_hote(d.path(),Arc::new(|_|Err("raw chat forbidden".into())),|m|{clear_raw_llm(m);},move|h|host_gates.campaign_host(h,host_campaign,provider));
    let repository = petit_depot(&d.path().join("project"));
    std::fs::create_dir_all(repository.join("notes")).unwrap();
    std::fs::write(repository.join("notes/deliveries.csv"), CSV).unwrap();
    for args in [
        vec!["add", "notes/deliveries.csv"],
        vec!["commit", "-qm", "add synthetic deliveries"],
    ] {
        assert!(std::process::Command::new("git")
            .arg("-C")
            .arg(&repository)
            .args(args)
            .status()
            .unwrap()
            .success());
    }
    workshop
        .appeler("attach_worktree", json!({"path": repository}))
        .unwrap();
    attendre_l_index(&workshop, &repository);
    // Declare the team's tool on the owned test backend, then reopen it. The IDE
    // must use its ordinary declared-tool route, not an unoffered meta-tool.
    let roots = workshop.host.racines_de_code().unwrap();
    let name = crate::code_tree::name_of_tree(&repository.canonicalize().unwrap()).unwrap();
    let manifest = roots.manifest(&name).canonicalize().unwrap();
    let session = workshop.host.ide_session();
    let closed = workshop.host.close(Some(&session), &manifest);
    assert_eq!(closed["ok"], json!(true), "private backend close: {closed}");
    let mut declared: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    clear_raw_llm(&mut declared);
    declared["teammate"]["max_output_tokens"]=json!(4096);
    declared["teammate"]["delegation"] = json!({"max_depth":1,"max_usd":0.1,"timeout_s":120});
    declared["tools"]["ask_delivery_analyst"] = json!({
        "graph": "ask_delivery_analyst.mmd", "description": "Ask the read-only delivery analyst to check Wednesday's source.",
        "policy": {"call_models": true, "read_files": true}
    });
    std::fs::write(
        manifest.parent().unwrap().join("ask_delivery_analyst.mmd"),
        include_str!("../../tests/fixtures/team-dispatch/ask_delivery_analyst.mmd").replace(
            "\"max_usd\": 0.05",
            "\"max_usd\": 0.05",
        ),
    )
    .unwrap();
    std::fs::write(&manifest, serde_json::to_vec_pretty(&declared).unwrap()).unwrap();
    // code_tree registers its declarations as a Git repository. The task starts
    // from its committed state, so this fixture must be part of that state.
    for args in [
        vec!["add", "backend.json", "ask_delivery_analyst.mmd"],
        vec![
            "-c",
            "user.name=Personne Test",
            "-c",
            "user.email=personne@example.org",
            "commit",
            "-qm",
            "declare the synthetic delivery analyst",
        ],
    ] {
        assert!(std::process::Command::new("git")
            .arg("-C")
            .arg(manifest.parent().unwrap())
            .args(args)
            .status()
            .unwrap()
            .success());
    }
    let config = workshop
        .host
        .racines_de_code()
        .unwrap()
        .config
        .join("templates");
    std::fs::create_dir_all(config.join("models")).unwrap();
    std::fs::create_dir_all(config.join("dataflow")).unwrap();
    std::fs::write(
        config.join("models/roles.json"),
        json!({"roles":{"large":["demo-deepseek-orchestrator"],"delivery-analyst":["demo-deepseek-analyste"],"small":["demo-deepseek-auxiliary"],"vision":["demo-deepseek-auxiliary"]}}).to_string(),
    )
    .unwrap();
    std::fs::write(
        config.join("models/catalog.json"),
        json!({"models":[role_source("orchestrator"),role_source("analyste"),role_source("auxiliary")]}).to_string(),
    )
    .unwrap();
    let mut agents: Value =
        serde_json::from_str(include_str!("../../templates/dataflow/agents.json")).unwrap();
    agents["agents"]["analyste"] = json!({"adapter": "teammate", "role": "delivery-analyst", "instruction": ANALYST,
        "tools": ["read_file"], "reports_usage": true, "resume_session": false, "streams_events": false, "delegates_writes": false});
    std::fs::write(config.join("dataflow/agents.json"), agents.to_string()).unwrap();

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || {
        crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".to_string()))
    });
    let mut n=Navigateur::lancer(&binary);let _=n.end_the_film();n.set_capture_viewport(1920,1080);n.start_filming(film);
    let set = |n: &mut Navigateur, selector: &str, value: &str| {
        n.evaluer(&format!("(() => {{ const e = document.querySelector({}); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(e, {}); e.dispatchEvent(new Event('input', {{bubbles:true}})); return true; }})()", serde_json::to_string(selector).unwrap(), serde_json::to_string(value).unwrap()));
    };
    n.aller(
        &format!("{base}/ide/entrer?jeton=j"),
        "!!document.querySelector('[data-new-project]')",
    );
    n.cliquer("[data-new-project]");
    n.attendre(
        "!!document.querySelector('[data-new-project-dialog] input')",
        "project dialog",
    );
    set(&mut n, "[data-new-project-dialog] input", "Delivery team");
    n.cliquer("[data-new-project-dialog] [data-create-project]");
    n.attendre(
        "!!document.querySelector('[data-project=\"Delivery team\"] [data-add-repo]')",
        "created project",
    );
    n.cliquer("[data-project=\"Delivery team\"] [data-add-repo]");
    n.attendre(
        "!!document.querySelector('[data-add-repo-dialog] [data-plug]')",
        "repository choice",
    );
    n.cliquer("[data-add-repo-dialog] [data-plug]");
    n.attendre(
        "!!document.querySelector('[data-project=\"Delivery team\"] [data-repo]')",
        "attached repository",
    );
    n.cliquer("[data-project=\"Delivery team\"] > button");
    n.attendre(
        "(document.querySelector('[data-board-scope]')?.innerText ?? '').includes('Delivery team')",
        "project scope",
    );
    // Reopening the declared backend can schedule vector-debt indexing. A task
    // snapshot must wait for that owned index to become quiescent.
    attendre_l_index(&workshop, &repository);
    let resolved = verify_role_bindings(&workshop, &manifest, &gates).unwrap();
    let binding_paths = [
        manifest.clone(),
        config.join("models/roles.json"),
        config.join("models/catalog.json"),
        config.join("dataflow/agents.json"),
    ];
    let bindings_before: Vec<_> = binding_paths
        .iter()
        .map(|p| {
            blake3::hash(&std::fs::read(p).unwrap())
                .to_hex()
                .to_string()
        })
        .collect();
    n.prepare_model_capture(Path::new("ffmpeg")).expect("capture ready before all provider calls");
    let capture_dir=std::fs::read_dir(proof_dir.join("guarded-film")).unwrap().flatten().find(|e|e.path().is_dir()).unwrap().path();
    verify_hd_file(&capture_dir.join("000000.jpg"),&proof_dir.join("first-image-probe.json"));
    let launch=std::time::SystemTime::now();
    std::fs::write(proof_dir.join("preflight.json"),serde_json::to_vec_pretty(&json!({"paid":paid,"goal":GOAL,"hypothesis":"autonomous delegation and useful return, then observable A17","model":MODEL,"location":"global","max_attempt_usd":0.1,"resolved_roles":resolved,"base":base,"capture_ready":true,"bindings":bindings_before})).unwrap()).unwrap();
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        set(&mut n,"[data-ask]",GOAL);hold_frame(&mut n,3);
        if paid {
            let marker=std::fs::OpenOptions::new().create_new(true).write(true).open(ledger_base.join("a17-first-launch.json")).expect("one-shot marker already exists: diagnose before any paid retry");
            serde_json::to_writer_pretty(marker,&json!({"day":campaign::day(),"proof":proof_dir,"cap_usd":0.1,"model":MODEL})).unwrap();
        }
        n.cliquer("[data-launch]");
        let card="[...document.querySelectorAll('#board [data-card-kind=\"task\"]')].find(c=>(c.querySelector('[data-card-title]')?.textContent??'').includes('As a team'))";
        n.attendre(&format!("!!({card})?.querySelector('[data-thread-link]')"),"actual task link");
        n.evaluer(&format!("({card}).querySelector('[data-thread-link]').setAttribute('data-a17-thread','');true"));n.cliquer("[data-a17-thread]");
        n.attendre("!!document.querySelector('[data-verbosity-choice=verbose]')","thread");n.cliquer("[data-verbosity-choice=verbose]");
        let deadline=std::time::Instant::now()+std::time::Duration::from_secs(180);
        loop {
            n.evaluer("(() => {const e=document.querySelector('[data-tool=ask_delivery_analyst]');if(e){e.open=true;e.scrollIntoView({block:'center'});}return true;})()");
            n.film_checkpoint().unwrap();
            if n.evaluer("!!document.querySelector('[data-conclusion]')")==json!(true){break;}
            assert!(std::time::Instant::now()<deadline,"attempt deadline reached, no automatic retry");
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
        hold_frame(&mut n,5);
        let visible=n.evaluer("({path:location.pathname,text:document.querySelector('[data-task-thread]').innerText,child_return:document.querySelector('[data-tool=ask_delivery_analyst] pre:last-of-type')?.textContent})");
        let uri=visible["path"].as_str().unwrap();let parts:Vec<_>=uri.split('/').filter(|p|!p.is_empty()).collect();let at=parts.iter().position(|p|*p=="taches").unwrap();
        let task=workshop.host.tache(parts[at-1],parts[at+1]).unwrap();
        let root=task.workspace.as_ref().map(|w|w.racine.clone()).unwrap_or(task.arbre.clone());
        let output=std::fs::read_to_string(root.join("reports/dispatch.md")).unwrap_or_default();
        let journals:Vec<_>=workshop.host.journal_des_runs().runs_de(&task.id).iter().filter_map(|run|workshop.host.journal_des_runs().lire(&task.id,run)).collect();
        let (lines,bad)=ledger.lines(&campaign::day()[..7]);
        let trace=json!({"paid":paid,"goal":GOAL,"ui":visible,"output":output,"journals":journals,"billing":{"lines":lines,"bad":bad,"report":ledger.report(&campaign::day()[..7],&campaign::day())},"factory_events":gates.events.lock().unwrap().clone(),"elapsed_s":launch.elapsed().unwrap().as_secs_f64()});
        std::fs::write(proof_dir.join("trace.json"),serde_json::to_vec_pretty(&trace).unwrap()).unwrap();
        assert!(output.contains("A17")&&output.contains("notes/deliveries.csv")&&!output.contains("B04")&&!output.contains("C21"),"A17 oracle failed; judge does not grant product success");
        assert!(visible["text"].as_str().unwrap().contains("A17"),"result must be visible");
        assert!(lines.iter().any(|l|l.kind=="settle"&&l.caller.agent=="analyste"&&!l.ancestor_runs.is_empty()),"two-agent cooperation required");
        let child:Value=serde_json::from_str(visible["child_return"].as_str().expect("actual delegated tool return missing")).expect("delegated return JSON");
        assert_eq!(child["result"]["status"]["state"],"finished");
        assert!(child["result"]["trace"].as_array().unwrap().iter().any(|e|e["tool"]=="read_file" && e["outcome"]=="ok" && e["target"].as_str().is_some_and(|t|t.contains("notes/deliveries.csv"))),"child source read must be effective, not a judge assumption");
        assert!(bad.is_empty());
        for (file,seconds) in [("notes/deliveries.csv",5),("reports/dispatch.md",8)] {
            n.aller(&format!("{base}/ide/code/{}/fichier/{file}",parts[at-1]),"!!document.querySelector('#L1')");hold_frame(&mut n,seconds);
        }
    }));
    n.film_checkpoint().ok();
    let movie_result=n.end_the_film().unwrap();
    let day=campaign::day();
    std::fs::write(proof_dir.join("budget-after.json"),serde_json::to_vec_pretty(&ledger.report(&day[..7],&day)).unwrap()).unwrap();
    std::fs::write(proof_dir.join("attempt-result.json"),serde_json::to_vec_pretty(&json!({"oracle_passed":result.is_ok(),"paid":paid,"film":movie_result.as_ref().map(|p|p.to_string_lossy().to_string()).map_err(|e|e.to_string()),"retry":false})).unwrap()).unwrap();
    assert_eq!(crate::daemon_host::tests::demander("POST",&format!("{base}/arret"),Some("j")).0,200);thread.join().unwrap();
    let mut archived=Vec::new();
    for entry in std::fs::read_dir(workshop.host.journal_des_runs().racine()).into_iter().flatten().flatten() {
        if entry.path().is_dir() {let backend=entry.file_name().to_string_lossy().to_string();for run in workshop.host.journal_des_runs().runs_de(&backend) {archived.push(json!({"backend":backend,"run":run,"value":workshop.host.journal_des_runs().lire(&backend,&run)}));}}
    }
    std::fs::write(proof_dir.join("journals-after-stop.json"),serde_json::to_vec_pretty(&archived).unwrap()).unwrap();
    drop(n);
    let movie=movie_result.expect("film retained even on failure");
    verify_hd_file(&movie,&proof_dir.join("export-probe.json"));
    if let Err(e)=result {std::panic::resume_unwind(e);}
}
