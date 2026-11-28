//! **rag3weaver-tty** : le terminal de l'agent de code. Par défaut la vue inline
//! (lot tty-2) ; `--plain` écrit le texte brut, sans terminal riche (lot tty-1).
//!
//! ```text
//! rag3weaver-tty [--plain] [--theme daemon|foret|cyberpunk|cyborg|alien] [--repo <nom|chemin>] [--task <nom>] [--continue] [--request "<texte>"]
//!                [--daemon-json <chemin> | --daemon-cmd "<commande>" [--user-token-cmd "<commande>"]] [--address hôte:port]
//!                [--since <id>] [--log <fichier>]
//! ```
//!
//! `--log` écrit en texte brut ce qui part dans l'historique du terminal (lot
//! tty-7). Sous mosh, qui ne garde aucun historique au-delà de l'écran, un journal
//! s'ouvre de lui-même dans `~/.local/state/rag3weaver/tty/`, et la vue dit la
//! commande qui le relit.
//!
//! Écrit au fil de l'eau ce que fait l'équipier de la tâche : les tokens du
//! modèle, ses outils, sa boîte. Une `--request` lance l'équipier (une
//! `request`). Le flux se reprend tout seul après une coupure, sans perte ni
//! doublon (`Last-Event-ID`). S'arrête quand l'équipier a fini (`ended`).
//!
//! L'hôte sur une autre machine : `--daemon-cmd "ssh luciepc cat .local/share/rag3weaver/daemon.json"`
//! et `--address 127.0.0.1:17970` derrière un `ssh -L 17970:127.0.0.1:7970 luciepc`.
//!
//! **Le titre d'humain** (mode auto, 21 novembre 2026) : ce que l'on tape au clavier (un message, une réponse, un
//! arrêt, une commande `!`) part avec `X-Rag3weaver-User`, le jeton d'utilisateur lu dans `user/user_token` à côté de
//! `daemon.json`, ou par `--user-token-cmd "ssh luciepc cat .local/share/rag3weaver/user/user_token"`. Une `--request`
//! donnée en argument ne le porte jamais.

use rag3weaver_tty::journal::{self, Journal};
use rag3weaver_tty::{client, endpoint::Endpoint, flux, plain, theme::Theme, tui};
use serde_json::{json, Value};
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
struct Options {
    depot: String,
    task: String,
    steps: bool,
    /// `--still`: the thinking does not scroll beside the animation (23 Nov. 2026).
    still: bool,
    demande: Option<String>,
    daemon_json: Option<String>,
    daemon_cmd: Option<String>,
    /// The command that prints the user's token, for a host on another machine (`--user-token-cmd`).
    user_token_cmd: Option<String>,
    adresse: Option<String>,
    depuis: Option<u64>,
    plain: bool,
    /// Le thème de la vue (`--theme`, ou `RAG3WEAVER_TTY_THEME`) ; « daemon » sans rien.
    theme: Option<String>,
    /// Le journal de séance (`--journal <fichier>`, lot tty-7).
    journal: Option<String>,
    /// `--continue` : la dernière conversation du dépôt.
    continuer: bool,
    /// `--gate bac|judge|cards`: the gate a request asks for (23 Nov. 2026: the mode auto by default, the bac).
    gate: String,
}

/// The repository of a folder: its git root, or the folder itself when it has none.
fn folder_repository(folder: &std::path::Path) -> std::path::PathBuf {
    std::process::Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|t| !t.is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| folder.to_path_buf())
}

/// A new conversation's name, from its date (`month0` from 0).
fn new_conversation_name(day: u32, month0: u32, hour: u32, minute: u32) -> String {
    format!("{day:02}-{:02}-{hour:02}h{minute:02}", month0 + 1)
}

/// **A card the plain mode cannot answer**: what it says, for an approval of the teammate; `None` for any other line.
fn plain_cannot_answer(l: &Value) -> Option<String> {
    if l["from"] != "teammate" || l["kind"] != "approval" {
        return None;
    }
    let quoi = l["command"].as_str().or_else(|| l["tool"].as_str()).or_else(|| l["text"].as_str()).unwrap_or("?");
    Some(format!("une carte attend ton accord : {quoi} — réponds dans la vue (rag3weaver-tty sans --plain) ou dans l'IDE"))
}

/// **Whether the plain mode stops**: only when the teammate is suspended on a card it cannot answer (a host line « en
/// attente du superviseur » after an approval still unanswered); a card while the teammate works on is said, not a stop.
fn plain_suspended_on_a_card(lines: &[Value], since: usize) -> bool {
    let answered = |id: &Value| lines.iter().any(|r| r["reply_to"] == *id && r["kind"] == "answer");
    let Some(n) = lines.iter().rposition(|l| l["from"] == "teammate" && l["kind"] == "approval" && !answered(&l["id"])) else {
        return false;
    };
    // The suspension is this session's: a host line « en attente du superviseur » after the card and after `since`.
    lines.iter().enumerate().skip((n + 1).max(since)).any(|(_, l)| l["from"] == "host" && l["text"].as_str().is_some_and(|t| t.starts_with("en attente du superviseur")))
}

