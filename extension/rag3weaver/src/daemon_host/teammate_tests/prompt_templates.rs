//! **The teammate's prompt is a template, edited without restarting anything** (Lucie, 23 Nov 2026: « comment ça se
//! fait que son invite ne soit pas un gabarit modifiable sans tout relancer ? »). The prompt's texts are files shipped
//! under `templates/teammate/prompts/`, overridden by the user's own file under
//! `<config>/templates/teammate/prompts/`, read again at each step: an edit is in the next turn. A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::*;
use std::time::{Duration, Instant};

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn an_edited_prompt_file_is_in_the_next_turn_without_a_restart() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let systems = Arc::new(Mutex::new(Vec::<String>::new()));
    let model: ChatModel = {
        let systems = systems.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let systems = systems.clone();
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
                if let Some(t) = turns.iter().find(|t| t.role == "system") {
                    systems.lock().unwrap().push(t.content.clone());
                }
                answer(turns, opts, sink, "Bonjour !", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "fait", "remaining": "" }))]))
            })))
        })
    };
    let roots = crate::code_tree::Roots { config: d.path().join("config"), data: d.path().join("data") };
    let prompts = roots.config.join("templates/teammate/prompts");
    std::fs::create_dir_all(&prompts).unwrap();
    std::fs::write(prompts.join("reply_first.md"), "MARK-ONE: write to {$user} first.\n").unwrap();
    let host = Arc::new(hote(d.path(), model).with_racines_de_code(roots).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "doc", "lucie", "request", None, "bonjour!", &json!({ "by": { "kind": "human", "client": "tty" }, "gate": "bac" })).unwrap();
    let files = host.teammate_files(&h.id, "doc").unwrap();
    let wait = |n: usize| {
        let fin = Instant::now() + Duration::from_secs(60);
        while files.mailbox().iter().filter(|l| l["kind"] == "ended").count() < n && Instant::now() < fin {
            std::thread::sleep(Duration::from_millis(100));
        }
    };
    wait(1);
    std::fs::write(prompts.join("reply_first.md"), "MARK-TWO: write to {$user} first.\n").unwrap();
    host.post_to_teammate(&h.id, "doc", "lucie", "instruction", None, "encore", &json!({ "by": { "kind": "human", "client": "tty" } })).unwrap();
    wait(2);
    let s = systems.lock().unwrap().clone();
    assert!(s.first().is_some_and(|p| p.contains("MARK-ONE")), "the user's file is the prompt: {s:#?}");
    assert!(s.last().is_some_and(|p| p.contains("MARK-TWO") && !p.contains("MARK-ONE")), "the edit is in the next turn, without a restart: {s:#?}");
    assert!(s.iter().all(|p| !p.contains("{$user}")), "the variables are filled: {s:#?}");
}

