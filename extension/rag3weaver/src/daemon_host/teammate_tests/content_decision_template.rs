use super::*;
use crate::daemon_host::teammate::ContentVerdict;

#[test]
fn content_policy_and_question_are_read_again_without_rebuilding() {
    let d=tempfile::tempdir().unwrap();
    let (_,manifest)=depot_inscrit(d.path(),true);
    let roots=crate::code_tree::Roots{config:d.path().join("judge-config"),data:d.path().join("judge-data")};
    let prompts=roots.config.join("templates/teammate/prompts");
    let graphs=roots.config.join("templates/teammate/graphs");
    std::fs::create_dir_all(&prompts).unwrap();std::fs::create_dir_all(&graphs).unwrap();
    let seen=Arc::new(Mutex::new(Vec::new()));let record=seen.clone();
    let model:ChatModel=Arc::new(move |_|{let record=record.clone();Ok(Arc::new(CallbackLlm::new("content-local",8192,move |turns,opts,sink|{
        assert_eq!(opts.max_tokens,512);assert_eq!(opts.temperature,0.0);assert_eq!(opts.reasoning,Some(crate::llm::ReasoningEffort::Minimal));assert!(opts.tools.is_empty());
        record.lock().unwrap().push(last_user(turns));answer(turns,opts,sink,"action",vec![])
    })))});
    let host=hote(d.path(),model).with_racines_de_code(roots).with_runs_root(d.path().join("runs"));
    let root=host.hosted(&manifest).unwrap();host.ouvrir_une_tache(&root.id,"doc").unwrap();let task=host.tache(&root.id,"doc").unwrap();
    let mailbox=vec![json!({"kind":"request","from":"supervisor","text":"Range les fichiers."}),json!({"kind":"report","from":"teammate","text":"Fichiers rangés."})];
    let judge=|b:&[Value],text:&str|host.judge_the_content(&task,"content-test",b,0,text);
    assert!(matches!(judge(&mailbox,""),ContentVerdict::Action));
    assert!(seen.lock().unwrap()[0].contains("delivered, missing or action"));
    assert!(matches!(judge(&mailbox,"Déjà répondu."),ContentVerdict::NotAsked));
    let mut declared=mailbox.clone();declared[0]["expects"]=json!({"text":true});assert!(matches!(judge(&declared,""),ContentVerdict::NotAsked));
    let mut long=mailbox.clone();long[1]["text"]=json!("é".repeat(300));assert!(matches!(judge(&long,""),ContentVerdict::NotAsked));
    assert_eq!(seen.lock().unwrap().len(),1);
    std::fs::write(prompts.join("content_judge.md"),"CUSTOM-CONTENT {$request} / {$reports}. delivered, missing or action").unwrap();
    assert!(matches!(judge(&mailbox,""),ContentVerdict::Action));
    assert!(seen.lock().unwrap().last().unwrap().starts_with("CUSTOM-CONTENT Range les fichiers. / Fichiers rangés."),"personal question must reach actual model");
    std::fs::write(graphs.join("content_judge.mmd"),"%% tool: content_judge\n%% description: Personal eligibility witness\n%% param: step json! -- observed facts\n%% result: rule.result\ngraph LR\n rule[\"RhaiNode(script='#{verdict: `skip`}', value=$step)\"]\n").unwrap();
    match judge(&mailbox,"") { ContentVerdict::NotAsked => {}, ContentVerdict::Failed(e) => panic!("edited eligibility failed: {e}"), _ => panic!("edited eligibility ignored") };assert_eq!(seen.lock().unwrap().len(),2);
    std::fs::write(graphs.join("content_judge.mmd"),"invalid declaration").unwrap();
    assert!(matches!(judge(&mailbox,""),ContentVerdict::Failed(_)));assert_eq!(seen.lock().unwrap().len(),2,"invalid policy must not construct/call a model");
    if let Ok(path)=std::env::var("BANC_CONTENT_DECISION_PROOF") {
        std::fs::write(path,serde_json::to_vec_pretty(&json!({"questions":*seen.lock().unwrap(),"same_host":true,"same_binary":true,"model":"content-local","calls":2,"custom_graph_skips":true,"invalid_graph_refused":true,"no_provider":true})).unwrap()).unwrap();
    }
    host.shutdown();
}