/// The last conversation of a repository in the host's list of teammates.
/// What the host's answer to opening a folder says at the start (its first commit in a new folder).
fn opening_line(r: &Value) -> Option<String> {
    r["first_commit"].as_str().filter(|t| !t.trim().is_empty()).map(str::to_string)
}

fn last_conversation(list: &Value, parent: &str) -> Option<String> {
    let all = list["teammates"].as_array().or_else(|| list["result"]["teammates"].as_array())?;
    all.iter().filter(|t| t["parent"] == parent).max_by_key(|t| t["at"].as_u64().unwrap_or(0)).and_then(|t| t["task"].as_str()).map(str::to_string)
}

fn options() -> Result<Options, String> {
    parse_options(std::env::args().skip(1), std::env::var("RAG3WEAVER_TTY_THEME").ok())
}

fn parse_options(args: impl IntoIterator<Item = String>, default_theme: Option<String>) -> Result<Options, String> {
    let mut args = args.into_iter();
    let mut o = Options { depot: String::new(), task: String::new(), steps: false, still: false, demande: None, daemon_json: None, daemon_cmd: None, user_token_cmd: None, adresse: None, depuis: None, plain: false, theme: default_theme.filter(|v| !v.is_empty()), journal: None, continuer: false, gate: "bac".into() };
    while let Some(a) = args.next() {
        let mut valeur = || args.next().ok_or_else(|| format!("{a} attend une valeur"));
        match a.as_str() {
            "--plain" => o.plain = true,
            "--theme" => o.theme = Some(valeur()?),
            // The gate a request asks for (23 Nov. 2026): the bac by default, the judge, or a card for each command.
            "--gate" => {
                let v = valeur()?;
                if !matches!(v.as_str(), "bac" | "judge" | "cards") {
                    return Err(format!("--gate {v} : la porte est bac, judge ou cards"));
                }
                o.gate = v;
            }
            "--repo" | "--depot" | "--backend" => o.depot = valeur()?,
            "--task" | "--tache" => o.task = valeur()?,
            "--request" | "--demande" => o.demande = Some(valeur()?),
            "--log" | "--journal" => o.journal = Some(valeur()?),
            // Les étapes de l'équipier dans l'historique (sinon, elles défilent dans la zone vivante).
            "--steps" | "--etapes" => o.steps = true,
            "--still" => o.still = true,
            "--daemon-json" => o.daemon_json = Some(valeur()?),
            "--daemon-cmd" => o.daemon_cmd = Some(valeur()?),
            "--user-token-cmd" => o.user_token_cmd = Some(valeur()?),
            "--address" | "--adresse" => o.adresse = Some(valeur()?),
            "--continue" => o.continuer = true,
            "--since" | "--depuis" => o.depuis = Some(valeur()?.parse().map_err(|e| format!("--since : {e}"))?),
            "-h" | "--help" => return Err(String::new()),
            autre => return Err(format!("option inconnue : {autre}")),
        }
    }
    // **Nothing is required** (Lucie, 22 November 2026): the repository is the current folder's, the conversation a
    // new one; `--repo`, `--task` and `--continue` choose otherwise.
    Ok(o)
}

const AIDE: &str = "rag3weaver-tty [--plain] [--theme daemon|foret|cyberpunk|cyborg|alien] [--repo <nom|chemin>] [--task <nom>] [--continue] [--request \"<texte>\"] [--daemon-json <chemin> | --daemon-cmd \"<commande>\" [--user-token-cmd \"<commande>\"]] [--address hôte:port] [--since <id>] [--log <fichier>] [--steps] [--still] [--gate bac|judge|cards]\nAnciens noms acceptés : --depot/--backend, --tache, --demande, --journal, --etapes, --adresse, --depuis.";

fn main() {
    let o = match options() {
        Ok(o) => o,
        Err(e) => {
            if !e.is_empty() {
                eprintln!("rag3weaver-tty : {e}");
            }
            eprintln!("{AIDE}");
            std::process::exit(2);
        }
    };
    if let Err(e) = lancer(o) {
        eprintln!("rag3weaver-tty : {e}");
        std::process::exit(1);
    }
}

/// **The host comes up with the terminal** (Lucie, 24 Nov. 2026): when the local host is not there or does not answer,
/// `start` is called once, and `probe` is asked again every `pause` until it answers or `wait` has passed. `Ok(true)`
/// when the host had to be started; an `Err` that says how to look when it still does not answer.
fn ensure_host(probe: &mut dyn FnMut() -> bool, start: &mut dyn FnMut(), wait: std::time::Duration, pause: std::time::Duration) -> Result<bool, String> {
    if probe() {
        return Ok(false);
    }
    start();
    let fin = std::time::Instant::now() + wait;
    while std::time::Instant::now() < fin {
        std::thread::sleep(pause);
        if probe() {
            return Ok(true);
        }
    }
    Err(format!("l'hôte ne répond pas {} s après sa relance : systemctl --user status rag3weaver-daemon.service", wait.as_secs()))
}

/// Whether something listens at the host's address (a socket unit answers for a host it starts).
fn answers(address: &str) -> bool {
    use std::net::ToSocketAddrs;
    address
        .to_socket_addrs()
        .ok()
        .and_then(|mut a| a.next())
        .is_some_and(|a| std::net::TcpStream::connect_timeout(&a, std::time::Duration::from_secs(1)).is_ok())
}

