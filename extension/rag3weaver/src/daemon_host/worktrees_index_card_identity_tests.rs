//! Registered visual witness of the current receipt; no new identity schema.
//! Native browser witness cloned from the existing card lifecycle fixture.
//! All generations are scripted and embeddings come from a bounded local fixture.
use crate::daemon_host::chat::ChatModel;
use crate::llm::{CallbackLlm, Llm, MockLlm, Turn};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::{Arc, Mutex};
fn save_stage(stage:&str,value:&Value) {
    if let Ok(path)=std::env::var("ED_INDEX_CARD_PROOF") {
        let root=std::path::Path::new(&path).parent().unwrap();
        std::fs::write(root.join(format!("stage-{stage}.json")),serde_json::to_vec_pretty(value).unwrap()).unwrap();
    }
}
fn git(dir: &Path, args: &[&str]) {
    assert!(std::process::Command::new("git").args(args).current_dir(dir).status().unwrap().success());
}
    #[test]
    #[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
    fn the_index_card_keeps_the_actual_source_root_after_verdict_and_reload() {
        use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
        const TEMOIN: &str = "the_index_card_keeps_the_actual_source_root_after_verdict_and_reload";
        let Some(binaire) = navigateur_ou_saut(TEMOIN) else {
            return;
        };
        let d = tempfile::tempdir().unwrap();
        let depot = d.path().join("rag3db-essai");
        std::fs::create_dir_all(depot.join("src")).unwrap();
        for i in 0..200 {
            std::fs::write(depot.join(format!("src/f{i}.rs")),format!("pub fn f{i}() -> u32 {{ {i} }}\n")).unwrap();
        }
        for args in [&["init", "-q", "-b", "essai"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"], &["add", "-A"], &["commit", "-q", "-m", "le dépôt"]] {
            git(&depot, args);
        }
        let gabarits = d.path().join("config/atelier/templates");
        std::fs::create_dir_all(gabarits.parent().unwrap()).unwrap();
        crate::code_tree::copy(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates"), &gabarits, false).unwrap();
        let atelier = gabarits.join("backends/atelier/backend.json");
        let racines = crate::code_tree::Roots { config: d.path().join("config"), data: d.path().join("data") };
        // Register the exact disposable root before opening it, to pin its provider.
        let source=gabarits.join("backends/code/backend.json");
        let registered=crate::code_tree::add_files(&racines,&depot,&source.display().to_string(),Some("code-rag3db-essai")).unwrap();
        let gate=Arc::new((Mutex::new(false),std::sync::Condvar::new()));
        struct Release(Arc<(Mutex<bool>,std::sync::Condvar)>);
        impl Drop for Release { fn drop(&mut self){let (m,c)=&*self.0;*m.lock().unwrap_or_else(|p|p.into_inner())=true;c.notify_all();} }
        let release=Release(gate.clone());
        let (entered,entered_rx)=std::sync::mpsc::channel();
        struct Synthetic { gate:Arc<(Mutex<bool>,std::sync::Condvar)>, entered:std::sync::mpsc::Sender<()> }
        impl crate::embedder::Embedder for Synthetic {
            fn name(&self)->&str {"granite-278m"}
            fn dim(&self)->usize {768}
            fn embed(&self,texts:&[String])->Result<Vec<Vec<f32>>,crate::embedder::EmbedError> {
                let _=self.entered.send(());
                let (m,c)=&*self.gate;let mut open=m.lock().unwrap_or_else(|p|p.into_inner());
                let end=std::time::Instant::now()+std::time::Duration::from_secs(60);
                while !*open {
                    let left=end.saturating_duration_since(std::time::Instant::now());
                    if left.is_zero(){return Err(crate::embedder::EmbedError::Timeout);}
                    open=c.wait_timeout(open,left).unwrap_or_else(|p|p.into_inner()).0;
                }
                Ok(texts.iter().map(|_|{let mut v=vec![0.0;768];v[0]=1.0;v}).collect())
            }
        }
        let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address=listener.local_addr().unwrap().to_string();
        std::thread::spawn(move || {let _=crate::daemon::EmbedDaemon::new(Arc::new(Synthetic{gate,entered})).servir_lie(listener);});
        let until=std::time::Instant::now()+std::time::Duration::from_secs(10);
        while crate::daemon::DaemonEmbedder::joindre(&address).is_err(){assert!(std::time::Instant::now()<until);std::thread::sleep(std::time::Duration::from_millis(20));}
        let mut pinned:Value=serde_json::from_slice(&std::fs::read(&registered.manifest).unwrap()).unwrap();
        pinned["embeddings"]["address"]=json!(address);
        pinned["embeddings"]["catch_up_on_open"]=json!(false);
        // No real filesystem observer is started by this visual fixture.
        pinned["watches"]=json!({});
        std::fs::write(&registered.manifest,serde_json::to_vec_pretty(&pinned).unwrap()).unwrap();
        let chemin = depot.display().to_string();
        let model: ChatModel = Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let chemin = chemin.clone();
            Ok(Arc::new(CallbackLlm::new("faux-atelier", 8192, move |turns: &[Turn], opts, sink| {
                let depuis = turns.iter().rposition(|t| t.role == "user").unwrap_or(0);
                if turns[depuis..].iter().any(|t| t.role == "tool") {
                    MockLlm::new("C'est fait.").generate(turns, opts, sink)
                } else {
                    MockLlm::new("").with_tool_calls(vec![("attach_worktree".to_string(), json!({ "path": chemin }).to_string())]).generate(turns, opts, sink)
                }
            })))
        });
        let (runs, chats) = (d.path().join("runs"), d.path().join("chats"));
        let (adresse, fil) = crate::daemon_host::tests::hote_garde_avec("j", move |h| {
            let h = h.with_racines_de_code(racines).with_runs_root(runs).with_chats_root(chats).with_chat_model(model).with_modele_nomme(Arc::new(|_|Err("no named/provider model in visual fixture".into())));
            // Same preparation as a_progress_card_reaches_the_page_and_never_the_model:
            // rate probing precedes async indexing and must not enter the fixture's held gate.
            let target = h.hosted(&registered.manifest).unwrap();
            h.with_backend(&target, |b| b.catalog.lock().unwrap().note_measured_embedding_rate(
                crate::estimate::Rate::from_sample(100_000, std::time::Duration::from_secs(1)).unwrap(),
            ).unwrap()).unwrap();
            let session = h.open_session("préparation fixture carte", None, Vec::new(), None);
            assert_eq!(h.close(Some(&session), &registered.manifest)["ok"], true);
            h
        });
        let racine = format!("http://{adresse}");
        let ide = |methode: &str, route: &str, corps: Value| -> Value {
            let agent = crate::daemon::agent_de_temoin();
            let mut r = if methode == "GET" {
                agent.get(format!("{racine}{route}")).header("Cookie", "rag3weaver_ide=j").call().unwrap()
            } else {
                agent.post(format!("{racine}{route}")).header("Cookie", "rag3weaver_ide=j").header("content-type", "application/json").send(corps.to_string()).unwrap()
            };
            serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
        };
        assert_eq!(ide("POST", "/ide/describe", json!({ "manifest": atelier }))["ok"], true);
        let etat = ide("GET", "/ide/etat", Value::Null);
        let canon = atelier.canonicalize().unwrap();
        let id = etat["backends"]
            .as_array()
            .and_then(|a| a.iter().find(|b| b["manifest"].as_str().map(Path::new) == Some(canon.as_path())))
            .and_then(|b| b["id"].as_str())
            .unwrap_or_else(|| panic!("l'atelier dans l'état : {etat:#}"))
            .to_string();

        let mut n = Navigateur::lancer(&binaire);
        n.commande("Emulation.setDeviceMetricsOverride", json!({ "width": 1920, "height": 1080, "deviceScaleFactor": 1, "mobile": false }));
        n.aller(&format!("{racine}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
        n.aller(
            &format!("{racine}/ide/code/{id}/chat"),
            "document.querySelector('#send') && !document.querySelector('#send').disabled && document.getElementById('lien')?.textContent === 'flux : ouvert'",
        );
        n.evaluer("(() => { const s = document.querySelector('#vue-barre'); const set = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set; set.call(s, 'repo'); s.dispatchEvent(new Event('change', { bubbles: true })); })()");
        n.attendre("!!document.querySelector('#arbre-depots')", "la vue par dépôt");
        let sel = "#arbre-depots .depot[data-depot=\"rag3db-essai\"]";
        // The root is pre-registered solely to pin its synthetic embedding provider.
        // Une marque dans la page : un rechargement l'effacerait.
        n.evaluer("window.__pas_rechargee = 1");
        n.evaluer(&format!("document.querySelector('#message').value = 'Ouvre le worktree {}'; document.querySelector('#send').click()", depot.display()));
        n.attendre("document.querySelector('#status')?.textContent === 'fini'", "le tour de l'atelier");
        n.attendre(&format!("!!document.querySelector('{sel} .espace')"), "le dépôt attaché sous « Dépôts »");
        let espace = n.evaluer(&format!("document.querySelector('{sel} .espace').textContent"));
        assert!(espace.as_str().unwrap_or_default().contains("rag3db-essai · essai"), "le dépôt et sa branche : {espace}");
        entered_rx.recv_timeout(std::time::Duration::from_secs(20)).expect("the local synthetic embedder holds a real running index");
        // The source is not the manifest, database, or the agent's parent directory.
        // The external judge knows the source path; it is not guessed from the card title.
        let source_root = depot.canonicalize().unwrap().display().to_string();
        // La carte sous l'appel d'attach_worktree : son titre, sa fin.
        let carte = "details.outil[data-outil=\"attach_worktree\"] + .ui-du-tour .carte-avancement";
        n.attendre(&format!("!!document.querySelector('{carte}')"), "la carte sous l'appel d'attach_worktree");
        let rendered = n.evaluer(&format!("document.querySelector('{carte}').textContent"));
        eprintln!("[index-card-identity] {}", json!({"phase":"card","source_root":source_root,"rendered":rendered}));
        let receipt=ide("GET",&format!("/ide/chat?backend={id}"),Value::Null);
        let proof=json!({"source_root":source_root,"rendered":rendered,"chat":receipt,"phase":"synthetic embedding gate held"});
        if let Ok(path)=std::env::var("ED_INDEX_CARD_PROOF"){std::fs::write(path,serde_json::to_vec_pretty(&proof).unwrap()).unwrap();}
        assert!(rendered.as_str().unwrap_or_default().contains(&source_root), "actual indexed root missing from visible card: {rendered}");
        drop(release); // Only after the during-index identity judge has passed.

        let cards=receipt["result"]["turns"].as_array().expect("actual chat turns").iter()
            .flat_map(|t|t["ui"].as_array().into_iter().flatten())
            .filter(|u|u["kind"]=="index_progress").collect::<Vec<_>>();
        assert_eq!(cards.len(),1,"one actual attachment card in this fixture");
        let origin=&cards[0]["index_origin"];
        assert_eq!(origin["target"]["root"],source_root);
        assert_eq!(origin["target"]["label"],"code-rag3db-essai","fixture's canonical label");
        assert_eq!(origin["target"]["git"]["branch"],"essai","fixture's launch branch");
        let matched_card=format!("Array.from(document.querySelectorAll({})).filter(c => c.dataset.repo === {} && c.dataset.execution === {})",
            json!(carte),origin["target"]["context"]["target"]["id"],origin["execution_id"]);
        let identity=n.evaluer(&format!("(() => {{ const cards={matched_card}; const c=cards[0]; return {{count:cards.length,repo:c?.dataset.repo,execution:c?.dataset.execution,label:c?.firstElementChild?.children[0]?.textContent,branch:c?.querySelector('.index-git > .index-branch')?.textContent}}; }})()"));
        save_stage("identity-before-assert",&json!({"origin":origin,"dom":identity}));
        assert_eq!(identity["count"],1,"one DOM card matches this receipt, not another run");
        assert_eq!(identity["repo"],origin["target"]["context"]["target"]["id"]);
        assert_eq!(identity["execution"],origin["execution_id"]);
        assert_eq!(identity["label"],format!("index {}",origin["target"]["label"].as_str().unwrap()),"complete canonical label in the card header");
        assert_eq!(identity["branch"],format!("branche observée : {}",origin["target"]["git"]["branch"].as_str().unwrap()),"complete launch branch in its own semantic field");
        save_stage("before-final-judge",&json!({"chat":ide("GET",&format!("/ide/chat?backend={id}"),Value::Null),"dom":n.evaluer(&format!("document.querySelector('{carte}').outerHTML"))}));
        n.attendre(&format!("document.querySelector('{carte}')?.dataset.etat === 'fini' && document.querySelector('{carte}').textContent.includes('terminé')"), "la carte dit la fin de l'index");

        save_stage("final",&json!({"chat":ide("GET",&format!("/ide/chat?backend={id}"),Value::Null),"dom":n.evaluer(&format!("document.querySelector('{carte}').outerHTML"))}));
        assert_eq!(n.evaluer("window.__pas_rechargee ?? null"), json!(1), "la page s'est rechargée");
        // Rechargée : la carte reparaît, relue dans le tour (turn.ui), et dit l'index prêt.
        n.aller(&format!("{racine}/ide/code/{id}/chat"), "document.getElementById('lien')?.textContent === 'flux : ouvert'");
        save_stage("reloaded-before-final-judge",&json!({"chat":ide("GET",&format!("/ide/chat?backend={id}"),Value::Null),"dom":n.evaluer(&format!("document.querySelector('{carte}')?.outerHTML ?? null"))}));
        n.attendre(&format!("document.querySelector('{carte}')?.dataset.etat === 'fini' && document.querySelector('{carte}').textContent.includes('index prêt')"), "la carte relue après le rechargement");

        let reopened = n.evaluer(&format!("document.querySelector('{carte}').textContent"));
        eprintln!("[index-card-identity] {}", json!({"phase":"reopened","source_root":source_root,"rendered":reopened}));
        save_stage("reopened",&json!({"source_root":source_root,"rendered":reopened}));
        assert!(reopened.as_str().unwrap_or_default().contains(&source_root), "source identity disappeared after reload: {reopened}");
        assert!(n.erreurs.is_empty(), "erreurs à la console : {:#?}", n.erreurs);
        drop(n);
        let (statut, _) = crate::daemon_host::tests::demander("POST", &format!("{racine}/arret"), Some("j"));
        assert_eq!(statut, 200);
        fil.join().unwrap();
    }

