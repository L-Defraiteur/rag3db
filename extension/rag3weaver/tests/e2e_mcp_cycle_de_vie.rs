//! **La marche 4 de la forme C : le cycle de vie de l'hôte du démon**, éprouvé
//! par le binaire (page C, §4, §5, §7 et décisions 3 et 6 du §9).
//!
//! Sans `--daemon`, le serveur MCP lit `daemon.json`, s'attache à l'hôte qui
//! y est écrit, et **le lance s'il n'est pas là** — un seul lancement même si
//! deux clients démarrent ensemble (verrou de fichier), et l'hôte survit au
//! client. Chaque requête porte le jeton local. L'outil `daemon_status` dit ce
//! qui se passe, même quand l'hôte manque.
//!
//! Chaque témoin a son dossier de démon (`RAG3WEAVER_DAEMON_DIR`) et un port
//! libre (`RAG3WEAVER_DAEMON_ADDRESS=127.0.0.1:0`) : aucun ne touche au
//! `daemon.json` de la personne, ni au port 7970. Chacun arrête l'hôte qu'il a
//! fait lancer, par `POST /arret` et le jeton.
//!
//! Le gabarit `proto/boutique`, qui s'ouvre sans service d'embarquement.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

fn boutique(dir: &Path) -> PathBuf {
    fn copier(src: &Path, dst: &Path) {
        std::fs::create_dir_all(dst).unwrap();
        for e in std::fs::read_dir(src).unwrap() {
            let e = e.unwrap();
            let cible = dst.join(e.file_name());
            if e.file_type().unwrap().is_dir() {
                copier(&e.path(), &cible);
            } else {
                std::fs::copy(e.path(), &cible).unwrap();
            }
        }
    }
    let ou = dir.join("boutique");
    copier(&Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/proto/boutique"), &ou);
    let chemin = ou.join("backend.json");
    let mut m: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
    m["vector_extension"] =
        json!(std::path::PathBuf::from(crate::common::vector_extension()).to_string_lossy());
    std::fs::write(&chemin, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    chemin
}

/// **Le gabarit de code livré**, copié avec ses outils (les graphes s'y
/// lisent par `../../tools`) sur un dossier d'une ligne : il déclare
/// `granite-278m`, donc du vecteur. Commandes fermées, comme le paquet npm.
fn code(dir: &Path) -> PathBuf {
    fn copier(src: &Path, dst: &Path) {
        std::fs::create_dir_all(dst).unwrap();
        for e in std::fs::read_dir(src).unwrap() {
            let e = e.unwrap();
            let cible = dst.join(e.file_name());
            if e.file_type().unwrap().is_dir() {
                copier(&e.path(), &cible);
            } else {
                std::fs::copy(e.path(), &cible).unwrap();
            }
        }
    }
    let gabarits = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    let t = dir.join("templates");
    copier(&gabarits.join("tools"), &t.join("tools"));
    copier(&gabarits.join("backends/code"), &t.join("backends/code"));
    let ws = dir.join("ws");
    std::fs::create_dir_all(&ws).unwrap();
    std::fs::write(ws.join("main.rs"), "fn main() {\n    println!(\"bonjour\");\n}\n").unwrap();
    let chemin = t.join("backends/code/backend.json");
    let mut m: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
    m["name"] = json!("code-sans-service");
    m["database"] = json!(dir.join("code.rag3db").to_string_lossy());
    m["vector_extension"] =
        json!(std::path::PathBuf::from(crate::common::vector_extension()).to_string_lossy());
    m["workspace"]["root"] = json!(ws.to_string_lossy());
    m["workspace"]["commands"] = json!("off");
    // With the gate closed, every tool that declares run_commands goes (run_command, tail…), not one name.
    m["tools"].as_object_mut().unwrap().retain(|_, t| t["policy"]["run_commands"] != true);
    m["tools"].as_object_mut().unwrap().remove("wait_output");
    std::fs::write(&chemin, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    chemin
}

/// Le dossier du démon d'un témoin, et ce qu'on y lit.
struct Demon {
    dir: PathBuf,
}

impl Demon {
    fn new(racine: &Path) -> Self {
        let dir = racine.join("demon");
        std::fs::create_dir_all(&dir).unwrap();
        Self { dir }
    }

    fn fiche(&self) -> Option<Value> {
        let octets = std::fs::read(self.dir.join("daemon.json")).ok()?;
        serde_json::from_slice(&octets).ok()
    }

    fn pid(&self) -> Option<u32> {
        self.fiche()?["pid"].as_u64().map(|p| p as u32)
    }

    /// `GET /etat`, avec le jeton de `daemon.json`.
    fn etat(&self) -> Value {
        let f = self.fiche().expect("daemon.json");
        reqwest::blocking::Client::new()
            .get(format!("http://{}/etat", f["address"].as_str().unwrap()))
            .bearer_auth(f["token"].as_str().unwrap())
            .send()
            .and_then(|r| r.json())
            .expect("l'état du démon")
    }

    /// Combien de fois un hôte a démarré dans ce dossier : une ligne par
    /// démarrage dans son journal.
    fn demarrages(&self) -> usize {
        std::fs::read_to_string(self.dir.join("daemon.log"))
            .unwrap_or_default()
            .lines()
            // L'heure en tête de chaque ligne (ticket « ni heure ni auteur ») : on la passe.
            .filter(|l| sans_heure(l).unwrap_or(l).starts_with("[démon] rag3weaver-daemon"))
            .count()
    }

    fn attendre_la_fin(pid: u32) {
        let debut = Instant::now();
        while vivant(pid) {
            assert!(debut.elapsed() < Duration::from_secs(30), "le pid {pid} vit encore");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for Demon {
    /// L'hôte survit à ses clients : le témoin l'arrête lui-même.
    fn drop(&mut self) {
        let Some(f) = self.fiche() else { return };
        let _ = reqwest::blocking::Client::new()
            .post(format!("http://{}/arret", f["address"].as_str().unwrap_or("")))
            .bearer_auth(f["token"].as_str().unwrap_or(""))
            .send();
        if let Some(pid) = f["pid"].as_u64() {
            let debut = Instant::now();
            while vivant(pid as u32) && debut.elapsed() < Duration::from_secs(30) {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

fn vivant(pid: u32) -> bool {
    // Un zombie n'est pas vivant : l'hôte est détaché, mais un enfant du test
    // tué reste zombie tant qu'il n'est pas attendu.
    match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(s) => !s.split(") ").nth(1).is_some_and(|reste| reste.starts_with('Z')),
        Err(_) => false,
    }
}

/// Un client MCP lancé comme `claude mcp add` le lance : sans `--daemon`.
struct Client {
    enfant: Child,
    entree: ChildStdin,
    sortie: BufReader<std::process::ChildStdout>,
    id: u64,
    /// Les notifications reçues (lignes sans `id`), gardées dans l'ordre.
    notifications: Vec<Value>,
}

impl Client {
    fn lancer(manifeste: &Path, demon: &Demon, adresse: &str) -> Self {
        let mut enfant = Command::new(env!("CARGO_BIN_EXE_rag3weaver-backend"))
            .args(["mcp", "--manifest", &manifeste.to_string_lossy()])
            .env("RAG3WEAVER_DAEMON_DIR", &demon.dir)
            .env("RAG3WEAVER_DAEMON_ADDRESS", adresse)
            // L'hôte hérite de l'environnement du client qui le lance : sans
            // ces deux variables, aucun témoin ne dépend du service
            // d'embarquement de la personne qui joue la suite.
            .env_remove("RAG3WEAVER_EMBED_SERVICE")
            .env_remove("RAG3WEAVER_SERVICE_EMBED")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("lancer le client MCP");
        let entree = enfant.stdin.take().unwrap();
        let sortie = BufReader::new(enfant.stdout.take().unwrap());
        Self { enfant, entree, sortie, id: 0, notifications: Vec::new() }
    }

    /// **Un écrivain autonome** : la forme `--standalone`, qui possède sa
    /// base sans hôte.
    #[cfg(feature = "rag3db-native")]
    fn autonome(manifeste: &Path, demon: &Demon) -> Self {
        let mut enfant = Command::new(env!("CARGO_BIN_EXE_rag3weaver-backend"))
            .args(["mcp", "--manifest", &manifeste.to_string_lossy(), "--standalone"])
            .env("RAG3WEAVER_DAEMON_DIR", &demon.dir)
            .env_remove("RAG3WEAVER_EMBED_SERVICE")
            .env_remove("RAG3WEAVER_SERVICE_EMBED")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("lancer l'écrivain autonome");
        let entree = enfant.stdin.take().unwrap();
        let sortie = BufReader::new(enfant.stdout.take().unwrap());
        Self { enfant, entree, sortie, id: 0, notifications: Vec::new() }
    }

    /// **Branched on a given host** (`--daemon <address>`): never launched from here, never relaunched.
    #[cfg(feature = "daemon")]
    fn branche(manifeste: &Path, adresse: &str) -> Self {
        let mut enfant = Command::new(env!("CARGO_BIN_EXE_rag3weaver-backend"))
            .args(["mcp", "--manifest", &manifeste.to_string_lossy(), "--daemon", adresse])
            .env_remove("RAG3WEAVER_EMBED_SERVICE")
            .env_remove("RAG3WEAVER_SERVICE_EMBED")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("lancer le client MCP");
        let entree = enfant.stdin.take().unwrap();
        let sortie = BufReader::new(enfant.stdout.take().unwrap());
        Self { enfant, entree, sortie, id: 0, notifications: Vec::new() }
    }

    fn demander(&mut self, methode: &str, params: Value) -> Value {
        self.id += 1;
        let requete = json!({"jsonrpc": "2.0", "id": self.id, "method": methode, "params": params});
        writeln!(self.entree, "{requete}").unwrap();
        self.entree.flush().unwrap();
        // Une notification peut arriver avant la réponse : on la garde, et on lit
        // jusqu'à la réponse de cet `id`.
        loop {
            let mut ligne = String::new();
            let lus = self.sortie.read_line(&mut ligne).expect("lire la réponse");
            assert!(lus > 0, "le client n'a rien répondu à {requete}");
            let v: Value = serde_json::from_str(&ligne).unwrap_or_else(|e| panic!("réponse illisible ({e}) : {ligne}"));
            if v.get("id").is_none() {
                self.notifications.push(v);
                continue;
            }
            return v;
        }
    }

    fn initialiser(&mut self) -> Value {
        self.demander(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "le témoin", "version": "0"}}),
        )
    }

    fn outils(&mut self) -> Vec<String> {
        let r = self.demander("tools/list", json!({}));
        r["result"]["tools"]
            .as_array()
            .map(|a| a.iter().filter_map(|t| t["name"].as_str().map(str::to_string)).collect())
            .unwrap_or_default()
    }

    fn appeler(&mut self, nom: &str, args: Value) -> (bool, String) {
        let r = self.demander("tools/call", json!({"name": nom, "arguments": args}));
        let texte = r["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string();
        (r["result"]["isError"] == true, texte)
    }

    fn fermer(mut self) {
        drop(self.entree);
        let debut = Instant::now();
        loop {
            if let Ok(Some(_)) = self.enfant.try_wait() {
                return;
            }
            if debut.elapsed() > Duration::from_secs(30) {
                let _ = self.enfant.kill();
                let _ = self.enfant.wait();
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

const LIBRE: &str = "127.0.0.1:0";

/// **(1) Sans hôte, le client le lance, et un appel répond** — puis l'hôte
/// survit au client qui l'a lancé.
#[test]
#[ignore = "e2e : lance le client MCP, qui lance l'hôte"]
fn sans_hote_le_client_lance_l_hote_et_un_appel_repond() {
    let tmp = tempfile::tempdir().unwrap();
    let manifeste = boutique(tmp.path());
    let demon = Demon::new(tmp.path());
    assert!(demon.fiche().is_none());

    let mut c = Client::lancer(&manifeste, &demon, LIBRE);
    assert!(c.initialiser().get("result").is_some());
    let outils = c.outils();
    assert!(outils.iter().any(|o| o == "daemon_status"), "l'outil d'état est là : {outils:?}");
    assert!(outils.iter().any(|o| o == "put_category"), "les outils du manifeste aussi : {outils:?}");
    let (erreur, texte) = c.appeler("put_category", json!({"record": {"key": "outils", "name": "Les outils"}}));
    assert!(!erreur, "{texte}");
    let (erreur, texte) = c.appeler("list_categories", json!({}));
    assert!(!erreur && texte.contains("outils"), "{texte}");

    let fiche = demon.fiche().expect("l'hôte lancé a écrit daemon.json");
    for champ in ["address", "pid", "token", "build"] {
        assert!(fiche.get(champ).is_some_and(|v| !v.is_null()), "daemon.json porte {champ} : {fiche}");
    }
    let pid = demon.pid().unwrap();
    c.fermer();
    assert!(vivant(pid), "l'hôte survit au client qui l'a lancé");
    assert_eq!(demon.etat()["sessions"].as_array().map(Vec::len), Some(0), "la session du client est fermée");
}

/// **(2) Deux clients lancés ensemble, sans hôte : un seul hôte**, deux
/// sessions à son état.
#[test]
#[ignore = "e2e : deux clients MCP, qui assurent l'hôte en même temps"]
fn deux_clients_ensemble_sans_hote_font_un_seul_hote() {
    let tmp = tempfile::tempdir().unwrap();
    let manifeste = boutique(tmp.path());
    let demon = Demon::new(tmp.path());

    let mut a = Client::lancer(&manifeste, &demon, LIBRE);
    let mut b = Client::lancer(&manifeste, &demon, LIBRE);
    let (ra, rb) = std::thread::scope(|s| {
        let ta = s.spawn(|| a.initialiser());
        let tb = s.spawn(|| b.initialiser());
        (ta.join().unwrap(), tb.join().unwrap())
    });
    assert!(ra.get("result").is_some() && rb.get("result").is_some());
    let _ = a.outils();
    let _ = b.outils();
    assert_eq!(demon.demarrages(), 1, "un seul hôte a démarré");
    let etat = demon.etat();
    assert_eq!(etat["sessions"].as_array().map(Vec::len), Some(2), "deux sessions : {etat}");
    assert_eq!(etat["backends"].as_array().map(Vec::len), Some(1), "un seul backend : {etat}");
    a.fermer();
    b.fermer();
}

/// **(3) L'hôte tué (`kill -TERM`) : l'appel suivant le relance**, rouvre sa
/// session, et retrouve la base.
#[test]
#[ignore = "e2e : tue l'hôte entre deux appels"]
fn l_hote_tue_est_relance_par_l_appel_suivant() {
    let tmp = tempfile::tempdir().unwrap();
    let manifeste = boutique(tmp.path());
    let demon = Demon::new(tmp.path());

    let mut c = Client::lancer(&manifeste, &demon, LIBRE);
    c.initialiser();
    let (erreur, texte) = c.appeler("put_category", json!({"record": {"key": "outils", "name": "Les outils"}}));
    assert!(!erreur, "{texte}");
    let premier = demon.pid().unwrap();
    assert!(Command::new("kill").args(["-TERM", &premier.to_string()]).status().unwrap().success());
    Demon::attendre_la_fin(premier);
    assert!(demon.fiche().is_none(), "un hôte arrêté par SIGTERM retire daemon.json");

    let (erreur, texte) = c.appeler("list_categories", json!({}));
    assert!(!erreur, "l'appel suivant relance l'hôte : {texte}");
    assert!(texte.contains("outils"), "et retrouve la base : {texte}");
    let second = demon.pid().expect("un nouvel hôte a écrit daemon.json");
    assert_ne!(second, premier);
    assert_eq!(demon.demarrages(), 2);
    c.fermer();
}

/// **(4) L'outil `daemon_status`, sans hôte et avec.** Sans hôte — et quand le
/// lancement échoue, ici parce que le port est pris — le client démarre quand
/// même, dit pourquoi, et n'expose que cet outil ; les autres appels sont des
/// erreurs dites au modèle. Avec l'hôte, l'outil dit sa version et ses sessions.
#[test]
#[ignore = "e2e : l'outil d'état du démon"]
fn l_etat_du_demon_sans_hote_et_avec() {
    let tmp = tempfile::tempdir().unwrap();
    let manifeste = boutique(tmp.path());
    let demon = Demon::new(tmp.path());

    // Sans hôte possible : le port voulu est occupé par autre chose.
    let occupe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = occupe.local_addr().unwrap().to_string();
    let mut c = Client::lancer(&manifeste, &demon, &adresse);
    let r = c.initialiser();
    assert!(r.get("result").is_some(), "le client démarre sans hôte : {r}");
    let instructions = r["result"]["instructions"].as_str().unwrap_or_default();
    assert!(!instructions.is_empty(), "initialize dit pourquoi : {r}");
    assert_eq!(c.outils(), vec!["daemon_status".to_string()], "seul l'outil d'état sans hôte");
    let (erreur, texte) = c.appeler("daemon_status", json!({}));
    assert!(!erreur, "l'état se dit, ce n'est pas une erreur : {texte}");
    assert!(texte.contains("absent") || texte.contains("injoignable"), "{texte}");
    assert!(texte.contains("daemon.log"), "il dit où lire : {texte}");
    let (erreur, texte) = c.appeler("list_categories", json!({}));
    assert!(erreur, "un autre outil sans hôte est une erreur dite au modèle : {texte}");
    c.fermer();
    drop(occupe);

    // Avec l'hôte.
    let mut c = Client::lancer(&manifeste, &demon, LIBRE);
    c.initialiser();
    let (erreur, texte) = c.appeler("daemon_status", json!({}));
    assert!(!erreur, "{texte}");
    let etat: Value = serde_json::from_str(&texte).unwrap_or_else(|e| panic!("{e} : {texte}"));
    assert_eq!(etat["state"], "running", "{etat}");
    assert!(etat["build"].as_str().is_some_and(|b| !b.is_empty()), "{etat}");
    assert_eq!(etat["sessions"].as_array().map(Vec::len), Some(1), "{etat}");
    c.fermer();
}

/// **(5) Un `daemon.json` périmé (pid mort) est ignoré et réécrit.**
#[test]
#[ignore = "e2e : daemon.json d'un hôte mort"]
fn un_daemon_json_perime_est_ignore_et_reecrit() {
    let tmp = tempfile::tempdir().unwrap();
    let manifeste = boutique(tmp.path());
    let demon = Demon::new(tmp.path());

    let mut mort = Command::new("true").spawn().unwrap();
    let pid_mort = mort.id();
    mort.wait().unwrap();
    std::fs::write(
        demon.dir.join("daemon.json"),
        serde_json::to_vec(&json!({"address": "127.0.0.1:1", "pid": pid_mort, "token": "périmé", "build": "ancien"}))
            .unwrap(),
    )
    .unwrap();

    let mut c = Client::lancer(&manifeste, &demon, LIBRE);
    c.initialiser();
    let (erreur, texte) = c.appeler("list_categories", json!({}));
    assert!(!erreur, "{texte}");
    let fiche = demon.fiche().unwrap();
    assert_ne!(fiche["pid"].as_u64(), Some(pid_mort as u64), "réécrit par le nouvel hôte : {fiche}");
    assert_ne!(fiche["token"], "périmé");
    c.fermer();
}

/// **(6) Un démon** (relecture de l'arbre principal) : un second hôte lancé
/// sans `--address` alors qu'un hôte vivant répond refuse de démarrer, en
/// nommant l'autre et comment l'arrêter ; il ne touche pas à son fichier.
#[test]
#[ignore = "e2e : un second hôte devant un hôte vivant"]
fn un_second_hote_devant_un_hote_vivant_refuse_de_demarrer() {
    let tmp = tempfile::tempdir().unwrap();
    let manifeste = boutique(tmp.path());
    let demon = Demon::new(tmp.path());
    let mut c = Client::lancer(&manifeste, &demon, LIBRE);
    c.initialiser();
    let avant = demon.fiche().expect("le premier hôte");

    let second = Command::new(env!("CARGO_BIN_EXE_rag3weaver-backend"))
        .arg("daemon")
        .env("RAG3WEAVER_DAEMON_DIR", &demon.dir)
        .env("RAG3WEAVER_DAEMON_ADDRESS", LIBRE)
        .stdin(Stdio::null())
        .output()
        .expect("lancer un second hôte");
    assert!(!second.status.success(), "un second hôte refuse de démarrer");
    let erreurs = String::from_utf8_lossy(&second.stderr);
    let pid = avant["pid"].to_string();
    assert!(
        erreurs.contains("un hôte répond déjà") && erreurs.contains(&format!("kill -TERM {pid}")),
        "le refus nomme l'autre et comment l'arrêter : {erreurs}"
    );
    assert_eq!(demon.fiche(), Some(avant), "le fichier du premier hôte est intact");
    assert_eq!(demon.demarrages(), 1);
    c.fermer();
}

/// **(7) La session d'un client mort se ferme** (ticket
/// `2026-10-11-la-session-d-un-client-mort-reste-listee`) : un client tué par
/// SIGKILL ne ferme pas sa session ; l'hôte, qui connaît son pid, la ferme, et
/// `daemon_status` d'un autre client ne la montre plus.
#[test]
#[ignore = "e2e : un client tué sans fermer sa session"]
fn la_session_d_un_client_tue_se_ferme() {
    let tmp = tempfile::tempdir().unwrap();
    let manifeste = boutique(tmp.path());
    let demon = Demon::new(tmp.path());

    let mut a = Client::lancer(&manifeste, &demon, LIBRE);
    a.initialiser();
    let (_, texte) = a.appeler("daemon_status", json!({}));
    let session_a = serde_json::from_str::<Value>(&texte).unwrap()["this_session"].as_str().unwrap().to_string();
    let mut b = Client::lancer(&manifeste, &demon, LIBRE);
    b.initialiser();
    assert_eq!(demon.etat()["sessions"].as_array().map(Vec::len), Some(2));

    a.enfant.kill().expect("SIGKILL"); // pas de DELETE /session
    a.enfant.wait().unwrap();

    let (erreur, texte) = b.appeler("daemon_status", json!({}));
    assert!(!erreur, "{texte}");
    let etat: Value = serde_json::from_str(&texte).unwrap();
    let ids: Vec<&str> = etat["sessions"].as_array().unwrap().iter().filter_map(|s| s["id"].as_str()).collect();
    assert!(!ids.contains(&session_a.as_str()), "la session du client tué est fermée : {etat}");
    assert_eq!(ids.len(), 1, "seule celle de b reste : {etat}");
    assert!(etat["closed_dead_sessions"].as_u64().is_some_and(|n| n >= 1), "l'état dit ce qu'il a fermé : {etat}");
    b.fermer();
}

/// **(8) Les outils reviennent seuls quand l'hôte devient joignable** (retour du
/// cœur C++, 11 octobre 2026 : sans hôte au démarrage, les outils restaient
/// absents jusqu'à un `/mcp`). Le client démarre avec `daemon_status` seul,
/// retente toutes les 10 s, lance l'hôte dès que le port se libère, et annonce
/// `notifications/tools/list_changed` ; la liste relue a les outils.
#[test]
#[ignore = "e2e : l'hôte devient joignable après le démarrage du client"]
fn les_outils_reviennent_seuls_quand_l_hote_devient_joignable() {
    let tmp = tempfile::tempdir().unwrap();
    let manifeste = boutique(tmp.path());
    let demon = Demon::new(tmp.path());
    let occupe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = occupe.local_addr().unwrap().to_string();
    let mut c = Client::lancer(&manifeste, &demon, &adresse);
    let r = c.initialiser();
    assert_eq!(r["result"]["capabilities"]["tools"]["listChanged"], true, "le client annonce une liste qui peut changer : {r}");
    assert_eq!(c.outils(), vec!["daemon_status".to_string()], "sans hôte, l'outil d'état seul");
    drop(occupe); // le port se libère : l'hôte pourra le prendre
    let debut = Instant::now();
    while !c.notifications.iter().any(|n| n["method"] == "notifications/tools/list_changed") {
        assert!(debut.elapsed() < Duration::from_secs(40), "pas d'annonce de liste changée en 40 s : {:?}", c.notifications);
        std::thread::sleep(Duration::from_secs(2));
        let _ = c.appeler("daemon_status", json!({})); // lit ce qui est arrivé entre-temps
    }
    let outils = c.outils();
    assert!(outils.iter().any(|o| o == "put_category"), "la liste relue a les outils du backend : {outils:?}");
    let (erreur, texte) = c.appeler("put_category", json!({"record": {"key": "outils", "name": "Les outils"}}));
    assert!(!erreur, "{texte}");
    c.fermer();
}

/// **(9) Un backend de code sans service d'embarquement s'ouvre dans
/// l'hôte** : le gabarit livré déclare du vecteur, et sans service l'hôte
/// l'ouvre en plein texte seul, vecteurs en dette, comme la porte des
/// lignes JSON. Le 11 octobre 2026, l'hôte refusait (« n'ouvre pas ce
/// backend : models.embed (granite-278m) : ni `address`… ») et le client ne
/// montrait que `daemon_status` — vu par le témoin de l'archive alpha.3.
#[test]
#[ignore = "e2e : le gabarit de code, sans service, dans l'hôte lancé par le client"]
fn un_backend_de_code_sans_service_s_ouvre_dans_l_hote() {
    let tmp = tempfile::tempdir().unwrap();
    let manifeste = code(tmp.path());
    let demon = Demon::new(tmp.path());

    let mut c = Client::lancer(&manifeste, &demon, LIBRE);
    assert!(c.initialiser().get("result").is_some());
    let outils = c.outils();
    assert!(outils.iter().any(|o| o == "list_files"), "les outils du gabarit, pas seulement l'état : {outils:?}");
    let (erreur, texte) = c.appeler("list_files", json!({}));
    assert!(!erreur && texte.contains("main.rs"), "{texte}");
    let (erreur, texte) = c.appeler("search_code", json!({"query": "bonjour", "options": {}}));
    assert!(!erreur, "la recherche répond par les mots : {texte}");
    let (erreur, texte) = c.appeler("daemon_status", json!({}));
    assert!(!erreur && texte.contains("\"running\""), "{texte}");
    c.fermer();
    let journal = std::fs::read_to_string(demon.dir.join("daemon.log")).unwrap_or_default();
    assert!(
        journal.contains("pas de service d'embarquement") && journal.contains("aucun service déclaré"),
        "l'hôte dit qu'il ouvre sans service, et pourquoi, dans son journal : {journal}"
    );
}

/// **(10) Un client ne lance pas d'hôte sur une base tenue par un écrivain
/// autonome** (ticket du 12 octobre 2026) : pendant qu'un serveur
/// `--standalone` écrit la base, le client mince ne fait naître aucun hôte ;
/// son outil d'état dit « refusé » en nommant la base et le pid de
/// l'écrivain. L'écrivain parti, sa marque tombe, et l'appel suivant lance
/// l'hôte et s'y attache.
#[test]
#[ignore = "e2e : un écrivain autonome, puis le client MCP"]
#[cfg(feature = "rag3db-native")]
fn un_client_ne_lance_pas_d_hote_sur_une_base_tenue_par_un_ecrivain_autonome() {
    let tmp = tempfile::tempdir().unwrap();
    let manifeste = boutique(tmp.path());
    let demon = Demon::new(tmp.path());
    let prepare = rag3weaver::backend::PreparedBackend::load(&manifeste).expect("le manifeste");
    let base = prepare.path(&prepare.manifest.database);
    let marque = rag3weaver::marque_d_ecrivain::chemin(&base);

    let mut ecrivain = Client::autonome(&manifeste, &demon);
    let r = ecrivain.initialiser();
    assert!(r.get("result").is_some(), "l'écrivain autonome démarre : {r}");
    let (erreur, texte) = ecrivain.appeler("put_category", json!({"record": {"key": "outils", "name": "Les outils"}}));
    assert!(!erreur, "il écrit sa base : {texte}");
    let lue = rag3weaver::marque_d_ecrivain::lire(&base).unwrap_or_else(|| panic!("la marque {} est posée", marque.display()));
    assert_eq!(lue.role, rag3weaver::marque_d_ecrivain::ROLE_AUTONOME);
    assert_eq!(lue.pid, ecrivain.enfant.id(), "la marque nomme l'écrivain");

    let mut c = Client::lancer(&manifeste, &demon, LIBRE);
    c.initialiser();
    let (erreur, texte) = c.appeler("daemon_status", json!({}));
    assert!(!erreur, "l'état se dit : {texte}");
    let etat: Value = serde_json::from_str(&texte).unwrap_or_else(|e| panic!("{e} : {texte}"));
    assert_eq!(etat["state"], "refusé", "{etat}");
    let raison = etat["reason"].as_str().unwrap_or_default();
    assert!(raison.contains(&format!("pid {}", lue.pid)), "le refus nomme l'écrivain : {raison}");
    assert!(raison.contains(&base.display().to_string()), "le refus nomme la base : {raison}");
    let (erreur, texte) = c.appeler("list_categories", json!({}));
    assert!(erreur, "un outil du backend se refuse : {texte}");
    assert_eq!(demon.demarrages(), 0, "aucun hôte n'est né");
    assert!(demon.fiche().is_none(), "aucun daemon.json");

    // L'écrivain parti, la marque tombe, et l'appel suivant s'attache.
    ecrivain.fermer();
    assert!(!marque.exists(), "la marque tombe avec l'écrivain");
    let debut = Instant::now();
    loop {
        let (_, texte) = c.appeler("daemon_status", json!({}));
        if serde_json::from_str::<Value>(&texte).is_ok_and(|v| v["state"] == "running") {
            break;
        }
        assert!(debut.elapsed() < Duration::from_secs(40), "pas d'hôte 40 s après l'écrivain : {texte}");
        std::thread::sleep(Duration::from_secs(2));
    }
    assert_eq!(demon.demarrages(), 1, "un hôte, une fois l'écrivain parti");
    let (erreur, texte) = c.appeler("list_categories", json!({}));
    assert!(!erreur, "l'hôte ouvre la base et répond : {texte}");
    let lue = rag3weaver::marque_d_ecrivain::lire(&base).expect("l'hôte marque la base qu'il ouvre");
    assert_eq!(lue.role, rag3weaver::marque_d_ecrivain::ROLE_HOTE, "{lue:?}");
    c.fermer();
}

/// La marque d'heure en tête d'une ligne du journal de l'hôte :
/// `AAAA-MM-JJTHH:MM:SS.mmm` (puis le décalage), et le reste de la ligne.
fn sans_heure(ligne: &str) -> Option<&str> {
    let b = ligne.as_bytes();
    let forme = b.len() > 24
        && b[4] == b'-'
        && b[7] == b'-'
        && b[10] == b'T'
        && b[13] == b':'
        && b[16] == b':'
        && b[19] == b'.'
        && b[..4].iter().chain(&b[20..23]).all(u8::is_ascii_digit);
    if !forme {
        return None;
    }
    ligne.split_once(' ').map(|(_, reste)| reste)
}

/// **(11) Le journal de l'hôte dit l'heure et l'auteur de chaque ligne**
/// (ticket du 11 octobre 2026, « Le journal de l'hôte du démon n'a ni heure
/// ni auteur ») : deux clients MCP appellent `search_code` sur le même hôte ;
/// chaque ligne de `daemon.log` commence par l'heure ISO à la milliseconde,
/// et chaque ligne du crochet de `search_code` nomme le client, la session et
/// le backend de l'appel qui l'a fait naître — une rafale s'attribue.
#[test]
#[ignore = "e2e : deux clients MCP appellent search_code, le journal de l'hôte les distingue"]
fn le_journal_de_l_hote_dit_l_heure_et_l_auteur_de_chaque_ligne() {
    let tmp = tempfile::tempdir().unwrap();
    let manifeste = code(tmp.path());
    let demon = Demon::new(tmp.path());

    let mut a = Client::lancer(&manifeste, &demon, LIBRE);
    assert!(a.initialiser().get("result").is_some());
    let mut b = Client::lancer(&manifeste, &demon, LIBRE);
    assert!(b.initialiser().get("result").is_some());
    let (pa, pb) = (a.enfant.id(), b.enfant.id());
    for (c, q) in [(&mut a, "bonjour"), (&mut b, "main")] {
        let (erreur, texte) = c.appeler("search_code", json!({"query": q, "options": {}}));
        assert!(!erreur, "{texte}");
    }
    let etat = demon.etat();
    let backend = etat["backends"][0]["id"].as_str().unwrap_or_else(|| panic!("un backend : {etat}")).to_string();
    a.fermer();
    b.fermer();

    let journal = std::fs::read_to_string(demon.dir.join("daemon.log")).unwrap_or_default();
    let lignes: Vec<&str> = journal.lines().filter(|l| !l.trim().is_empty()).collect();
    assert!(!lignes.is_empty(), "le journal de l'hôte est vide");
    let sans: Vec<&str> = lignes.iter().copied().filter(|l| sans_heure(l).is_none()).take(5).collect();
    assert!(sans.is_empty(), "des lignes sans heure ISO à la milliseconde en tête : {sans:#?}");

    let crochet: Vec<&str> = lignes.iter().filter_map(|l| sans_heure(l)).filter(|l| l.starts_with("[crochet search_code]")).collect();
    assert!(crochet.len() >= 2, "deux appels, au moins deux lignes du crochet : {journal}");
    for (pid, qui) in [(pa, "a"), (pb, "b")] {
        let siennes: Vec<&&str> = crochet.iter().filter(|l| l.contains(&format!("mcp (pid {pid})"))).collect();
        assert!(!siennes.is_empty(), "aucune ligne du crochet n'attribue l'appel du client {qui} (mcp (pid {pid})) : {crochet:#?}");
        for l in siennes {
            assert!(l.contains("session ") && l.contains(&format!("backend {backend}")), "la ligne nomme la session et le backend : {l}");
        }
    }
    assert!(
        crochet.iter().all(|l| l.contains("mcp (pid ")),
        "chaque ligne du crochet nomme son client : {crochet:#?}"
    );
}

/// (The fake host speaks HTTP through `tiny_http`, a dependency of the `daemon` feature.)
#[cfg(feature = "daemon")]
/// **A fake host, by route**, for the thin client's index watch: every `/call` answers « not ready » (an estimate of
/// 1 s), `/index_state` answers ready from its `ready_after`-th poll on. Gives its address and the count of polls.
fn faux_hote_pas_pret(ready_after: usize) -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let serveur = tiny_http::Server::http("127.0.0.1:0").expect("a port");
    let adresse = serveur.server_addr().to_ip().expect("an ip address").to_string();
    let sondes = std::sync::Arc::new(AtomicUsize::new(0));
    let compte = sondes.clone();
    let describe = json!({"name": "toy", "version": 3, "tools": [{
        "name": "search_code",
        "description": "cherche",
        "inputSchema": {"type": "object", "properties": {"query": {"type": "string"}, "view": {"type": "object"}}}
    }]});
    std::thread::spawn(move || {
        for mut requete in serveur.incoming_requests() {
            let mut corps = String::new();
            let _ = std::io::Read::read_to_string(requete.as_reader(), &mut corps);
            let reponse = match requete.url() {
                "/session" => json!({"session": "s-1"}),
                "/open" => json!({"ok": true, "result": {"describe": describe, "reactions": []}}),
                "/describe" => json!({"ok": true, "result": describe}),
                "/call" => json!({"ok": true, "result": {"result": "rien encore", "index": {"ready": false, "eta_s": 1, "pending_files": 1}}}),
                "/index_state" => json!({"ok": true, "result": {"ready": compte.fetch_add(1, Ordering::SeqCst) + 1 >= ready_after}}),
                _ => json!({"ok": true, "result": {}}),
            };
            let _ = requete.respond(tiny_http::Response::from_string(reponse.to_string()));
        }
    });
    (adresse, sondes)
}

/// **One notice when the index of a view that answered « not ready » is ready, through the real binary** (c7,
/// 20 November 2026; page `docs/recherche/19-11-2026/03-…`). Two calls answer « not ready » on the view `w`; the host
/// says the layer ready from its third poll. The MCP client receives exactly one `notifications/message`, level
/// info, that names the view; nothing more after.
#[cfg(feature = "daemon")]
#[test]
#[ignore]
fn a_view_not_ready_is_notified_once_when_its_index_is_ready() {
    let (adresse, sondes) = faux_hote_pas_pret(3);
    let dir = tempfile::tempdir().unwrap();
    let manifeste = dir.path().join("backend.json");
    std::fs::write(
        &manifeste,
        json!({"search": {"ready_watch": {"first_poll_max_s": 1, "every_s": 1, "max_s": 30, "eta_factor": 10}}}).to_string(),
    )
    .unwrap();
    let mut c = Client::branche(&manifeste, &adresse);
    c.initialiser();
    for _ in 0..2 {
        let (erreur, texte) = c.appeler("search_code", json!({"query": "x", "view": {"layer": "w"}}));
        assert!(!erreur, "the call answers: {texte}");
    }
    let est_un_avis = |n: &&Value| n["method"] == "notifications/message";
    let debut = Instant::now();
    while !c.notifications.iter().any(|n| est_un_avis(&n)) {
        assert!(
            debut.elapsed() < Duration::from_secs(30),
            "no notice in 30 s ({} polls of the host): {:?}",
            sondes.load(std::sync::atomic::Ordering::SeqCst),
            c.notifications
        );
        std::thread::sleep(Duration::from_millis(300));
        c.demander("ping", json!({}));
    }
    std::thread::sleep(Duration::from_secs(3));
    c.demander("ping", json!({}));
    let avis: Vec<&Value> = c.notifications.iter().filter(est_un_avis).collect();
    assert_eq!(avis.len(), 1, "exactly one notice, for two « not ready » on one view: {avis:?}");
    assert_eq!(avis[0]["params"]["level"], json!("info"));
    assert!(avis[0]["params"]["data"].as_str().is_some_and(|d| d.contains("vue w")), "the notice names the view: {avis:?}");
    c.fermer();
}

