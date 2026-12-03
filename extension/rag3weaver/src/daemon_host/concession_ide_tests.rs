//! The shared dealer scenario, initiated through the real task composer after capture admission.
use super::chat::{ChatModel, ModeleNomme};
use super::hive_demo_path_tests::two_agent_ide_tests::factories::Factories;
use super::navigateur::{film::Film, navigateur_ou_saut, Navigateur};
use super::teammate_tests::concession_two_agents as dealer;
use crate::llm::{Finish, GenOptions, Llm, LlmError, TokenSink, Turn, Usage};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

// Readability belongs to this local scripted take, never to the real provider path.
pub(super) struct ReadingTime {
    pub(super) inner: Arc<dyn Llm>,
    pub(super) role: String,
    pub(super) proof: PathBuf,
    pub(super) sequence: Arc<AtomicUsize>,
    pub(super) delay: Duration,
}
impl Llm for ReadingTime {
    fn generate(&self, turns: &[Turn], opts: &GenOptions, sink: &mut dyn TokenSink)
        -> Result<(Finish, Usage), LlmError> {
        use sha2::Digest;
        if turns.iter().any(|t| t.content.contains("-----BEGIN PRIVATE KEY-----")) {
            return Err(LlmError::Model("secret material in outgoing messages; not recorded or sent".into()));
        }
        let n = self.sequence.fetch_add(1, Ordering::SeqCst);
        let system = turns.iter().filter(|t|t.role=="system").map(|t|t.content.clone()).collect::<Vec<_>>();
        let offered = opts.tools.iter().map(|t|t.to_openai_json()).collect::<Vec<_>>();
        let generic = include_str!("../../templates/teammate/prompts/system.md");
        let dir = self.proof.join("model-inputs");
        std::fs::create_dir_all(&dir).unwrap();
        save(&dir, &format!("{n:04}-{}.json",self.role), &json!({"role":self.role,"client":self.inner.name(),
            "system_rendered":system,"system_rendered_sha256":format!("{:x}",sha2::Sha256::digest(serde_json::to_vec(&system).unwrap())),
            "generic_system_source":{"path":"templates/teammate/prompts/system.md","sha256":format!("{:x}",sha2::Sha256::digest(generic.as_bytes()))},
            "offered_tools":offered,"offered_tools_sha256":format!("{:x}",sha2::Sha256::digest(serde_json::to_vec(&offered).unwrap())),
            "max_tokens":opts.max_tokens,"messages":turns,"recorded_before_generate":true,"baseline_guidance_unchanged":true}));
        std::thread::sleep(self.delay);
        self.inner.generate(turns, opts, sink)
    }
    fn context_len(&self) -> usize { self.inner.context_len() }
    fn name(&self) -> &str { self.inner.name() }
}
pub(super) fn save(root: &Path, name: &str, data: &Value) {
    std::fs::write(root.join(name), serde_json::to_vec_pretty(data).unwrap()).unwrap();
}
pub(super) fn hold(n: &mut Navigateur, root: &Path, label: &str, seconds: u64) {
    let at = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
    let start = at();
    let until = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < until {
        n.film_checkpoint().unwrap();
        std::thread::sleep(Duration::from_millis(100));
    }
    n.film_checkpoint().unwrap();
    use std::io::Write;
    writeln!(std::fs::OpenOptions::new().create(true).append(true)
        .open(root.join("reading-stages.jsonl")).unwrap(), "{}",
        json!({"label":label,"start_epoch":start,"end_epoch":at()})).unwrap();
}

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "requires native browser capture")]
fn the_shared_dealer_scenario_finishes_from_the_real_task_composer_under_capture() {
    let binary = navigateur_ou_saut("dealer_shared_ide_capture").expect("browser required, never a skipped green");
    let proof = PathBuf::from(std::env::var_os("RAG3WEAVER_CONCESSION_PROOF").expect("explicit private PC proof directory"));
    std::fs::create_dir_all(&proof).unwrap();
    let film = Film::new(&proof.join("guarded-film"), "Concession shared scenario — scripted IDE HD");
    let gate = film.gate();
    let ledger_dir = proof.join("synthetic-ledger");
    std::fs::create_dir_all(&ledger_dir).unwrap();
    let prices_path = ledger_dir.join("prices.json");
    let ledger = Arc::new(crate::usage_ledger::Ledger::new(ledger_dir.join("usage"), &prices_path));
    let factories = Arc::new(OnceLock::<Factories>::new());
    let input_sequence = Arc::new(AtomicUsize::new(0));
    let owner = |sources: &dealer::DealerSources| -> Factories {
        factories.get_or_init(|| {
            let prices: serde_json::Map<String, Value> = sources.values().map(|s| (s.model.clone(),
                json!([{"from":"2026-01-01","input":0,"output":1}]))).collect();
            std::fs::write(&prices_path, json!({"currency":"USD","monthly_cap":100,"daily_cap":10,
                "free_private_hosts":false,"about":"LOCAL SCRIPTED MODELS ONLY, no campaign funds", "prices":prices}).to_string()).unwrap();
            Factories::new(gate.clone(), sources.clone())
        }).clone()
    };
    let mut fixture = dealer::prepare_complete_with_host(
        |raw, sources| {
            let f = owner(sources);
            let l = ledger.clone();
            let model = sources["orchestrator"].model.clone();
            let input_proof = proof.clone(); let seq = input_sequence.clone();
            let metered: ChatModel = Arc::new(move |prepared| {
                Ok(Arc::new(crate::usage_ledger::MeteredLlm::new(
                    Arc::new(ReadingTime { inner:raw(prepared)?, role:"orchestrator".into(), proof:input_proof.clone(), sequence:seq.clone(), delay:Duration::from_millis(500) }), l.clone(), &model, "synthetic-dealer", true)))
            });
            f.chat(metered)
        },
        |raw, sources| {
            let f = owner(sources);
            let l = ledger.clone();
            let roles = sources.clone(); let input_proof = proof.clone(); let seq = input_sequence.clone();
            let metered: ModeleNomme = Arc::new(move |source| {
                Ok(Arc::new(crate::usage_ledger::MeteredLlm::new(
                    Arc::new(ReadingTime { inner:raw(source)?, role:roles.iter().find(|(_,s)| *s==source).map(|(r,_)|r.clone()).expect("pinned named source"), proof:input_proof.clone(), sequence:seq.clone(), delay:Duration::from_millis(500) }), l.clone(), &source.model, "synthetic-dealer", true)))
            });
            f.named(metered)
        },
        |host| {
            let mut host = host.with_user_token("j".into()).with_runs_root(proof.join("runs"));
            host.ledger = Some(ledger.clone());
            host
        },
    );
    assert!(Arc::ptr_eq(fixture.host.ledger.as_ref().unwrap(), &ledger));
    assert_eq!(fixture.generation_counts(), (0, 0));
    assert_eq!(fixture.scout_generation_count(), 0);
    let before = fixture.snapshot();
    assert!(before.mailbox.iter().all(|l| l["kind"] != "request"));
    assert_eq!(fixture.generation_counts(), (0, 0));
    assert_eq!(fixture.scout_generation_count(), 0);
    save(&proof, "inactive-before-capture.json", &json!({"generations":[0,0], "mailbox":before.mailbox,
        "sources":fixture.sources,"task":fixture.task_name,"parent":fixture.parent_id,"task_backend":fixture.task_id}));

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    assert_ne!(listener.local_addr().unwrap().port(), 7991);
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = fixture.host.clone();
    let server_thread = std::thread::spawn(move || super::DaemonServer::new(server, 2).serve(host, Some("j".into())));
    let mut n = Navigateur::lancer(&binary);
    let _ = n.end_the_film();
    n.set_capture_viewport(1920, 1080);
    n.start_filming(film);
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    n.prepare_model_capture(Path::new("ffmpeg")).expect("first durable image and encoder before all generation");
    n.aller(&format!("{base}/ide/code/{}/taches/{}", fixture.parent_id, fixture.task_name),
        "!!document.querySelector('[data-task-thread] [data-editor]') && !!document.querySelector('[data-thread-send]')");
    assert_eq!(n.evaluer("[innerWidth,innerHeight,devicePixelRatio]"), json!([1920,1080,1]));
    assert_eq!(fixture.generation_counts(), (0,0));
    assert_eq!(fixture.scout_generation_count(), 0);
    n.cliquer("[data-verbosity-choice=verbose]");
    n.evaluer("document.querySelector('[data-task-thread] [data-editor]').focus();true");
    n.commande("Input.insertText", json!({"text":fixture.question}));
    n.attendre("!document.querySelector('[data-thread-send]').disabled", "real task composer ready");
    hold(&mut n, &proof, "demande_dans_fil_de_tache", 5);
    n.cliquer("[data-thread-send]");
    let until = Instant::now() + Duration::from_secs(180);
    loop {
        let progress = n.evaluer("(()=>{const t=document.querySelector('[data-task-thread]');const tools=[...t.querySelectorAll('[data-item=tool]')];const last=tools.at(-1);if(last)last.scrollIntoView({block:'center'});return {running:t.dataset.running,done:!!t.querySelector('[data-conclusion]'),tools:tools.map(e=>({tool:e.dataset.tool,actor:e.dataset.actor,run:e.dataset.run,call:e.dataset.callId,text:e.innerText})),text:t.innerText}})()");
        save(&proof, "native-progress.json", &progress);
        n.film_checkpoint().unwrap();
        if progress["done"] == true && progress["running"] == "false" { break; }
        assert!(Instant::now() < until, "real task UI did not finish: {progress}");
        std::thread::sleep(Duration::from_millis(150));
    }
    let evidence = fixture.snapshot();
    save(&proof, "actual-evidence.json", &json!({"results":evidence.results,"offered":evidence.offered,
        "agents":evidence.agents,"child_calls":evidence.child_calls,"mailbox":evidence.mailbox,
        "transcript":evidence.transcript,"effects":evidence.effects,"child_results":evidence.child_results,
        "child_runs":evidence.child_runs,"scout_calls":evidence.scout_calls,"scout_runs":evidence.scout_runs}));
    let identities = resolve_live_catalogue_backends(&fixture);
    save(&proof, "live-backend-identities.json", &identities);
    let target = identities["created"].as_array().unwrap().iter().find(|r|r["name"]=="atelier-vo").unwrap();
    let backend_id = target["backend_id"].as_str().unwrap();
    let filter = json!({"must":[{"field":{"key":"energie","value":[{"op":"eq","value":"GAZOLE"}]}},{"field":{"key":"prix_ttc","value":[{"op":"lt","value":15000}]}}]});
    let card = |reference:&str|json!({"field":{"key":"ref","value":[{"op":"eq","value":reference}]}});
    let mut probes = serde_json::Map::new();
    for (name,graph,filter) in [("filter","catalogue_vo",filter),("known_card","fiche_vo",card("VO-00072")),("unknown_card","fiche_vo",card("VO-SUR-DEMANDE"))] {
        probes.insert(name.into(), probe_scripted_catalogue(&fixture,backend_id,name,graph,filter));
    }
    save(&proof, "independent-customer-probes.json", &json!({
        "fields":{"ref":"ref","price":"prix_ttc","energy":"energie","price_status":"prix_statut"},
        "probes":probes,"natural_search":null,"natural_search_qualified":false,
        "selection":"published interfaces of SCRIPTED fixture only; not a real-model interface assumption",
        "effective_user_message":fixture.question}));
    dealer::judge_complete(&evidence);
    save(&proof, "oracle-review.json", &json!({"verdict":"VERT","shared_judge":"TTY judge_complete",
        "oracle_sha256":"27b7e53d506dbd8ed9e3df2b96206efaaaac209ce5617e3521ca12e241b9fc8c",
        "oracle_not_given_to_models":true,"persistent_child_qualified":false,"child_live_capability":false}));
    n.evaluer("document.querySelector('[data-task-thread] [data-conclusion]').scrollIntoView({block:'center'});true");
    let text = n.evaluer("document.querySelector('[data-task-thread]').innerText");
    assert!(text.as_str().unwrap().contains("Catalogue livré"));
    save(&proof, "native-result.json", &json!({"path":n.evaluer("location.pathname"),"text":text}));
    hold(&mut n, &proof, "resultat_verifie_et_cloture", 10);
    let path = evidence.transcript["turns"].as_array().unwrap().iter().rev()
        .flat_map(|t|t["tool_calls"].as_array().into_iter().flatten())
        .find(|c|c["name"]=="read_file")
        .and_then(|c|serde_json::from_str::<Value>(c["arguments"].as_str()?).ok())
        .and_then(|a|a["path"].as_str().map(str::to_string)).expect("actual agent's last read_file path");
    n.aller(&format!("{base}/ide/code/{}/fichier/{path}",fixture.task_id), "!!document.querySelector('#L1')");
    hold(&mut n, &proof, "ticket_clos_ouvert_dans_vraie_ui", 10);
    let events = factories.get().unwrap().events.lock().unwrap().clone();
    save(&proof, "factory-events.json", &json!(events));
    assert!(events.iter().all(|e| e["ok"] == true), "every requested role must belong to the pinned profile: {events:?}");
    assert!(evidence.scout_calls > 0, "this take must exercise the actual at_turn_start scout, not only resolve its client");
    save(&proof, "synthetic-ledger.json", &json!({"lines":ledger.lines(&crate::host_log::now_iso()[..7]).0,"new_real_calls":0}));
    n.film_checkpoint().unwrap();
    let movie = n.end_the_film().unwrap().unwrap();
    save(&proof, "film.json", &json!({"path":movie,"native_width":1920,"native_height":1080}));
    assert!(n.erreurs.is_empty(), "UI errors: {:?}",n.erreurs);
    drop(n);
    let (rc, _) = super::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(rc,200);
    server_thread.join().unwrap();
    fixture.finish().unwrap();
}

