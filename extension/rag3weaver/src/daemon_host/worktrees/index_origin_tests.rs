// Origin A must remain associated with the accepted index after branch B and a fresh host.
// Real tools and index; local embedding barrier, no model invocation.
use super::*;
use std::time::{Duration, Instant};

fn save_origin_evidence(value: &Value) {
    if let Ok(path) = std::env::var("ARCHI_INDEX_ORIGIN_EVIDENCE") {
        std::fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
    }
}

fn card_origin(value: &Value) -> Option<&Value> {
    value.get("index_origin").or_else(|| value.get("ui").and_then(Value::as_array)
        .and_then(|items| items.iter().find_map(|u| u.get("index_origin"))))
}

#[test]
fn a_started_index_keeps_its_origin_after_branch_change_and_host_reopen() {
        let d = tempfile::tempdir().unwrap();
        let depot = d.path().join("rag3db-essai");
        std::fs::create_dir_all(depot.join("src")).unwrap();
        for i in 0..15 {
            std::fs::write(depot.join(format!("src/f{i}.rs")), format!("pub fn f{i}() -> u32 {{ {i} }}\n")).unwrap();
        }
        for args in [&["init", "-q", "-b", "origin-a"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"], &["add", "-A"], &["commit", "-q", "-m", "le dépôt"]] {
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

        let head = || {
            let out = std::process::Command::new("git").arg("-C").arg(&depot).args(["rev-parse", "--verify", "HEAD"]).output().unwrap();
            assert!(out.status.success());
            String::from_utf8(out.stdout).unwrap().trim().to_string()
        };
        let commit_a = head();
        let model: ChatModel = Arc::new(|_| -> Result<Arc<dyn Llm>, String> {
            Err("no model is allowed in the native origin witness".into())
        });
        let host = Arc::new(hote(d.path(), model.clone()).with_racines_de_code(racines.clone()).with_runs_root(d.path().join("runs")));
        let indexed = host.hosted(&inscrit.manifest).unwrap();
        host.with_backend(&indexed, |b| b.catalog.lock().unwrap().note_measured_embedding_rate(
            crate::estimate::Rate::from_sample(100_000, Duration::from_secs(1)).unwrap(),
        ).unwrap()).unwrap();
        let session = host.open_session("native origin witness", None, Vec::new(), None);
        assert_eq!(host.close(Some(&session), &inscrit.manifest)["ok"], true);
        host.se_connaitre();
        let flux = Arc::new(Mutex::new(Vec::new()));
        host.ide_flux().abonner(Box::new(Capte(flux.clone())), None, None);
        let caller = host.hosted(&atelier).unwrap();
        let liberation = Libere(porte);
        let attached = host.with_backend(&caller, |b| b.call("attach_worktree", json!({"path":depot}))).unwrap().unwrap();
        let mut evidence = json!({"stage":"accepted_under_a", "expected_root":depot.canonicalize().unwrap(),
            "expected_branch_a":"origin-a", "expected_head_a":commit_a, "attached":attached});
        save_origin_evidence(&evidence);
        entre_rx.recv_timeout(Duration::from_secs(120)).expect("the real index entered its local embedding barrier");
        assert!(host.with_backend(&indexed, |b| crate::dataflow::index_nodes::indexings_running(&b.catalog)).unwrap() > 0);
        git(&depot, &["checkout", "-q", "-b", "origin-b"]);
        git(&depot, &["commit", "-q", "--allow-empty", "-m", "branch B, unchanged source bytes"]);
        let commit_b = head();
        assert_ne!(commit_a, commit_b, "the judge really changed HEAD");
        let current_b = host.with_backend(&caller, |b| b.call("show_progress", json!({"repo":depot}))).unwrap().unwrap();
        evidence["stage"] = json!("active_index_after_branch_b");
        evidence["expected_head_b"] = json!(commit_b);
        evidence["show_progress_b"] = current_b.clone();
        save_origin_evidence(&evidence);
        drop(liberation);
        let end = Instant::now() + Duration::from_secs(120);
        while !String::from_utf8_lossy(&flux.lock().unwrap()).contains("RepoIndexed") && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(String::from_utf8_lossy(&flux.lock().unwrap()).contains("RepoIndexed"), "real index never published a verdict");
        evidence["repo_events"] = json!(String::from_utf8_lossy(&flux.lock().unwrap()).to_string());
        evidence["close"] = host.close(Some(&session), &inscrit.manifest);
        evidence["stage"] = json!("closed_before_fresh_host");
        save_origin_evidence(&evidence);
        assert_eq!(evidence["close"]["ok"], true, "the indexed backend must close before a fresh host: {evidence}");
        drop(indexed);
        drop(caller);
        drop(host);
        let reopened_host = Arc::new(hote(d.path(), model).with_racines_de_code(racines).with_runs_root(d.path().join("runs")));
        reopened_host.se_connaitre();
        let reopened_target = reopened_host.hosted(&inscrit.manifest).unwrap();
        reopened_host.with_backend(&reopened_target, |_| ()).unwrap();
        let reopened_caller = reopened_host.hosted(&atelier).unwrap();
        let reopened = reopened_host.with_backend(&reopened_caller, |b| b.call("show_progress", json!({"repo":depot}))).unwrap().unwrap();
        evidence["show_progress_reopened"] = reopened.clone();
        evidence["stage"] = json!("fresh_host_show_progress_under_b");
        evidence["legacy_unknown_explicit"] = json!(reopened.to_string().contains("identité de lancement non conservée"));
        save_origin_evidence(&evidence);
        println!("INDEX_ORIGIN_EVIDENCE={evidence}");

        // Collect the whole A/B/reopen sequence before the first contract assertion.
        let origin_a = card_origin(&attached);
        assert!(origin_a.is_some_and(Value::is_object), "[first invariant: accepted index origin] the new index has no captured index_origin: {attached}");
        let origin_a = origin_a.unwrap();
        assert!(origin_a["execution_id"].as_str().is_some_and(|s| !s.is_empty()), "accepted index requires an execution id: {origin_a}");
        assert_eq!(origin_a["target"]["root"], evidence["expected_root"]);
        assert_eq!(origin_a["target"]["git"]["branch"], "origin-a");
        assert_eq!(origin_a["target"]["git"]["commit"], commit_a);
        assert_eq!(card_origin(&current_b), Some(origin_a), "changing branch must not relabel the running index");
        assert_eq!(card_origin(&reopened), Some(origin_a), "a fresh host must read the persisted execution origin, not current HEAD B");
}

/// The existing index graph returns a valid receipt without the host's new origin capsule.
/// Preserve it untouched, as an older receipt would be, then exercise the normal host reader.
#[test]
fn a_legacy_index_receipt_stays_unknown_after_branch_change_and_host_reopen() {
    let d = tempfile::tempdir().unwrap();
    let depot = d.path().join("legacy-repo");
    std::fs::create_dir_all(depot.join("src")).unwrap();
    for i in 0..15 {
        std::fs::write(depot.join(format!("src/f{i}.rs")), format!("pub fn f{i}() -> u32 {{ {i} }}\n")).unwrap();
    }
    for args in [&["init", "-q", "-b", "legacy-a"][..], &["config", "user.name", "Witness"], &["config", "user.email", "witness@example.org"], &["add", "-A"], &["commit", "-q", "-m", "legacy fixture"]] { git(&depot, args); }
    let workspace = d.path().join("workshop");
    std::fs::create_dir_all(&workspace).unwrap();
    let (atelier, roots) = atelier_pose(d.path(), &workspace);
    let source = roots.config.join("atelier/templates/backends/code/backend.json");
    let registered = crate::code_tree::add_files(&roots, &depot, &source.display().to_string(), Some("code-legacy-repo")).unwrap();
    let mut m: Value = serde_json::from_slice(&std::fs::read(&registered.manifest).unwrap()).unwrap();
    m["embeddings"]["address"] = json!(service_granite());
    m["embeddings"]["catch_up_on_open"] = json!(false);
    std::fs::write(&registered.manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let head = || {
        let output = std::process::Command::new("git").arg("-C").arg(&depot).args(["rev-parse", "--verify", "HEAD"]).output().unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap().trim().to_string()
    };
    let head_a = head();
    let model: ChatModel = Arc::new(|_| -> Result<Arc<dyn Llm>, String> { Err("no model allowed in legacy origin witness".into()) });
    let host = Arc::new(hote(d.path(), model.clone()).with_racines_de_code(roots.clone()).with_runs_root(d.path().join("runs")));
    host.se_connaitre();
    let target = host.hosted(&registered.manifest).unwrap();
    host.with_backend(&target, |b| b.catalog.lock().unwrap().note_measured_embedding_rate(
        crate::estimate::Rate::from_sample(100_000, Duration::from_secs(1)).unwrap(),
    ).unwrap()).unwrap();
    // Real unchanged graph entry: no stripping fields from a newly captured receipt, no fake journal.
    let legacy = host.with_backend(&target, |b| b.call("index", json!({"confirm":true}))).unwrap().unwrap();
    let original = serde_json::to_vec(&legacy).unwrap();
    let journal = super::super::journal_du_recu(&legacy).expect("the real index graph returned its journal");
    let capsule = crate::builtin_templates::state_dir_of(&registered.manifest).join("index-origin.json");
    let mut evidence = json!({"stage":"legacy_graph_receipt", "original_receipt":legacy,
        "original_blake3":format!("{}", blake3::hash(&original)), "expected_head_a":head_a,
        "journal":journal,"capsule_before_reopen":capsule.exists()});
    save_origin_evidence(&evidence);
    assert_eq!(legacy["validation"]["accepted"], true, "legacy receipt must be genuinely accepted: {evidence}");
    assert!(legacy.get("index_origin").is_none() && card_origin(&legacy).is_none(), "fixture is a real receipt without origin");
    let end = Instant::now() + Duration::from_secs(120);
    loop {
        let done = std::fs::read_to_string(&journal).ok().is_some_and(|s| s.lines().last().is_some_and(|l| l.starts_with(crate::dataflow::index_nodes::DONE_LINE)));
        let running = host.with_backend(&target, |b| crate::dataflow::index_nodes::indexings_running(&b.catalog)).unwrap();
        if done && running == 0 { break; }
        assert!(Instant::now() < end, "legacy index never completed: {evidence}");
        std::thread::sleep(Duration::from_millis(50));
    }
    evidence["journal_after_completion"] = json!(std::fs::read_to_string(&journal).unwrap());
    git(&depot, &["checkout", "-q", "-b", "legacy-b"]);
    git(&depot, &["commit", "-q", "--allow-empty", "-m", "new HEAD, same source bytes"]);
    let head_b = head();
    assert_ne!(head_a, head_b);
    evidence["expected_head_b"] = json!(head_b);
    let session = host.open_session("legacy origin fixture", None, Vec::new(), None);
    evidence["close"] = host.close(Some(&session), &registered.manifest);
    evidence["stage"] = json!("legacy_closed_under_b");
    save_origin_evidence(&evidence);
    assert_eq!(evidence["close"]["ok"], true);
    drop(target);
    drop(host);
    let reopened_host = Arc::new(hote(d.path(), model).with_racines_de_code(roots).with_runs_root(d.path().join("runs")));
    reopened_host.se_connaitre();
    let reopened_target = reopened_host.hosted(&registered.manifest).unwrap();
    reopened_host.with_backend(&reopened_target, |_| ()).unwrap();
    let caller = reopened_host.hosted(&atelier).unwrap();
    let response = reopened_host.with_backend(&caller, |b| b.call("show_progress", json!({"repo":depot}))).unwrap().unwrap();
    evidence["stage"] = json!("legacy_fresh_host_show_progress");
    evidence["show_progress"] = response.clone();
    evidence["capsule_after_show_progress"] = json!(capsule.exists());
    evidence["original_unchanged"] = json!(serde_json::to_vec(&legacy).unwrap() == original);
    save_origin_evidence(&evidence);
    println!("LEGACY_INDEX_ORIGIN_EVIDENCE={evidence}");
    assert_eq!(card_origin(&response), Some(&Value::Null), "[legacy invariant] unknown origin must be explicit, not rebuilt from HEAD: {response}");
    let text = response["result"].as_str().unwrap();
    assert!(text.contains("identité de lancement non conservée"), "unknown must be said explicitly: {response}");
    for forbidden in [head_a.as_str(), head_b.as_str(), "legacy-a", "legacy-b"] {
        assert!(!text.contains(forbidden), "no observed or published HEAD may be substituted for an unknown launch origin: {response}");
    }
    assert!(!capsule.exists(), "reading a legacy receipt must not mint a captured origin");
    assert_eq!(serde_json::to_vec(&legacy).unwrap(), original, "the original legacy receipt is never mutated");
}

/// The existing HTTP replay can recover exact terminal events while retained; it is not a durable lookup.
#[test]
fn http_replay_distinguishes_two_index_verdicts_and_says_when_they_are_gone() {
    use std::io::{Read, Write};
    use std::net::TcpStream;
    fn until(stream: &mut TcpStream, raw: &mut String, marker: &str) {
        let end = Instant::now() + Duration::from_secs(15);
        while !raw.contains(marker) {
            assert!(Instant::now() < end, "HTTP stream did not reach {marker}: {raw}");
            let mut bytes = [0u8; 8192];
            match stream.read(&mut bytes) {
                Ok(0) => panic!("HTTP stream closed before {marker}: {raw}"),
                Ok(n) => raw.push_str(&String::from_utf8_lossy(&bytes[..n])),
                Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {},
                Err(e) => panic!("HTTP read: {e}"),
            }
            assert!(raw.len() <= 2 * 1024 * 1024, "bounded synthetic replay exceeded fixture cap");
        }
    }
    fn connect(address: std::net::SocketAddr, path: &str, extra: &str) -> TcpStream {
        let mut s = TcpStream::connect_timeout(&address, Duration::from_secs(3)).unwrap();
        s.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
        write!(s, "GET {path} HTTP/1.1\r\nHost: localhost\r\nCookie: rag3weaver_ide=index-replay-only\r\n{extra}\r\n").unwrap();
        s
    }
    fn terminal_frames(raw: &str) -> Vec<Value> {
        raw.lines().filter_map(|l| l.strip_prefix("data: "))
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter(|v| v["evenement"]["kind"] == "RepoIndexed").collect()
    }
    let d = tempfile::tempdir().unwrap();
    let repo = d.path().join("replay-repo");
    std::fs::create_dir_all(repo.join("src")).unwrap();
    for i in 0..15 { std::fs::write(repo.join(format!("src/f{i}.rs")), format!("pub fn f{i}() -> u32 {{ {i} }}\n")).unwrap(); }
    for args in [&["init", "-q", "-b", "fixture"][..], &["config", "user.name", "Witness"], &["config", "user.email", "witness@example.org"], &["add", "-A"], &["commit", "-q", "-m", "first index corpus"]] { git(&repo, args); }
    let workspace = d.path().join("workshop");
    std::fs::create_dir_all(&workspace).unwrap();
    let (atelier, roots) = atelier_pose(d.path(), &workspace);
    let template = roots.config.join("atelier/templates/backends/code/backend.json");
    let registered = crate::code_tree::add_files(&roots, &repo, &template.display().to_string(), Some("code-replay-repo")).unwrap();
    let mut m: Value = serde_json::from_slice(&std::fs::read(&registered.manifest).unwrap()).unwrap();
    m["embeddings"]["address"] = json!(service_granite());
    m["embeddings"]["catch_up_on_open"] = json!(false);
    std::fs::write(&registered.manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let model: ChatModel = Arc::new(|_| -> Result<Arc<dyn Llm>, String> { Err("no model allowed in index terminal replay witness".into()) });
    let host = Arc::new(hote(d.path(), model).with_racines_de_code(roots).with_runs_root(d.path().join("runs")).with_user_token("index-replay-only".into()));
    host.se_connaitre();
    let target = host.hosted(&registered.manifest).unwrap();
    host.with_backend(&target, |b| b.catalog.lock().unwrap().note_measured_embedding_rate(
        crate::estimate::Rate::from_sample(100_000, Duration::from_secs(1)).unwrap(),
    ).unwrap()).unwrap();
    let session = host.open_session("terminal replay witness", None, Vec::new(), None);
    assert_eq!(host.close(Some(&session), &registered.manifest)["ok"], true);
    let live = Arc::new(Mutex::new(Vec::new()));
    host.ide_flux().abonner(Box::new(Capte(live.clone())), None, None);
    let caller = host.hosted(&atelier).unwrap();
    let mut receipts = Vec::new();
    let mut verdicts = Vec::new();
    for n in 0..2 {
        if n == 1 {
            assert_eq!(host.close(Some(&session), &registered.manifest)["ok"], true);
            std::fs::write(repo.join("src/second.rs"), "pub fn second() -> u32 { 16 }\n").unwrap();
            git(&repo, &["add", "-A"]);
            git(&repo, &["commit", "-q", "-m", "second index corpus"]);
        }
        let receipt = host.with_backend(&caller, |b| b.call("attach_worktree", json!({"path":repo}))).unwrap().unwrap();
        let execution = card_origin(&receipt).unwrap()["execution_id"].as_str().unwrap().to_string();
        let end = Instant::now() + Duration::from_secs(120);
        let verdict = loop {
            let raw = String::from_utf8_lossy(&live.lock().unwrap()).to_string();
            if let Some(v) = terminal_frames(&raw).into_iter().find(|v| v["evenement"]["execution_id"] == execution) { break v; }
            assert!(Instant::now() < end, "actual index did not finish: {execution}");
            std::thread::sleep(Duration::from_millis(50));
        };
        assert_eq!(verdict["evenement"]["ok"], true);
        assert_eq!(verdict["evenement"]["fichiers"], 15 + n);
        assert_eq!(verdict["evenement"]["symboles"], 15 + n);
        receipts.push(receipt);
        verdicts.push(verdict);
    }
    assert_ne!(verdicts[0]["evenement"]["execution_id"], verdicts[1]["evenement"]["execution_id"]);
    assert_eq!(verdicts[0]["backend"], verdicts[1]["backend"], "the fixture must forbid last-verdict-per-backend substitution");
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = crate::daemon_host::DaemonServer::new(tiny_http::Server::from_listener(listener, None).unwrap(), 3);
    struct Served(crate::daemon_host::Stopper, Option<std::thread::JoinHandle<()>>);
    impl Drop for Served { fn drop(&mut self) { self.0.stop(); if let Some(h) = self.1.take() { let _ = h.join(); } } }
    let stop = server.stopper();
    let h = host.clone();
    let _served = Served(stop, Some(std::thread::spawn(move || server.serve(h, Some("index-replay-only".into())))));
    // Same route and cookie as the page, with an explicit old cursor.
    host.ide_flux().publier("repos", &registered.manifest.display().to_string(), json!({"kind":"ReplayBoundary","tag":"retained-end"}));
    let mut replay = connect(address, "/ide/flux?sujets=repos&depuis=0", "");
    let mut retained = String::new();
    until(&mut replay, &mut retained, "retained-end");
    let recovered = terminal_frames(&retained);
    let mut evidence = json!({"stage":"retained_http_replay","receipts":receipts,"actual_verdicts":verdicts,"http_retained":retained});
    save_origin_evidence(&evidence);
    assert!(retained.starts_with("HTTP/1.1 200"), "real IDE route must accept the witness cookie");
    for actual in &verdicts {
        let found: Vec<_> = recovered.iter().filter(|v| v["evenement"]["execution_id"] == actual["evenement"]["execution_id"]).collect();
        assert_eq!(found, vec![actual], "retained replay must recover each exact verdict, never borrow the other execution");
    }
    drop(replay);
    // Exercise the named limit: unrelated global traffic can evict both terminal events.
    for i in 0..2050 { host.ide_flux().publier("witness-noise", "synthetic", json!({"kind":"Noise","n":i})); }
    host.ide_flux().publier("repos", &registered.manifest.display().to_string(), json!({"kind":"ReplayBoundary","tag":"evicted-end"}));
    let mut old = connect(address, "/ide/flux?sujets=repos", "Last-Event-ID: 0\r\n");
    let mut evicted = String::new();
    until(&mut old, &mut evicted, "evicted-end");
    evidence["http_evicted"] = json!(evicted);
    evidence["stage"] = json!("retained_then_evicted_http_replay");
    save_origin_evidence(&evidence);
    println!("INDEX_TERMINAL_READ_EVIDENCE={evidence}");
    assert!(evicted.contains("event: lacune"), "eviction must say the gap, not silently use the latest backend verdict");
    assert!(terminal_frames(&evicted).is_empty(), "the replay no longer has either verdict; this is unknown, not an index failure");
    for receipt in &receipts { assert!(card_origin(receipt).unwrap().is_object(), "original received origins stay intact"); }
}
