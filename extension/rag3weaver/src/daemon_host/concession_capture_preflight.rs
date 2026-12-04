//! Fresh real-source capture admission, ending before SDK/auth/client construction.
use super::*;

#[test]
fn current_real_profile_reaches_only_the_pre_provider_barrier_under_hd_capture(){
    use sha2::Digest;
    let proof=root();verify_public_assets(&proof);
    let opening=Path::new("/home/lucied/.cache/rag3weaver-build/banc-opening-utc-20261204/banc-opening.json");
    let ledger=Path::new(campaign::REAL_BASE).join("usage/2026-12.jsonl");let ledger_before=std::fs::read(&ledger).unwrap();
    let prices=Path::new(campaign::REAL_BASE).join("prices.json");let prices_before=std::fs::read(&prices).unwrap();
    let markers=["concession-first-attempt.started","concession-second-attempt.started"].map(|n|{let p=Path::new(campaign::REAL_BASE).join(n);let b=std::fs::read(&p).unwrap();(p,b)});
    let binary=navigateur_ou_saut("current-real-source-capture-barrier").expect("explicit browser before private HOME");
    let film=Film::new(&proof.join("guarded-film"),"Current real profile HD preflight before SDK only");
    let mut a=prepare_with_opening(&proof,&film,false,opening);
    assert_eq!(verify_visible_sources(&a.fixture,&proof).len(),2);
    for (role,source) in &a.fixture.sources{
        a.factories.verify(role,source).unwrap();let model=(a.named)(source).unwrap();assert_eq!(model.name(),source.model);
    }
    let small=(a.named)(&a.fixture.sources["small"]).unwrap();
    let error=small.generate(&[],&GenOptions::default(),&mut StringSink::default()).unwrap_err();
    assert!(error.to_string().contains("capture not ready"));assert_eq!(a.providers.load(Ordering::SeqCst),0);assert!(a.provider_barriers.lock().unwrap().is_empty());
    save(&proof,"before-capture-refusal.json",&json!({"error":error.to_string(),"provider_constructions":0,"sdk_barrier_attempts":0,"request_not_sent":true}));
    let files=a.fixture.host.teammate_files(&a.fixture.parent_id,&a.fixture.task_name).unwrap();
    let call=crate::llm::ToolCall::new("preflight-declarations-only","read_declaration",json!({"path":"backend.json"}).to_string());
    let (tools,read)=super::super::teammate_tools::collector_task_call(&a.fixture.host,&a.fixture.task_id,files,&call,"capture-preflight-readonly").unwrap();
    assert!(tools.iter().any(|d|d.name=="backend_templates"));
    assert!(!tools.iter().any(|d|d.name=="create_backend"),"collector definitions remain separate from real turn additions");
    save(&proof,"collector-tools-only.json",&json!({"task_id":a.fixture.task_id,"tools":tools.iter().map(|d|d.to_openai_json()).collect::<Vec<_>>(),"declaration_response":read,"provider_constructions":0}));
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let addr=listener.local_addr().unwrap();assert_ne!(addr.port(),7991);
    let base=format!("http://{addr}");let server=tiny_http::Server::from_listener(listener,None).unwrap();let host=a.fixture.host.clone();
    let worker=std::thread::spawn(move||super::super::DaemonServer::new(server,2).serve(host,Some("j".into())));
    let mut n=Navigateur::lancer(&binary);let _=n.end_the_film();n.set_capture_viewport(1920,1080);
    n.aller(&format!("{base}/ide/entrer?jeton=j"),"location.pathname.startsWith('/ide/')");
    n.aller(&format!("{base}/ide/code/{}/taches/{}",a.fixture.parent_id,a.fixture.task_name),"!!document.querySelector('[data-task-thread] [data-editor]')");
    n.cliquer("[data-verbosity-choice=verbose]");
    n.evaluer("document.querySelector('[data-task-thread] [data-editor]').focus();true");n.commande("Input.insertText",json!({"text":user_message()}));
    n.attendre("!document.querySelector('[data-thread-send]').disabled","original request typed, not sent");
    n.start_filming(film);n.prepare_model_capture(Path::new("ffmpeg")).expect("first useful durable native HD image and real encoder before generation");
    assert_eq!(n.evaluer("[innerWidth,innerHeight,devicePixelRatio]"),json!([1920,1080,1]));n.film_checkpoint().unwrap();
    let ready_path=std::fs::read_dir(proof.join("guarded-film")).unwrap().filter_map(Result::ok).map(|e|e.path().join("capture-ready.json")).find(|p|p.is_file()).expect("fresh durable capture receipt");
    let ready:Value=serde_json::from_slice(&std::fs::read(&ready_path).unwrap()).unwrap();
    let view=n.evaluer("({path:location.pathname,editor:document.querySelector('[data-task-thread] [data-editor]').innerText,text:document.body.innerText,viewport:[innerWidth,innerHeight,devicePixelRatio]})");
    assert!(authorized_request(view["editor"].as_str().unwrap()));
    save(&proof,"before-provider.json",&json!({"capture_receipt_path":ready_path,"capture":ready,"view":view,"base":base,"port":addr.port(),"provider_constructions":a.providers.load(Ordering::SeqCst),"barrier_attempts":a.provider_barriers.lock().unwrap().clone(),"opening":a.campaign.state(),"ledger_sha256":format!("{:x}",sha2::Sha256::digest(&ledger_before))}));
    assert_eq!(a.providers.load(Ordering::SeqCst),0);assert!(a.provider_barriers.lock().unwrap().is_empty());
    hold(&mut n,&proof,"HD_utile_avant_barriere",3);
    n.cliquer("[data-thread-send]");
    let until=Instant::now()+Duration::from_secs(30);
    let hit=loop{
        n.film_checkpoint().unwrap();
        let rows=a.provider_barriers.lock().unwrap().clone();
        if rows.iter().any(|r|r["source_name"]=="demo-deepseek-orchestrator"){break true;}
        if Instant::now()>=until{break false;}
        std::thread::sleep(Duration::from_millis(50));
    };
    let input=std::fs::read_dir(proof.join("model-inputs")).unwrap().filter_map(Result::ok)
        .map(|e|e.path()).find(|p|p.file_name().unwrap().to_string_lossy().ends_with("-orchestrator.json"));
    let actual=input.as_ref().map(|p|serde_json::from_slice::<Value>(&std::fs::read(p).unwrap()).unwrap());
    save(&proof,"real-turn-catalogue.json",&json!({"input_path":input,"input":actual,"source":"ReadingTime.generate opts.tools before guarded campaign model","collector_is_not_complete_turn":true}));
    save(&proof,"provider-barrier-events.json",&json!({"events":a.provider_barriers.lock().unwrap().clone(),"root_reached":hit,"providers_constructed":a.providers.load(Ordering::SeqCst),"no_auth_or_sdk_called":true}));
    save(&proof,"factory-events.json",&json!(*a.factories.events.lock().unwrap()));
    save(&proof,"barrier-observation.json",&super::super::concession_observation::take(&a.fixture));
    save(&proof,"after-barrier-ui.json",&n.evaluer("({path:location.pathname,text:document.body.innerText,viewport:[innerWidth,innerHeight,devicePixelRatio]})"));
    hold(&mut n,&proof,"refus_avant_constructeur",3);
    let movie=n.end_the_film().unwrap();save(&proof,"film.json",&json!({"movie":movie,"paid_attempt":false,"business_scenario_played":false}));drop(n);
    let (rc,_)=super::super::tests::demander("POST",&format!("{base}/arret"),Some("j"));assert_eq!(rc,200);worker.join().unwrap();a.fixture.finish().unwrap();
    assert_eq!(a.providers.load(Ordering::SeqCst),0);
    let no_reserve=std::fs::read(&ledger).unwrap()==ledger_before;let same_prices=std::fs::read(&prices).unwrap()==prices_before;
    let same_markers=markers.iter().all(|(p,b)|std::fs::read(p).as_ref().is_ok_and(|v|v==b));
    save(&proof,"postflight-safety.json",&json!({"root_provider_barrier_reached":hit,"provider_constructions":0,"ledger_bytes_unchanged":no_reserve,"prices_unchanged":same_prices,"historical_markers_unchanged":same_markers,"fresh_future_capture_required":true}));
    assert!(actual.as_ref().is_some_and(|v|v["offered_tools"].as_array().unwrap().iter().any(|d|d["function"]["name"]=="create_backend")),"actual guarded turn lacks create_backend");
    assert!(movie.is_ok(),"film assembly failed: {movie:?}");assert!(hit,"root never reached the explicit pre-SDK barrier; preserve film and trace");assert!(no_reserve&&same_prices&&same_markers);
}