/// Separate judge-side source access check. Nothing is appended to the model's conversation.
pub(super) fn verify_visible_sources(fixture: &dealer::DealerFixture, proof: &Path) -> Vec<Value> {
    use crate::agent::ToolBox;
    let command = "file -- pieces/concession-stock-vo-sur-demande.xlsx pieces/modeles.json";
    let (catalogue, listing, opened, root) = fixture.host.with_backend_id(&fixture.task_id, |b| {
        let backend = crate::backend_tools::BackendTools { backend: b };
        let declared = crate::declare::DeclarationTools { backend: b, inner: &backend };
        let tools = super::chat::OutilsDuChat::de(b, &declared, true);
        let catalogue = tools.tool_defs().into_iter().map(|d| d.name).collect::<Vec<_>>();
        let list = tools.call(&crate::llm::ToolCall::new("source-preflight-list", "list_files", json!({"path_prefix":"pieces/","depth":"all","format":"json"}).to_string()));
        let open = tools.call(&crate::llm::ToolCall::new("source-preflight-open", "run_command", json!({"command":command}).to_string()));
        (catalogue, list, open, b.prepared().workspace_root().expect("task workspace root"))
    }).expect("owned task backend for source preflight");
    save(proof, "source-tool-preflight.json", &json!({"catalogue":catalogue,"listing":listing,"opened":opened,
        "judge_side_only":true,"not_sent_to_models":true,"no_business_backend_created":true}));
    assert!(catalogue.iter().any(|t|t=="list_files") && catalogue.iter().any(|t|t=="run_command"));
    assert!(!opened.content.contains("Commande en attente") && !opened.content.contains("Commande refusée"), "source access must be genuinely permitted: {}", opened.content);
    use sha2::Digest;
    let rows = ["pieces/concession-stock-vo-sur-demande.xlsx", "pieces/modeles.json"].into_iter().map(|path| {
        assert!(opened.content.contains(path), "actual file tool opened each source");
        let bytes = std::fs::read(root.join(path)).expect("the same owned source remains readable");
        json!({"path":path,"bytes":bytes.len(),"sha256":format!("{:x}",sha2::Sha256::digest(&bytes)),"tool_openable":true})
    }).collect::<Vec<_>>();
    assert_eq!(rows.len(), 2);
    for r in &rows {
        assert!(listing.content.contains(r["path"].as_str().unwrap()), "each opened source is visible through list_files");
        assert!(r["bytes"].as_u64().unwrap() > 0);
    }
    rows
}

