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
