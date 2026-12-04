// First index completion after the requesting task has ended its first turn.
// No runtime change: real index, controlled local embedder, callback model only.
use super::*;
use std::time::{Duration, Instant};

#[test]
fn a_completed_first_index_wakes_its_finished_requesting_task_once() {
        let d = tempfile::tempdir().unwrap();
        let depot = d.path().join("rag3db-essai");
        std::fs::create_dir_all(depot.join("src")).unwrap();
        for i in 0..15 {
            std::fs::write(depot.join(format!("src/f{i}.rs")), format!("pub fn f{i}() -> u32 {{ {i} }}\n")).unwrap();
        }
        for args in [&["init", "-q", "-b", "essai"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"], &["add", "-A"], &["commit", "-q", "-m", "le dépôt"]] {
            git(&depot, args);
        }
        let racine = d.path().join("poste");
        std::fs::create_dir_all(&racine).unwrap();
        let (atelier, racines) = atelier_pose(d.path(), &racine);
        // Ticket activation/résidence, rouge d'union : 200 fichiers ne sont
        // pas une barrière. Garder un vrai index actif jusqu'aux deux reçus.
        struct Libere(Arc<(Mutex<bool>, std::sync::Condvar)>);
        impl Drop for Libere {
            fn drop(&mut self) {
                let (verrou, reveil) = &*self.0;
                *verrou.lock().unwrap_or_else(|p| p.into_inner()) = true;
                reveil.notify_all();
            }
        }
        struct GraniteControle {
            porte: Arc<(Mutex<bool>, std::sync::Condvar)>,
            entre: std::sync::mpsc::Sender<()>,
        }
        impl crate::embedder::Embedder for GraniteControle {
            fn name(&self) -> &str { "granite-278m" }
            fn dim(&self) -> usize { 768 }
            fn embed(&self, textes: &[String]) -> Result<Vec<Vec<f32>>, crate::embedder::EmbedError> {
                let _ = self.entre.send(());
                let (verrou, reveil) = &*self.porte;
                let debut = std::time::Instant::now();
                let mut libre = verrou.lock().unwrap_or_else(|p| p.into_inner());
                while !*libre {
                    // 300 s of a shut gate: the witness frees it once its assertions are done, which a loaded machine
                    // (a whole lib at the pusher, with reindexings) slows; the bound only keeps it from hanging.
                    let reste = std::time::Duration::from_secs(300).saturating_sub(debut.elapsed());
                    if reste.is_zero() { return Err(crate::embedder::EmbedError::Timeout); }
                    libre = reveil.wait_timeout(libre, reste).unwrap_or_else(|p| p.into_inner()).0;
                }
                Ok(textes.iter().map(|_| { let mut v = vec![0.0; 768]; v[0] = 1.0; v }).collect())
            }
        }
        let porte = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
        let (entre, entre_rx) = std::sync::mpsc::channel();
        let adresse = servir(Arc::new(GraniteControle { porte: porte.clone(), entre }));
        let source = racines.config.join("atelier/templates/backends/code/backend.json");
        let inscrit = crate::code_tree::add_files(&racines, &depot, &source.display().to_string(), Some("code-rag3db-essai")).unwrap();
        let mut m: Value = serde_json::from_slice(&std::fs::read(&inscrit.manifest).unwrap()).unwrap();
        m["embeddings"]["address"] = json!(adresse);
        m["embeddings"]["catch_up_on_open"] = json!(false);
        std::fs::write(&inscrit.manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();

        // The requesting task owns a real disposable Git workspace.
        for args in [&["init", "-q", "-b", "fixture"][..], &["config", "user.name", "Witness"], &["config", "user.email", "witness@example.org"]] { git(&racine, args); }
        std::fs::write(racine.join("README.md"), "Disposable requesting task.\n").unwrap();
        git(&racine, &["add", "-A"]);
        git(&racine, &["commit", "-q", "-m", "request workspace"]);
        let boundaries = Arc::new(Mutex::new(Vec::<String>::new()));
        let chemin = depot.display().to_string();
        let model: ChatModel = {
            let boundaries = boundaries.clone();
            Arc::new(move |_| -> Result<Arc<dyn Llm>, String> {
                let (boundaries, chemin) = (boundaries.clone(), chemin.clone());
                Ok(Arc::new(CallbackLlm::new("local-index-witness", 32768, move |turns, opts, sink| {
                    let boundary = turns.iter().rposition(|t| t.role == "user").unwrap_or(0);
                    if turns[boundary..].iter().all(|t| t.role != "tool") {
                        boundaries.lock().unwrap().push(turns[boundary].content.clone());
                    }
                    let tool = turns[boundary..].iter().any(|t| t.role == "tool");
                    let resumed = boundaries.lock().unwrap().len() > 1;
                    let (name, args) = if tool || resumed {
                        ("step_done", json!({"item":"", "succeeded":true, "done":if resumed {"Index terminé : utilisatrice prévenue."} else {"Index lancé en fond."}, "remaining":""}))
                    } else { ("attach_worktree", json!({"path":chemin})) };
                    let text = if name == "step_done" {
                        if resumed { "Le premier index est terminé. Je te préviens de son résultat ; ce tour est terminé." }
                        else { "Le premier index est lancé en fond. Ce premier tour est terminé ; je te préviendrai du résultat." }
                    } else { "" };
                    MockLlm::new(text).with_context_len(32768).with_tool_calls(vec![(name.to_string(), args.to_string())]).generate(turns, opts, sink)
                })))
            })
        };
        let host = Arc::new(hote(d.path(), model).with_racines_de_code(racines).with_runs_root(d.path().join("runs")));
        let lie = host.hosted(&inscrit.manifest).unwrap();
        host.with_backend(&lie, |b| b.catalog.lock().unwrap().note_measured_embedding_rate(
            crate::estimate::Rate::from_sample(100_000, Duration::from_secs(1)).unwrap(),
        ).unwrap()).unwrap();
        let session = host.open_session("index fixture preparation", None, Vec::new(), None);
        assert_eq!(host.close(Some(&session), &inscrit.manifest)["ok"], true);
        host.se_connaitre();
        let flux = Arc::new(Mutex::new(Vec::new()));
        let flux_second = Arc::new(Mutex::new(Vec::new()));
        host.ide_flux().abonner(Box::new(Capte(flux.clone())), None, None);
        host.ide_flux().abonner(Box::new(Capte(flux_second.clone())), None, None);
        let parent = host.hosted(&atelier).unwrap();
        host.with_backend(&parent, |_| ()).unwrap();
        let liberation = Libere(porte);
        host.post_to_teammate(&parent.id, "index-requester", "lucie", "request", None,
            "Attache ce worktree et lance son premier index, termine ce tour ; préviens-moi quand il sera terminé.",
            &json!({"by":{"kind":"human","client":"fixture"}})).unwrap();
        let files = host.teammate_files(&parent.id, "index-requester").unwrap();
        let wait = |seconds: u64, predicate: &dyn Fn() -> bool| {
            let end = Instant::now() + Duration::from_secs(seconds);
            while !predicate() && Instant::now() < end { std::thread::sleep(Duration::from_millis(50)); }
            predicate()
        };
        let ended = || files.mailbox().iter().filter(|l| l["kind"] == "ended").count();
        assert!(wait(60, &|| ended() == 1), "first turn did not end: {:#?}", files.mailbox());
        let first_mailbox = files.mailbox();
        let first_visible = first_mailbox.iter().filter(|l| l["from"] == "teammate" && l["kind"] == "report"
            && l["text"].as_str().is_some_and(|t| t.contains("Le premier index est lancé en fond."))).count();
        let first_normal = first_visible == 1
            && !first_mailbox.iter().any(|l| l["answered_nothing"] == true)
            && first_mailbox.iter().any(|l| l["kind"] == "step_done" && l["succeeded"] == true);
        let before_release = json!({"stage":"first_turn_before_index_release", "first_normal":first_normal,
            "first_visible_reports":first_visible, "mailbox":first_mailbox,
            "repo_events":String::from_utf8_lossy(&flux.lock().unwrap()).to_string()});
        if let Ok(path) = std::env::var("ARCHI_INDEX_WAKE_EVIDENCE") {
            std::fs::write(path, serde_json::to_vec_pretty(&before_release).unwrap()).unwrap();
        }
        assert!(first_normal, "first invariant: normal ended turn with one actual visible reply before releasing index: {before_release}");
        entre_rx.recv_timeout(Duration::from_secs(120)).expect("the real vector index reached the barrier after the request");
        assert!(host.with_backend(&lie, |b| crate::dataflow::index_nodes::indexings_running(&b.catalog)).unwrap() > 0);
        assert!(!String::from_utf8_lossy(&flux.lock().unwrap()).contains("RepoIndexed"), "completion cannot precede barrier release");
        drop(liberation);
        assert!(wait(120, &|| String::from_utf8_lossy(&flux.lock().unwrap()).contains("RepoIndexed")), "real index never published completion");
        let woke = wait(10, &|| ended() == 2);
        let evidence = json!({"stage":"after_index_completion", "first_normal":first_normal,
            "first_visible_reports":first_visible,"first_mailbox":first_mailbox,
            "mailbox":files.mailbox(),"boundaries":*boundaries.lock().unwrap(),
            "repo_events":String::from_utf8_lossy(&flux.lock().unwrap()).to_string(),
            "second_subscriber":String::from_utf8_lossy(&flux_second.lock().unwrap()).to_string(),
            "ended":ended(),"second_turn_ended":woke});
        println!("FIRST_INDEX_WAKE_EVIDENCE={evidence}");
        if let Ok(path) = std::env::var("ARCHI_INDEX_WAKE_EVIDENCE") {
            std::fs::write(path, serde_json::to_vec_pretty(&evidence).unwrap()).unwrap();
        }
        assert!(woke, "RepoIndexed must wake the requesting task after its first ended turn; evidence: {evidence}");
        assert_eq!(ended(), 2, "one completion, one additional turn");
        assert_eq!(files.mailbox().iter().filter(|l| l["from"] == "background" && l["kind"] == "message").count(), 1);
        assert_eq!(files.mailbox().iter().filter(|l| l["from"] == "teammate" && l["kind"] == "report"
            && l["text"].as_str().is_some_and(|t| t.contains("Le premier index est terminé."))).count(), 1,
            "one actual visible completion reply, not the step_done.done field");
        assert!(!files.mailbox().iter().any(|l| l["answered_nothing"] == true), "both turns end normally");
}