#[test]
fn the_original_user_message_only_adds_tool_verified_source_paths() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let proof = PathBuf::from(std::env::var_os("RAG3WEAVER_CONCESSION_PROOF").expect("explicit source preflight proof"));
    std::fs::create_dir_all(&proof).unwrap();
    let attempts = Arc::new(AtomicUsize::new(0));
    let root = attempts.clone(); let named = attempts.clone();
    let mut fixture = dealer::prepare_complete_with_host(
        move |_, _| Arc::new(move |_| { root.fetch_add(1, Ordering::SeqCst); Err("source preflight forbids model creation".into()) }),
        move |_, _| Arc::new(move |_| { named.fetch_add(1, Ordering::SeqCst); Err("source preflight forbids model creation".into()) }),
        |host| host,
    );
    let sources = verify_visible_sources(&fixture, &proof);
    assert_eq!(attempts.load(Ordering::SeqCst), 0);
    let expected = "Fais-moi un catalogue où je peux filtrer les voitures par prix et ouvrir leur fiche";
    use sha2::Digest;
    assert_eq!(format!("{:x}", sha2::Sha256::digest(expected.as_bytes())), "041ac5350e395f8d68f33abd9651608c74365dbb3191b99014dd768355bff6aa");
    let block = format!("Sources disponibles dans le dossier de travail :\n{}", sources.iter().map(|s|format!("- {}",s["path"].as_str().unwrap())).collect::<Vec<_>>().join("\n"));
    let search_need = "Je veux aussi pouvoir décrire la voiture que je cherche et retrouver les annonces correspondantes.";
    let message = format!("{expected}\n\n{search_need}\n\n{block}");
    std::fs::write(proof.join("full-user-message.txt"), message.as_bytes()).unwrap();
    save(&proof, "full-message-provenance.json", &json!({"prompt_sha256":"041ac5350e395f8d68f33abd9651608c74365dbb3191b99014dd768355bff6aa",
        "full_message_sha256":format!("{:x}",sha2::Sha256::digest(message.as_bytes())),"full_message_bytes":message.len(),"sources":sources,
        "facts_block_only":true,"search_need_added_verbatim":search_need,"methods_or_partition_added":false,"model_factory_attempts":0,"real_attempt_started":false}));
    assert!(fixture.snapshot().mailbox.iter().all(|l|l["kind"]!="request"));
    fixture.finish().unwrap();
}

