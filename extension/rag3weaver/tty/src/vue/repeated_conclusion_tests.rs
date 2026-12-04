//! Diagnostic only: a scripted producer emits one conclusion. The fixture varies
//! cross-topic delivery order; it is not a trace of Lucie's personal session.
use super::*;
use serde_json::json;

#[test]
fn one_scripted_conclusion_is_shown_once_even_if_its_copy_overtakes_tokens() {
    for copy_first in [false, true] {
        let mut generations = 0;
        let mut local_double = || {
            generations += 1;
            "Conclusion témoin 742 : l'index a été vérifié.".to_string()
        };
        let final_text = local_double();
        let token = json!({"evenement":{"kind":"Token","run":"diagnostic-r1","node":"chat","seq":1,"text":final_text}});
        let copy = json!({"id":"diagnostic/t:2","from":"teammate","kind":"report","origin":"host_copy","text":final_text});
        let end = json!({"evenement":{"kind":"RunFinished","run":"diagnostic-r1","ok":true}});
        let mut v = Vue::new(200,true);
        let mut trace = Vec::new();
        v.ligne_de_boite(&json!({"id":"diagnostic/t:1","from":"supervisor","kind":"request","text":"Vérifie l'index."}));
        v.trame(&json!({"evenement":{"kind":"RunStarted","run":"diagnostic-r1"}}));
        if !copy_first { v.trame(&token); trace.push(token.clone()); }
        v.trame(&end); trace.push(end);
        v.ligne_de_boite(&copy); trace.push(json!({"mailbox":copy}));
        if copy_first { v.trame(&token); trace.push(token); }
        v.tick(Instant::now()+Duration::from_secs(5));
        let live_before_end = v.en_cours.clone();
        v.ligne_de_boite(&json!({"id":"diagnostic/t:3","from":"host","kind":"ended","text":"fait sans plan"}));
        let rendered:Vec<String> = v.prendre_lignes().into_iter().map(|l|l.texte).collect();
        let proof = json!({"fixture_only":true,"copy_first":copy_first,"scripted_generations":generations,"run_finished_events":1,"token_events":1,"trace":trace,"rendered":rendered,"live_before_end":live_before_end});
        eprintln!("[tty-conclusion-order-proof] {proof}");
        assert_eq!(generations,1);
        assert_eq!(rendered.iter().filter(|l|l.contains("Conclusion témoin 742")).count() + usize::from(live_before_end.contains("Conclusion témoin 742")),1,
            "a single generated conclusion must not become two rendered answers: {proof}");
    }
}

