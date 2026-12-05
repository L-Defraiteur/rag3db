//! Same fixture and oracle on both bases; no-index host attachment, not a TTY project journey.
use super::HoteDesWorktrees;
use crate::daemon_host::{atelier_fichiers::tests::atelier, DaemonHost};
use serde_json::{json, Value};
use std::{path::Path, sync::{Arc, Mutex, mpsc}, thread, time::{Duration, Instant}};

fn resolutions(host: &DaemonHost, root: &Path) -> Vec<Value> {
    host.racines_de_code().unwrap().registered_manifests().into_iter().filter_map(|m| {
        let v: Value = serde_json::from_slice(&std::fs::read(&m).ok()?).ok()?;
        let matches = v["workspace"]["root"].as_str().and_then(|p| Path::new(p).canonicalize().ok()).as_deref() == Some(root);
        if !matches { return None }
        let h = host.hosted(&m).unwrap();
        Some(json!({"manifest":m,"database":v["database"],"label":v["name"],"id":h.id}))
    }).collect()
}

fn attempt(host: Arc<DaemonHost>, parent: String, root: std::path::PathBuf) -> Value {
    let began = Instant::now();
    let result = HoteDesWorktrees { hote:Arc::downgrade(&host), backend:parent }.attach_with(&root,false);
    json!({"ok":result.is_ok(),"error":result.as_ref().err(),"text":result.as_ref().ok().map(|r|&r.text),
        "canonical_root":root,"resolutions":resolutions(&host,&root),"elapsed_ms":began.elapsed().as_millis()})
}

struct Workers { release:mpsc::Sender<()>, handles:Vec<thread::JoinHandle<Value>> }
impl Drop for Workers {
    fn drop(&mut self) {
        let _ = self.release.send(());
        for h in self.handles.drain(..) { let _ = h.join(); }
    }
}

#[test]
fn concurrent_no_index_attachment_resolves_one_canonical_target_twice() {
    let d = tempfile::tempdir().unwrap();
    let a = atelier(d.path());
    let root = d.path().join("multi-root");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("README.fixture"),"Synthetic non-Git parent; do not index.\n").unwrap();
    let root = root.canonicalize().unwrap();
    let config = a.host.racines_de_code().unwrap();
    let reserved = config.config.join(crate::code_tree::name_of_tree(&root).unwrap());
    let (created_tx,created_rx) = mpsc::channel();
    let (release_tx,release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    assert!(crate::code_tree::REGISTRATION_DIRECTORY_CREATED_FOR_TEST.set(Box::new(move |folder| {
        if folder == reserved && thread::current().name() == Some("registration-first") {
            created_tx.send(()).unwrap();
            release_rx.lock().unwrap().recv_timeout(Duration::from_secs(15)).expect("controller releases first creator without requiring second inside lock");
        }
    })).is_ok(),"one publication gate per isolated test process");
    let mut workers = Workers { release:release_tx,handles:Vec::new() };
    let (host,parent,path)=(a.host.clone(),a.h.id.clone(),root.clone());
    workers.handles.push(thread::Builder::new().name("registration-first".into()).spawn(move || attempt(host,parent,path)).unwrap());
    created_rx.recv_timeout(Duration::from_secs(30)).expect("first creator reaches directory reservation");
    let held = json!({"directory_exists":reserved_path(&config,&root).is_dir(),
        "manifest_exists":config.manifest(&crate::code_tree::name_of_tree(&root).unwrap()).exists(),
        "matching_registrations":resolutions(&a.host,&root).len()});
    let (started_tx,started_rx)=mpsc::channel();
    let (early_tx,early_rx)=mpsc::channel();
    let (host,parent,path)=(a.host.clone(),a.h.id.clone(),root.clone());
    workers.handles.push(thread::Builder::new().name("registration-second".into()).spawn(move || {
        started_tx.send(()).unwrap();
        let v=attempt(host,parent,path); let _=early_tx.send(v.clone());v
    }).unwrap());
    started_rx.recv_timeout(Duration::from_secs(10)).unwrap();
    // The controller waits outside registration. No barrier asks two actors to enter a lock.
    let early = early_rx.recv_timeout(Duration::from_secs(2)).ok();
    workers.release.send(()).unwrap();
    let first=workers.handles.remove(0).join().unwrap();
    let second=workers.handles.remove(0).join().unwrap();
    let final_targets=resolutions(&a.host,&root);
    let db_files=std::fs::read_dir(&config.data).unwrap().filter_map(Result::ok)
        .filter(|e|e.path().extension().is_some_and(|x|x=="rag3db")).count();
    let mut indexings=Vec::new();
    for t in &final_targets {
        let m=Path::new(t["manifest"].as_str().unwrap());let h=a.host.hosted(m).unwrap();
        indexings.push(a.host.with_backend(&h,|b|crate::dataflow::index_nodes::indexings_running(&b.catalog)).unwrap());
    }
    let observed=json!({"phase":"after_two_attempts_before_assertions","root":root,"config":config.config,
        "prepublication":held,"second_returned_before_release":early.is_some(),"early_second":early,
        "first":first,"second":second,"final_targets":final_targets,"database_files":db_files,"indexings_running":indexings});
    // Private evidence, written only when its destination is given: a pass without it is still a full run.
    if let Ok(p) = std::env::var("RECHERCHE_CONCURRENT_ATTACH_EVIDENCE") { std::fs::write(p,serde_json::to_vec_pretty(&observed).unwrap()).unwrap(); }
    eprintln!("CONCURRENT_ATTACHMENT_OBSERVED {observed}");
    assert_eq!(observed["prepublication"],json!({"directory_exists":true,"manifest_exists":false,"matching_registrations":0}));
    assert!(observed["first"]["ok"]==true && observed["second"]["ok"]==true,"[same-root: two accepted resolutions] {observed}");
    let one=observed["first"]["resolutions"].as_array().unwrap();let two=observed["second"]["resolutions"].as_array().unwrap();
    assert_eq!(one.len(),1);assert_eq!(two.len(),1);assert_eq!(one,two,"both requests return the same canonical registered identity");
    assert_eq!(observed["final_targets"].as_array().unwrap().len(),1);assert_eq!(db_files,1);
    assert!(indexings.iter().all(|n|*n==0),"no index started");
    assert!(super::attached_without_index(Path::new(observed["final_targets"][0]["manifest"].as_str().unwrap())));
}

fn reserved_path(config:&crate::code_tree::Roots,root:&Path)->std::path::PathBuf {
    config.config.join(crate::code_tree::name_of_tree(root).unwrap())
}
