//! Real bootstrap API on a virgin config, no host/index/provider and no preinstallation.
use super::*;
use serde_json::json;
use std::{collections::BTreeMap,sync::{Mutex,mpsc},thread,time::Duration};

fn tree(root:&Path)->BTreeMap<String,String> {
    fn walk(base:&Path,p:&Path,out:&mut BTreeMap<String,String>) {
        for entry in std::fs::read_dir(p).unwrap() {
            let e=entry.unwrap();let path=e.path();let kind=e.file_type().unwrap();
            if kind.is_dir(){walk(base,&path,out);continue}
            let rel=path.strip_prefix(base).unwrap().to_string_lossy().to_string();
            if rel=="backends/atelier/backend.json" {continue}
            let value=if kind.is_symlink(){format!("link:{}",std::fs::read_link(&path).unwrap().display())}
                else{blake3::hash(&std::fs::read(&path).unwrap()).to_hex().to_string()};
            out.insert(rel,value);
        }
    }
    let mut out=BTreeMap::new();walk(root,root,&mut out);out
}
fn snapshot(manifest:&Path,roots:&Roots,launch:&Path,expected:&BTreeMap<String,String>)->Value {
    let bytes=std::fs::read(manifest).unwrap();let m:Value=serde_json::from_slice(&bytes).unwrap();
    let templates=roots.config.join("atelier/templates");
    let book=std::fs::read(crate::builtin_templates::livre_of(manifest)).ok().and_then(|b|serde_json::from_slice::<Value>(&b).ok());
    let bookkeeping_matches=book.as_ref().is_some_and(|v|v["written"]==json!(blake3::hash(&bytes).to_hex().to_string()));
    json!({"manifest":manifest,"typed_valid":serde_json::from_value::<crate::backend::BackendManifest>(m.clone()).is_ok(),
        "database_correct":m["database"]==json!(roots.data.join("atelier.rag3db")),"root_correct":m["workspace"]["root"]==json!(launch),
        "launched_from_correct":m["workspace"]["launched_from"]==json!(launch),"templates_complete":tree(&templates)==*expected,
        "bookkeeping_exists":crate::builtin_templates::livre_of(manifest).is_file(),"bookkeeping_matches":bookkeeping_matches})
}
struct Calls { release:mpsc::Sender<()>,handles:Vec<thread::JoinHandle<Value>> }
impl Drop for Calls {fn drop(&mut self){let _=self.release.send(());for h in self.handles.drain(..){let _=h.join();}}}
#[test]
fn virgin_atelier_is_published_complete_once_for_two_concurrent_callers() {
    let d=tempfile::tempdir().unwrap();let roots=Roots{config:d.path().join("config"),data:d.path().join("data")};
    let launch=d.path().join("launch");let home=d.path().join("home");std::fs::create_dir(&launch).unwrap();std::fs::create_dir(&home).unwrap();
    let pristine=!roots.config.exists()&&!roots.data.exists();assert!(pristine,"no preinstalled atelier or data");
    let expected=tree(&crate::builtin_templates::root().unwrap());
    let (copied_tx,copied_rx)=mpsc::channel();let (release_tx,release_rx)=mpsc::channel();let release_rx=Mutex::new(release_rx);
    assert!(ATELIER_TEMPLATE_COPIED_FOR_TEST.set(Box::new(move |_| {
        if thread::current().name()==Some("atelier-first") {
            copied_tx.send(()).unwrap();release_rx.lock().unwrap().recv_timeout(Duration::from_secs(15)).unwrap();
        }
    })).is_ok());
    let call=|r:Roots,l:PathBuf,h:PathBuf,e:BTreeMap<String,String>|->Value {
        match poser_l_atelier(&r,&l,Some(&h)) {
            Ok((m,new,root))=>json!({"ok":true,"created":new,"posed_root":root,"snapshot":snapshot(&m,&r,&l,&e)}),
            Err(error)=>json!({"ok":false,"error":error})
        }
    };
    let mut calls=Calls{release:release_tx,handles:Vec::new()};
    let (r,l,h,e)=(roots.clone(),launch.clone(),home.clone(),expected.clone());
    calls.handles.push(thread::Builder::new().name("atelier-first".into()).spawn(move||call(r,l,h,e)).unwrap());
    copied_rx.recv_timeout(Duration::from_secs(30)).unwrap();
    let manifest=roots.config.join("atelier/templates/backends/atelier/backend.json");let final_visible_while_held=manifest.is_file();
    let (started_tx,started_rx)=mpsc::channel();let (early_tx,early_rx)=mpsc::channel();
    let (r,l,h,e)=(roots.clone(),launch.clone(),home.clone(),expected.clone());
    calls.handles.push(thread::Builder::new().name("atelier-second".into()).spawn(move||{started_tx.send(()).unwrap();let v=call(r,l,h,e);let _=early_tx.send(v.clone());v}).unwrap());
    started_rx.recv_timeout(Duration::from_secs(10)).unwrap();let early=early_rx.recv_timeout(Duration::from_secs(2)).ok();
    calls.release.send(()).unwrap();let first=calls.handles.remove(0).join().unwrap();let second=calls.handles.remove(0).join().unwrap();
    let final_snapshot=snapshot(&manifest,&roots,&launch,&expected);
    let observed=json!({"initially_pristine":pristine,"final_visible_while_held":final_visible_while_held,"early_second":early,
        "first":first,"second":second,"final_snapshot":final_snapshot,"expected_template_entries":expected.len()});
    // The private evidence is kept only where its destination is given (5 Dec 2026: a witness of the lib needs none).
    if let Ok(path)=std::env::var("RECHERCHE_ATELIER_EVIDENCE"){std::fs::write(path,serde_json::to_vec_pretty(&observed).unwrap()).unwrap();}
    eprintln!("ATELIER_BOOTSTRAP_OBSERVED {observed}");
    assert!(!final_visible_while_held,"[atelier-publication] copied template is not yet a configured, complete atelier");
    assert!(observed["first"]["ok"]==true&&observed["second"]["ok"]==true);
    assert_eq!(observed["first"]["created"],true);assert_eq!(observed["second"]["created"],false);
    assert_eq!(observed["first"]["snapshot"]["manifest"],observed["second"]["snapshot"]["manifest"]);
    for key in ["first","second"] {for check in ["typed_valid","database_correct","root_correct","launched_from_correct","templates_complete","bookkeeping_exists","bookkeeping_matches"] {
        assert_eq!(observed[key]["snapshot"][check],true,"complete at return: {key}/{check}");
    }}
    for check in ["typed_valid","database_correct","root_correct","launched_from_correct","templates_complete","bookkeeping_exists","bookkeeping_matches"] {assert_eq!(observed["final_snapshot"][check],true);}
}