/// Opt-in because its input is private evidence from the native host witness.
/// Both branches use the real SSE client and a loopback TCP relay; only the
/// second branch deliberately delays Token delivery, without changing payloads.
#[test]
#[ignore = "requires native local-host capture in TTY_CONCLUSION_CAPTURE"]
fn native_conclusion_over_local_transport_is_visible_once() {
    use std::io::{Read,Write};
    use std::sync::atomic::AtomicBool;
    use crate::{endpoint::Endpoint,flux};
    let input=std::env::var("TTY_CONCLUSION_CAPTURE").expect("native capture path");
    let capture:serde_json::Value=serde_json::from_slice(&std::fs::read(input).unwrap()).unwrap();
    assert_eq!(capture["model_calls"].as_array().unwrap().len(),1);
    assert_eq!(capture["mailbox"].as_array().unwrap().iter().filter(|l|l["kind"]=="step_done").count(),1);
    assert!(capture["mailbox"].as_array().unwrap().iter().any(|l|l["kind"]=="ended"&&l["text"]=="fait sans plan"));
    for delay_tokens in [false,true] {
        let source=capture["frames"].as_array().unwrap();
        let mut order=Vec::new();
        for row in source {
            if delay_tokens && row["frame"]["evenement"]["kind"]=="Token" {continue;}
            order.push(row.clone());
            if delay_tokens && row["frame"]["evenement"]["line"]["origin"]=="host_copy" {
                order.extend(source.iter().filter(|r|r["frame"]["evenement"]["kind"]=="Token").cloned());
            }
        }
        assert_eq!(order.len(),source.len(),"the relay must neither invent nor lose events");
        let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address=listener.local_addr().unwrap().to_string();
        let wire=order.clone();
        let server=std::thread::spawn(move ||{
            let(mut socket,_)=listener.accept().unwrap();socket.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut request=Vec::new();let mut b=[0u8;1];
            while !request.ends_with(b"\r\n\r\n"){socket.read_exact(&mut b).unwrap();request.push(b[0]);assert!(request.len()<8192);}
            socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n").unwrap();
            // A new local relay's SSE ids are monotonic; the captured payloads
            // retain the original host ids, recorded separately in `order`.
            for(i,row)in wire.iter().enumerate(){write!(socket,"id: {}\ndata: {}\n\n",i+1,row["frame"]).unwrap();}
            socket.write_all(b"event: diagnostic_done\ndata: {}\n\n").unwrap();socket.flush().unwrap();
        });
        let ep=Endpoint{address,token:"local-replay-only".into(),user_token:None};
        let mut v=Vue::new(200,true);let mut history=Vec::new();let mut snapshots=Vec::new();let mut received=Vec::new();
        let result=flux::suivre(&ep,&["agent","tokens","mailbox"],None,&AtomicBool::new(false),&mut ||{},|t|{
            if t.event=="diagnostic_done" {return flux::Suite::Couper;}
            if let Ok(frame)=serde_json::from_str::<serde_json::Value>(&t.data){
                v.trame(&frame);let delta=v.prendre_lignes().into_iter().map(|l|l.texte).collect::<Vec<_>>();
                history.extend(delta.clone());snapshots.push(json!({"received_id":t.id,"history_delta":delta,"live":v.en_cours}));received.push(frame);
            }
            flux::Suite::Continuer
        }).unwrap();server.join().unwrap();
        assert_eq!(result.1,flux::Fin::Coupe);
        assert_eq!(received,order.iter().map(|r|r["frame"].clone()).collect::<Vec<_>>(),"wire order and contents must match the declared relay");
        v.tick(Instant::now()+Duration::from_secs(5));history.extend(v.prendre_lignes().into_iter().map(|l|l.texte));
        let count=history.iter().filter(|s|s.contains("Conclusion transport853")).count()+usize::from(v.en_cours.contains("Conclusion transport853"));
        let proof=json!({"native_model_calls":1,"native_step_done":1,"controlled_token_delay":delay_tokens,"original_order":source,"relay_order":order,"received":received,"snapshots":snapshots,"history":history,"live":v.en_cours,"visible_conclusions":count});
        if let Ok(dir)=std::env::var("TTY_CONCLUSION_RENDER_PROOFS"){
            std::fs::write(std::path::Path::new(&dir).join(if delay_tokens{"relay-delayed.json"}else{"relay-natural.json"}),serde_json::to_vec_pretty(&proof).unwrap()).unwrap();
        }
        eprintln!("[tty-native-render-summary] {}",json!({"controlled_token_delay":delay_tokens,"frames":received.len(),"visible_conclusions":count,"model_calls":1,"step_done":1}));
        assert_eq!(count,1,"one real captured conclusion rendered twice (controlled token delay={delay_tokens}); native generation and closure counts remain one");
    }
}