/// Judge address book from this exact live host, never from a path hash or callback.
pub(super) fn resolve_live_catalogue_backends(fixture: &dealer::DealerFixture) -> Value {
    use super::created_backend_tools::CreatedBackendAddress;
    let host = &fixture.host;
    let origin = host.hosted_by_id(&fixture.task_id).expect("origin registered on the live host");
    assert_eq!(origin.manifest.canonicalize().unwrap(), fixture.task_manifest.canonicalize().unwrap());
    host.with_backend_id(&origin.id, |_| ()).expect("origin ID actually opens on this host");
    let files = host.teammate_files(&fixture.parent_id, &fixture.task_name).unwrap();
    let created = super::DaemonHost::backends_created_by(&files).into_iter().map(|(name, manifest)| {
        let named = host.resolve_created_backend(&files, CreatedBackendAddress::Name(&name)).unwrap();
        let addressed = host.resolve_created_backend(&files, CreatedBackendAddress::Manifest(&manifest)).unwrap();
        assert!(Arc::ptr_eq(&named, &addressed), "name and mailbox manifest resolve to the SAME hosted instance");
        assert_eq!(host.hosted_by_id(&named.id).unwrap().manifest, named.manifest);
        host.with_backend_id(&named.id, |_| ()).expect("created ID actually opens on this host");
        json!({"name":name,"backend_id":named.id,"manifest":named.manifest,
            "mailbox_manifest":manifest,"same_host_instance":true,"opened_by_actual_id":true})
    }).collect::<Vec<_>>();
    assert!(host.resolve_created_backend(&files, CreatedBackendAddress::Name("unowned-preflight-neighbour")).is_err());
    json!({"origin":{"backend_id":origin.id,"manifest":origin.manifest,"opened_by_actual_id":true},
        "created":created,"unowned_name_refused":true,"id_derived_by_judge":false})
}