/// Starts the user's host units, the socket then the host, and says so once.
fn start_the_local_host() {
    eprintln!("[tty] l'hôte ne répond pas : je le relance");
    let _ = std::process::Command::new("systemctl")
        .args(["--user", "start", "rag3weaver-daemon.socket", "rag3weaver-daemon.service"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

fn lancer(o: Options) -> Result<(), String> {
    if o.steps { std::env::set_var("RAG3WEAVER_TTY_ETAPES", "1"); }
    if o.still { std::env::set_var("RAG3WEAVER_TTY_STILL", "1"); }
    std::env::set_var("RAG3WEAVER_TTY_GATE", &o.gate);
    let ep = match (&o.daemon_json, &o.daemon_cmd) {
        (Some(p), _) => Endpoint::depuis_fichier(std::path::Path::new(p))?,
        (None, Some(c)) => Endpoint::depuis_commande(c)?,
        // **The host comes up with the terminal** (Lucie, 24 Nov. 2026): the local host, found by its daemon.json, is
        // started when it is not there or does not answer. A host given by --address, --daemon-json or --daemon-cmd
        // is never started.
        (None, None) => {
            if o.adresse.is_none() {
                let mut sonde = || Endpoint::par_defaut().is_ok_and(|e| answers(&e.address));
                ensure_host(&mut sonde, &mut start_the_local_host, std::time::Duration::from_secs(30), std::time::Duration::from_millis(300))?;
            }
            Endpoint::par_defaut()?
        }
    };
    let ep = match &o.adresse {
        Some(a) => ep.a_l_adresse(a),
        None => ep,
    };
    let ep = match &o.user_token_cmd {
        Some(c) => ep.with_user_token_from_command(c)?,
        None => ep,
    };
    // Without the user's token, what is typed reaches the host without the human title: said once, nothing blocks.
    if ep.user_token.is_none() {
        eprintln!("[tty] pas de jeton d'utilisateur (user/user_token à côté de daemon.json, ou --user-token-cmd) : ce que vous tapez part sans le titre d'humain, et ne vaut pas accord en mode auto");
    }
    let agent = client::agent();
    let mut o = o;
    // **Le dépôt du dossier courant** (Lucie, 22 nov.) : sans --repo, la racine git du dossier, ou le dossier ;
    // l'hôte qui ne le connaît pas l'ouvre, comme « Ouvrir un dossier » de l'IDE.
    let depuis_le_dossier = o.depot.is_empty();
    if depuis_le_dossier {
        let ici = std::env::current_dir().map_err(|e| format!("le dossier courant : {e}"))?;
        o.depot = folder_repository(&ici).display().to_string();
    }
    // **The theme is the host's** (23 November 2026): read beside the repository's resolution, not before it, so that
    // the start pays no request in series; `--plain` draws no theme and asks none.
    let theme_en_vol = (!o.plain).then(|| {
        let (a, e, nom) = (agent.clone(), ep.clone(), o.theme.clone().unwrap_or_else(|| "daemon".into()));
        std::thread::spawn(move || Theme::of_the_host_or_none(&a, &e, &nom))
    });
    let depot = match client::resoudre(&agent, &ep, &o.depot) {
        Ok(d) => d,
        Err(_) if depuis_le_dossier || std::path::Path::new(&o.depot).is_absolute() => {
            let ouvert = client::open_folder(&agent, &ep, &o.depot).map_err(|e| format!("l'hôte n'ouvre pas {} : {}", o.depot, tui::refusal_in_words(&e)))?;
            if let Some(t) = opening_line(&ouvert) {
                eprintln!("[tty] {t}");
            }
            client::resoudre(&agent, &ep, &o.depot).map_err(|e| tui::refusal_in_words(&e))?
        }
        Err(e) => return Err(tui::refusal_in_words(&e)),
    };
    // **La conversation** : nommée, reprise (--continue), ou neuve, nommée par sa date.
    let quoi = if !o.task.is_empty() {
        format!("conversation « {} »", o.task)
    } else if o.continuer {
        let liste = client::lire(&agent, &ep, "/ide/teammate/list?supervisor=supervisor").unwrap_or_default();
        match last_conversation(&liste, &depot.id) {
            Some(t) => {
                o.task = t;
                format!("reprise de « {} »", o.task)
            }
            None => return Err(format!("aucune conversation à reprendre dans {} : lance-en une sans --continue", depot.repo)),
        }
    } else {
        let maintenant = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        let (j, m, h, mi) = rag3weaver_tty::boite::local_parts(maintenant);
        o.task = new_conversation_name(j, m, h, mi);
        format!("conversation neuve ({})", o.task)
    };
    eprintln!("[tty] {} · {quoi}", depot.repo);
    // Le journal de séance : `--journal`, ou de lui-même sous mosh, qui ne garde
    // aucun historique au-delà de l'écran (lot tty-7). Un journal qui ne s'ouvre
    // pas de lui-même se dit, et la séance continue.
    let mosh = journal::sous_mosh();
    let mut journal = match (&o.journal, mosh) {
        (Some(c), _) => Some(Journal::ouvrir(std::path::Path::new(c))?),
        (None, true) => match journal::dossier_d_etat().ok_or_else(|| "aucun dossier d'état (ni XDG_STATE_HOME ni HOME)".to_string()).and_then(|d| Journal::neuf_dans(&d)) {
            Ok(j) => Some(j),
            Err(e) => {
                eprintln!("[tty] sous mosh, l'historique ne se relit pas au défilement, et le journal ne s'ouvre pas : {e}");
                None
            }
        },
        (None, false) => None,
    };
    let mut depot = depot;
    if !o.plain {
        // Le thème se choisit avant d'ouvrir l'écran : un nom inconnu s'y dit et arrête. Un hôte qui ne sert aucun
        // thème (le terminal n'en embarque plus, 24 Nov. 2026) se dit, et le texte brut prend la suite.
        'vue: {
        let Some(mut theme) = theme_en_vol.ok_or("no theme was asked")?.join().map_err(|_| "the theme's request failed".to_string())?? else {
            eprintln!("[tty] l'hôte ne sert aucun thème : je passe en texte brut (--plain)");
            break 'vue;
        };
        loop {
            match tui::lancer(ep.clone(), tui::Tache { depot: depot.clone(), task: o.task.clone() }, o.demande.clone(), o.depuis, theme, journal.take(), mosh) {
                Ok(tui::Fin::Quitter) => return Ok(()),
                // `/tache` ou `/depot` (tty-13) : la vue repart sur l'autre cible, sans
                // redemander quoi que ce soit à l'équipier.
                Ok(tui::Fin::Changer { depot: d, tache: t, journal: j, theme: th }) => {
                    if let Some(d) = d {
                        match client::resoudre(&agent, &ep, &d) {
                            Ok(neuf) => depot = neuf,
                            Err(e) => eprintln!("[tty] /depot {d} : {e}"),
                        }
                    }
                    if let Some(t) = t {
                        o.task = t;
                    }
                    o.demande = None;
                    o.depuis = None;
                    journal = j;
                    theme = th;
                }
                Err(tui::Echec::Autre(e)) => return Err(e),
                // La vue ne démarre pas (un terminal qui ne rend pas la position du
                // curseur, un lien trop lent) : on le dit, et le texte brut prend la
                // suite, plutôt que de s'arrêter.
                Err(tui::Echec::VueIndisponible(e, j)) => {
                    eprintln!("[tty] la vue ne démarre pas ({e}) : je passe en texte brut (--plain)");
                    journal = j;
                    break;
                }
            }
        }
        }
    }
    if let (true, Some(j)) = (mosh, &journal) {
        eprintln!("[tty] sous mosh, l'historique ne se relit pas au défilement : {}", j.relecture());
    }
    let backend = depot.id.clone();
    let sortie = Arc::new(Mutex::new((std::io::stdout(), journal)));
    let ecrire = {
        let sortie = sortie.clone();
        move |t: &str| {
            let mut s = sortie.lock().unwrap_or_else(|p| p.into_inner());
            let _ = s.0.write_all(t.as_bytes());
            let _ = s.0.flush();
            if let Some(j) = s.1.as_mut() {
                j.ecrire(t);
            }
        }
    };
    let arret = Arc::new(AtomicBool::new(false));
    // **Ce qui est déjà dans la boîte n'est pas de cette séance** (T1, 16 nov.) : une demande précédente de la
    // même tâche y a laissé sa fin (`ended`), que la relecture prenait pour la sienne et qui rendait la main en
    // 3 s. On part de la longueur de la boîte avant la demande ; le manifeste de la tâche filtre le flux,
    // comme dans le terminal riche : une trame d'une autre tâche ne la regarde pas.
    let chemin = format!("/ide/teammate?backend={}&task={}", client::encoder(&backend), client::encoder(&o.task));
    let au_depart = client::lire(&agent, &ep, &chemin).ok();
    let deja = au_depart.as_ref().and_then(|v| v["mailbox"].as_array().map(Vec::len)).unwrap_or(0);
    let task_manifest: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(au_depart.as_ref().and_then(|v| v["backend"].as_str().map(str::to_string))));
    let lues = Arc::new(AtomicUsize::new(deja));
    if nothing_to_follow(o.demande.as_deref(), task_manifest.lock().unwrap_or_else(|p| p.into_inner()).is_some()) {
        eprintln!("[tty] rien à suivre : la conversation « {} » n'a pas encore de tour, et aucune demande n'est donnée (--request)", o.task);
        return Ok(());
    }

    // La boîte n'est pas encore relayée sur le flux (lot 1 de l'équipier) :
    // on la relit toutes les 2 s, et on s'arrête à la ligne `ended`. Quand le
    // flux portera `MailboxLine`, cette relecture s'efface d'elle-même.
    let boite_au_flux = Arc::new(AtomicBool::new(false));
    // The mailbox lines already written, by their id: by the reading of the mailbox, by the flux, or after a restart.
    let written_ids: Arc<Mutex<std::collections::HashSet<String>>> = Arc::new(Mutex::new(Default::default()));
    let releve = {
        let (ep, agent, arret, lues, boite_au_flux, ecrire, task_manifest) = (ep.clone(), agent.clone(), arret.clone(), lues.clone(), boite_au_flux.clone(), ecrire.clone(), task_manifest.clone());
        let written_ids = written_ids.clone();
        let chemin = chemin.clone();
        let (repo_id, task_name) = (backend.clone(), o.task.clone());
        std::thread::spawn(move || {
            // **The end of a request** (ticket of 16 nov., 18 nov.): the host writes `ended` once per run, but a
            // supervisor line that came in during the last step restarts the teammate right after. An `ended`
            // is the end only when no line has followed it for RESUME_GRACE and the task is no longer running.
            let mut end_seen: Option<std::time::Instant> = None;
            while !arret.load(Ordering::SeqCst) {
                if let Ok(v) = client::lire(&agent, &ep, &chemin) {
                    // La tâche peut naître de la demande : son manifeste se lit dès qu'il existe.
                    if let Some(m) = v["backend"].as_str() {
                        *task_manifest.lock().unwrap_or_else(|p| p.into_inner()) = Some(m.to_string());
                    }
                    let lignes = v["mailbox"].as_array().cloned().unwrap_or_default();
                    for l in lignes.iter().skip(lues.load(Ordering::SeqCst)) {
                        if !boite_au_flux.load(Ordering::SeqCst) {
                            for l in unwritten_lines(std::slice::from_ref(l), &mut written_ids.lock().unwrap_or_else(|p| p.into_inner())) {
                                ecrire(&plain::ligne_de_boite(&l));
                            }
                        }
                        // **A card the plain mode cannot answer** is said once (c7, 22 nov.)…
                        if let Some(dit) = plain_cannot_answer(l).filter(|_| !lignes.iter().any(|r| r["reply_to"] == l["id"])) {
                            eprintln!("[tty] {dit}");
                        }
                        end_seen = (l["kind"] == "ended").then(std::time::Instant::now);
                    }
                    lues.store(lignes.len(), Ordering::SeqCst);
                    // … and the session stops only when the teammate is suspended on it (essai de la demande 4).
                    if plain_suspended_on_a_card(&lignes, deja) {
                        eprintln!("[tty] l'équipier attend ton accord pour continuer : réponds dans la vue (rag3weaver-tty sans --plain) ou dans l'IDE");
                        arret.store(true, Ordering::SeqCst);
                    }
                }
                if let Some(t) = end_seen {
                    let state = client::lire(&agent, &ep, "/ide/teammate/list?supervisor=supervisor").ok().and_then(|v| {
                        v["teammates"].as_array().into_iter().flatten().find(|x| x["task"].as_str() == Some(task_name.as_str()) && x["parent"].as_str().is_none_or(|p| p == repo_id)).and_then(|x| x["state"].as_str().map(str::to_string))
                    });
                    if run_is_over(t.elapsed(), state.as_deref()) {
                        arret.store(true, Ordering::SeqCst);
                    }
                }
                std::thread::sleep(Duration::from_secs(2));
            }
        })
    };

    // La demande part une fois l'abonnement pris : rien de son run ne manque.
    let mut demande = o.demande.clone();
    let mut erreur_de_demande: Option<String> = None;
    let arret_de_la_demande = arret.clone();
    let mut ouvert = || {
        if let Some(texte) = demande.take() {
            match client::poster(&agent, &ep, "/ide/teammate/mailbox", &json!({ "backend": backend, "task": o.task, "kind": "request", "text": texte, "gate": o.gate })) {
                Ok(r) => {
                    eprintln!("[tty] demande posée ({})", if r["started"] == true { "l'équipier part" } else { "l'équipier tournait déjà" });
                    // The task exists now: its manifest filters the flux from its first frame (24 Nov. 2026).
                    if let Some(m) = client::lire(&agent, &ep, &chemin).ok().and_then(|v| v["backend"].as_str().map(str::to_string)) {
                        *task_manifest.lock().unwrap_or_else(|p| p.into_inner()) = Some(m);
                    }
                }
                // **A refused request is said at once** (c7, 22 nov.: 280 s of silence): the session stops on it.
                Err(e) => {
                    let dit = tui::refusal_in_words(&e);
                    eprintln!("[tty] la demande est refusée : {dit}");
                    erreur_de_demande = Some(dit);
                    arret_de_la_demande.store(true, Ordering::SeqCst);
                }
            }
        }
    };
    let sujets = ["agent", "tokens", "mailbox", "chat"];
    let rendu = flux::suivre_sans_fin(
        &ep,
        &sujets,
        o.depuis,
        &arret,
        &mut ouvert,
        |pourquoi| eprintln!("\n[tty] flux coupé ({pourquoi}) : je reprends"),
        |t| {
            if t.event == "lacune" {
                eprintln!("\n[tty] lacune : le tampon de l'hôte a perdu des événements ({})", t.data);
                return flux::Suite::Continuer;
            }
            // **After a restart of the host** (28 Nov. 2026): its mailbox read again, the lines of the gap written once.
            if t.event == "host_restarted" {
                if let Ok(v) = client::lire(&agent, &ep, &chemin) {
                    let lines = v["mailbox"].as_array().cloned().unwrap_or_default();
                    for l in unwritten_lines(&lines, &mut written_ids.lock().unwrap_or_else(|p| p.into_inner())) {
                        ecrire(&plain::ligne_de_boite(&l));
                    }
                }
                return flux::Suite::Continuer;
            }
            if let Ok(v) = serde_json::from_str::<Value>(&t.data) {
                if !frame_is_ours(&v, task_manifest.lock().unwrap_or_else(|p| p.into_inner()).as_deref()) {
                    return flux::Suite::Continuer;
                }
                if v["evenement"]["kind"] == "MailboxLine" {
                    boite_au_flux.store(true, Ordering::SeqCst);
                    let line = std::slice::from_ref(&v["evenement"]["line"]);
                    if unwritten_lines(line, &mut written_ids.lock().unwrap_or_else(|p| p.into_inner())).is_empty() {
                        return flux::Suite::Continuer;
                    }
                }
                if let Some(texte) = plain::trame(&v) {
                    ecrire(&texte);
                }
            }
            flux::Suite::Continuer
        },
    );
    arret.store(true, Ordering::SeqCst);
    let _ = releve.join();
    if let Some(e) = erreur_de_demande {
        return Err(e);
    }
    rendu.map(|_| ())
}

/// **The mailbox lines not written yet** (28 Nov. 2026), marked written by their `id`: after a restart of the host,
/// the plain mode reads its mailbox again and writes only what it had not.
fn unwritten_lines(lines: &[Value], written: &mut std::collections::HashSet<String>) -> Vec<Value> {
    lines.iter().filter(|l| l["id"].as_str().is_none_or(|id| written.insert(id.to_string()))).cloned().collect()
}

/// **Is a frame of the flux this session's** (24 Nov. 2026)? Its backend is the task's manifest.
fn frame_is_ours(v: &Value, task_manifest: Option<&str>) -> bool {
    task_manifest.is_some_and(|m| v["backend"].as_str() == Some(m))
}

/// **Is there nothing to follow** (24 Nov. 2026)? No request given, and the task does not exist yet.
fn nothing_to_follow(request: Option<&str>, task_exists: bool) -> bool {
    request.is_none() && !task_exists
}

#[cfg(test)]
mod own_frames_tests {
    use super::*;

    /// **A conversation shows only its own frames** (a trial on 24 November 2026: a new conversation opened with no
    /// request, in another folder, printed « [toi · consigne] ajoute aussi un README » — a line of another conversation
    /// on the same host): before its task exists, no frame is the session's.
    #[test]
    fn a_new_conversation_shows_no_frame_of_another() {
        let autre = serde_json::json!({ "backend": "/autre/.rag3weaver/m.json", "evenement": { "kind": "MailboxLine" } });
        assert!(!frame_is_ours(&autre, None), "no task yet: nothing is ours");
        assert!(!frame_is_ours(&autre, Some("/a/.rag3weaver/m.json")));
        let la_notre = serde_json::json!({ "backend": "/a/.rag3weaver/m.json" });
        assert!(frame_is_ours(&la_notre, Some("/a/.rag3weaver/m.json")));
    }

    /// **A plain session with nothing to follow says so and ends** (the same trial: `--plain < /dev/null` in a new folder
    /// followed the flux until a timeout).
    #[test]
    fn a_plain_session_with_no_request_and_no_task_has_nothing_to_follow() {
        assert!(nothing_to_follow(None, false));
        assert!(!nothing_to_follow(None, true), "an existing task is followed");
        assert!(!nothing_to_follow(Some("fais ça"), false), "a request opens the task");
    }
}

/// How long an `ended` must stay the last line before the plain mode takes it for the end of its request.
const RESUME_GRACE: Duration = Duration::from_secs(2);

/// **Is the request over**, an `ended` having been the last line for `since`, the task's state being `state`
/// (`None` when the host could not say)? Not while the host runs the teammate again, nor before the grace.
fn run_is_over(since: Duration, state: Option<&str>) -> bool {
    since >= RESUME_GRACE && state != Some("running")
}

#[cfg(test)]
mod run_end_tests {
    use super::*;

    #[test]
    fn an_end_is_the_end_only_after_the_grace_and_when_the_task_no_longer_runs() {
        assert!(!run_is_over(Duration::from_millis(500), Some("ended")), "too early: a restart may follow");
        assert!(!run_is_over(Duration::from_secs(3), Some("running")), "the host runs the teammate again");
        assert!(run_is_over(Duration::from_secs(3), Some("ended")));
        assert!(run_is_over(Duration::from_secs(3), Some("waiting")));
        assert!(run_is_over(Duration::from_secs(3), None), "the host cannot say: the end stands");
    }
}

#[cfg(test)]
mod english_options_tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Options, String> {
        parse_options(args.iter().map(|s| s.to_string()), None)
    }

    #[test]
    fn english_options_match_legacy_and_last_value_wins() {
        let english = parse(&["--repo", "r", "--task", "t", "--request", "hello", "--log", "l", "--address", "localhost:1", "--since", "9", "--steps"]).unwrap();
        let legacy = parse(&["--depot", "r", "--tache", "t", "--demande", "hello", "--journal", "l", "--adresse", "localhost:1", "--depuis", "9", "--etapes"]).unwrap();
        assert_eq!(english, legacy);
        assert!(AIDE.starts_with("rag3weaver-tty"));
        assert!(AIDE.contains("--repo") && AIDE.contains("Anciens noms"));
        let options = parse(&["--repo", "first", "--depot", "last", "--task", "sample",
            "--request", "hello", "--log", "session.log", "--address", "127.0.0.1:1",
            "--since", "42", "--steps"]).unwrap();
        assert_eq!(options.depot, "last");
        assert_eq!(options.task, "sample");
        assert_eq!(options.demande.as_deref(), Some("hello"));
        assert_eq!(options.journal.as_deref(), Some("session.log"));
        assert_eq!(options.adresse.as_deref(), Some("127.0.0.1:1"));
        assert_eq!(options.depuis, Some(42));
        assert!(options.steps);
        let mixed = parse(&["--backend", "repo", "--task", "sample"]).unwrap();
        assert_eq!(mixed.depot, "repo");
        assert_eq!(mixed.task, "sample");
        for flag in ["--repo", "--task", "--request", "--log", "--address", "--since"] {
            assert!(parse(&["--repo", "repo", "--task", "sample", flag]).is_err(), "{flag}");
        }
    }
}

