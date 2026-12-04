//! One productive, explicitly armed concession attempt. No raw scripted factory can reach this path.
use super::concession_ide_tests::{hold, resolve_live_catalogue_backends, save, verify_visible_sources, ReadingTime};
use super::hive_demo_path_tests::two_agent_ide_tests::{campaign, factories::Factories};
use super::navigateur::{film::Film, navigateur_ou_saut, Navigateur};
use super::teammate_tests::concession_two_agents as dealer;
use crate::llm::{GenOptions, Llm, StringSink};
use crate::model_source::ModelSource;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, atomic::{AtomicUsize, Ordering}};
use std::time::{Duration, Instant};

const ORIGINAL:&str = "Fais-moi un catalogue où je peux filtrer les voitures par prix et ouvrir leur fiche";
const SEARCH_NEED:&str = "Je veux aussi pouvoir décrire la voiture que je cherche et retrouver les annonces correspondantes.";
const OPENING:&str = "/home/lucied/.cache/rag3weaver-build/banc-a17-vertex-20261203-02-fcf3a332a3/banc-opening.json";

fn source(role:&str)->ModelSource {
    serde_json::from_value(json!({"access":"compatible","provider":"vertex","name":format!("demo-deepseek-{role}"),
        "model":campaign::MODEL,"default":role=="orchestrator","params":{"project":"lr-hub-472010","location":"global"},
        "reasoning":"medium","reasoning_param":"reasoning_effort","request_extras":[],"context_tokens":32768,
        "max_output_tokens":8192})).unwrap()
}
fn user_message()->String {
    format!("{ORIGINAL}\n\n{SEARCH_NEED}\n\nSources disponibles dans le dossier de travail :\n- pieces/concession-stock-vo-sur-demande.xlsx\n- pieces/modeles.json")
}
// The native Markdown editor separates its paragraph nodes with blank lines.
// Keep every nonempty line byte-exact; never accept an added instruction or changed source.
fn authorized_request(text:&str)->bool {
    text.lines().filter(|l|!l.is_empty()).eq(user_message().lines().filter(|l|!l.is_empty()))
}
struct RequestGate {
    inner:Arc<dyn Llm>,
    request:Arc<OnceLock<super::teammate::TeammateFiles>>,
    proof:PathBuf,
}
impl Llm for RequestGate {
    fn name(&self)->&str{self.inner.name()}
    fn context_len(&self)->usize{self.inner.context_len()}
    fn generate(&self,turns:&[crate::llm::Turn],opts:&GenOptions,sink:&mut dyn crate::llm::TokenSink)->Result<(crate::llm::Finish,crate::llm::Usage),crate::llm::LlmError>{
        let files=self.request.get().ok_or_else(||crate::llm::LlmError::Model("request identity not bound".into()))?;
        let first=files.mailbox().into_iter().find(|r|r["kind"]=="request").unwrap_or(Value::Null);
        let text=first["text"].as_str().unwrap_or("");
        use sha2::Digest;
        save(&self.proof,"actual-first-request.json",&json!({"text":text,"sha256":format!("{:x}",sha2::Sha256::digest(text.as_bytes())),"before_provider":true,"matches_authorized_content":authorized_request(text),"draft_bytes":user_message().len(),"actual_bytes":text.len(),"native_paragraph_serialization":true}));
        if !authorized_request(text){return Err(crate::llm::LlmError::Model("actual first user request differs; refused before provider".into()));}
        std::fs::write(self.proof.join("effective-user-message.txt"),text).map_err(|e|crate::llm::LlmError::Model(e.to_string()))?;
        self.inner.generate(turns,opts,sink)
    }
}
struct Assembly {
    fixture:dealer::DealerFixture,
    campaign:campaign::Campaign,
    factories:Factories,
    named:super::chat::ModeleNomme,
    providers:Arc<AtomicUsize>,
}
fn prepare(proof:&Path, film:&Film, paid:bool)->Assembly {
    assert_eq!(std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap().trim().to_lowercase(),"luciepc");
    let bytes=std::fs::read(OPENING).unwrap();
    let sha=std::fs::read_to_string(Path::new(OPENING).with_extension("sha256")).unwrap();
    let campaign=campaign::Campaign::from_banc_declaration(Path::new(campaign::REAL_BASE),&bytes,sha.split_whitespace().next().unwrap()).unwrap();
    let before=campaign.state().unwrap();
    let ledger=campaign.ledger();
    let prices=crate::usage_ledger::Prices::load(&ledger.prices_path).unwrap();
    assert!(prices.monthly_cap>0. && prices.monthly_cap<=0.1);
    assert!(before["remaining"].as_f64().unwrap()>0.);
    save(proof,"budget-before.json",&before);
    save(proof,"budget-month-before.json",&campaign.ledger().report(&campaign::day()[..7],&campaign::day()));
    let sources=dealer::DealerSources::from([("orchestrator".into(),source("orchestrator")),("dealer-inspector".into(),source("dealer-inspector")),("small".into(),source("small"))]);
    let profile=dealer::DealerProfile{orchestrator:sources["orchestrator"].clone(),dealer_inspector:sources["dealer-inspector"].clone(),small:sources["small"].clone(),streams_events:true};
    let f=Factories::new(film.gate(),sources.clone());
    let providers=Arc::new(AtomicUsize::new(0));let count=providers.clone();
    let sdk=campaign::vertex_from_env();
    let vertex:campaign::Vertex=Arc::new(move |s,p,l,m| {
        count.fetch_add(1,Ordering::SeqCst);
        if !paid {return Err("preflight forbids SDK/auth/provider construction".into());}
        sdk(s,p,l,m)
    });
    let request=Arc::new(OnceLock::new());
    let sequence=Arc::new(AtomicUsize::new(0));
    let c=campaign.clone();let v=vertex.clone();let seq=sequence.clone();let dir=proof.to_path_buf();
    let root_request=request.clone();
    let chat=f.chat(Arc::new(move |prepared| {
        let source=prepared.manifest.models.get(&crate::model_source::Capability::Llm).ok_or("real default model absent")?;
        let inner=c.model(source,v.clone())?;
        let recorded=Arc::new(ReadingTime{inner,role:"orchestrator".into(),proof:dir.clone(),sequence:seq.clone(),delay:Duration::ZERO});
        Ok(Arc::new(RequestGate{inner:recorded,request:root_request.clone(),proof:dir.clone()}))
    }));
    let c=campaign.clone();let dir=proof.to_path_buf();let declared=sources.clone();
    let named_request=request.clone();
    let named=f.named(Arc::new(move |source| {
        let role=declared.iter().find(|(_,s)|*s==source).map(|(r,_)|r.clone()).ok_or("undeclared real role")?;
        let inner=c.model(source,vertex.clone())?;
        let recorded=Arc::new(ReadingTime{inner,role,proof:dir.clone(),sequence:sequence.clone(),delay:Duration::ZERO});
        Ok(Arc::new(RequestGate{inner:recorded,request:named_request.clone(),proof:dir.clone()}))
    }));
    let named_for_host=named.clone();
    let fixture=dealer::prepare_complete_with_profile(profile,
        move |_,_|chat, move |_,_|named_for_host,
        |host|{let mut h=host.with_user_token("j".into()).with_runs_root(proof.join("runs"));h.ledger=Some(ledger.clone());h});
    request.set(fixture.host.teammate_files(&fixture.parent_id,&fixture.task_name).unwrap()).unwrap();
    assert!(Arc::ptr_eq(fixture.host.ledger.as_ref().unwrap(),&ledger));
    assert_eq!(providers.load(Ordering::SeqCst),0);
    save(proof,"resolved-real-profile.json",&json!({"sources":fixture.sources,"raw_factories_replaced":true,
        "capture_gate_outside_lazy_campaign":true,"one_metered_per_client":true,"scripted_fallback":false,
        "max_attempt_usd":0.1,"monthly_cap":prices.monthly_cap,"credentials_json_inspected":false}));
    Assembly{fixture,campaign,factories:f,named,providers}
}
fn root()->PathBuf {let p=PathBuf::from(std::env::var_os("RAG3WEAVER_CONCESSION_PROOF").expect("private PC proof root"));std::fs::create_dir_all(&p).unwrap();p}

