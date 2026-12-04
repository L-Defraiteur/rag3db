//! A real local host and SSE transport, with only model generation scripted.
#![cfg(all(feature="code",feature="rag3db-native"))]
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration,Instant};
use rag3weaver_tty::{client,endpoint::Endpoint,flux};

#[test]
fn one_conclusion_keeps_its_model_calls_closure_and_real_sse_trace() {
    let d=tempfile::tempdir().unwrap();
    let (_repo,manifest)=depot_inscrit(d.path(),true);
    let calls=Arc::new(Mutex::new(Vec::<Value>::new()));
    let emitted=Arc::new(Mutex::new(Vec::<String>::new()));
    let text=format!("Conclusion transport853 : {} fin853.",(0..300).map(|i|format!("preuve{i}")).collect::<Vec<_>>().join(" "));
    struct TraceSink<'a>{inner:&'a mut dyn crate::llm::TokenSink, emitted:Arc<Mutex<Vec<String>>>}
    impl crate::llm::TokenSink for TraceSink<'_>{
        fn on_token(&mut self,delta:&str)->crate::llm::Flow{
            self.emitted.lock().unwrap().push(delta.into());self.inner.on_token(delta)
        }
        fn on_finish(&mut self,finish:&crate::llm::Finish){self.inner.on_finish(finish)}
    }
    let model:ChatModel={let(calls,emitted,text)=(calls.clone(),emitted.clone(),text.clone());Arc::new(move |_|{
        let(calls,emitted,text)=(calls.clone(),emitted.clone(),text.clone());
        Ok(Arc::new(CallbackLlm::new("conclusion-transport-double",1<<20,move |turns,opts,sink|{
            calls.lock().unwrap().push(json!({"turns":turns,"tools":opts.tools.iter().map(|t|json!({"name":t.name,"parameters":t.parameters})).collect::<Vec<_>>()}));
            let mut sink=TraceSink{inner:sink,emitted:emitted.clone()};
            answer(turns,opts,&mut sink,&text,super::calls(&[("step_done",json!({"item":"","succeeded":true,"done":"Conclusion livrée.","remaining":""}))]))
        })) as Arc<dyn Llm>)
    })};
    let host=Arc::new(hote(d.path(),model).with_runs_root(d.path().join("runs")));
    let h=host.hosted(&manifest).unwrap();host.with_backend(&h,|_|()).unwrap();
    host.ouvrir_une_tache(&h.id,"conclusion").unwrap();
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address=listener.local_addr().unwrap().to_string();
    let server=tiny_http::Server::from_listener(listener,None).unwrap();
    {let host=host.clone();std::thread::spawn(move ||super::super::DaemonServer::new(server,4).serve(host,Some("local-conclusion-test".into())));}
    let ep=Endpoint{address,token:"local-conclusion-test".into(),user_token:None};
    let stop=Arc::new(AtomicBool::new(false));let(tx,rx)=mpsc::channel();let(ready_tx,ready_rx)=mpsc::channel();
    let start=Instant::now();
    let reader={let(ep,stop)=(ep.clone(),stop.clone());std::thread::spawn(move ||flux::suivre(&ep,&["agent","tokens","mailbox"],None,&stop,&mut ||{ready_tx.send(()).unwrap();},|t|{
        if let(Some(id),Ok(frame))=(t.id,serde_json::from_str::<Value>(&t.data)){let _=tx.send(json!({"id":id,"elapsed_ms":start.elapsed().as_millis(),"frame":frame}));}
        flux::Suite::Continuer
    }))};
    ready_rx.recv_timeout(Duration::from_secs(10)).unwrap();
    let posted=client::poster(&client::agent(),&ep,"/ide/teammate/mailbox",&json!({"backend":h.id,"task":"conclusion","kind":"request","text":"Donne une conclusion unique, puis déclare le pas terminé."})).unwrap();
    let mut frames=Vec::new();let mut ended=false;let deadline=Instant::now()+Duration::from_secs(30);
    while Instant::now()<deadline{
        match rx.recv_timeout(Duration::from_millis(1000)){
            Ok(v)=>{ended|=v["frame"]["evenement"]["kind"]=="MailboxLine"&&v["frame"]["evenement"]["line"]["kind"]=="ended";frames.push(v);}
            Err(mpsc::RecvTimeoutError::Timeout) if ended=>break,
            Err(mpsc::RecvTimeoutError::Timeout)=>{},Err(_)=>break,
        }
    }
    stop.store(true,Ordering::SeqCst);let transport=reader.join().unwrap();
    let mailbox=host.teammate_files(&h.id,"conclusion").unwrap().mailbox();
    let proof=json!({"local_host_and_sse":true,"scripted_generation_only":true,"text":text,"model_calls":*calls.lock().unwrap(),"model_tokens":*emitted.lock().unwrap(),"frames":frames,"mailbox":mailbox,"post":posted,"transport":format!("{transport:?}")});
    eprintln!("[tty-native-conclusion-transport] {proof}");
    if let Ok(path)=std::env::var("TTY_CONCLUSION_CAPTURE"){std::fs::write(path,serde_json::to_vec_pretty(&proof).unwrap()).unwrap();}
    assert!(ended,"the native turn must end within its bound: {proof}");
    assert_eq!(calls.lock().unwrap().len(),1,"no model relaunch: {proof}");
    assert_eq!(mailbox.iter().filter(|l|l["kind"]=="step_done").count(),1);
    assert!(mailbox.iter().any(|l|l["kind"]=="ended"&&l["text"]=="fait sans plan"),"{proof}");
    assert_eq!(emitted.lock().unwrap().concat(),text);
    assert!(frames.iter().any(|v|v["frame"]["evenement"]["kind"]=="Token"));
    assert!(frames.iter().any(|v|v["frame"]["evenement"]["line"]["origin"]=="host_copy"));
}