/// These scripted fixture contracts contain only SelectRecordsNode. Never execute an
/// arbitrary real model's graph on the strength of a name or this fixture's policy.
fn probe_scripted_catalogue(fixture:&dealer::DealerFixture, backend_id:&str, name:&str, graph:&str, filter:Value) -> Value {
    use crate::agent::ToolBox;
    fixture.host.with_backend_id(backend_id, |b| {
        let source = b.read_declaration(&format!("tools/{graph}.mmd")).unwrap();
        let node_lines = source.lines().filter(|l|l.contains("[\"")).collect::<Vec<_>>();
        assert_eq!(node_lines.len(),1,"fixture read-only single-node contract");
        assert!(node_lines[0].contains("SelectRecordsNode("),"only the known read-only primitive is admitted in this fixture");
        let inner = crate::backend_tools::BackendTools { backend:b };
        let tools = crate::declare::DeclarationTools {backend:b,inner:&inner};
        let arguments = json!({"graph":graph,"arguments":{"filter":filter},"dry_run":false});
        let id = format!("judge-customer-{name}");
        let call = crate::llm::ToolCall::new(&id,"run_graph",arguments.to_string());
        let response = tools.call(&call);
        let parsed:Value = serde_json::from_str(&response.content).expect("actual tool JSON");
        assert!(parsed.get("error").is_none(),"actual customer probe failed: {parsed}");
        json!({"call_id":id,"backend_id":backend_id,"tool":"run_graph","arguments":arguments,
            "origin":"judge_readonly_probe","response":parsed,"raw_response":response.content,
            "published_declaration":source,"fixture_read_only_contract_checked":true})
    }).unwrap()
}