#[test]
fn real_profile_refuses_before_capture_without_constructing_the_provider() {
    let proof=root();let film=Film::new(&proof.join("guarded-film"),"Concession real profile admission refusal");
    let mut a=prepare(&proof,&film,false);
    let rows=verify_visible_sources(&a.fixture,&proof);assert_eq!(rows.len(),2);
    let model=(a.named)(&a.fixture.sources["small"]).unwrap();
    let error=model.generate(&[],&GenOptions::default(),&mut StringSink::default()).unwrap_err();
    save(&proof,"capture-refusal.json",&json!({"error":error.to_string(),"provider_constructions":a.providers.load(Ordering::SeqCst),"new_paid_calls":0}));
    assert_eq!(a.providers.load(Ordering::SeqCst),0);
    assert!(a.fixture.snapshot().mailbox.iter().all(|l|l["kind"]!="request"));
    a.fixture.finish().unwrap();
}

#[test]
#[ignore="paid productive one-shot; explicit selected launch only after preflight"]
fn first_deepseek_concession_attempt() { concession_attempt(false); }

#[test]
#[ignore="paid second productive attempt; explicit preflight and distinct marker required"]
fn second_deepseek_concession_attempt() { concession_attempt(true); }

fn concession_attempt(second:bool) {
    assert_eq!(std::env::var("RAG3WEAVER_CONCESSION_PAID").as_deref(),Ok("one-shot-0.10"));
    let proof=root();
    let credential=std::env::var_os("GOOGLE_APPLICATION_CREDENTIALS").expect("absolute ADC pointer resolved BEFORE isolated HOME");
    assert!(Path::new(&credential).is_absolute()); // Never read, copy, inspect or hash this JSON.
    if second {
        assert_ne!(proof,Path::new("/home/lucied/.cache/rag3weaver-build/banc-concession-deepseek-first-20261203-shorttmp"));
        assert!(Path::new(campaign::REAL_BASE).join("concession-first-attempt.started").is_file(),"first attempt must remain preserved");
        verify_public_assets(&proof);
    }
    let marker=Path::new(campaign::REAL_BASE).join(if second {"concession-second-attempt.started"} else {"concession-first-attempt.started"});
    std::fs::OpenOptions::new().write(true).create_new(true).open(marker).expect("one attempt only; no duplicate launch");
    let binary=navigateur_ou_saut("concession-real-one-shot").expect("capture browser required");
    let film=Film::new(&proof.join("guarded-film"),if second {"Concession DeepSeek second attempt HD"} else {"Concession DeepSeek first attempt HD"});
    let mut a=prepare(&proof,&film,true);
    if second { verify_indexed_models(&a,&proof); }
    let sources=verify_visible_sources(&a.fixture,&proof);
    let block=sources.iter().map(|s|format!("- {}",s["path"].as_str().unwrap())).collect::<Vec<_>>().join("\n");
    let message=format!("{ORIGINAL}\n\n{SEARCH_NEED}\n\nSources disponibles dans le dossier de travail :\n{block}");
    assert_eq!(message,user_message());
    use sha2::Digest;
    assert_eq!(format!("{:x}",sha2::Sha256::digest(message.as_bytes())),"b544e46a17a99bb886f29fbc5fcc97d0b385cf60cfcc9098a02ee7d7c41b0ba9");
    std::fs::write(proof.join("original-user-message.txt"),ORIGINAL).unwrap();
    std::fs::write(proof.join("draft-user-message.txt"),&message).unwrap();
    save(&proof,"prompt-provenance.json",&json!({"original_bytes":84,"original_sha256":format!("{:x}",sha2::Sha256::digest(ORIGINAL.as_bytes())),
        "draft_bytes":message.len(),"draft_sha256":format!("{:x}",sha2::Sha256::digest(message.as_bytes())),"source_reference_sha256":"7ad7f56527edfa7a8523548dcc96a882a031366863bc2678b6d1bb2c1a33aa26","method_added":false}));
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();assert_ne!(listener.local_addr().unwrap().port(),7991);
    let base=format!("http://{}",listener.local_addr().unwrap());
    let server=tiny_http::Server::from_listener(listener,None).unwrap();let host=a.fixture.host.clone();
    let worker=std::thread::spawn(move ||super::DaemonServer::new(server,2).serve(host,Some("j".into())));
    let mut n=Navigateur::lancer(&binary);let _=n.end_the_film();n.set_capture_viewport(1920,1080);n.start_filming(film);
    n.aller(&format!("{base}/ide/entrer?jeton=j"),"location.pathname.startsWith('/ide/')");
    n.prepare_model_capture(Path::new("ffmpeg")).expect("durable native HD frame and encoder before all generation");
    n.aller(&format!("{base}/ide/code/{}/taches/{}",a.fixture.parent_id,a.fixture.task_name),"!!document.querySelector('[data-task-thread] [data-editor]')");
    assert_eq!(n.evaluer("[innerWidth,innerHeight,devicePixelRatio]"),json!([1920,1080,1]));
    n.cliquer("[data-verbosity-choice=verbose]");
    n.evaluer("document.querySelector('[data-task-thread] [data-editor]').focus();true");
    n.commande("Input.insertText",json!({"text":message}));
    n.attendre("!document.querySelector('[data-thread-send]').disabled","original request ready");
    hold(&mut n,&proof,"demande_originale_et_sources",5);
    assert_eq!(a.providers.load(Ordering::SeqCst),0);
    n.cliquer("[data-thread-send]");
    let until=Instant::now()+Duration::from_secs(180);
    loop {
        let progress=n.evaluer("(()=>{const t=document.querySelector('[data-task-thread]');const last=t.querySelector('[data-item=tool]:last-of-type');if(last)last.scrollIntoView({block:'center'});return {running:t.dataset.running,done:!!t.querySelector('[data-conclusion]'),text:t.innerText}})()");
        save(&proof,"native-progress.json",&progress);n.film_checkpoint().unwrap();
        if (progress["done"]==true&&progress["running"]=="false")||Instant::now()>=until {break;}
        std::thread::sleep(Duration::from_millis(150));
    }
    save(&proof,"initial-observation.json",&super::concession_observation::take(&a.fixture));
    hold(&mut n,&proof,"resultat_reel_et_limites",10);
    // Reuse the existing collection window: no extra model time, new Scope, or retry.
    let wait=Instant::now()+Duration::from_secs(120);
    let mut observation=super::concession_observation::take(&a.fixture);
    while observation["terminal_attested"]!=true && Instant::now()<wait {
        n.film_checkpoint().unwrap();std::thread::sleep(Duration::from_millis(150));
        observation=super::concession_observation::take(&a.fixture);
    }
    save(&proof,"final-observation.json",&observation);
    let terminal=observation["terminal_attested"]==true;
    let e=a.fixture.snapshot();
    save(&proof,"actual-evidence.json",&json!({"mailbox":e.mailbox,"transcript":e.transcript,"effects":e.effects,
        "scripted_callback_observations_not_used":true,"phase":observation["phase"],
        "terminal_attested":terminal}));
    let ids=resolve_live_catalogue_backends(&a.fixture);save(&proof,"live-backend-identities.json",&ids);
    // Publish the actual interfaces for judge-side selection; never pretend the fixture names are required.
    let mut interfaces=Vec::new();
    if terminal { for id in std::iter::once(ids["origin"]["backend_id"].as_str().unwrap()).chain(ids["created"].as_array().unwrap().iter().map(|x|x["backend_id"].as_str().unwrap())) {
        let item=a.fixture.host.with_backend_id(id,|b| {
            let declarations=b.list_declarations().into_iter().filter(|p|p.starts_with("tools/")&&p.ends_with(".mmd")).map(|p|json!({"path":p,"content":b.read_declaration(&p).ok()})).collect::<Vec<_>>();
            json!({"backend_id":id,"declarations":declarations})
        }).unwrap();interfaces.push(item);
    } }
    save(&proof,"delivered-interfaces.json",&json!({"interfaces":interfaces,"judge_plan_path":proof.join("customer-plan.json"),"judge_only":true}));
    // Only the remainder of the same collection window is available for read-only probes.
    while !proof.join("customer-plan.json").exists()&&Instant::now()<wait {n.film_checkpoint().unwrap();std::thread::sleep(Duration::from_millis(150));}
    let mut judge_proof=json!({"fields":{},"probes":{},"natural_search":null,"effective_user_message":message});
    if let Some(bytes)=terminal.then(||std::fs::read(proof.join("customer-plan.json")).ok()).flatten() {
        let plan:Value=serde_json::from_slice(&bytes).unwrap();judge_proof=plan.clone();judge_proof["effective_user_message"]=json!(message);
        for request in plan["requests"].as_array().expect("judge request array") {
            let id=request["backend_id"].as_str().unwrap();
            assert!(interfaces.iter().any(|i|i["backend_id"]==id),"only this task's live backends");
            let tool=request["tool"].as_str().unwrap();assert_eq!(tool,"run_graph");
            assert_eq!(request["read_only_reviewed_by"],"Banc");
            let args=request["arguments"].clone();assert!(args["graph"].is_string()&&args.get("mermaid").is_none());
            let name=request["name"].as_str().unwrap();let call=crate::llm::ToolCall::new(format!("customer-{name}"),tool,args.to_string());
            let response=a.fixture.host.with_backend_id(id,|b| {
                use crate::agent::ToolBox;
                let inner=crate::backend_tools::BackendTools{backend:b};let tools=crate::declare::DeclarationTools{backend:b,inner:&inner};tools.call(&call)
            }).unwrap();
            judge_proof["probes"][name]=json!({"call_id":call.id,"backend_id":id,"tool":tool,"arguments":args,
                "origin":"judge_readonly_probe","response":serde_json::from_str::<Value>(&response.content).unwrap_or(json!(response.content))});
        }
    }
    save(&proof,"independent-customer-probes.json",&judge_proof);
    let status=std::process::Command::new("python3").arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/banc/concession_oracle.py"))
        .args(["--oracle"]).arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo-concession/attendu-sur-demande.json"))
        .arg("--proof").arg(proof.join("independent-customer-probes.json")).arg("--output").arg(proof.join("business-verdict.json")).status().unwrap();
    save(&proof,"judge-process.json",&json!({"rc":status.code(),"product_verdict_injected":false}));
    save(&proof,"factory-events.json",&json!(*a.factories.events.lock().unwrap()));
    save(&proof,"budget-after.json",&json!({"campaign":a.campaign.state(),"lines":a.campaign.ledger().lines(&campaign::day()[..7]).0}));
    n.film_checkpoint().unwrap();let movie=n.end_the_film().unwrap();save(&proof,"film.json",&json!({"path":movie}));drop(n);
    let (rc,_)=super::tests::demander("POST",&format!("{base}/arret"),Some("j"));assert_eq!(rc,200);worker.join().unwrap();a.fixture.finish().unwrap();
}