#[cfg(test)]
mod launch_from_a_folder_tests {
    use super::*;

    /// **`rag3weaver-tty` alone starts** (Lucie, 22 November 2026: « je lance une session depuis un répertoire, déjà
    /// ça devrait commencer comme ça ») : `--repo` and `--task` are options; `--continue` takes the last conversation.
    #[test]
    fn no_argument_is_required_and_continue_is_an_option() {
        let o = parse_options(Vec::<String>::new(), None).expect("no argument is required");
        assert_eq!((o.depot.as_str(), o.task.as_str(), o.continuer), ("", "", false));
        let c = parse_options(vec!["--continue".to_string()], None).unwrap();
        assert!(c.continuer);
    }

    /// The repository is the folder's git root, or the folder itself when it has none.
    #[test]
    fn the_repository_is_the_folders_git_root_or_the_folder() {
        let d = std::env::temp_dir().join(format!("tty-dossier-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("projet/src")).unwrap();
        assert_eq!(folder_repository(&d.join("projet/src")), d.join("projet/src"), "no git: the folder itself");
        assert!(std::process::Command::new("git").args(["init", "-q"]).current_dir(d.join("projet")).status().unwrap().success());
        let root = folder_repository(&d.join("projet/src"));
        assert_eq!(root.canonicalize().unwrap(), d.join("projet").canonicalize().unwrap(), "the git root");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A new conversation is named by its date; `--continue` takes the last one of the repository.
    #[test]
    fn a_new_conversation_is_named_by_its_date_and_continue_takes_the_last() {
        assert_eq!(new_conversation_name(22, 10, 22, 41), "22-11-22h41");
        let list = serde_json::json!({ "teammates": [
            { "parent": "b1", "task": "ancienne", "state": "ended" },
            { "parent": "b2", "task": "autre-depot", "state": "ended" },
            { "parent": "b1", "task": "derniere", "state": "waiting" }
        ] });
        assert_eq!(last_conversation(&list, "b1").as_deref(), Some("derniere"));
        assert_eq!(last_conversation(&list, "b3"), None);
    }
}

#[cfg(test)]
mod plain_approval_tests {
    use super::*;

    /// **The plain mode says a card it cannot answer, and stops** (c7, 22 Nov.: 600 s waiting on an approval with no
    /// way to answer it).
    #[test]
    fn a_card_the_plain_mode_cannot_answer_is_said() {
        let card = serde_json::json!({ "from": "teammate", "kind": "approval", "command": "python3 fizzbuzz.py", "text": "commande en attente d'accord : python3 fizzbuzz.py" });
        let said = plain_cannot_answer(&card).expect("an approval is said");
        assert!(said.contains("python3 fizzbuzz.py") && said.contains("sans --plain"), "{said}");
        assert_eq!(plain_cannot_answer(&serde_json::json!({ "from": "teammate", "kind": "report", "text": "fait" })), None);
    }
}

#[cfg(test)]
mod plain_suspension_tests {
    use super::*;

    /// **The plain mode stops only when the teammate is suspended on a card** (essai de la demande 4, 23 Nov.: it
    /// stopped on the card while the teammate went on, and its answer was lost).
    #[test]
    fn the_plain_mode_stops_only_when_the_teammate_is_suspended_on_a_card() {
        let card = serde_json::json!({ "id": "b/t:3", "from": "teammate", "kind": "approval", "command": "find / -name pytest" });
        let working = vec![card.clone(), serde_json::json!({ "from": "teammate", "kind": "report", "text": "j'avance sans la commande" })];
        assert!(!plain_suspended_on_a_card(&working, 0), "a card while the teammate works on is not a stop");
        let suspended = vec![card.clone(), serde_json::json!({ "from": "host", "kind": "report", "text": "en attente du superviseur depuis 01:26 : approval b/t:3" })];
        assert!(plain_suspended_on_a_card(&suspended, 0), "suspended on it: stop");
        // **Only this session's lines** (essai de la demande 4 rejouée, 23 Nov.: the card of the previous session
        // stopped the next one in 6 s, before the teammate even read the new request).
        let mut next = suspended.clone();
        next.push(serde_json::json!({ "from": "supervisor", "kind": "request", "text": "ok corrige" }));
        assert!(!plain_suspended_on_a_card(&next, suspended.len()), "a card of an earlier session does not stop this one");
        let answered = vec![card, serde_json::json!({ "from": "host", "kind": "report", "text": "en attente du superviseur depuis 01:26 : approval b/t:3" }), serde_json::json!({ "from": "user", "kind": "answer", "reply_to": "b/t:3", "approved": true })];
        assert!(!plain_suspended_on_a_card(&answered, 0), "answered elsewhere: no stop");
    }
}

#[cfg(test)]
mod help_tests {
    use super::*;

    /// **The help says what is optional** (23 Nov.: `--help` still showed `--repo` and `--task` as required).
    #[test]
    fn the_help_shows_repo_and_task_as_options_and_names_continue() {
        assert!(AIDE.contains("[--repo <nom|chemin>]") && AIDE.contains("[--task <nom>]"), "{AIDE}");
        assert!(AIDE.contains("--continue"), "{AIDE}");
    }
}

#[cfg(test)]
mod first_commit_tests {
    use super::*;

    /// **The host's first commit in a new folder is said at the start** (23 Nov.: it was only in the folder's git).
    #[test]
    fn the_first_commit_of_a_new_folder_is_said() {
        let r = serde_json::json!({ "ok": true, "first_commit": "premier commit par rag3weaver (dossier neuf)", "git": true });
        assert_eq!(opening_line(&r).as_deref(), Some("premier commit par rag3weaver (dossier neuf)"));
        assert_eq!(opening_line(&serde_json::json!({ "ok": true })), None);
    }
}

#[cfg(test)]
mod gate_option_tests {
    use super::*;

    /// **The gate is chosen at launch, the bac by default** (23 Nov. 2026: requests from the terminal carried no gate,
    /// and a task kept the project's, a card for each command).
    #[test]
    fn the_gate_is_the_bac_unless_chosen_and_an_unknown_one_is_refused() {
        let parse = |a: &[&str]| parse_options(a.iter().map(|s| s.to_string()), None);
        assert_eq!(parse(&[]).unwrap().gate, "bac");
        assert_eq!(parse(&["--gate", "judge"]).unwrap().gate, "judge");
        assert_eq!(parse(&["--gate", "cards"]).unwrap().gate, "cards");
        assert!(parse(&["--gate", "autre"]).is_err(), "an unknown gate is refused");
    }
}

#[cfg(test)]
mod host_start_tests {
    use super::*;
    use std::time::Duration;

    /// **The terminal starts its host when it does not answer** (Lucie, 24 Nov. 2026: the command that opens the
    /// terminal brings the host up itself): the starter is called once, then the terminal connects.
    #[test]
    fn a_host_that_does_not_answer_is_started_once_and_then_reached() {
        let demarre = std::cell::Cell::new(0);
        let mut sonde = || demarre.get() > 0;
        let mut demarrer = || demarre.set(demarre.get() + 1);
        let r = ensure_host(&mut sonde, &mut demarrer, Duration::from_secs(2), Duration::from_millis(10));
        assert_eq!(r, Ok(true), "started, then reached");
        assert_eq!(demarre.get(), 1, "started once");
        let mut deja = || true;
        let mut jamais = || panic!("a host that answers is not started");
        assert_eq!(ensure_host(&mut deja, &mut jamais, Duration::from_secs(2), Duration::from_millis(10)), Ok(false));
    }

    /// **A host that still does not answer after the wait is said**, with how to look at it.
    #[test]
    fn a_host_that_still_does_not_answer_after_the_wait_is_said() {
        let demarre = std::cell::Cell::new(0);
        let mut sonde = || false;
        let mut demarrer = || demarre.set(demarre.get() + 1);
        let t = std::time::Instant::now();
        let e = ensure_host(&mut sonde, &mut demarrer, Duration::from_millis(200), Duration::from_millis(20)).unwrap_err();
        assert!(t.elapsed() >= Duration::from_millis(200), "it waited the delay");
        assert_eq!(demarre.get(), 1, "started once, not in a loop");
        assert!(e.contains("ne répond pas") && e.contains("systemctl --user status rag3weaver-daemon.service"), "{e}");
    }
}

#[cfg(test)]
mod plain_restart_tests {
    use super::*;

    /// **After a restart of the host, the plain mode writes the lines of the gap, once** (28 November 2026: its
    /// mailbox's lines written during the restart were counted and never written). The lines it already wrote, by the
    /// flux or by its reading of the mailbox, are not written again.
    #[test]
    fn after_a_restart_the_plain_mode_writes_the_lines_of_the_gap_once() {
        let line = |id: &str| serde_json::json!({ "id": id, "from": "teammate", "kind": "report", "text": id });
        let mut written: std::collections::HashSet<String> = ["b/t:1", "b/t:2"].iter().map(|s| s.to_string()).collect();
        let mailbox = vec![line("b/t:1"), line("b/t:2"), line("b/t:3"), line("b/t:4")];
        let ids: Vec<String> = unwritten_lines(&mailbox, &mut written).iter().map(|l| l["id"].as_str().unwrap().to_string()).collect();
        assert_eq!(ids, vec!["b/t:3", "b/t:4"], "the lines of the gap, in order");
        assert!(unwritten_lines(&mailbox, &mut written).is_empty(), "never twice");
    }
}
