//! One scripted user scenario: shipped failure instructions, then personal edits on the same host/binary.
//! No failed command or TTY replay: their mechanism is already isolated by TTY d647.
#![cfg(all(feature="code",feature="rag3db-native",target_os="linux"))]
use super::*;
use crate::daemon_host::chat_qui_code::{depot_inscrit,hote};
use std::time::{Duration,Instant};
/// The captures, kept as private proofs only when a proof root is given (`ED_TERMINAL_PROMPT_PROOF`); without it the
/// witness asserts the same, and writes nothing — a witness that needs a private folder would be red in every pass.
fn proof(name: &str, value: &Value) {
    let Some(root) = std::env::var_os("ED_TERMINAL_PROMPT_PROOF").map(std::path::PathBuf::from) else {
        return;
    };
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(name), serde_json::to_vec_pretty(value).unwrap()).unwrap();
}
#[test]
fn a_user_can_clarify_terminal_failure_and_task_instructions_without_rebuilding() {
    let d=tempfile::tempdir().unwrap();
    let (_,manifest)=depot_inscrit(d.path(),true);
    let captures=Arc::new(Mutex::new(Vec::<Value>::new()));let seen=captures.clone();
    let model:ChatModel=Arc::new(move |_| {
        let seen=seen.clone();
        Ok(Arc::new(CallbackLlm::new("prompt-only-script",32768,move |turns,opts,sink| {
            seen.lock().unwrap().push(json!({"pid":std::process::id(),"exe":std::env::current_exe().unwrap(),"system":turns.iter().filter(|t|t.role=="system").map(|t|t.content.clone()).collect::<Vec<_>>().join("\n")}));
            let text = if seen.lock().unwrap().len() == 1 {
                "Instructions A reçues."
            } else {
                "Instructions B reçues."
            };
            answer(turns,opts,sink,text,calls(&[("step_done",json!({"item":"","succeeded":false,"done":"capture synthétique de consigne uniquement","remaining":""}))]))
        })) as Arc<dyn Llm>)
    });
    let host=Arc::new(hote(d.path(),model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate"))
        .with_modele_nomme(Arc::new(|_|Err("no named/provider model in prompt witness".into()))));
    host.se_connaitre();let h=host.hosted(&manifest).unwrap();
    let request=|text:&str,ends:usize| {
        host.post_to_teammate(&h.id,"prompt-templates","lucie","request",None,text,&json!({"by":{"kind":"human","client":"fixture"}})).unwrap();
        let files=host.teammate_files(&h.id,"prompt-templates").unwrap();let end=Instant::now()+Duration::from_secs(30);
        while files.mailbox().iter().filter(|l|l["kind"]=="ended").count()<ends {
            assert!(Instant::now()<end,"prompt witness did not end: {:?}",files.mailbox());
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    request("Relève les instructions applicatives de ce tour sans exécuter de commande.",1);
    let first=captures.lock().unwrap().clone();proof("shipped-before-assert.json",&json!({"captures":first}));
    assert_eq!(first.len(),1,"one generation, not a repeated mechanism check");
    let system=first[0]["system"].as_str().unwrap();
    assert!(system.contains("A definitive external failure") && system.contains("succeeded=false") && system.contains("remaining=\"\"") && system.contains("explain the blocker once"),"shipped terminal-failure contract missing or ambiguous: {system}");
    let guard=crate::daemon_host::observed::OBSERVED_CONTENT_RULE;
    assert_eq!(system.matches(guard).count(),1,"one untrusted-content rule in the actual prompt");
    let prompts=d.path().join("code-roots/config/templates/teammate/prompts");std::fs::create_dir_all(&prompts).unwrap();
    let shipped=include_str!("../../../templates/teammate/prompts/system.md");
    std::fs::write(prompts.join("system.md"),format!("{shipped}\nPERSONAL_SYSTEM_NEXT_TURN\n")).unwrap();
    std::fs::write(prompts.join("task_code.md"),"PERSONAL_TASK_NEXT_TURN: inspect before editing; no broader permission.").unwrap();
    request("Relève la consigne personnelle modifiée, sur le même hôte, sans commande.",2);
    let all=captures.lock().unwrap().clone();proof("personal-before-assert.json",&json!({"captures":all,"mailbox":host.teammate_files(&h.id,"prompt-templates").unwrap().mailbox()}));
    assert_eq!(all.len(),2,"one generation per user request, no matrix");
    assert_eq!(all[0]["pid"],all[1]["pid"]);assert_eq!(all[0]["exe"],all[1]["exe"]);
    let changed=all[1]["system"].as_str().unwrap();
    assert!(changed.contains("PERSONAL_SYSTEM_NEXT_TURN"));
    assert!(changed.contains("PERSONAL_TASK_NEXT_TURN"),"Rust task variant did not resolve the personal template");
    assert!(!changed.contains("The code of this backend's tree is yours to change"),"shipped task variant must be replaced, not duplicated");
    assert_eq!(changed.matches(guard).count(),1,"personal prompt must preserve one untrusted-content rule");
    host.shutdown();
}