/// **The step's message and the relaunches are template texts too** (the remaining prompt texts, 23 Nov 2026): the
/// user's `texts.json` overrides one key, and the next step's message carries it; the other keys stay as shipped.
#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_text_of_the_step_message_is_overridden_by_the_user_key_by_key() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let frontiers = Arc::new(Mutex::new(Vec::<String>::new()));
    let model: ChatModel = {
        let frontiers = frontiers.clone();
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let frontiers = frontiers.clone();
            Ok(Arc::new(CallbackLlm::new("faux-equipier", 16384, move |turns, opts, sink| {
                frontiers.lock().unwrap().push(last_user(turns));
                answer(turns, opts, sink, "Bonjour !", calls(&[("step_done", json!({ "item": "", "succeeded": true, "done": "fait", "remaining": "" }))]))
            })))
        })
    };
    let roots = crate::code_tree::Roots { config: d.path().join("config"), data: d.path().join("data") };
    let prompts = roots.config.join("templates/teammate/prompts");
    std::fs::create_dir_all(&prompts).unwrap();
    std::fs::write(prompts.join("texts.json"), r#"{ "frontier.answer_or_act": "MARK-THREE: answer {$user}." }"#).unwrap();
    let host = Arc::new(hote(d.path(), model).with_racines_de_code(roots).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    host.post_to_teammate(&h.id, "doc", "lucie", "request", None, "bonjour!", &json!({ "by": { "kind": "human", "client": "tty" }, "gate": "bac" })).unwrap();
    let files = host.teammate_files(&h.id, "doc").unwrap();
    let fin = Instant::now() + Duration::from_secs(60);
    while !files.mailbox().iter().any(|l| l["kind"] == "ended") && Instant::now() < fin {
        std::thread::sleep(Duration::from_millis(100));
    }
    let f = frontiers.lock().unwrap().clone();
    assert!(f.first().is_some_and(|m| m.contains("MARK-THREE: answer the user.")), "the user's key is in the step's message, filled: {f:#?}");
    assert!(f.first().is_some_and(|m| m.contains("Boîte aux lettres, depuis le pas précédent")), "the other keys stay as shipped: {f:#?}");
}


#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn project_context_policy_is_reloaded_between_two_native_turns() {
    let d=tempfile::tempdir().unwrap();
    let (repo,manifest)=depot_inscrit(d.path(),true);
    crate::daemon_host::chat_qui_code::en_copie(&manifest);
    let seen=Arc::new(Mutex::new(Vec::<String>::new()));
    let model:ChatModel={let seen=seen.clone();Arc::new(move |_| -> Result<Arc<dyn Llm>,String>{
        let seen=seen.clone();Ok(Arc::new(CallbackLlm::new("local-project-template",32768,move |turns,opts,sink|{
            seen.lock().unwrap().push(last_user(turns));
            answer(turns,opts,sink,"Observation du contexte terminée.",calls(&[("step_done",json!({"item":"","succeeded":true,"done":"contexte observé","remaining":""}))]))
        })))
    })};
    let roots=crate::code_tree::Roots{config:d.path().join("config"),data:d.path().join("data")};
    std::fs::write(roots.config.join("projects.json"),json!({"projects":[
        {"id":"aurora-fixture","name":"Aurora fixture","repos":[repo],"backends":[]},
        {"id":"borealis-fixture","name":"Borealis fixture","repos":[repo],"backends":[]}
    ]}).to_string()).unwrap();
    let prompts=roots.config.join("templates/teammate/prompts");std::fs::create_dir_all(&prompts).unwrap();
    let override_file=prompts.join("texts.json");
    let write_policy=|mark:&str|std::fs::write(&override_file,json!({
        "context.project":format!("{mark}: propose les candidats et attends le choix explicite. Données projet: {{$project}}"),
        "context.workspace":"RACINES-SURCHARGEES arbre={$tree} dossier={$folder}"
    }).to_string()).unwrap();
    write_policy("POLITIQUE-A");
    let host=Arc::new(hote(d.path(),model).with_racines_de_code(roots).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();let parent=host.hosted(&manifest).unwrap();host.with_backend(&parent,|_|()).unwrap();
    let wait=|n:usize|{
        let until=Instant::now()+Duration::from_secs(30);
        while host.teammate_files(&parent.id,"template-project").unwrap().mailbox().iter().filter(|l|l["kind"]=="ended").count()<n && Instant::now()<until {
            std::thread::sleep(Duration::from_millis(20));
        }
        while host.teammates.lock().unwrap().contains(&format!("{}/template-project",parent.id)) && Instant::now()<until {std::thread::sleep(Duration::from_millis(20));}
    };
    host.post_to_teammate(&parent.id,"template-project","user","request",None,"Observe le contexte.",&json!({"gate":"bac"})).unwrap();wait(1);
    let boundary=seen.lock().unwrap().len();
    write_policy("POLITIQUE-B");
    host.post_to_teammate(&parent.id,"template-project","user","instruction",None,"Observe encore le même contexte.",&Value::Null).unwrap();wait(2);
    let captured=seen.lock().unwrap().clone();let task=host.tache(&parent.id,"template-project").unwrap();
    let evidence=json!({"first_turn_observation_count":boundary,"messages":captured,"mailbox":host.teammate_files(&parent.id,"template-project").unwrap().mailbox(),"selected_project":task.project,"host_restarted":false,"template_path":override_file});
    // The private evidence is kept only where its destination is given (5 Dec 2026: a witness of the lib needs none).
    if let Ok(evidence_path)=std::env::var("ARCHI_PROJECT_EVIDENCE"){std::fs::write(evidence_path,serde_json::to_vec_pretty(&evidence).unwrap()).unwrap();}
    assert!(boundary>0 && captured.len()>boundary,"both native turns reached the same local observer: {evidence}");
    assert!(captured[0].contains("POLITIQUE-A") && captured[boundary].contains("POLITIQUE-B"),"project formulation follows the live template override: {evidence}");
    for message in [&captured[0],&captured[boundary]] {
        assert!(message.contains("aurora-fixture")&&message.contains("borealis-fixture")&&message.contains("\"selected\":null"),"same structured facts, no automatic choice: {message}");
        assert!(message.contains("RACINES-SURCHARGEES")&&!message.contains("{$tree}")&&!message.contains("{$folder}"),"neighbor workspace text follows the same mechanism: {message}");
        assert!(!message.contains("Project context (host data")&&!message.contains("Do not select a project automatically from candidates.")&&!message.contains("You work in your own tree ("),"no competing hardcoded context instruction: {message}");
    }
    assert!(task.project.is_none(),"template changes never select a project");
}
