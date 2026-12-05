// Diagnostic local uniquement : aucune connexion, clé, configuration personnelle ou modèle.
use super::*;
use crate::code_tools::{FileSource, WorkingTree, FILE_SOURCE_SERVICE};
use crate::commande::{BacASable, Mode};
use crate::dataflow::services::ServiceRegistry;
use std::sync::Arc;

#[test]
fn synthetic_ssh_alias_keeps_resolution_and_exposes_config_visibility() {
    // Its receipt goes to the private folder given, never over an earlier one; without one, to a temporary folder,
    // so that the witness plays in every pass.
    let _temporary = tempfile::tempdir().unwrap();
    let evidence = match std::env::var("TTY_SSH_DIAGNOSTIC_DIR") {
        Ok(p) => {
            let p = std::path::PathBuf::from(p);
            assert!(!p.exists(), "ne pas écraser un reçu");
            p
        }
        Err(_) => _temporary.path().join("receipt"),
    };
    std::fs::create_dir_all(&evidence).unwrap();
    let root = evidence.join("workspace");
    let external = evidence.join("configuration-exterieure");
    std::fs::create_dir_all(root.join("home/.ssh")).unwrap();
    std::fs::create_dir_all(&external).unwrap();
    let config = "Host alias-synthetique\n HostName 192.0.2.77\n User utilisateur-synthetique\n CanonicalizeHostname no\n IdentityAgent none\n IdentitiesOnly yes\n IdentityFile none\n UserKnownHostsFile /dev/null\n GlobalKnownHostsFile /dev/null\n ProxyCommand none\n ProxyJump none\n";
    std::fs::write(root.join("home/.ssh/config"), config).unwrap();
    std::fs::write(external.join("config"), config).unwrap();
    let home = root.join("home");
    let bac = BacASable::autour(&root).avec_env("HOME", home.to_str().unwrap());
    bac.ruleset().expect("Landlock obligatoire, pas de saut");
    assert!(!bac.reseau);
    for (name, path) in [("dans-domaine", root.join("home/.ssh/config")), ("hors-domaine", external.join("config"))] {
        let script = format!(r#"import json, os, subprocess
p = subprocess.run(['/usr/bin/ssh','-G','-F',{},'alias-synthetique'], text=True, capture_output=True, timeout=5)
fields = [s for s in p.stdout.splitlines() if s.startswith(('hostname ', 'user '))]
print(json.dumps(dict(HOME=os.environ.get('HOME'), ssh_rc=p.returncode, fields=fields, stderr=p.stderr)))
"#, serde_json::to_string(path.to_str().unwrap()).unwrap());
        std::fs::write(root.join("probe.py"), script).unwrap();
        // Même argv/racine/HOME dans le shell témoin ; -F interdit la lecture implicite du HOME réel.
        let shell = std::process::Command::new("/bin/sh").args(["-c", "python3 probe.py"])
            .current_dir(&root).env("HOME", &home).output().unwrap();
        let shell_text = String::from_utf8(shell.stdout).unwrap();
        std::fs::write(evidence.join(format!("{name}-shell.json")), &shell_text).unwrap();
        assert!(shell.status.success() && shell_text.contains("192.0.2.77"), "témoin : {shell_text}");
        // Même Garde et même BacASable pour l'exécuteur direct et le vrai RunCommandNode.
        let ligne = "python3 probe.py";
        let garde = Arc::new(Garde::new(Mode::Approbation));
        let contexte = Contexte { accorde_par_l_utilisateur: true, domaine: Some(root.clone()) };
        garde.accorder_ligne(ligne, &contexte).unwrap();
        let autorisee = garde.autoriser_ligne(ligne, &contexte).unwrap().remove(0);
        let sortie = executer(autorisee, &Atelier::dans(&root).avec_bac_a_sable(bac.clone())).unwrap();
        let direct = format!("{sortie:?}");
        std::fs::write(evidence.join(format!("{name}-executer.txt")), &direct).unwrap();
        let mut services = ServiceRegistry::new();
        services.register(GARDE_SERVICE, garde);
        services.register(BAC_A_SABLE_SERVICE, Arc::new(bac.clone()));
        let source: Arc<dyn FileSource> = Arc::new(WorkingTree::new(&root));
        services.register(FILE_SOURCE_SERVICE, source);
        let mut ctx = NodeContext::with_services(Arc::new(services));
        RunCommandNode::new("run", ligne).execute(&mut ctx).unwrap();
        let result = ctx.drain_outputs().remove("result")
            .and_then(super::super::port::take_or_clone::<serde_json::Value>).unwrap();
        let result = result.as_str().unwrap();
        std::fs::write(evidence.join(format!("{name}-run_command.txt")), result).unwrap();
        let expected = if name == "dans-domaine" { "192.0.2.77" } else { "Permission denied" };
        assert!(direct.contains(expected), "exécuteur : {direct}");
        assert!(result.contains(expected), "run_command : {result}");
        assert!(result.contains(home.to_str().unwrap()), "HOME déclaré conservé : {result}");
    }
}