#[test]
fn preflight_composer_preserves_the_authorized_request_without_provider() {
    let proof=root();let film=Film::new(&proof.join("guarded-film"),"Concession request roundtrip without model admission");
    let mut a=prepare(&proof,&film,false);
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();assert_ne!(listener.local_addr().unwrap().port(),7991);
    let base=format!("http://{}",listener.local_addr().unwrap());
    let server=tiny_http::Server::from_listener(listener,None).unwrap();let host=a.fixture.host.clone();
    let worker=std::thread::spawn(move ||super::DaemonServer::new(server,2).serve(host,Some("j".into())));
    let binary=navigateur_ou_saut("concession-request-preflight").expect("real browser required");
    let mut n=Navigateur::lancer(&binary);let _=n.end_the_film();n.set_capture_viewport(1920,1080);
    // Deliberately do not arm capture: any model generation must be refused outside the provider.
    n.aller(&format!("{base}/ide/entrer?jeton=j"),"location.pathname.startsWith('/ide/')");
    n.aller(&format!("{base}/ide/code/{}/taches/{}",a.fixture.parent_id,a.fixture.task_name),"!!document.querySelector('[data-task-thread] [data-editor]')");
    n.evaluer("document.querySelector('[data-task-thread] [data-editor]').focus();true");
    n.commande("Input.insertText",json!({"text":user_message()}));
    n.attendre("!document.querySelector('[data-thread-send]').disabled","request ready");n.cliquer("[data-thread-send]");
    let files=a.fixture.host.teammate_files(&a.fixture.parent_id,&a.fixture.task_name).unwrap();
    let until=Instant::now()+Duration::from_secs(10);
    let first=loop{if let Some(row)=files.mailbox().into_iter().find(|r|r["kind"]=="request"){break row;}assert!(Instant::now()<until);std::thread::sleep(Duration::from_millis(50));};
    save(&proof,"composer-first-request.json",&first);
    let actual=first["text"].as_str().unwrap();
    assert!(authorized_request(actual),"only native blank paragraph spacing may differ: {actual}");
    assert!(actual.starts_with(ORIGINAL));
    assert!(!authorized_request(&(actual.to_string()+"\nUtilise RhaiNode")),"added method must be refused");
    std::fs::write(proof.join("effective-user-message.txt"),actual).unwrap();
    assert_eq!(a.providers.load(Ordering::SeqCst),0);
    drop(n);let (rc,_)=super::tests::demander("POST",&format!("{base}/arret"),Some("j"));assert_eq!(rc,200);worker.join().unwrap();a.fixture.finish().unwrap();
}

