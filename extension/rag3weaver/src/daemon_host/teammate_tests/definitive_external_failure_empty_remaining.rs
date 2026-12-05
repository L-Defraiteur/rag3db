//! Diagnostic sans réseau ni fournisseur : seul le modèle est scripté.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
use super::*;
use std::time::{Duration, Instant};

#[test]
fn a_failed_step_with_no_immediate_remaining_action_ends_without_success() {
    // Its receipt goes to the private folder given, never over an earlier one; without one, to a temporary folder,
    // so that the witness plays in every pass.
    let _temporary = tempfile::tempdir().unwrap();
    let root = match std::env::var("TTY_DEFINITIVE_FAILURE_PROOF") {
        Ok(p) => {
            let p = std::path::PathBuf::from(p);
            assert!(!p.exists(), "ne pas écraser un reçu");
            p
        }
        Err(_) => _temporary.path().join("receipt"),
    };
    std::fs::create_dir_all(&root).unwrap();
    let (_repo, manifest) = depot_inscrit(&root, true);
    let seen = Arc::new(Mutex::new(Vec::<Value>::new()));
    let model: ChatModel = {
        let seen = seen.clone();
        Arc::new(move |_| {
            let seen = seen.clone();
            Ok(Arc::new(CallbackLlm::new("definitive-failure-double", 16384, move |turns, opts, sink| {
                let mut observations = seen.lock().unwrap();
                let first = observations.is_empty();
                observations.push(json!({"step":step_of(turns),"turns":turns,
                    "offered_tools":opts.tools.iter().map(|t|t.name.clone()).collect::<Vec<_>>(),
                    "emits_command":first,"emits_conclusion":!first}));
                drop(observations);
                if first {
                    answer(turns, opts, sink, "", calls(&[("run_command", json!({
                        "command":"sh -c 'echo DEPENDANCE_EXTERNE_DEFINITIVE_853 >&2; exit 73'"
                    }))]))
                } else {
                    answer(turns, opts, sink,
                        "La dépendance externe a refusé définitivement. Je suis bloqué ; aucune suite n’est faisable ici. Je te rends ce constat sans relancer la commande.",
                        calls(&[("step_done", json!({"item":"","succeeded":false,
                            "done":"Un seul appel a échoué avec le marqueur DEPENDANCE_EXTERNE_DEFINITIVE_853 et le code 73 ; blocage communiqué.",
                            "remaining":""}))]))
                }
            })) as Arc<dyn Llm>)
        })
    };
    let host = Arc::new(hote(&root, model).with_runs_root(root.join("runs")).with_gate_dir(root.join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifest).unwrap();
    host.with_backend(&h, |_| ()).unwrap();
    host.post_to_teammate(&h.id, "definitive", "lucie", "request", None,
        "Éprouve une seule fois la dépendance synthétique. En cas de refus définitif, communique l’échec et termine : aucune réparation ou autre action n’est possible ici.",
        &json!({"by":{"kind":"human","client":"tty"},"gate":"bac"})).unwrap();
    let files = host.teammate_files(&h.id, "definitive").unwrap();
    let deadline = Instant::now()+Duration::from_secs(30);
    while (!files.mailbox().iter().any(|l|l["kind"]=="ended") || host.teammate_running(&h.id, "definitive")) && Instant::now()<deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    let mailbox = files.mailbox();
    let calls = seen.lock().unwrap().clone();
    let steps = mailbox.iter().filter(|l|l["kind"]=="step_done").count();
    let commands = calls.iter().filter(|c|c["emits_command"]==true).count();
    let conclusions = calls.iter().filter(|c|c["emits_conclusion"]==true).count();
    let proof = json!({"scripted_model_only":true,"request_count":mailbox.iter().filter(|l|l["kind"]=="request").count(),
        "command_calls":commands,"generations":calls.len(),"conclusion_generations":conclusions,
        "step_done_count":steps,"model_calls":calls,"mailbox":mailbox,
        "teammate_running":host.teammate_running(&h.id, "definitive"),
        "semantics":{"succeeded":false,"remaining":""},
        "expected":{"command_calls":1,"step_done_count":1,"conclusion_generations":1}});
    std::fs::write(root.join("proof.json"),serde_json::to_vec_pretty(&proof).unwrap()).unwrap();
    assert!(mailbox.iter().any(|l|l["kind"]=="ended"),"fin native attendue, voir preuve");
    assert_eq!(commands,1,"aucun rejeu de commande par le double");
    assert!(calls.iter().any(|c|c["turns"].as_array().unwrap().iter().any(|t|
        t["role"]=="tool" && t["content"].as_str().is_some_and(|s|s.contains("DEPENDANCE_EXTERNE_DEFINITIVE_853")&&s.contains("73")))),
        "le double doit avoir reçu le vrai refus local");
    assert_eq!(steps,1,"un échec définitif déjà communiqué sans suite faisable ne doit pas engendrer de nouveaux pas ; preuve={}",root.display());
    assert_eq!(conclusions,1,"une seule conclusion métier");
    assert_eq!(calls.len(),2,"une génération commande, une génération conclusion");
    assert!(!host.teammate_running(&h.id,"definitive"),"pas de tour en attente");
    let done = mailbox.iter().filter(|l|l["kind"]=="step_done").collect::<Vec<_>>();
    assert_eq!(done[0]["succeeded"],false,"l’arrêt ne transforme pas le refus en succès");
    assert_eq!(done[0]["remaining"],"");
    assert!(!mailbox.iter().any(|l| !l["awaiting"].is_null() || l["kind"]=="question"),
        "une intervention mentionnée dans le texte ne crée pas une question persistante");
}