#[test]
fn conclusion_identity_preserves_equal_turns_and_stop_boundaries() {
    // The original discriminating red, both delivery orders.
    one_scripted_conclusion_is_shown_once_even_if_its_copy_overtakes_tokens();
    let ev=|e:serde_json::Value|json!({"evenement":e});
    for copy_first in [false,true] {
        let mut v=Vue::new(200,true);let mut history=Vec::new();
        let text="Réponse identique 946, mais occurrence distincte.";
        for n in 1..=2 {
            let run=format!("equal-r{n}");
            v.ligne_de_boite(&json!({"id":format!("equal:{n}:request"),"from":"supervisor","kind":"request","text":"Ma vraie question suivante."}));
            v.trame(&ev(json!({"kind":"RunStarted","run":run,"run_kind":"agent"})));
            let token=ev(json!({"kind":"Token","run":run,"text":text}));
            let copy=json!({"id":format!("equal:{n}:copy"),"from":"teammate","kind":"report","origin":"host_copy","text":text});
            if !copy_first {v.trame(&token);}
            v.trame(&ev(json!({"kind":"RunFinished","run":run,"ok":true})));
            v.ligne_de_boite(&copy);
            if copy_first {v.trame(&token);}
            v.tick(Instant::now()+Duration::from_secs(5));
            v.ligne_de_boite(&json!({"id":format!("equal:{n}:ended"),"from":"host","kind":"ended","text":"fait sans plan"}));
            history.extend(v.prendre_lignes().into_iter().map(|l|l.texte));
            assert_eq!(history.iter().filter(|s|s.contains("Réponse identique 946")).count(),n,
                "different turns keep their equal answers: {history:?}");
        }
        eprintln!("[tty-identity-turns] {}",json!({"copy_first":copy_first,"distinct_turns":2,"equal_answers":2,"history":history}));
    }
    // A foreign explicit identity or an ambiguous legacy copy cannot cover a
    // different run merely because it was the last one observed.
    for ambiguous in [false,true] {
        let mut v=Vue::new(200,true);
        v.ligne_de_boite(&json!({"id":"unknown:request","from":"supervisor","kind":"request","text":"Question."}));
        v.trame(&ev(json!({"kind":"RunStarted","run":"known-r","run_kind":"agent"})));
        if ambiguous {v.trame(&ev(json!({"kind":"RunStarted","run":"other-r","run_kind":"agent"})));}
        let mut copy=json!({"id":"unknown:copy","from":"teammate","kind":"report","origin":"host_copy","text":"Copie distincte 948."});
        if !ambiguous {copy["run"]=json!("foreign-r");}
        v.ligne_de_boite(&copy);
        v.trame(&ev(json!({"kind":"Token","run":"known-r","text":"Réponse courante 949."})));
        v.trame(&ev(json!({"kind":"RunFinished","run":"known-r","ok":true})));
        v.tick(Instant::now()+Duration::from_secs(5));
        assert!(v.prendre_lignes().iter().any(|l|l.texte.contains("Réponse courante 949")),"an unbound copy must not hide another occurrence");
    }
    for copy_before_stop in [false,true] {
        let mut v=Vue::new(200,true);
        v.ligne_de_boite(&json!({"id":"stop:request","from":"supervisor","kind":"request","text":"Travaille."}));
        v.trame(&ev(json!({"kind":"RunStarted","run":"stopped-r","run_kind":"agent"})));
        let copy=json!({"id":"stop:copy","from":"teammate","kind":"report","origin":"host_copy","text":"Conclusion tardive 947."});
        if copy_before_stop {v.ligne_de_boite(&copy);}
        let before=v.prendre_lignes().into_iter().map(|l|l.texte).collect::<Vec<_>>();
        v.ligne_de_boite(&json!({"id":"stop:ended","from":"host","kind":"ended","stopped":true,"landed":[],"text":"arrêté par la boîte"}));
        v.trame(&ev(json!({"kind":"Token","run":"stopped-r","text":"Conclusion tardive 947."})));
        if !copy_before_stop {v.ligne_de_boite(&copy);}
        v.tick(Instant::now()+Duration::from_secs(5));
        let after=v.prendre_lignes().into_iter().map(|l|l.texte).collect::<Vec<_>>();
        assert!(!after.iter().any(|s|s.contains("Conclusion tardive 947")) && !v.en_cours.contains("Conclusion tardive 947"),"stop adds no new conclusion: {after:?}");
        assert!(matches!(v.etat,Etat::Fini(_)));
        eprintln!("[tty-identity-stop] {}",json!({"copy_before_stop":copy_before_stop,"before":before,"after":after,"live":v.en_cours}));
        // A genuine next answer is allowed, even with identical words.
        v.ligne_de_boite(&json!({"id":"next:request","from":"supervisor","kind":"request","text":"Nouvelle question."}));
        v.trame(&ev(json!({"kind":"RunStarted","run":"next-r","run_kind":"agent"})));
        v.trame(&ev(json!({"kind":"Token","run":"next-r","text":"Conclusion tardive 947."})));
        v.trame(&ev(json!({"kind":"RunFinished","run":"next-r","ok":true})));
        v.tick(Instant::now()+Duration::from_secs(5));
        assert_eq!(v.prendre_lignes().iter().filter(|l|l.texte.contains("Conclusion tardive 947")).count(),1);
    }
}