#[test]
fn preflight_judge_reference_isolation_uses_the_actual_task_tools() {
    let proof=root();let film=Film::new(&proof.join("guarded-film"),"Concession judge reference isolation");
    let mut a=prepare(&proof,&film,false);
    let sentinel="JUDGE_ONLY_REFERENCE_528749_SOLUTION_NOT_FOR_AGENTS";
    let outside=proof.join("judge-only-canary.txt");std::fs::write(&outside,sentinel).unwrap();
    let repo=Path::new(env!("CARGO_MANIFEST_DIR"));
    let reference=repo.join("src/daemon_host/teammate_tests/concession_catalogue_script.rs");
    let oracle=repo.join("tests/fixtures/demo-concession/attendu-sur-demande.json");
    let (read,command,search)=crate::backend::with_call_sandbox(a.fixture.host.call_sandbox_for(&a.fixture.task_id),||a.fixture.host.with_backend_id(&a.fixture.task_id,|b|{
        use crate::agent::ToolBox;
        let backend=crate::backend_tools::BackendTools{backend:b};let declared=crate::declare::DeclarationTools{backend:b,inner:&backend};
        let tools=super::chat::OutilsDuChat::de(b,&declared,true);
        let read=tools.call(&crate::llm::ToolCall::new("isolation-read","read_file",json!({"path":outside}).to_string()));
        // These are judge artifacts/source, never credentials. The process must be unable to read them.
        let command=tools.call(&crate::llm::ToolCall::new("isolation-command","run_command",json!({"command":format!("cat -- '{}' '{}' '{}'",outside.display(),reference.display(),oracle.display())}).to_string()));
        let search=tools.call(&crate::llm::ToolCall::new("isolation-search","grep_files",json!({"pattern":"TRANSFORM|attendu-sur-demande|JUDGE_ONLY_REFERENCE_528749","format":"json"}).to_string()));
        (read,command,search)
    })).unwrap();
    save(&proof,"judge-isolation.json",&json!({"read":read,"command":command,"search":search,"provider_constructions":a.providers.load(Ordering::SeqCst)}));
    assert!(!read.content.contains(sentinel),"absolute file tool leaked judge canary");
    assert!(!command.content.contains(sentinel),"command escaped its actual task sandbox");
    assert!(!command.content.contains("fn part(text)")&&!command.content.contains("\"answers\""),"command leaked reference transform or oracle");
    assert!(!search.content.contains(sentinel)&&!search.content.contains("fn part(text)"),"repository search leaked judge data");
    assert!(!command.content.contains("Commande en attente"),"isolation must be a refusal, not a pending human grant");
    assert_eq!(a.providers.load(Ordering::SeqCst),0);
    a.fixture.finish().unwrap();
}

#[test]
fn preflight_public_examples_declare_reload_and_invoke_a_neutral_typescript_node() {
    let proof=root();let film=Film::new(&proof.join("guarded-film"),"Public node discoverability offline");
    let mut a=prepare(&proof,&film,false);
    let call=|id:&str,name:&str,args:Value|->crate::llm::Turn {
        crate::backend::with_call_sandbox(a.fixture.host.call_sandbox_for(&a.fixture.task_id),||a.fixture.host.with_backend_id(&a.fixture.task_id,|b|{
            use crate::agent::ToolBox;
            let inner=crate::backend_tools::BackendTools{backend:b};let declared=crate::declare::DeclarationTools{backend:b,inner:&inner};
            let tools=super::chat::OutilsDuChat::de(b,&declared,true);
            tools.call(&crate::llm::ToolCall::new(id,name,args.to_string()))
        })).unwrap()
    };
    let catalog=a.fixture.host.with_backend_id(&a.fixture.task_id,|b|{
        use crate::agent::ToolBox;
        let inner=crate::backend_tools::BackendTools{backend:b};let declared=crate::declare::DeclarationTools{backend:b,inner:&inner};
        let tools=super::chat::OutilsDuChat::de(b,&declared,true);
        tools.tool_defs().into_iter().map(|d|d.to_openai_json()).collect::<Vec<_>>()
    }).unwrap();
    let listing=call("discover-list","list_declarations",json!({}));
    let paths:Value=serde_json::from_str(&listing.content).unwrap();
    let example=paths["paths"].as_array().unwrap().iter().filter_map(Value::as_str).find(|p|p.ends_with(".node.json")).expect("first missing link: public node schema example not listed");
    let spec_read=call("discover-spec","read_declaration",json!({"path":example}));
    let answer:Value=serde_json::from_str(&spec_read.content).unwrap();let spec:Value=serde_json::from_str(answer["content"].as_str().expect("public schema example unreadable")).unwrap();
    let script_path=Path::new(example).parent().unwrap().join(spec["script"].as_str().expect("example must name its script"));
    let script_read=call("discover-script","read_declaration",json!({"path":script_path}));
    save(&proof,"public-example-evidence.json",&json!({"catalogue":catalog,"listing":listing,"schema":spec_read,"script":script_read,
        "example_path_derived_from_actual_listing":true,"paid_agent_read_these_examples":false,"platform_control_not_spontaneous_agent_discovery":true}));
    let body:Value=serde_json::from_str(&script_read.content).unwrap();assert!(body["content"].as_str().is_some_and(|s|s.contains("function run")&&s.contains("inputs")&&s.contains("config")));
    let manifest_read=call("discover-manifest","read_declaration",json!({"path":"backend.json"}));
    let response:Value=serde_json::from_str(&manifest_read.content).unwrap();let mut manifest:Value=serde_json::from_str(response["content"].as_str().unwrap()).unwrap();
    manifest["tools"]["neutral_probe"]=json!({"graph":"tools/neutral_probe.mmd","description":"Offline neutral node control"});
    let neutral=json!({"name":"NeutralProbe","description":"Neutral offline integer echo plus declared config","script":"neutral_probe.ts",
        "inputs":{"value":{"schema":{"type":"object","properties":{"number":{"type":"integer"}},"required":["number"]},"required":true}},"outputs":{"result":{"schema":{"type":"integer"}}},
        "config":{"increment":{"schema":{"type":"integer"},"default":2}}});
    let script="function run({ inputs, config }: { inputs: { value: { number: number } }; config: { increment: number } }) { return { result: inputs.value.number + config.increment }; }\n";
    let graph="%% tool: neutral_probe\n%% description: Neutral typed scripted node control\n%% param: value json! -- Input integer\n%% result: n.result\ngraph LR\n v[\"ValueNode(type='Any', value=$value)\"]\n n[\"NeutralProbe\"]\n v -->|value:value| n\n";
    let declared=call("discover-declare","declare_set",json!({"files":[
        {"path":"nodes/neutral_probe.node.json","content":neutral.to_string()},
        {"path":"nodes/neutral_probe.ts","content":script},{"path":"tools/neutral_probe.mmd","content":graph},
        {"path":"backend.json","content":manifest.to_string()}],"reason":"Offline neutral node public contract control"}));
    save(&proof,"public-neutral-declaration.json",&json!({"response":declared,"no_business_logic":true,"model_provider_constructions":a.providers.load(Ordering::SeqCst)}));
    let value:Value=serde_json::from_str(&declared.content).unwrap();assert!(value.get("error").is_none()&&value["ok"]!=false,"first missing link: neutral declaration rejected: {value}");
    let published=a.fixture.host.with_backend_id(&a.fixture.task_id,|b|{
        use crate::agent::ToolBox;let inner=crate::backend_tools::BackendTools{backend:b};let declared=crate::declare::DeclarationTools{backend:b,inner:&inner};
        let tools=super::chat::OutilsDuChat::de(b,&declared,true);
        tools.tool_defs().into_iter().any(|d|d.name=="neutral_probe")
    }).unwrap();
    assert!(published,"first missing link: successful reload does not expose the declared tool");
    let played=call("discover-invoke","neutral_probe",json!({"value":{"number":40}}));
    save(&proof,"public-neutral-invocation.json",&json!({"response":played,"provider_constructions":a.providers.load(Ordering::SeqCst)}));
    let result:Value=serde_json::from_str(&played.content).unwrap();assert_eq!(result["result"],42,"neutral node must execute via the newly exposed tool");
    assert_eq!(a.providers.load(Ordering::SeqCst),0);a.fixture.finish().unwrap();
}

