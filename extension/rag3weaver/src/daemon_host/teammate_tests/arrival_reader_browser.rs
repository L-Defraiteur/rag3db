//! UI receipt -> actual ephemeral advice -> real reader -> published cell, local script only.
use super::*;
use crate::daemon_host::{DaemonHost,DaemonServer,navigateur::{Navigateur,navigateur_ou_saut,film::Film}};
use base64::Engine;
use std::path::{Path,PathBuf};
use std::time::{Duration,Instant};
fn save(root:&Path,name:&str,v:&Value){std::fs::write(root.join(name),serde_json::to_vec_pretty(v).unwrap()).unwrap();}
fn hold(n:&mut Navigateur,seconds:u64){let until=Instant::now()+Duration::from_secs(seconds);while Instant::now()<until{n.evaluer("document.body.offsetHeight");std::thread::sleep(Duration::from_millis(100));}}
struct Cleanup{host:Arc<DaemonHost>,base:String,server:Option<std::thread::JoinHandle<()>>,proof:PathBuf}
impl Drop for Cleanup{fn drop(&mut self){
    let (rc,reply)=crate::daemon_host::tests::demander("POST",&format!("{}/arret",self.base),Some("j"));
    let joined=self.server.take().map(|t|t.join().is_ok()).unwrap_or(true);let rest=self.host.shutdown();
    save(&self.proof,"closure.json",&json!({"status":rc,"reply":reply,"joined":joined,"remaining_backends":rest,"during_panic":std::thread::panicking()}));
}}
#[test]
fn a_selected_xlsx_is_advised_read_and_its_cell_visible_in_hd(){
    assert!(crate::workspace_documents::available(),"matching trusted sibling docparse required, no skipped green");
    let proof=PathBuf::from(std::env::var_os("BANC_ARRIVAL_HD_PROOF").expect("private PC proof"));std::fs::create_dir_all(&proof).unwrap();
    let d=tempfile::tempdir().unwrap();let (_,manifest)=depot_inscrit(d.path(),false);
    let captured=Arc::new(Mutex::new(Vec::<Value>::new()));let frames=captured.clone();let out=proof.clone();
    let model:ChatModel=Arc::new(move |_|{
        let frames=frames.clone();let out=out.clone();
        Ok(Arc::new(CallbackLlm::new("arrival-reader-browser-script",32768,move |turns,opts,sink|{
            let notice=turns.iter().rev().find(|t|t.metadata.as_ref().is_some_and(|m|m["kind"]=="attachment_format_hint"));
            let advice=notice.and_then(|t|t.content.split_once(": ")).and_then(|(_,v)|serde_json::from_str::<Value>(v).ok());
            let replies=turns.iter().filter(|t|t.role=="tool").collect::<Vec<_>>();
            let frame=json!({"advice":advice,"turns":turns,"tools":opts.tools.iter().map(|t|json!({"name":t.name,"description":t.description,"parameters":t.parameters})).collect::<Vec<_>>()});
            {let mut f=frames.lock().unwrap();f.push(frame.clone());save(&out,"model-frames.json",&json!(*f));}
            if replies.is_empty(){let a=&frame["advice"]["action"];
                if a["tool"]!="read_document"{return Err(crate::llm::LlmError::Model("script stops: actual advice lacks offered reader".into()));}
                return answer(turns,opts,sink,"",vec![(a["tool"].as_str().unwrap().into(),a["arguments"].to_string())]);
            }
            let actual:Value=serde_json::from_str(&replies[0].content).unwrap_or(Value::Null);
            let visible=actual["result"]["segments"].to_string();save(&out,"actual-reader.json",&actual);
            answer(turns,opts,sink,&visible,vec![("step_done".into(),json!({"item":"","succeeded":true,"done":"Cellules lues et repères publiés.","remaining":""}).to_string())])
        })) as Arc<dyn Llm>)
    });
    let host=Arc::new(hote(d.path(),model).with_user_token("local-user-fixture".into()).with_task_attachment_reception(4096).unwrap().with_modele_nomme(Arc::new(|_|Err("no provider or named model admitted in local browser witness".into()))).with_runs_root(proof.join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();let h=host.hosted(&manifest).unwrap();host.ouvrir_une_tache(&h.id,"arrival-reader-hd").unwrap();
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let addr=listener.local_addr().unwrap();assert_ne!(addr.port(),7991);let base=format!("http://{addr}");
    let server=tiny_http::Server::from_listener(listener,None).unwrap();let hs=host.clone();let thread=std::thread::spawn(move||DaemonServer::new(server,2).serve(hs,Some("j".into())));
    let _cleanup=Cleanup{host:host.clone(),base:base.clone(),server:Some(thread),proof:proof.clone()};
    let bytes=include_bytes!("../../../tests/fixtures/attachment-reception/synthetic.xlsx");let selected=d.path().join("selected-piece.xlsx");std::fs::write(&selected,bytes).unwrap();
    let bin=navigateur_ou_saut("arrival-reader-hd").expect("real browser required");let mut n=Navigateur::lancer(&bin);let _=n.end_the_film();
    let entry=host.issue_entry_code(Some("local-user-fixture")).unwrap();
    n.aller(&format!("{base}/ide/entrer?code={entry}"),"location.pathname.startsWith('/ide/')");
    n.aller(&format!("{base}/ide/code/{}/taches/arrival-reader-hd",h.id),"!!document.querySelector('[data-task-thread] [data-editor]')");
    n.start_filming_attachment_hd(Film::new(&proof.join("film"),"Scripted XLSX receipt advice reader and visible cell HD"));
    assert_eq!(n.evaluer("[innerWidth,innerHeight,devicePixelRatio]"),json!([1920,1080,1]));
    n.evaluer(r#"(()=>{window.__receipts=[];const f=window.fetch;window.fetch=async function(i,o){const r=await f.call(this,i,o);if(String(i).endsWith('/ide/teammate/mailbox')&&o?.method==='POST')window.__receipts.push({request:JSON.parse(o.body),status:r.status,response:await r.clone().json()});return r};return true})()"#);
    hold(&mut n,2);
    let doc=n.commande("DOM.getDocument",json!({}));let node=n.commande("DOM.querySelector",json!({"nodeId":doc["root"]["nodeId"],"selector":"[data-task-thread] input[type=file]"}));
    n.commande("DOM.setFileInputFiles",json!({"nodeId":node["nodeId"],"files":[selected]}));
    n.attendre("document.querySelectorAll('[data-task-thread] [data-attached] li').length===1","real XLSX file selected");
    save(&proof,"selected-ui.json",&n.evaluer("({attached:document.querySelector('[data-attached]').innerText,files:[...document.querySelector('[data-task-thread] input[type=file]').files].map(f=>({name:f.name,size:f.size,type:f.type}))})"));
    n.evaluer("document.querySelector('[data-task-thread] [data-editor]').focus();true");n.commande("Input.insertText",json!({"text":"Quelles valeurs contient la pièce jointe ? Donne leurs repères."}));hold(&mut n,3);
    n.cliquer("[data-thread-send]");n.attendre("window.__receipts.length===1","actual UI mailbox receipt");let receipt=n.evaluer("window.__receipts[0]");save(&proof,"ui-receipt.json",&receipt);
    let sent=base64::engine::general_purpose::STANDARD.decode(receipt["request"]["attachments"][0]["data_base64"].as_str().expect("real document envelope")).unwrap();assert_eq!(sent,bytes);assert_eq!(receipt["status"],200);assert_eq!(receipt["response"]["result"]["line"]["by"]["kind"],"human");
    n.attendre("document.querySelector('[data-task-thread]').innerText.includes('attachment-witness-only')&&document.querySelector('[data-task-thread]').innerText.includes('Synthetic')","real reader cell and anchor visible in task thread");
    let files=host.teammate_files(&h.id,"arrival-reader-hd").unwrap();let task=host.tache(&h.id,"arrival-reader-hd").unwrap();let chat=host.chat_state(&task.id).unwrap();
    save(&proof,"published-proof.json",&json!({"base":base,"parent_id":h.id,"task_id":task.id,"mailbox":files.mailbox(),"chat":chat,"model_frames":*captured.lock().unwrap(),"dom":n.evaluer("({text:document.querySelector('[data-task-thread]').innerText,viewport:[innerWidth,innerHeight,devicePixelRatio]})"),"decisions_scripted":true,"paid_calls":0}));
    let actual:Value=serde_json::from_slice(&std::fs::read(proof.join("actual-reader.json")).unwrap()).unwrap();
    assert!(actual["result"]["segments"].as_array().unwrap().iter().any(|s|s["text"]=="attachment-witness-only"&&s["source"]["Cell"]["sheet"]=="Synthetic"&&s["source"]["Cell"]["row"]==0&&s["source"]["Cell"]["col"]==0));
    hold(&mut n,8);
    let mailbox=files.mailbox();let final_dom=n.evaluer("({text:document.querySelector('[data-task-thread]').innerText,running:document.querySelector('[data-task-thread]').dataset.running,human:!document.querySelector('[data-not-in-her-name]')})");
    save(&proof,"terminal-proof.json",&json!({"mailbox":mailbox,"dom":final_dom,"frames":*captured.lock().unwrap()}));
    let movie=n.end_the_film().unwrap();save(&proof,"film.json",&json!({"movie":movie,"reception":"opt-in synthetic XLSX1387bytes, not business stock or public default","no_provider":true}));assert!(movie.is_ok());
    assert_eq!(final_dom["human"],true,"actual user entry required");
    assert_eq!(final_dom["running"],"false","turn must really end");
    let ended=mailbox.iter().filter(|l|l["kind"]=="ended").collect::<Vec<_>>();
    assert_eq!(ended.len(),1,"one real host terminal event");
    assert_eq!(ended[0]["text"],"fait sans plan","successful turn, not safety stop");
    assert_eq!(mailbox.iter().filter(|l|l["kind"]=="step_done").count(),1,"exactly one accepted closure");
    assert_eq!(captured.lock().unwrap().len(),2,"one reader then one textual answer and closure, no repeated loop");
    let step=mailbox.iter().find(|l|l["kind"]=="step_done").unwrap();
    let lines=final_dom["text"].as_str().unwrap().lines().map(str::trim).filter(|s|!s.is_empty()).collect::<Vec<_>>();
    let head=step["done"].as_str().filter(|s|!s.trim().is_empty()).expect("actual closure summary");
    let source_text=step["text"].as_str().filter(|s|!s.trim().is_empty()).expect("actual closure text");
    assert!(lines.windows(4).any(|w|w==[step["name"].as_str().unwrap_or("équipier"),head.trim(),source_text.trim(),"le compte rendu"]),"actual conclusion summary visible in IDE");
}
