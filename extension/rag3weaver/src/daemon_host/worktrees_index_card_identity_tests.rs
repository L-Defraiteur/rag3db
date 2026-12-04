//! PREPARED, NOT REGISTERED OR RUN. Shared receipt/identity agreement comes first.
//! Native browser witness cloned from the existing card lifecycle fixture.
//! Must pin a bounded synthetic embedder before execution; never contact real providers.
use crate::daemon_host::chat::ChatModel;
use crate::llm::{CallbackLlm, Llm, MockLlm, Turn};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;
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
        std::fs::write(depot.join("src/lib.rs"), "pub fn un() -> u32 { 1 }\n").unwrap();
        for args in [&["init", "-q", "-b", "essai"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"], &["add", "-A"], &["commit", "-q", "-m", "le dépôt"]] {
            git(&depot, args);
        }
        let gabarits = d.path().join("atelier/templates");
        std::fs::create_dir_all(gabarits.parent().unwrap()).unwrap();
        crate::code_tree::copy(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates"), &gabarits, false).unwrap();
        let atelier = gabarits.join("backends/atelier/backend.json");
        let racines = crate::code_tree::Roots { config: d.path().join("config"), data: d.path().join("data") };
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
        let (adresse, fil) = crate::daemon_host::tests::hote_garde_avec("j", move |h| h.with_racines_de_code(racines).with_runs_root(runs).with_chats_root(chats).with_chat_model(model));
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
        assert_eq!(n.evaluer(&format!("!!document.querySelector('{sel}')")), json!(false), "le dépôt paraît avant d'être attaché");
        // Une marque dans la page : un rechargement l'effacerait.
        n.evaluer("window.__pas_rechargee = 1");
        n.evaluer(&format!("document.querySelector('#message').value = 'Ouvre le worktree {}'; document.querySelector('#send').click()", depot.display()));
        n.attendre("document.querySelector('#status')?.textContent === 'fini'", "le tour de l'atelier");
        n.attendre(&format!("!!document.querySelector('{sel} .espace')"), "le dépôt attaché sous « Dépôts »");
        let espace = n.evaluer(&format!("document.querySelector('{sel} .espace').textContent"));
        assert!(espace.as_str().unwrap_or_default().contains("rag3db-essai · essai"), "le dépôt et sa branche : {espace}");
        // La fin du premier index : une ligne de la page dans le chat de l'atelier, et le
        // rag du dépôt indexé dans la barre, sans recharger.
        n.attendre("!!document.querySelector('.fin-d-index')", "la ligne de fin d'index dans le chat de l'atelier");
        let ligne = n.evaluer("document.querySelector('.fin-d-index').textContent");
        let ligne = ligne.as_str().unwrap_or_default().to_string();
        assert!(ligne.starts_with("index de rag3db-essai · essai terminé") && ligne.contains("fichiers") && ligne.contains("symboles") && ligne.contains(" s"), "{ligne}");
        assert_eq!(n.evaluer("document.querySelectorAll('.message.assistant').length"), json!(1), "la ligne n'est pas un tour de l'agent");
        n.attendre(&format!("document.querySelector('{sel} .espace')?.textContent.includes('rag indexé')"), "le rag du dépôt indexé dans la barre");
        // The source is not the manifest, database, or the agent's parent directory.
        // The external judge knows the source path; it is not guessed from the card title.
        let source_root = depot.canonicalize().unwrap().display().to_string();
        // La carte sous l'appel d'attach_worktree : son titre, sa fin.
        let carte = "details.outil[data-outil=\"attach_worktree\"] + .ui-du-tour .carte-avancement";
        n.attendre(&format!("!!document.querySelector('{carte}')"), "la carte sous l'appel d'attach_worktree");
        let rendered = n.evaluer(&format!("document.querySelector('{carte}').textContent"));
        eprintln!("[index-card-identity] {}", json!({"phase":"card","source_root":source_root,"rendered":rendered}));
        assert!(rendered.as_str().unwrap_or_default().contains(&source_root), "actual indexed root missing from visible card: {rendered}");
        assert!(n.evaluer(&format!("document.querySelector('{carte}').textContent")).as_str().unwrap_or_default().contains("rag3db-essai · essai"), "le titre de la carte");
        n.attendre(&format!("document.querySelector('{carte}')?.dataset.etat === 'fini' && document.querySelector('{carte}').textContent.includes('terminé')"), "la carte dit la fin de l'index");

        assert_eq!(n.evaluer("window.__pas_rechargee ?? null"), json!(1), "la page s'est rechargée");
        // Rechargée : la carte reparaît, relue dans le tour (turn.ui), et dit l'index prêt.
        n.aller(&format!("{racine}/ide/code/{id}/chat"), "document.getElementById('lien')?.textContent === 'flux : ouvert'");
        n.attendre(&format!("document.querySelector('{carte}')?.dataset.etat === 'fini' && document.querySelector('{carte}').textContent.includes('index prêt')"), "la carte relue après le rechargement");

        let reopened = n.evaluer(&format!("document.querySelector('{carte}').textContent"));
        eprintln!("[index-card-identity] {}", json!({"phase":"reopened","source_root":source_root,"rendered":reopened}));
        assert!(reopened.as_str().unwrap_or_default().contains(&source_root), "source identity disappeared after reload: {reopened}");
        assert!(n.erreurs.is_empty(), "erreurs à la console : {:#?}", n.erreurs);
        drop(n);
        let (statut, _) = crate::daemon_host::tests::demander("POST", &format!("{racine}/arret"), Some("j"));
        assert_eq!(statut, 200);
        fil.join().unwrap();
    }