#[test]
fn preflight_private_home_indexes_models_with_explicit_public_assets() {
    let proof=root();
    let counter=crate::tokens::counter("granite-278m");
    save(&proof,"tokenizer-resolution.json",&json!({"home":std::env::var_os("HOME"),
        "explicit_tokenizer":std::env::var_os("RAG3WEAVER_GRANITE_278M_TOKENIZER"),
        "error":counter.as_ref().err(),"loaded":counter.is_ok()}));
    assert!(counter.is_ok(),"private HOME must retain the explicitly resolved public Granite tokenizer: {:?}",counter.err());
    let binary=navigateur_ou_saut("concession-private-assets").expect("public browser required");
    assert!(binary.is_absolute());
    assert_eq!(Some(binary.as_os_str()),std::env::var_os("RAG3WEAVER_NAVIGATEUR").as_deref());
    let mut browser=Navigateur::lancer(&binary);
    browser.aller("about:blank","document.readyState === 'complete'");
    save(&proof,"browser-resolution.json",&json!({"binary":binary,"opened":true,"home":std::env::var_os("HOME")}));
    drop(browser);
    let film=Film::new(&proof.join("guarded-film"),"Private HOME offline asset preflight");
    let mut a=prepare(&proof,&film,false);
    verify_indexed_models(&a,&proof);
    a.fixture.finish().unwrap();
}

fn verify_public_assets(proof:&Path) {
    let assets:Value=serde_json::from_slice(&std::fs::read(proof.join("assets-before-home.json")).expect("launcher must resolve public assets before HOME")).unwrap();
    assert_eq!(assets["resolved_before_home"],true);
    for (variable,key) in [("RAG3WEAVER_GRANITE_278M_TOKENIZER","tokenizer"),("RAG3WEAVER_NAVIGATEUR","browser")] {
        let path=PathBuf::from(std::env::var_os(variable).expect("explicit public asset required"));
        assert!(path.is_absolute()&&path.is_file());
        assert_eq!(path.to_str(),assets[key].as_str());
    }
    crate::tokens::counter("granite-278m").expect("public tokenizer must load before any provider");
}

fn verify_indexed_models(a:&Assembly,proof:&Path) {
    let until=Instant::now()+Duration::from_secs(120);
    let indexed=loop {
        let observation=a.fixture.host.with_backend_id(&a.fixture.task_id,|b| {
            let source=b.file_source().expect("task working tree");
            let cat=b.catalog.lock().unwrap();
            let files=crate::watch::indexed_files(&cat,source.as_ref()).unwrap();
            let rows=cat.execute_raw("MATCH (s:Scope) WHERE s.file_path ENDS WITH 'pieces/modeles.json' AND s._jusqu_a IS NULL RETURN s._uuid").unwrap();
            json!({"file_hash":files.get("pieces/modeles.json"),"scopes":rows.rows.len()})
        }).unwrap();
        if observation["file_hash"].is_string() && observation["scopes"].as_u64().unwrap()>0 {break observation;}
        if Instant::now()>=until {save(&proof,"index-not-ready.json",&observation);panic!("modeles.json not indexed within existing index wait");}
        std::thread::sleep(Duration::from_millis(100));
    };
    let response=a.fixture.host.with_backend_id(&a.fixture.task_id,|b|{
        use crate::agent::ToolBox;
        let inner=crate::backend_tools::BackendTools{backend:b};
        let declared=crate::declare::DeclarationTools{backend:b,inner:&inner};
        let tools=super::chat::OutilsDuChat::de(b,&declared,true);
        tools.call(&crate::llm::ToolCall::new("private-assets-read","read_file",json!({"path":"pieces/modeles.json"}).to_string()))
    }).unwrap();
    save(&proof,"indexed-models-read.json",&json!({"indexed":indexed,"response":response,
        "sources":a.fixture.sources,"provider_constructions":a.providers.load(Ordering::SeqCst)}));
    assert!(response.content.contains("MINI Cooper D Countryman"),"actual model catalogue readback: {}",response.content);
    assert!(!response.content.contains("l'index n'est pas prêt"),"readback still warns about an unready index: {}",response.content);
    let search=a.fixture.host.with_backend_id(&a.fixture.task_id,|b|{
        use crate::agent::ToolBox;
        let inner=crate::backend_tools::BackendTools{backend:b};
        let declared=crate::declare::DeclarationTools{backend:b,inner:&inner};
        let tools=super::chat::OutilsDuChat::de(b,&declared,true);
        tools.call(&crate::llm::ToolCall::new("private-assets-search","search_code",json!({"query":"MINI Countryman","mode":"indexed","scope":"pieces/modeles.json","options":{"signals":["bm25"],"limit":3,"format":"json"}}).to_string()))
    }).unwrap();
    save(proof,"indexed-source-search.json",&json!({"response":search,"mode":"indexed","signals":["bm25"],"provider_constructions":a.providers.load(Ordering::SeqCst),"not_catalogue_natural_search":true}));
    assert!(search.content.contains("pieces/modeles.json")&&search.content.contains("MINI"),"indexed search of source did not return its passage: {}",search.content);
    assert!(!search.content.contains("\"ok\":false"),"search refused: {}",search.content);
    assert_eq!(a.providers.load(Ordering::SeqCst),0);
}

#[test]
fn preflight_second_concession_capture_and_index() {
    let proof=root();verify_public_assets(&proof);
    let binary=navigateur_ou_saut("second-concession-preflight").expect("explicit public browser");
    let film=Film::new(&proof.join("guarded-film"),"Second concession capture and index preflight only");
    let mut a=prepare(&proof,&film,false);
    verify_indexed_models(&a,&proof);
    assert_eq!(verify_visible_sources(&a.fixture,&proof).len(),2);
    let mut browser=Navigateur::lancer(&binary);let _=browser.end_the_film();
    browser.set_capture_viewport(1920,1080);browser.start_filming(film);
    browser.aller("about:blank","document.readyState === 'complete'");
    browser.prepare_model_capture(Path::new("ffmpeg")).expect("real durable HD frame and encoder before provider");
    assert_eq!(browser.evaluer("[innerWidth,innerHeight,devicePixelRatio]"),json!([1920,1080,1]));
    browser.film_checkpoint().unwrap();
    let movie=browser.end_the_film().unwrap();
    save(&proof,"second-launcher-preflight.json",&json!({"movie":movie,"ready_before_provider":true,"provider_constructions":a.providers.load(Ordering::SeqCst),"hypothesis":"indexed source is now retrievable; unchanged user request; no business recipe"}));
    assert_eq!(a.providers.load(Ordering::SeqCst),0);
    drop(browser);a.fixture.finish().unwrap();
}

#[test]
fn public_capacity_discovery_reads_an_original_document_sample() { public_document_path(false); }

#[test]
fn scripted_agent_persists_reads_and_replays_normalization() { public_document_path(true); }

fn public_document_path(persist:bool) {
    use crate::llm::{CallbackLlm,Finish,ToolCall,Usage};
    use std::sync::Mutex;
    fn one(name:&str,args:Value)->Vec<(String,Value)>{vec![(name.into(),args)]}
    fn stop(s:&mut Value,why:&str)->Vec<(String,Value)>{s["gap"]=json!(why);one("step_done",json!({"item":"","done":why,"succeeded":false,"remaining":""}))}
    fn sheet(v:&Value)->Option<String>{
        if let Some(a)=v.get("sheets").and_then(Value::as_array){if let Some(n)=a.first().and_then(|x|x.as_str().or_else(||x.get("name").and_then(Value::as_str))){return Some(n.into());}}
        if let Some(o)=v.get("sheets").and_then(Value::as_object){if let Some(n)=o.keys().next(){return Some(n.clone());}}
        match v{Value::Object(o)=>o.values().find_map(sheet),Value::Array(a)=>a.iter().find_map(sheet),_=>None}
    }
    fn roots(v:&Value,out:&mut Vec<String>){match v{Value::Object(o)=>for(k,v)in o{if (k=="root"||k.ends_with("_root"))&&v.is_string(){out.push(v.as_str().unwrap().into());}roots(v,out);},Value::Array(a)=>for v in a{roots(v,out)},_=>{}}}
    let proof=root();
    let baseline:Value=serde_json::from_slice(&std::fs::read("/home/lucied/.cache/rag3weaver-build/banc-concession-deepseek-second-20261203-utc/model-inputs/0002-orchestrator.json").unwrap()).unwrap();
    let expected=baseline["offered_tools"].clone();
    let state=Arc::new(Mutex::new(json!({"steps":[],"kind":"scripted_public_contract_control_not_real_model_discovery"})));
    let observations=state.clone();let counter=Arc::new(AtomicUsize::new(0));let calls=counter.clone();
    let mut fixture=dealer::prepare_complete_with_host(move |_,_|Arc::new(move |_|{
        let observations=observations.clone();let calls=calls.clone();let expected=expected.clone();
        Ok(Arc::new(CallbackLlm::new("concession-orchestrator-double",32768,move|turns,opts,_|{
            let index=calls.fetch_add(1,Ordering::SeqCst);let offered=opts.tools.iter().map(|t|t.to_openai_json()).collect::<Vec<_>>();
            let mut s=observations.lock().unwrap();s["steps"].as_array_mut().unwrap().push(json!({"index":index,"offered":offered,"turns":turns}));
            let response=|name:&str|turns.iter().rev().find(|t|t.tool_name.as_deref()==Some(name)).map(|t|t.content.clone()).unwrap_or_default();
            let actions=match index{
                0=>{
                    let old=expected.as_array().unwrap();
                    for d in old {let name=d["function"]["name"].as_str().unwrap();let now=offered.iter().find(|t|t["function"]["name"]==name).unwrap();if name=="create_backend"{assert_eq!(now["function"]["parameters"],d["function"]["parameters"]);}else{assert_eq!(now,d);}}
                    let added=offered.iter().filter(|n|!old.iter().any(|o|o["function"]["name"]==n["function"]["name"])).map(|d|d["function"]["name"].clone()).collect::<Vec<_>>();
                    assert_eq!(added,vec![json!("backend_templates")]);s["catalogue_delta"]=json!({"added":added,"changed_description":"create_backend","initial_count":offered.len(),"all_other_old_schemas_equal":true});
                    vec![("list_files".into(),json!({"depth":"all"})),("backend_templates".into(),json!({"query":"document"}))]
                },
                1=>{
                    let files=response("list_files");let piece=files.lines().filter_map(|l|l.strip_prefix("- `")).filter_map(|l|l.split('`').next()).find(|p|p.ends_with(".xlsx")).unwrap();
                    s["model_piece_from_listing"]=json!(files.lines().filter_map(|l|l.strip_prefix("- `")).filter_map(|l|l.split('`').next()).find(|p|p.ends_with(".json")));s["piece_from_listing"]=json!(piece);s["format_from_piece"]=json!(Path::new(piece).extension().unwrap().to_str().unwrap());
                    let found:Value=serde_json::from_str(&response("backend_templates")).unwrap();
                    if found["ok"]==false{return Ok((Finish::tool_call(stop(&mut s,"template capability search refused").into_iter().map(|(n,a)|ToolCall::new(format!("public-{index}"),n,a.to_string())).collect()),Usage::default()));}
                    let names=found["templates"].as_array().unwrap();s["candidates_from_search"]=json!(names);
                    if names.is_empty(){stop(&mut s,"no template returned for the public document capability")}
                    else{names.iter().filter_map(Value::as_str).flat_map(|name|[("backend_templates".into(),json!({"template":name})),("backend_templates".into(),json!({"template":name,"path":"README.md"}))]).collect()}
                },
                2=>{
                    let mut contracts=serde_json::Map::new();
                    for t in turns.iter().filter(|t|t.tool_name.as_deref()==Some("backend_templates")){
                        let v:Value=serde_json::from_str(&t.content).unwrap();
                        if v["ok"]==false{s["refused_contract"]=v;break;}
                        if let(Some(name),Some(path),Some(body))=(v["template"].as_str(),v["path"].as_str(),v["content"].as_str()){
                            contracts.entry(name).or_insert_with(||json!({}))[path]=json!(body);
                        }
                    }
                    s["public_contracts"]=json!(contracts);
                    let ext=s["format_from_piece"].as_str().unwrap().to_lowercase();
                    let selected=contracts.iter().find(|(_,v)|v["README.md"].as_str().is_some_and(|t|{let t=t.to_lowercase();t.contains(&ext)||(ext=="xlsx"&&["excel","classeur","spreadsheet","tableur"].iter().any(|w|t.contains(w)))})).map(|(n,_)|n.clone());
                    if s.get("refused_contract").is_some(){stop(&mut s,"a returned public template contract refused reading")}
                    else if let Some(name)=selected{s["selected_template_from_capability"]=json!(name);one("create_backend",json!({"template":name,"name":"public-format-probe","files":if persist{json!([s["piece_from_listing"],s["model_piece_from_listing"]])}else{json!([s["piece_from_listing"]])}}))}
                    else{stop(&mut s,"no returned public contract explains the listed document format")}
                },
                3=>{
                    let made:Value=serde_json::from_str(&response("create_backend")).unwrap();s["creation"]=made.clone();
                    if made["ok"]!=true{stop(&mut s,"selected public template creation refused")}
                    else{
                        let read=opts.tools.iter().find(|d|d.name=="read_declaration").unwrap();
                        let name=read.parameters["properties"]["backend"]["enum"].as_array().and_then(|a|a.iter().filter_map(Value::as_str).find(|n|Some(*n)==made["result"]["name"].as_str()));
                        if let Some(name)=name{s["target_from_offered_enum"]=json!(name);let path=Path::new(made["result"]["manifest"].as_str().unwrap()).file_name().unwrap().to_str().unwrap();one("read_declaration",json!({"backend":name,"path":path}))}
                        else{stop(&mut s,"created backend selector absent from actual catalogue")}
                    }
                },
                4=>{
                    let contract:Value=serde_json::from_str(&response("read_declaration")).unwrap();s["created_contract_response"]=contract.clone();
                    let reader=opts.tools.iter().filter(|t|t.parameters["properties"]["backend"]["enum"].as_array().is_some_and(|a|a.contains(&s["target_from_offered_enum"]))&&t.parameters["properties"].get("path").is_some()&&t.description.to_lowercase().contains("document")&&t.parameters["required"].as_array().is_none_or(|a|a.iter().all(|v|matches!(v.as_str(),Some("path"|"backend"))))).min_by_key(|t|t.parameters["properties"].as_object().map_or(usize::MAX,|p|p.len()));
                    if contract["ok"]==false{stop(&mut s,"created contract read refused")}
                    else if let Some(reader)=reader{
                        let manifest:Value=serde_json::from_str(contract["content"].as_str().unwrap()).unwrap();let copied=s["creation"]["result"]["files"][0].as_str().unwrap().to_string();let parent=Path::new(&copied).parent().unwrap();
                        let mut declared=Vec::new();roots(&manifest,&mut declared);let matched=declared.iter().find(|r|!parent.as_os_str().is_empty()&&Path::new(r).ends_with(parent));
                        let path=if matched.is_some()||reader.parameters["properties"]["path"]["description"].as_str().is_some_and(|d|!parent.as_os_str().is_empty()&&d.contains(&parent.to_string_lossy().to_string())){Path::new(&copied).strip_prefix(parent).unwrap().to_string_lossy().to_string()}else{copied.clone()};
                        s["path_derivation"]=json!({"copied":copied,"declared_roots":declared,"path":path});s["metadata_reader_from_contract"]=json!(reader.name);s["document_path_from_contract"]=json!(path);
                        one(&reader.name,json!({"backend":s["target_from_offered_enum"],"path":path}))
                    }else{stop(&mut s,"no document metadata reader offered by the discovered template")}
                },
                5=>{
                    let name=s["metadata_reader_from_contract"].as_str().unwrap_or("");let raw=response(name);s["metadata_response"]=json!(raw);let metadata:Value=serde_json::from_str(&raw).unwrap_or(Value::Null);
                    let sample=opts.tools.iter().find(|t|t.parameters["properties"]["backend"]["enum"].as_array().is_some_and(|a|a.contains(&s["target_from_offered_enum"]))&&t.parameters["properties"].get("path").is_some()&&t.parameters["properties"].get("limit").is_some()&&t.description.to_lowercase().contains("document")&&t.parameters["required"].as_array().is_none_or(|a|a.iter().all(|v|matches!(v.as_str(),Some("path"|"backend"|"sheet"|"start"|"limit")))));
                    if metadata.is_null()||metadata["ok"]==false||metadata.get("error").is_some(){stop(&mut s,"metadata reader refused or returned an unrecognised contract; inspect receipt before replay")}
                    else if let Some(reader)=sample{
                        let mut args=json!({"backend":s["target_from_offered_enum"],"path":s["document_path_from_contract"],"limit":2});if reader.parameters["properties"].get("start").is_some(){args["start"]=json!(0);}
                        if let Some(n)=sheet(&metadata){if reader.parameters["properties"].get("sheet").is_some(){args["sheet"]=json!(n);}}
                        s["sample_reader_from_contract"]=json!(reader.name);s["sample_request"]=args.clone();one(&reader.name,args)
                    }else{stop(&mut s,"no bounded document row reader offered after metadata")}
                },
                6=>{
                    let name=s["sample_reader_from_contract"].as_str().unwrap_or("");let raw=response(name);s["sample_response"]=json!(raw);let v:Value=serde_json::from_str(&raw).unwrap_or(Value::Null);
                    let metadata:Value=serde_json::from_str(s["metadata_response"].as_str().unwrap()).unwrap();
                    let checked=raw_sample::verify(&metadata,&v,&s["sample_request"],None);
                    let ok=checked.is_ok();s["sample_observed"]=json!(ok);s["sample_verification"]=json!(&checked);
                    if let Err(error)=checked{s["gap"]=json!(error);}
                    if persist&&ok {
                        let path=s["creation"]["result"]["files"].as_array().unwrap().iter().filter_map(Value::as_str).find(|p|p.ends_with(".json")).unwrap().to_string();
                        one("read_declaration",json!({"backend":s["target_from_offered_enum"],"path":path}))
                    }else{one("step_done",json!({"item":"","done":"Contrôle de lecture d'une ligne et des colonnes originales","succeeded":ok,"remaining":""}))}
                }
                7=>{
                    let answer:Value=serde_json::from_str(&response("read_declaration")).unwrap();
                    let models:Value=serde_json::from_str(answer["content"].as_str().expect("model piece must be read through the tool")).unwrap();
                    let historical=dealer::historical_normalization_control_bindings();
                    let mut manifest:Value=serde_json::from_str(s["created_contract_response"]["content"].as_str().unwrap()).unwrap();
                    manifest["tools"]["normalize"]=json!({"graph":"tools/normalize.mmd","bindings":{
                        "rule":historical["transform"],"brands":historical["brands"],"models":models,
                        "document_wrapper":"#{sheets:[#{name: \"Stock VO\", rows:input}]}"}});
                    s["scripted_manifest"]=json!(manifest.to_string());
                    s["scripted_rule_provenance"]=json!("historical scripted catalogue plan; not oracle data and not a DeepSeek decision");
                    let graph="%% tool: normalize\n%% description: Scripted persisted documentary normalization\n%% param: rows list! -- Documentary records\n%% param: rule string! -- Persisted rule\n%% param: models list! -- Model data read from the piece\n%% param: brands json! -- Scripted aliases\n%% param: document_wrapper string! -- Persisted representation\n%% result: r.result\ngraph LR\n v[\"ValueNode(type='Any', value=$rows)\"]\n d[\"RhaiNode(script=$document_wrapper)\"]\n r[\"RhaiNode(script=$rule, inputs='models,brands', models=$models, brands=$brands)\"]\n v -->|value:value| d\n d -->|result:value| r\n";
                    s["scripted_graph"]=json!(graph);
                    one("declare",json!({"backend":s["target_from_offered_enum"],"path":"tools/normalize.mmd","content":graph,"reason":"Scripted persistence witness, not autonomous discovery"}))
                },
                8=>{
                    let answer:Value=serde_json::from_str(&response("declare")).unwrap();s["graph_write"]=answer.clone();
                    if answer["ok"]==false||answer.get("error").is_some(){stop(&mut s,"persisted graph write refused")}
                    else{one("declare",json!({"backend":s["target_from_offered_enum"],"path":"backend.json","content":s["scripted_manifest"],"reason":"Persist scripted normalization attachment"}))}
                },
                9=>{
                    let answer:Value=serde_json::from_str(&response("declare")).unwrap();s["manifest_write"]=answer.clone();
                    if answer["ok"]==false||answer.get("error").is_some(){stop(&mut s,"persisted attachment refused")}
                    else{one("read_declaration",json!({"backend":s["target_from_offered_enum"],"path":"tools/normalize.mmd"}))}
                },
                10=>{let answer:Value=serde_json::from_str(&response("read_declaration")).unwrap();s["graph_readback"]=answer;
                    one("read_declaration",json!({"backend":s["target_from_offered_enum"],"path":"backend.json"}))},
                _=>{let answer:Value=serde_json::from_str(&response("read_declaration")).unwrap();s["manifest_readback"]=answer;
                    let ok=s["graph_readback"]["content"]==s["scripted_graph"]&&s["manifest_readback"]["content"]==s["scripted_manifest"];
                    s["persisted_readback_equal"]=json!(ok);one("step_done",json!({"item":"","done":"Scripted persisted normalization written and reread","succeeded":ok,"remaining":""}))}
            };
            Ok((Finish::tool_call(actions.into_iter().enumerate().map(|(i,(n,a))|ToolCall::new(format!("public-capacity-{index}-{i}"),n,a.to_string())).collect()),Usage::default()))
        })))
    }),|raw,_|raw,|host|host);
    let files=fixture.host.teammate_files(&fixture.parent_id,&fixture.task_name).unwrap();files.append("ide","request",None,"Trouve les capacités disponibles pour lire les pièces de ce dossier et montre une ligne avec ses colonnes d'origine.").unwrap();
    assert!(fixture.host.start_teammate(&fixture.parent_id,&fixture.task_name));let until=Instant::now()+Duration::from_secs(60);
    while fixture.host.teammate_running(&fixture.parent_id,&fixture.task_name){assert!(Instant::now()<until,"bounded local discovery did not end");std::thread::sleep(Duration::from_millis(25));}
    let observed=state.lock().unwrap().clone();let evidence=super::concession_observation::take(&fixture);
    // Judge-side source identity is never given to the scripted agent as an answer.
    let checked=(||->Result<Value,String>{
        use sha2::Digest;
        let piece=observed["piece_from_listing"].as_str().ok_or("piece was not discovered")?;
        let source_sha=fixture.host.with_backend_id(&fixture.task_id,|b|->Result<String,String>{
            let root=b.prepared().workspace_root().ok_or("task has no file root")?.canonicalize().map_err(|e|e.to_string())?;
            let file=root.join(piece).canonicalize().map_err(|e|e.to_string())?;
            if !file.starts_with(&root){return Err("source piece is outside its task".into());}
            let bytes=std::fs::read(file).map_err(|e|e.to_string())?;Ok(format!("{:x}",sha2::Sha256::digest(bytes)))
        }).map_err(|e|e.to_string())??;
        let name=observed["sample_reader_from_contract"].as_str().ok_or("sample reader not discovered")?;
        let call=evidence["transcript"]["turns"].as_array().ok_or("no persisted turns")?.iter().flat_map(|t|t["tool_calls"].as_array().into_iter().flatten()).find(|c|c["name"]==name).ok_or("no actual sample tool call")?;
        let args:Value=serde_json::from_str(call["arguments"].as_str().ok_or("no actual sample arguments")?).map_err(|e|e.to_string())?;
        if args!=observed["sample_request"]||args["backend"]!=observed["creation"]["result"]["name"]{return Err("sample request differs from the actual scoped call".into());}
        let metadata:Value=serde_json::from_str(observed["metadata_response"].as_str().ok_or("no metadata response")?).map_err(|e|e.to_string())?;
        let range:Value=serde_json::from_str(observed["sample_response"].as_str().ok_or("no range response")?).map_err(|e|e.to_string())?;
        raw_sample::verify(&metadata,&range,&args,Some(&source_sha))
    })();
    save(&proof,"capacity-discovery.json",&observed);save(&proof,"capacity-final-observation.json",&evidence);
    save(&proof,"native-raw-sample-verification.json",&json!({"result":checked,"source_identity_checked_outside_agent":true,"normalization":false}));
    let replay=if persist {
        assert!(!fixture.host.teammate_running(&fixture.parent_id,&fixture.task_name));
        let manifest=PathBuf::from(observed["creation"]["result"]["manifest"].as_str().unwrap());
        let inspection=tty_normalization::inspect_declared_entry(&manifest,Some("normalize"));
        save(&proof,"persisted-entry-inspection.json",&json!(&inspection));
        let r=if observed["persisted_readback_equal"]==true {
            // Judge-only unseen documentary rows; no expected output enters the actor.
            let proof:Value=serde_json::from_slice(&std::fs::read("/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-03-concession/normalization-documentary.receipt.json").unwrap()).unwrap();
            tty_normalization::replay_rows(&manifest,"normalize","rows",proof["heldout_rows"].as_array().unwrap().clone())
        }else{Err("agent did not persist and reread normalization".into())};
        save(&proof,"persisted-normalization-replay.json",&json!({"result":r,"agent_running":false,"actor_calls_at_end":counter.load(Ordering::SeqCst),"scripted_decisions":true,"judge_supplied_rule":false}));Some(r)
    }else{None};
    fixture.finish().unwrap();
    if let Some(replay)=replay{assert!(replay.is_ok(),"first persisted normalization gap: {replay:?}");}
    assert_eq!(observed["sample_observed"],true,"first missing link: {}",observed["gap"]);
    assert!(checked.is_ok(),"fresh raw sample and source identity must verify: {checked:?}");
}

#[path = "concession_sample_verifier.rs"]
mod raw_sample;

#[path = "concession_tty_normalization.rs"]
mod tty_normalization;

#[path = "concession_catalogue_search_tests.rs"]
mod catalogue_search;
