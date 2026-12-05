//! **L'hôte du démon** : la marche 1 de la forme C
//! (`docs/11-octobre-2026-arbre-principal/01-le-demon-possede-le-catalogue.md`).
//!
//! Un processus, plusieurs backends, des clients minces qui lui parlent sur
//! la boucle locale. Ce que tient l'hôte :
//!
//! - **les backends**, chacun chargé une fois, à la première demande qui le
//!   nomme, et nommé par le **chemin canonique de son manifeste** (deux
//!   copies de `memory` s'appellent toutes deux « memory », un chemin est
//!   unique) ;
//! - **les appels sérialisés par backend** : un verrou par backend, le filet
//!   de la marche 1 (la bascule de cellule de `Catalog::rechercher` ne tient
//!   qu'à un appel à la fois). Deux backends travaillent en même temps. Le
//!   réacteur d'un backend tourne dans ses propres fils, hors de ce verrou :
//!   la marche 1 bis le règle, en retirant la cellule courante du catalogue ;
//! - **les sessions** : la première chose qu'un client fait (décision 12 de
//!   Lucie, le modèle de connexion de PostgreSQL). La session porte le nom du
//!   client, sa cellule et ses clés. Ici elles sont gardées et dites dans
//!   l'état du démon, pas encore appliquées : la cellule à la marche 1 bis,
//!   les clés à la marche 6 ;
//! - **la réouverture d'un seul backend** : une base qui doit être rouverte
//!   (un point de reprise échoué) fait lâcher **ce** backend. L'appel en cours
//!   rend une erreur transitoire nommée, jamais rejouée, et le suivant le
//!   rouvre. Les autres backends ne voient rien.
//!
//! Le fil : HTTP/1.1 en JSON, les messages du protocole `op` (le mode
//! positionnel de `rag3weaver-backend`), une route chacun. Voir
//! [`DaemonHost::handle`].
use crate::backend::{Backend, PreparedBackend};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// L'en-tête qui porte la session d'une requête.
pub const SESSION_HEADER: &str = "X-Rag3weaver-Session";

/// Le chemin qui arrête le démon.
pub const STOP: &str = "/arret";

/// Le nom de service que `/sante` rend, celui que `Serveur::assurer` sonde.
pub use crate::daemon::HOST_SERVICE as SERVICE;

/// Le début de l'erreur d'un appel qui a croisé une réouverture : il n'a pas
/// abouti, et il n'est pas rejoué.
pub const REOPENED: &str = "la base de ce backend a été rouverte";

/// Le refus d'ouvrir un manifeste qui n'existe pas.
pub const MANIFEST_MISSING: &str = "manifeste absent";

/// Le refus de fermer (ou de relire) un backend qu'une indexation tient.
pub const BUSY_INDEXING: &str = "backend tenu par une indexation";

/// Le refus de fermer un manifeste que cet hôte n'a jamais ouvert.
pub const NOT_HOSTED: &str = "aucun backend hébergé pour ce manifeste";
/// Le refus d'ouvrir, fermer ou relire un backend que des appels tiennent
/// encore au-delà de [`SLOT_WRITE_WAIT`] (lot L5) : rien n'a été fait.
pub const CALLS_IN_FLIGHT: &str = "des appels tiennent encore ce backend";

/// **Combien de temps une ouverture, une fermeture ou une relecture attend
/// les appels en vol d'un backend** (lot L5) avant de refuser en le disant.
pub const SLOT_WRITE_WAIT: std::time::Duration = std::time::Duration::from_secs(30);

/// **Combien de temps un appel attend le slot d'un backend qu'une ouverture,
/// une fermeture ou une réouverture tient** avant de répondre en le disant
/// (ticket du 11 octobre 2026, « Un appel d'outil attend derrière un index sans
/// le dire ») : une ouverture tient le slot le temps du schéma et des index
/// (26 s vues à l'hôte de Lucie), et un appel l'attendait sans borne.
pub const SLOT_READ_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

/// Le refus d'un appel arrivé pendant l'ouverture de son backend.
pub const OPENING: &str = "s'ouvre depuis";

/// The end of a refusal that did nothing because a close, a reopening or an opening held the backend: the call may be
/// made again, so the answer says it is transient.
pub const SLOT_BUSY: &str = "cet appel n'a rien fait, recommencez dans un moment";

/// Ouvre un backend depuis son manifeste chargé.
pub type Opener = Box<dyn Fn(PreparedBackend) -> Result<Backend, String> + Send + Sync>;

/// **Une session** : un client enregistré auprès du démon.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Session {
    pub id: String,
    pub client: String,
    /// La cellule que la session prend (gardée ; appliquée à la marche 1 bis).
    pub cell: Option<Value>,
    /// Ses clés (gardées ; filtrées à la marche 6).
    pub keys: Vec<String>,
    /// Millisecondes depuis l'époque Unix.
    pub opened_at: u128,
    /// Le pid du client, quand il le donne : l'hôte n'écoute que la boucle
    /// locale, donc ce pid est sur la même machine, et une session dont le
    /// client ne vit plus se ferme ([`DaemonHost::reap_dead_sessions`]).
    pub pid: Option<u32>,
    /// L'instant de démarrage de ce pid, lu par l'hôte à l'ouverture
    /// ([`crate::daemon_lifecycle::process_start`]) : un pid repris par un autre
    /// processus n'a pas le même, et la session se ferme quand même.
    pub pid_started: Option<u64>,
    /// **The view by default of the session** (V1, page of 20 November 2026): a reading tool called without `view`
    /// reads under it. Posed by `POST /session {view}` or [`DaemonHost::set_session_view`]; `None`: the backend.
    pub default_view: Option<Value>,
    /// **The Claude Code session that calls**, by its `sessionId` (read by the thin client in the registry of its
    /// ancestor `claude`): two thin clients of one session share its view, kept on disk under this id.
    pub claude_session: Option<String>,
    /// Its `name` in Claude Code's registry: whose folder is whose (the table of the folders).
    pub claude_name: Option<String>,
}

/// Un backend hébergé. `None` : pas encore ouvert, ou lâché pour être rouvert.
/// **Une fermeture qui tient** ([`Hosted::held_closed`]) : sa raison, l'heure annoncée (le texte, et
/// l'instant quand il se lit), et qui l'a posée.
#[derive(Clone)]
struct Fermeture {
    raison: String,
    jusqu_a: Option<String>,
    jusqu_a_instant: Option<jiff::Timestamp>,
    par: String,
    /// L'heure de la fermeture, que le refus d'une écriture rangée dit (« depuis »).
    depuis: jiff::Timestamp,
    /// La borne d'âge des écritures rangées sous elle (`queue_max_age_s`) : au-delà, le rejeu
    /// les refuse. [`QUEUE_MAX_AGE`] par défaut.
    max_age_s: u64,
}

/// La borne d'âge d'une écriture rangée, par défaut : une écriture d'hier ne s'applique pas sans
/// qu'on l'ait redemandée.
const QUEUE_MAX_AGE: u64 = 24 * 3600;
/// La borne en nombre de la file d'un backend : au-delà, le refus nommé d'avant.
const QUEUE_MAX_LEN: usize = 1000;

/// **Une écriture reçue sous une fermeture qui tient** (c7, 15 novembre 2026) : l'appel tel qu'il
/// est arrivé, et de quoi le rejouer au nom de qui l'a fait (la cellule de sa session, l'humain).
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct EcritureEnFile {
    outil: String,
    arguments: Value,
    cellule: Option<Value>,
    humain: bool,
    client: String,
    session: String,
    /// L'heure de réception (un horodatage), d'où l'âge au rejeu.
    recue: String,
    max_age_s: u64,
    /// The agent the write was made for (M7): replayed under the same key.
    #[serde(default)]
    agent: Option<String>,
}

/// **La file des écritures d'un backend** : celles qui attendent, ce que le dernier rejeu a fait.
/// `rejeu` : un rejeu court ; une écriture reçue pendant ce temps se range derrière les autres,
/// pour que l'ordre d'arrivée soit l'ordre appliqué (ED, 15 novembre 2026).
#[derive(Default)]
struct FileDesEcritures {
    attente: std::collections::VecDeque<EcritureEnFile>,
    rejouees: usize,
    perimees: usize,
    echecs: Vec<String>,
    rejeu: bool,
}

/// Ce qui tient sur disque, dans le dossier d'état du manifeste : la fermeture et sa file, pour
/// qu'un redémarrage de l'hôte ne rouvre pas la base ni ne perde les écritures rangées.
#[derive(serde::Serialize, serde::Deserialize, Default)]
struct FermetureSurDisque {
    fermeture: Option<Value>,
    file: Vec<EcritureEnFile>,
}

fn fichier_de_fermeture(manifest: &Path) -> PathBuf {
    crate::builtin_templates::state_dir_of(manifest).join("fermeture.json")
}

impl Fermeture {
    fn en_json(&self) -> Value {
        json!({
            "raison": self.raison,
            "jusqu_a": self.jusqu_a,
            "jusqu_a_instant": self.jusqu_a_instant.map(|t| t.to_string()),
            "par": self.par,
            "depuis": self.depuis.to_string(),
            "max_age_s": self.max_age_s,
        })
    }

    fn de_json(v: &Value) -> Option<Fermeture> {
        Some(Fermeture {
            raison: v["raison"].as_str()?.to_string(),
            jusqu_a: v["jusqu_a"].as_str().map(str::to_string),
            jusqu_a_instant: v["jusqu_a_instant"].as_str().and_then(|t| t.parse().ok()),
            par: v["par"].as_str().unwrap_or("un hôte d'avant").to_string(),
            depuis: v["depuis"].as_str().and_then(|t| t.parse().ok()).unwrap_or_else(jiff::Timestamp::now),
            max_age_s: v["max_age_s"].as_u64().unwrap_or(QUEUE_MAX_AGE),
        })
    }
}

impl Fermeture {
    /// « fermé : <raison>[, jusqu'à <quand>[ — au-delà de l'heure annoncée]], par <qui> » : l'heure
    /// annoncée n'ouvre rien d'elle-même, une passe en retard garde sa base fermée.
    fn dire(&self) -> String {
        let depuis = self.depuis.to_zoned(jiff::tz::TimeZone::system()).strftime("%H:%M:%S");
        let mut dit = format!("fermé : {}, depuis {depuis}", self.raison);
        if let Some(j) = &self.jusqu_a {
            dit.push_str(&format!(", jusqu'à {j}"));
            if self.jusqu_a_instant.is_some_and(|t| jiff::Timestamp::now() > t) {
                dit.push_str(" — au-delà de l'heure annoncée, la fermeture tient encore");
            }
        }
        dit.push_str(&format!(", par {}", self.par));
        dit
    }
}

/// L'instant d'un « jusqu'à » : un horodatage (`2026-11-14T18:50:00+01:00`), une date et heure
/// locales (`2026-11-14 18:50`), ou une heure du jour (`18:50`, `18 h 50`) ; sinon `None`, le
/// texte se dit seul.
fn instant_annonce(texte: &str) -> Option<jiff::Timestamp> {
    let t = texte.trim();
    if let Ok(ts) = t.parse::<jiff::Timestamp>() {
        return Some(ts);
    }
    let zone = jiff::tz::TimeZone::system();
    if let Ok(dt) = t.replace(' ', "T").parse::<jiff::civil::DateTime>() {
        return dt.to_zoned(zone).ok().map(|z| z.timestamp());
    }
    let heure = t.replace(" h ", ":").replace("h", ":").replace(' ', "");
    let heure = if heure.ends_with(':') { format!("{heure}00") } else { heure };
    let h = heure.parse::<jiff::civil::Time>().ok()?;
    jiff::Zoned::now().with_time_zone(zone).date().to_datetime(h).to_zoned(jiff::tz::TimeZone::system()).ok().map(|z| z.timestamp())
}

struct Hosted {
    id: String,
    manifest: PathBuf,
    /// **Le backend, partagé par les appels** (lot L5, 18 octobre 2026) : un
    /// appel le tient en lecture pour toute sa durée, et les appels d'un même
    /// backend courent en parallèle ; ouvrir, fermer, relire et lâcher le
    /// tiennent en écriture, qui attend les appels en vol. Le mutex d'avant
    /// sérialisait tous les appels : un seul bloqué derrière un écrivain (une
    /// recherche pendant la réaction de la montre) les faisait tous attendre.
    backend: std::sync::RwLock<Option<Backend>>,
    /// **Un index reparti de lui-même à l'ouverture** (`worktrees::a_l_ouverture`) : il ne
    /// tient pas la porte, une fermeture l'arrête au paquet suivant (c7, 8 novembre 2026).
    /// Un index lancé par un outil, lui, la tient (`BUSY_INDEXING`).
    #[cfg(feature = "code")]
    rattrapage: std::sync::atomic::AtomicBool,
    /// Combien de fois ce backend a été ouvert (1 au premier appel).
    opened: std::sync::atomic::AtomicUsize,
    /// Combien de fois il a été fermé par `POST /backend/close`.
    closed: std::sync::atomic::AtomicUsize,
    /// **Une fermeture qui tient** (14 novembre 2026) : posée par `POST /backend/close` avec une
    /// raison, « fermé : <raison>[, jusqu'à <quand>] ». Tant qu'elle tient, rien ne rouvre le
    /// backend (un appel d'outil, un hook, un juge, l'ancienne route `/open`) ; seul
    /// `POST /backend/open` la lève.
    held_closed: Mutex<Option<Fermeture>>,
    /// **La file des écritures reçues sous cette fermeture** (c7, 15 novembre 2026), rejouée dans
    /// l'ordre à `POST /backend/open`. Ordre des verrous : la file, puis `held_closed`.
    file: Mutex<FileDesEcritures>,
    /// L'empreinte du manifeste lu à la dernière ouverture : un manifeste
    /// modifié depuis se voit, se dit dans les réponses, et se relit à
    /// `POST /backend/open`.
    print: Mutex<Option<String>>,
    /// Le dernier refus d'ouverture, quand un écrivain autonome tenait la
    /// base (sa marque `<base>.ecrivain`) ; effacé à l'ouverture suivante.
    refused: Mutex<Option<String>>,
    /// **Depuis quand une ouverture tient le slot**, pour qu'un appel qui
    /// l'attend au-delà de [`SLOT_READ_WAIT`] dise depuis quand le backend s'ouvre.
    opening: Mutex<Option<std::time::Instant>>,
    /// **The steps of the last opening, with their durations** (2 December 2026): said in the journal, kept here.
    last_opening: Mutex<Option<OpeningReport>>,
}

/// **The steps of an opening of a backend, and their durations** (2 December 2026, ticket
/// 2026-11-21-un-arret-laisse-le-catalogue-ouvert-et-l-ouverture-rejoue-seize-minutes): each step in milliseconds, the
/// total, and the alert when the total passes `opening.warn_after_ms` of the manifest.
#[derive(Debug, Clone, serde::Serialize)]
pub struct OpeningReport {
    pub steps: Vec<(String, u64)>,
    pub total_ms: u64,
    pub alert: Option<String>,
}

/// L'empreinte d'un manifeste : son contenu, pas sa date (un `touch` ne
/// rouvre rien).
///
/// **Les Plans déclarés comptent** (`plans/`, à côté du manifeste) : un Plan
/// modifié change l'empreinte, et le backend se rouvre pour le relire.
fn manifest_print(manifest: &Path) -> Result<String, String> {
    let octets = std::fs::read(manifest).map_err(|e| format!("manifeste {} : {e}", manifest.display()))?;
    let mut h = blake3::Hasher::new();
    h.update(&octets);
    // The plans, and the instances (29 November 2026): a saved setting is a changed declaration, reread at the next open.
    for plans in ["plans", "instances"].into_iter().filter_map(|sub| manifest.parent().map(|d| d.join(sub))).filter(|d| d.is_dir()) {
        fn tous(d: &Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    tous(&p, out);
                } else {
                    out.push(p);
                }
            }
        }
        let mut fichiers = Vec::new();
        tous(&plans, &mut fichiers);
        fichiers.sort();
        for f in fichiers {
            h.update(f.strip_prefix(&plans).unwrap_or(&f).to_string_lossy().as_bytes());
            h.update(&std::fs::read(&f).map_err(|e| format!("plan {} : {e}", f.display()))?);
        }
    }
    Ok(h.finalize().to_hex()[..16].to_string())
}

/// Ce qu'une réponse dit d'un manifeste modifié depuis l'ouverture.
pub const MANIFEST_CHANGED: &str =
    "le manifeste a changé depuis l'ouverture de ce backend : il sert encore l'ancien ; POST /backend/open le relit";

/// **L'hôte** : les backends et les sessions d'un démon.
pub struct DaemonHost {
    /// **Where the views of the sessions are kept** (`<dir>/<claude session id>.json`), across thin clients and host
    /// restarts; `None`: `$XDG_STATE_HOME/rag3weaver/vues`, else `~/.local/state/rag3weaver/vues`.
    vues_dir: Mutex<Option<std::path::PathBuf>>,
    /// **The space of the sessions' worktrees and the table of their folders** (page 03 of 20 November 2026):
    /// `None` gives `~/git_workspaces` and `~/.config/rag3weaver/dossiers-des-sessions.json`.
    espace: Mutex<Option<(std::path::PathBuf, std::path::PathBuf)>>,
    /// **The views whose layer is being written in the background** (`open_view`): their name → when the writing began and
    /// how many files it writes. A read under one of them answers « index pas prêt » at once.
    vues_en_ecriture: Mutex<HashMap<String, (std::time::Instant, usize)>>,
    /// **The views that follow their worktree** (Lucie, 21 November 2026: a session searches its own worktree): by the
    /// view's layer, the stop of the thread that rewrites its layer when the worktree changes, and the thread itself.
    #[cfg(feature = "code")]
    view_followers: Mutex<HashMap<String, ViewFollower>>,
    /// The grants for one command (a human yes on a protected folder), spent by the next call of their agent.
    grants_once: Mutex<Vec<root_grants::Grant>>,
    /// **This host's machine and the way to its landings** (page 03 of 20 November 2026, O4): `None` reads
    /// `~/.config/rag3weaver/atterrissages.json`, the machine being the hostname unless the file names it.
    atterrissages: Mutex<Option<(String, VoieDesAtterrissages)>>,
    /// The witnesses' gate: the background writing of a view waits on it while it is shut.
    #[cfg(test)]
    #[cfg_attr(not(feature = "code"), allow(dead_code))]
    porte_d_ecriture: Mutex<Option<PorteDEcriture>>,
    /// The witnesses' gate between a view said written and the loop that follows its worktree.
    #[cfg(test)]
    #[cfg_attr(not(feature = "code"), allow(dead_code))]
    watch_window_gate: Mutex<Option<PorteDEcriture>>,
    /// The `gh` program the host reads pull requests with (`None`: `gh` from the `PATH`); the witnesses give a fake one.
    gh_program: Mutex<Option<std::path::PathBuf>>,
    /// Where the views' cargo targets go (`None`: `~/.cache/rag3weaver-build`); the witnesses give a temporary folder.
    views_target_root: Mutex<Option<std::path::PathBuf>>,
    /// **Soi, en lien faible** : posé par [`DaemonHost::se_connaitre`] (le service, les
    /// témoins), il permet à l'hôte de donner aux backends qu'il ouvre l'hôte des
    /// worktrees de l'atelier.
    soi: std::sync::OnceLock<std::sync::Weak<DaemonHost>>,
    /// A publication of the host's state runs in the background; one asked meanwhile is redone after it.
    publication_en_cours: std::sync::atomic::AtomicBool,
    publication_a_refaire: std::sync::atomic::AtomicBool,
    /// The witnesses' count of the states published, and their slow state.
    #[cfg(test)]
    publications_faites: std::sync::atomic::AtomicU64,
    #[cfg(test)]
    etat_lent_ms: std::sync::atomic::AtomicU64,
    /// The witnesses' count of the index parts the state read.
    #[cfg(test)]
    lectures_d_index: std::sync::atomic::AtomicU64,
    /// The same reads, by backend's manifest: two reads at once may both read a backend whose part was forgotten.
    #[cfg(test)]
    lectures_par_manifeste: Mutex<std::collections::HashMap<String, u64>>,
    /// The witnesses' index part, in place of the backend's.
    #[cfg(test)]
    index_force: Mutex<Option<Value>>,
    /// **The index part of each open backend's state**, by manifest, with the instance it was read on (23 November
    /// 2026: reading 84 indexes took 6.5 s at each `/ide/etat`); forgotten when an event is published for that backend.
    etats_d_index: Arc<Mutex<HashMap<String, (usize, Value, Value)>>>,
    /// **The background commands of each task** (`parent/task`; Lucie, 21 November 2026): their scope outlives the
    /// teammate's steps, and their ends come back to the task's mailbox.
    task_backgrounds: Mutex<std::collections::HashMap<String, Arc<teammate::TaskBackground>>>,
    /// Où l'atelier inscrit les worktrees qu'il attache ; `None` : ceux de
    /// l'utilisateur (`code_tree::Roots::of_user`).
    racines_de_code: Option<crate::code_tree::Roots>,
    backends: Mutex<HashMap<PathBuf, Arc<Hosted>>>,
    sessions: Mutex<HashMap<String, Session>>,
    opener: Opener,
    /// Combien de sessions ont été fermées parce que leur client était mort.
    closed_dead: std::sync::atomic::AtomicUsize,
    /// **Les runs en fond de ce processus** (commandes et graphes lancés) :
    /// l'état les montre, l'arrêt les annule avant de fermer les backends.
    /// Le registre du processus, sauf dans les témoins.
    background: Arc<crate::dataflow::background::Registry>,
    /// **Le flux de l'IDE** : le bus de chaque backend ouvert, relayé aux
    /// fenêtres de `/ide/flux` ([`crate::ide`]).
    ide: Arc<crate::ide::Flux>,
    /// La session des appels de l'IDE, ouverte au premier.
    ide_session: std::sync::OnceLock<String>,
    /// **Les tâches de l'agent** ouvertes, par le manifeste canonique de leur
    /// seconde instance ([`taches`]).
    taches: Mutex<std::collections::BTreeMap<PathBuf, taches::Tache>>,
    /// Où vivent leurs worktrees et leurs bases.
    racine_des_taches: PathBuf,
    /// Les tâches fermées, fusionnées ou rejetées (leur trace).
    taches_fermees: Mutex<Vec<Value>>,
    /// Les sessions de chat, par id de backend (page 11, `chat`).
    chats: Mutex<std::collections::BTreeMap<String, chat::ChatEntry>>,
    /// Les sessions relues dont le manifeste a disparu : dites, jamais rouvertes.
    orphan_chats: Mutex<Vec<Value>>,
    /// Le résumé de chaque run déjà lu pour la barre du chat (usage d'un tour,
    /// tâche à rôle), par (dépôt, run) : le journal ne garde que des runs finis,
    /// qui ne changent plus ; un rendu ne relit que les runs nouveaux.
    resumes_des_runs: Mutex<HashMap<(String, String), Option<Value>>>,
    /// **Les accords de l'atelier** (ask_permission) : les demandes et les chemins ouverts,
    /// en mémoire (un redémarrage les ferme ; le journal des décisions les garde).
    #[cfg(feature = "code")]
    accords: Mutex<atelier_fichiers::Accords>,
    /// **The watches of an index « not ready » in the chat** (the thin client's `ReadyWatches`, one per backend and
    /// view): once its layer is ready, one `IndexReady` on the IDE's stream.
    veilles_d_index: crate::daemon_client::ReadyWatches,
    /// La racine des sessions de chat (`RAG3WEAVER_CHATS_DIR`).
    chats_root: PathBuf,
    /// **The user's copy of the board's table**, when a witness names it (29 November 2026); else the configuration
    /// folder's `board.json`.
    board_copy: Mutex<Option<PathBuf>>,
    /// Ce qui donne le modèle d'un backend.
    chat_model: chat::ChatModel,
    /// Shut down (2 Dec 2026): a teammate's loop that waits for its mailbox ends.
    shut_down: std::sync::atomic::AtomicBool,
    /// A witness's host, shut down when its witness's thread ends (2 Dec 2026).
    #[cfg(all(test, unix, feature = "code"))]
    closes_with_its_witness: bool,
    /// Only the first witness thread that registers this host owns its shutdown.
    #[cfg(all(test, unix, feature = "code"))]
    witness_thread: std::sync::OnceLock<std::thread::ThreadId>,
    /// **The host's usage ledger** (1 Dec 2026): the user's when unset; a witness's host has its own.
    ledger: Option<Arc<crate::usage_ledger::Ledger>>,
    /// The calls to the memory for the session archived as it goes; `None`: the memory of
    /// `bilans.memoire`, through the host.
    rangeur: Option<Arc<dyn rangement::Rangeur>>,
    /// The conversations whose slice is being filed (one at a time each).
    rangements_en_vol: Arc<Mutex<std::collections::HashSet<String>>>,
    /// One writer at a time for the mark files (`chats/<backend>.rangement.json`).
    rangement_verrou: Arc<Mutex<()>>,
    /// The user's token, when the host knows it ([`DaemonHost::with_user_token`]): the title of a
    /// human (`by.kind = "human"`).
    user_token: Option<String>,
    /// The folder of the gate's declared configuration (`rules.json`, the judge's prompt), the
    /// user's, never an agent's repository (page 07 of rag3weaver-archi).
    #[cfg_attr(not(feature = "code"), allow(dead_code))]
    gate_dir: Option<PathBuf>,
    /// The gate's judge, when it is given here (the witnesses; in service it is the model the
    /// configuration names).
    #[cfg_attr(not(feature = "code"), allow(dead_code))]
    gate_judge: Option<GateJudge>,
    /// The IDE's one-use entry codes, with their deadline (ms).
    entry_codes: Arc<Mutex<std::collections::HashMap<String, u128>>>,
    /// **A guest host** (the night of 20 Nov 2026): started by hand in the root of a live host, it
    /// takes over nothing of it — no task reread, no chat, no teammate resumed. Names the owner.
    invite: Option<String>,
    /// The pair mode's registry entry, made at the first paired task (never before: a host
    /// without a paired task does not read or write the sessions registry).
    pair: std::sync::OnceLock<Option<Arc<pair::Pair>>>,
    /// **The browser bridge's socket** (tty, 21 November 2026): `None` is the bridge's own (`relai::chemin_du_socket`).
    browser_socket: Option<PathBuf>,
    /// **The host's one listening bridge**, opened at the first backend whose manifest declares `teammate.browser`.
    browser_listen: std::sync::OnceLock<Result<Arc<crate::pont_navigateur::ecoute::Ecoute>, String>>,
    /// The registry to use instead of the environment's (the witnesses).
    pair_registre: Option<pair::Registre>,
    /// **The thread table the host's steps read** (2 December 2026): `None` is the person's copy over the shipped one
    /// ([`thread_progress::table`]); a witness gives its own (a short slow threshold).
    thread_table: Option<Value>,
    /// Le modèle de langage nommé qu'une tâche a choisi, connecté (lot tty-14).
    modele_nomme: chat::ModeleNomme,
    /// Ce que les chats ont consommé, par run et par slug.
    chat_meter: Arc<crate::meter::Meter>,
    /// Le journal des runs (`RAG3WEAVER_RUNS_DIR`) : un fichier par run racine.
    journal: Arc<journal_des_runs::JournalDesRuns>,
    /// **Les fils qui suivent un premier index** (`index-suivi:<id>`), joints quand l'hôte se défait
    /// (ticket « un fil index-suivi survit à la fin du processus de test ») : détachés, ils tenaient
    /// leur backend au-delà de l'hôte, et un processus pouvait finir sous eux.
    suivis: Mutex<Vec<std::thread::JoinHandle<()>>>,
    /// Les bilans à faire, jugés par le fil que le serveur lance.
    bilans: juge::FileDesBilans,
    /// Le modèle du juge (par défaut celui de l'hôte, Vertex) : à part de celui
    /// du chat, pour juger un chat d'un modèle par un autre.
    juge_model: chat::ChatModel,
    /// Les équipiers qui tournent, par `<parent>/<tâche>` ([`teammate`]).
    teammates: Mutex<std::collections::HashSet<String>>,
    /// **The last occurrence of each declared schedule, as the host last saw it** (2 December 2026), by manifest and
    /// name: a closed backend is opened only when one of its schedules is due past it.
    schedules_seen: Mutex<HashMap<String, jiff::Timestamp>>,
}

/// Les tâches de l'agent : une branche, un worktree, une base à soi.
pub mod taches;
/// The declared schedules, played by the host on every backend it knows.
mod rendez_vous;

/// Le chat de l'atelier dans l'IDE : l'agent des gabarits, par backend.
pub mod chat;
/// Tools of another backend, offered to a backend's agent (23 Nov 2026).
mod imported_tools;
#[cfg(all(test, feature = "code"))]
#[path = "daemon_host/opening_tests.rs"]
mod opening_tests;
mod prompts;
/// The teammate's decisions as declared graphs: at each step_done, and after the step (23 Nov 2026).
pub(crate) mod step_graphs;
/// The models a template names by role (28 Nov 2026).
mod model_roles;
/// A turn that cannot verify stops instead of looping (28 Nov 2026).
mod command_impasse;
/// The model's thinking, kept beside the turn and out of its context (29 Nov 2026).
mod keep_thinking;
/// The start of a turn, declared (24 Nov 2026): the recall of the long-term memory.
mod turn_start;
/// The step's context, rewritten by batches before a model call (24 Nov 2026).
mod context_rewrite;

/// The roots granted to the agents (RootGrants), kept by the host.
pub mod root_grants;

/// The session archived as it goes: each turn to the memory, each slice to the archivist.
pub mod rangement;
pub mod pair;

/// Le journal des runs de l'hôte : un fichier par run racine, borné.
pub mod journal_des_runs;

/// Le juge de session : un agent déclaré qui relit un run et range son bilan.
pub mod juge;

/// L'équipier : un agent qui accomplit une tâche seul, par pas, et parle à un
/// superviseur par une boîte aux lettres.
pub mod teammate;
/// **The progress line of a working teammate** (D3b, 30 November 2026).
pub(crate) mod thread_progress;
/// **A task's thread, composed by the host** (D3b, 30 November 2026).
pub(crate) mod thread_view;
pub mod web_fetch;
/// The teammate's browser family (tty, 21 November 2026): read the tabs, a page and its console, through the bridge.
pub mod browser_tools;
/// Content observed from outside (a page, a search, a console) is data, never instructions (tty, 21 November 2026).
pub mod observed;
pub mod web_search;
/// The agents of the machine, as a tree (`GET /ide/agents`).
mod agents;
/// The pull requests of an agent and their diffs (`GET /agents/prs`, `/agents/prs/diff`), read from `gh`.
mod agent_prs;
/// The board of the hive's home: its declared columns, the held repositories' tickets, the agents' tasks (29 Nov 2026).
pub mod board;
/// The title of a human: the user token, the IDE's entry codes, `by` (21 Nov 2026).
pub mod user_title;
/// The work lands in the user's folder at each turn that commits (22 Nov 2026).
#[cfg(feature = "code")]
mod land;
/// A price written on the user's yes, and looked up for a proposal (22 Nov 2026).
pub mod prices;

/// The page says when it is not entered as the user (22 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod ide_not_human_tests;
/// The host publishes its state without holding its caller (23 November 2026).
#[cfg(test)]
mod state_publication_tests;
/// The host's state does not reread every index at each read (23 November 2026).
#[cfg(all(test, feature = "code"))]
mod state_cache_tests;
/// No load of the IDE's page waits for ever: a held answer, and the page recovers by itself (29 November 2026).
#[cfg(all(test, unix, feature = "code"))]
mod state_never_hangs_tests;
/// The gate of the auto mode, v1 (page 07 of rag3weaver-archi): the rules, one judge, the card.
#[cfg(feature = "code")]
pub mod gate;

/// The gate's judge: its input (the action, its class, the human turns, the pair), its verdict
/// (`{label: explicit | covered | not_authorized, quote}`).
pub type GateJudge = Arc<dyn Fn(&Value) -> Value + Send + Sync>;
/// A run as a tree, read-only (`GET /ide/run`).
mod run_tree;
/// The approval card: one card, its states, one closing (the gate of the auto mode).
pub mod card;

/// Le pas d'un équipier étanche au moteur : le backend pris à chaque appel
/// d'outil, le repli sur les fichiers du worktree quand il manque.
mod teammate_tools;
mod projects;
mod preferences;
mod call_questions;
mod created_backend_tools;
#[cfg(all(test, unix, feature = "code"))]
mod created_backend_tools_tests;

/// La livraison des lignes de boîte adressées à `codex:<nom>`, par `codex queue`.
pub mod livraison_codex;

/// Un symbole cité dans le chat, résolu par l'index pour en faire un lien.
mod symboles_cites;
mod chemins_cites;

/// L'atelier : l'hôte attache les worktrees (page 03 du 7 novembre 2026, lot 0).
#[cfg(feature = "code")]
pub mod worktrees;
#[cfg(feature = "code")]
mod invocation;

/// L'atelier lit et écrit : les outils de fichier, par l'hôte.
#[cfg(feature = "code")]
mod atelier_fichiers;

/// L'empreinte de lecture du chat : écrire des lignes exige de les avoir lues.
mod empreintes;

/// Combien de temps l'arrêt attend que les runs annulés finissent, avant de
/// fermer les backends quand même (et de le dire).
const BACKGROUND_STOP_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

impl DaemonHost {
    /// **La maintenance nocturne du plein texte** (15 novembre 2026, c7) : pour chaque backend ouvert
    /// dont la politique (`fts.maintenance` du manifeste, active à 03:30 par défaut) est due — l'heure
    /// passée, pas encore jouée cette nuit —, le slot en écriture puis le catalogue, s'il est libre (une
    /// passe qui le tient la remet au pas suivant), puis `Catalog::fts_maintenance_nocturne`. Rend une
    /// ligne par backend maintenu, aussi écrite au journal. `maintenant` est l'heure locale : le fil
    /// `demon-entretien` la donne, un témoin l'injecte.
    pub fn maintenance_periodique(&self, maintenant: jiff::civil::DateTime) -> Vec<String> {
        let mut faits = Vec::new();
        let hosted: Vec<Arc<Hosted>> = self.backends.lock().unwrap_or_else(|p| p.into_inner()).values().cloned().collect();
        for h in hosted {
            let politique = {
                let slot = h.backend.read().unwrap_or_else(|p| p.into_inner());
                let Some(b) = slot.as_ref() else { continue };
                let politique = b.prepared().manifest.fts_maintenance();
                if !politique.enabled {
                    continue;
                }
                let heure = match politique.heure() {
                    Ok(t) => t,
                    Err(e) => {
                        eprintln!("[démon] maintenance nocturne de {} : {e}", h.manifest.display());
                        continue;
                    }
                };
                if maintenant.time() < heure {
                    continue;
                }
                // Déjà jouée cette nuit ? Un catalogue tenu : au pas suivant.
                let Ok(cat) = b.catalog.try_lock() else { continue };
                if cat.derniere_maintenance_fts().is_some_and(|n| n["date"] == json!(maintenant.date().to_string())) {
                    continue;
                }
                politique
            };
            let Ok(slot) = self.ecrire_le_slot(&h) else { continue };
            let Some(b) = slot.as_ref() else { continue };
            let Ok(mut cat) = b.catalog.try_lock() else { continue };
            let Some(note) = cat.fts_maintenance_nocturne(maintenant, politique.max_purge_ratio, politique.compact) else { continue };
            let ligne = format!("{} : {}", h.manifest.display(), note["summary"].as_str().unwrap_or(""));
            eprintln!("[démon] maintenance nocturne du plein texte — {ligne}");
            faits.push(ligne);
        }
        faits
    }

    /// **Ce qui retient l'hôte de s'arrêter pour inactivité**, s'il y a quelque
    /// chose : un run en fond vivant, un appel en cours sur un backend (son verrou
    /// tenu), ou le travail d'un backend ([`Backend::travail_en_cours`] : index,
    /// montre). Ne bloque jamais.
    pub fn travail_en_cours(&self) -> Option<String> {
        let vivants = self.background.alive();
        if !vivants.is_empty() {
            return Some(format!("{} run(s) en fond vivant(s)", vivants.len()));
        }
        // **Un équipier en route retient l'arrêt** (8 novembre 2026, l'hôte de
        // Lucie à 4 h 46 : arrêté pour inactivité pendant un pas, le pas perdu,
        // la tâche reprise sur un 429) : qu'il travaille ou qu'il attende le
        // superviseur, sa boucle vit dans l'hôte.
        let equipiers: Vec<String> = self.teammates.lock().unwrap_or_else(|p| p.into_inner()).iter().cloned().collect();
        if !equipiers.is_empty() {
            return Some(format!("{} équipier(s) en route ({})", equipiers.len(), equipiers.join(", ")));
        }
        let hosted: Vec<Arc<Hosted>> = self.backends.lock().unwrap_or_else(|p| p.into_inner()).values().cloned().collect();
        for h in hosted {
            // `try_write`, pas `try_read` : un appel tient le slot en lecture
            // (L5), et seule l'écriture échoue tant qu'un appel est en cours.
            let Ok(slot) = h.backend.try_write() else {
                return Some(format!("un appel en cours sur {}", h.manifest.display()));
            };
            if let Some(cause) = slot.as_ref().and_then(Backend::travail_en_cours) {
                return Some(format!("{} : {cause}", h.manifest.display()));
            }
        }
        None
    }

    /// Un hôte qui ouvre ses bases sur disque, comme `serve` : le tampon du
    /// manifeste, l'embarqueur s'il en faut un.
    pub fn new() -> Self {
        Self::with_opener(Box::new(open_on_disk))
    }

    /// Un registre de runs en fond à lui, à la place de celui du processus
    /// (les témoins).
    pub fn with_background(mut self, registry: Arc<crate::dataflow::background::Registry>) -> Self {
        self.background = registry;
        self
    }

    /// Un hôte qui ouvre ses backends par `opener` (les témoins y posent leur
    /// crochet de point de reprise échoué).
    pub fn with_opener(opener: Opener) -> Self {
        // The index part of the state is forgotten when an event is published for its backend (23 November 2026).
        let etats_d_index: Arc<Mutex<HashMap<String, (usize, Value, Value)>>> = Arc::new(Mutex::new(HashMap::new()));
        let ide = crate::ide::Flux::new();
        {
            let etats = etats_d_index.clone();
            ide.ecouter(move |sujet, backend| {
                if !matches!(sujet, "agent" | "tokens" | "etat" | "repos") {
                    etats.lock().unwrap_or_else(|p| p.into_inner()).remove(backend);
                }
            });
        }
        Self {
            soi: std::sync::OnceLock::new(),
            publication_en_cours: std::sync::atomic::AtomicBool::new(false),
            publication_a_refaire: std::sync::atomic::AtomicBool::new(false),
            #[cfg(test)]
            publications_faites: std::sync::atomic::AtomicU64::new(0),
            #[cfg(test)]
            etat_lent_ms: std::sync::atomic::AtomicU64::new(0),
            #[cfg(test)]
            lectures_d_index: std::sync::atomic::AtomicU64::new(0),
            #[cfg(test)]
            lectures_par_manifeste: Mutex::new(Default::default()),
            #[cfg(test)]
            index_force: Mutex::new(None),
            etats_d_index,
            task_backgrounds: Default::default(),
            racines_de_code: None,
            backends: Mutex::new(HashMap::new()),
            sessions: Mutex::new(HashMap::new()),
            vues_dir: Mutex::new(None),
            espace: Mutex::new(None),
            vues_en_ecriture: Mutex::new(HashMap::new()),
            #[cfg(feature = "code")]
            view_followers: Mutex::new(HashMap::new()),
            grants_once: Mutex::new(Vec::new()),
            atterrissages: Mutex::new(None),
            #[cfg(test)]
            porte_d_ecriture: Mutex::new(None),
            #[cfg(test)]
            watch_window_gate: Mutex::new(None),
            gh_program: Mutex::new(None),
            // Under test, every host's views' targets go under the temporary folder, one root per host: no witness
            // writes in the user's cache, whether it opens its view through the helper or not.
            #[cfg(test)]
            views_target_root: Mutex::new(Some(test_views_target_root())),
            #[cfg(not(test))]
            views_target_root: Mutex::new(None),
            opener,
            closed_dead: std::sync::atomic::AtomicUsize::new(0),
            background: crate::dataflow::background::registry(),
            ide,
            ide_session: std::sync::OnceLock::new(),
            taches: Mutex::new(std::collections::BTreeMap::new()),
            racine_des_taches: taches::racine_par_defaut(),
            taches_fermees: Mutex::new(Vec::new()),
            chats: Mutex::new(std::collections::BTreeMap::new()),
            orphan_chats: Mutex::new(Vec::new()),
            resumes_des_runs: Mutex::new(HashMap::new()),
            #[cfg(feature = "code")]
            accords: Mutex::new(Default::default()),
            veilles_d_index: Default::default(),
            chats_root: chat::default_chats_root(),
            board_copy: Mutex::new(None),
            chat_model: chat::default_chat_model(),
            shut_down: std::sync::atomic::AtomicBool::new(false),
            #[cfg(all(test, unix, feature = "code"))]
            closes_with_its_witness: false,
            #[cfg(all(test, unix, feature = "code"))]
            witness_thread: std::sync::OnceLock::new(),
            ledger: None,
            rangeur: None,
            rangements_en_vol: Arc::new(Mutex::new(Default::default())),
            rangement_verrou: Arc::new(Mutex::new(())),
            user_token: None,
            gate_dir: None,
            gate_judge: None,
            entry_codes: Arc::new(Mutex::new(std::collections::HashMap::new())),
            invite: None,
            pair: std::sync::OnceLock::new(),
            browser_socket: None,
            browser_listen: std::sync::OnceLock::new(),
            pair_registre: None,
            thread_table: None,
            modele_nomme: chat::default_modele_nomme(),
            chat_meter: Arc::new(crate::meter::Meter::new()),
            journal: journal_des_runs::JournalDesRuns::par_defaut(),
            suivis: Default::default(),
            bilans: juge::FileDesBilans::default(),
            juge_model: chat::default_chat_model(),
            teammates: Mutex::new(std::collections::HashSet::new()),
            schedules_seen: Mutex::new(HashMap::new()),
        }
    }

    /// **L'hôte se connaît** : les backends qu'il ouvre ensuite reçoivent l'hôte des
    /// worktrees de l'atelier (`attach_worktree`, `list_worktrees`). Le service le pose
    /// au démarrage ; un témoin l'appelle sur son `Arc`.
    pub fn se_connaitre(self: &Arc<Self>) {
        self.watched_by_its_witness();
        let _ = self.soi.set(Arc::downgrade(self));
    }

    /// Où l'atelier inscrit ses worktrees (les témoins : sous un dossier temporaire).
    pub fn with_racines_de_code(mut self, racines: crate::code_tree::Roots) -> Self {
        self.racines_de_code = Some(racines);
        self
    }

    /// Les racines de l'atelier : celles posées, sinon celles de l'utilisateur.
    /// **A backend created from a shipped template, opened at once** (lot 10d2a, 30 November 2026): posed by
    /// [`crate::code_tree::create_backend`] under the code roots, then hosted. Gives its manifest, the id it is served
    /// under, its name and its template.
    pub fn create_backend(&self, template: &str, name: &str) -> Result<Value, String> {
        let racines = self.racines_de_code()?;
        let manifest = crate::code_tree::create_backend(&racines, template, name)?;
        let hosted = self.hosted(&manifest)?;
        self.with_backend(&hosted, |_| ())?;
        Ok(json!({ "manifest": manifest.display().to_string(), "backend": hosted.id, "name": name, "template": template }))
    }

    /// **A backend created for a task** (lot 10d2b, 30 November 2026): bounded per task by the table
    /// `teammate/created_backends.json`, and said in the task's mailbox with its path.
    pub fn create_backend_for_task(&self, files: &teammate::TeammateFiles, template: &str, name: &str) -> Result<Value, String> {
        const SHIPPED: &str = include_str!("../templates/teammate/created_backends.json");
        let table = crate::dataflow::table_node::read_table("teammate/created_backends.json", None)
            .map(|(v, _)| v)
            .ok()
            .filter(|v| v["max_per_task"].is_u64())
            .unwrap_or_else(|| serde_json::from_str(SHIPPED).unwrap_or(Value::Null));
        let max = table["max_per_task"].as_u64().unwrap_or(3) as usize;
        let made: Vec<String> = files
            .mailbox()
            .into_iter()
            .filter(|l| l["from"] == "host")
            .filter_map(|l| l["created_backend"].as_str().map(str::to_string))
            .collect();
        if made.len() >= max {
            return Err(format!(
                "create_backend: a task creates at most {max} backends per task (table teammate/created_backends.json), and this one made {}",
                made.join(", ")
            ));
        }
        let created = self.create_backend(template, name)?;
        let manifest = created["manifest"].as_str().unwrap_or_default().to_string();
        files.append_with(
            "host",
            "report",
            None,
            &format!("backend créé : {name} ({manifest}), depuis le gabarit {template}"),
            &json!({ "created_backend": name, "manifest": manifest, "template": template }),
        )?;
        // It plugs into the task's project (lot 10d3b).
        self.plug_into_task_project(files, &manifest)?;
        Ok(created)
    }

    /// **A backend created for a task with files from its tree** (the data demo, 2 December 2026: the client's export goes
    /// with the backend the team builds). Each path of `pieces` is in the task's tree `tree`; all are checked before
    /// anything is created (inside the tree, a regular file and not a link, within the table's size and number, one name
    /// each), then copied under the created backend's `files/`. The result lists them.
    pub fn create_backend_for_task_with(&self, files: &teammate::TeammateFiles, template: &str, name: &str, tree: Option<&std::path::Path>, pieces: &[String]) -> Result<Value, String> {
        let copies = if pieces.is_empty() { Vec::new() } else { Self::pieces_of_the_tree(tree, &files.dir, pieces)? };
        let mut created = self.create_backend_for_task(files, template, name)?;
        if copies.is_empty() {
            return Ok(created);
        }
        let folder = Self::created_backends_table()["files"]["folder"].as_str().unwrap_or("files").to_string();
        let manifest = std::path::PathBuf::from(created["manifest"].as_str().unwrap_or_default());
        let dir = manifest.parent().ok_or("create_backend: the created backend has no folder")?.join(&folder);
        std::fs::create_dir_all(&dir).map_err(|e| format!("create_backend: {}: {e}", dir.display()))?;
        let (mut listed, mut sources) = (Vec::new(), Vec::new());
        for (from, file, origin) in copies {
            std::fs::copy(&from, dir.join(&file)).map_err(|e| format!("create_backend: {file}: {e}"))?;
            listed.push(format!("{folder}/{file}"));
            sources.push(json!({ "file": format!("{folder}/{file}"), "from": origin }));
        }
        created["files"] = json!(listed);
        // Where each came from: a request's attached file (`pieces/…`, the task's folder) or the agent's tree.
        created["sources"] = json!(sources);
        Ok(created)
    }

    /// The table `teammate/created_backends.json`: the person's, else the shipped one.
    pub(crate) fn created_backends_table() -> Value {
        const SHIPPED: &str = include_str!("../templates/teammate/created_backends.json");
        let shipped: Value = serde_json::from_str(SHIPPED).unwrap_or(Value::Null);
        let mut table = crate::dataflow::table_node::read_table("teammate/created_backends.json", None).map(|(v, _)| v).unwrap_or(Value::Null);
        for k in ["max_per_task", "files"] {
            if table[k].is_null() {
                table[k] = shipped[k].clone();
            }
        }
        table
    }

    /// The files a task names, checked before anything is created: their paths, their names and where they come from.
    /// A path under `pieces/` is a request's attached file, in the task's folder `task_dir`; any other is in the task's
    /// tree — never both, so a name of the tree never stands for an attached file.
    fn pieces_of_the_tree(tree: Option<&std::path::Path>, task_dir: &std::path::Path, pieces: &[String]) -> Result<Vec<(std::path::PathBuf, String, &'static str)>, String> {
        let bounds = &Self::created_backends_table()["files"];
        let (max_bytes, max_count) = (bounds["max_bytes"].as_u64().unwrap_or(52_428_800), bounds["max_count"].as_u64().unwrap_or(10) as usize);
        if pieces.len() > max_count {
            return Err(format!("create_backend: {} files, more than the {max_count} of the table teammate/created_backends.json", pieces.len()));
        }
        let mut out: Vec<(std::path::PathBuf, String, &'static str)> = Vec::new();
        for p in pieces {
            let path = std::path::Path::new(p);
            if path.is_absolute() || path.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
                return Err(format!("create_backend: « {p} » is outside the task's tree"));
            }
            let tree_root = match tree {
                Some(t) => Some(t.canonicalize().map_err(|e| format!("create_backend: the task's tree {}: {e}", t.display()))?),
                None => None,
            };
            // A `pieces/` path is a file attached to the request (the task's folder) or one laid in the tree; where both
            // exist, the call is refused naming the ambiguity, never a silent choice.
            let (base, origin) = if path.starts_with("pieces") {
                let in_task = std::fs::symlink_metadata(task_dir.join(path)).is_ok();
                let in_tree = tree_root.as_ref().is_some_and(|r| std::fs::symlink_metadata(r.join(path)).is_ok());
                match (in_task, in_tree, &tree_root) {
                    (true, true, _) => return Err(format!("create_backend: « {p} » is both a file attached to the request and a file of the task's tree — move one")),
                    (false, true, Some(r)) => (r.clone(), "tree"),
                    _ => (task_dir.to_path_buf(), "task"),
                }
            } else {
                (tree_root.ok_or("create_backend: « files » outside pieces/ are read in the task's tree, and this call has none")?, "tree")
            };
            let at = base.join(path);
            let meta = std::fs::symlink_metadata(&at).map_err(|_| format!("create_backend: « {p} » is not in the task's tree (absent)"))?;
            if meta.file_type().is_symlink() || !meta.is_file() {
                return Err(format!("create_backend: « {p} » is not a regular file (a link or a folder)"));
            }
            if meta.len() > max_bytes {
                return Err(format!("create_backend: « {p} » weighs {} bytes, more than the {max_bytes} of the table teammate/created_backends.json", meta.len()));
            }
            let file = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if out.iter().any(|(_, f, _)| *f == file) {
                return Err(format!("create_backend: two files named « {file} »"));
            }
            out.push((at, file, origin));
        }
        Ok(out)
    }

    pub fn racines_de_code(&self) -> Result<crate::code_tree::Roots, String> {
        match &self.racines_de_code {
            Some(r) => Ok(r.clone()),
            None => crate::code_tree::Roots::of_user(),
        }
    }

    /// The sessions registry of the pair mode, instead of the environment's (the witnesses).
    pub fn with_pair_registry(mut self, registre: pair::Registre) -> Self {
        self.pair_registre = Some(registre);
        self
    }

    /// A guest of the live host `de` (« 127.0.0.1:7970 (pid 2800109) »): it resumes nothing of it.
    pub fn en_invite(mut self, de: String) -> Self {
        self.invite = Some(de);
        self
    }

    /// Le journal des runs, sous une autre racine (les témoins).
    /// The browser bridge's socket, in place of the bridge's own (a witness's).
    pub fn with_browser_socket(mut self, socket: PathBuf) -> Self {
        self.browser_socket = Some(socket);
        self
    }

    /// **The host's one listening bridge**, opened once, at its first call; a failure is kept and said, not retried.
    pub(crate) fn browser_listening(&self) -> Result<Arc<crate::pont_navigateur::ecoute::Ecoute>, String> {
        self.browser_listen
            .get_or_init(|| {
                let socket = match &self.browser_socket {
                    Some(s) => s.clone(),
                    None => crate::pont_navigateur::relai::chemin_du_socket()?,
                };
                let r = crate::pont_navigateur::ecoute::Ecoute::ouvrir(&socket, &crate::daemon_lifecycle::build_id(), Default::default()).map(Arc::new);
                match &r {
                    Ok(_) => eprintln!("[navigateur] l'hôte écoute l'extension sur {}", socket.display()),
                    Err(e) => eprintln!("[navigateur] l'écoute ne s'ouvre pas : {e}"),
                }
                r
            })
            .clone()
    }

    pub fn with_runs_root(mut self, racine: PathBuf) -> Self {
        self.journal = journal_des_runs::JournalDesRuns::new(racine);
        self
    }

    /// Le journal des runs.
    pub fn journal_des_runs(&self) -> &Arc<journal_des_runs::JournalDesRuns> {
        &self.journal
    }

    /// **L'état de l'hôte, poussé** (l'IDE par le flux, 9 novembre 2026) : ce que rend
    /// `GET /ide/etat`, publié quand un dépôt est attaché ou indexé, pour que la page ne
    /// relise pas tout l'hôte à chaque événement.
    pub fn publier_l_etat_de_l_hote(&self) {
        use std::sync::atomic::Ordering::SeqCst;
        // **In the background** (a measure on 23 November 2026: the whole state took 6.5 s with 84 backends, and opening a
        // folder waited on it): a host that knows itself publishes in a thread of its own; a publication asked while
        // one runs is redone once after it. A host that does not know itself (some witnesses) publishes at once.
        let Some(hote) = self.soi.get().and_then(std::sync::Weak::upgrade) else {
            return self.publier_l_etat_maintenant();
        };
        self.publication_a_refaire.store(true, SeqCst);
        if self.publication_en_cours.swap(true, SeqCst) {
            return;
        }
        let lance = std::thread::Builder::new().name("etat-de-l-hote".into()).spawn(move || loop {
            hote.publication_a_refaire.store(false, SeqCst);
            hote.publier_l_etat_maintenant();
            if hote.publication_a_refaire.load(SeqCst) {
                continue;
            }
            hote.publication_en_cours.store(false, SeqCst);
            // Asked between the check and the release: take it again, unless another thread did.
            if !hote.publication_a_refaire.load(SeqCst) || hote.publication_en_cours.swap(true, SeqCst) {
                break;
            }
        });
        if lance.is_err() {
            self.publication_en_cours.store(false, SeqCst);
            self.publier_l_etat_maintenant();
        }
    }

    /// The host's state published now, on the IDE's flux.
    fn publier_l_etat_maintenant(&self) {
        let (statut, v) = self.handle("GET", "/etat", None, &[]);
        if statut == 200 {
            self.ide_flux().publier_etat("hote", "*", v);
            #[cfg(test)]
            self.publications_faites.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
    }

    /// Le flux de l'IDE.
    pub fn ide_flux(&self) -> &Arc<crate::ide::Flux> {
        &self.ide
    }

    /// La session des appels de l'IDE : une seule, sans pid (le relevé des
    /// clients morts ne la ferme pas), ouverte au premier appel.
    pub fn ide_session(&self) -> String {
        self.ide_session.get_or_init(|| self.open_session("ide", None, Vec::new(), None)).clone()
    }

    /// **Enregistrer un client** : rend l'identifiant de sa session.
    pub fn open_session(&self, client: &str, cell: Option<Value>, keys: Vec<String>, process: Option<(u32, u64)>) -> String {
        let opened_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis();
        // A counter in the seed: two sessions opened by one client, in one millisecond, on one thread had the same id,
        // and the second replaced the first (seen by the witness of the views, 20 November 2026).
        static OUVERTES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let rang = OUVERTES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let seed = format!("{client}|{opened_at}|{}|{:?}|{rang}", std::process::id(), std::thread::current().id());
        let id = format!("s-{}", &blake3::hash(seed.as_bytes()).to_hex()[..16]);
        let session = Session {
            id: id.clone(),
            client: client.to_string(),
            cell,
            keys,
            opened_at,
            pid: process.map(|(p, _)| p),
            pid_started: process.map(|(_, d)| d),
            default_view: None,
            claude_session: None,
            claude_name: None,
        };
        self.sessions.lock().unwrap_or_else(|p| p.into_inner()).insert(id.clone(), session);
        id
    }

    /// Where the views of the sessions are kept (the witnesses give a temporary directory).
    pub fn set_vues_dir(&self, dir: std::path::PathBuf) {
        *self.vues_dir.lock().unwrap_or_else(|p| p.into_inner()) = Some(dir);
    }

    /// The witnesses: shut the gate of the views' background writing, and get it to open it again.
    #[cfg(test)]
    pub fn hold_view_writes(&self) -> PorteDEcriture {
        let p = PorteDEcriture::default();
        *self.porte_d_ecriture.lock().unwrap_or_else(|e| e.into_inner()) = Some(p.clone());
        p
    }

    /// The witnesses: shut the gate between a view said written and the loop that follows its worktree, and get it to
    /// open it again — the window in which a write in the worktree must already be seen by the kernel's events.
    #[cfg(test)]
    pub fn hold_view_watch_window(&self) -> PorteDEcriture {
        let p = PorteDEcriture::default();
        *self.watch_window_gate.lock().unwrap_or_else(|e| e.into_inner()) = Some(p.clone());
        p
    }

    /// Where the views' cargo targets go, instead of `~/.cache/rag3weaver-build`: the witnesses give a temporary folder,
    /// so that a test never writes in the user's cache.
    pub fn set_views_target_root(&self, root: Option<std::path::PathBuf>) {
        *self.views_target_root.lock().unwrap_or_else(|e| e.into_inner()) = root;
    }

    /// Waits until no view's layer is being written, at most `delai`; `true` when none is.
    pub fn attendre_l_ecriture_des_vues(&self, delai: std::time::Duration) -> bool {
        let fin = std::time::Instant::now() + delai;
        loop {
            if self.vues_en_ecriture.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
                return true;
            }
            if std::time::Instant::now() > fin {
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }

    /// The space of the worktrees and the table of the folders (the witnesses give temporary ones).
    pub fn set_espace(&self, espace: std::path::PathBuf, dossiers: std::path::PathBuf) {
        *self.espace.lock().unwrap_or_else(|p| p.into_inner()) = Some((espace, dossiers));
    }

    /// **`open_view <lot>`** (page 03 of 20 November 2026, O1): a worktree for the lot under the session's folder,
    /// `<space>/<folder>/<dd-mm-yyyy>-<lot>`, on a new branch `<folder>/<lot>`, its submodule initialized, noted in the
    /// session's state. The path is checked first, before any `git`, in this order: Lucie's tree, sairen, another
    /// session's folder, outside the session's folder, a path already taken.
    pub fn open_view(&self, session: Option<&str>, manifest: &Path, lot: &str, session_dir: Option<&str>) -> Value {
        let r = self.check_session(session).and_then(|s| {
            let qui = s.claude_name.clone().ok_or("open_view : la session Claude Code qui appelle n'est pas connue (son nom au registre) ; le client mince la donne à POST /session")?;
            let claude = s.claude_session.clone().ok_or("open_view : la session Claude Code qui appelle n'est pas connue (son sessionId)")?;
            let (espace, table) = self.espace_et_table();
            let mut dossiers = lire_la_table_des_dossiers(&table)?;
            let dossier = match session_dir {
                Some(d) => d.to_string(),
                None => dossiers
                    .iter()
                    .find(|(k, v)| k.as_str() != "_" && v.as_str() == Some(qui.as_str()))
                    .map(|(k, _)| k.clone())
                    .ok_or_else(|| format!("open_view : aucun dossier inscrit au nom de « {qui} » dans {} ; donnez session_dir", table.display()))?,
            };
            let date = date_locale();
            let chemin = normaliser(&espace.join(&dossier).join(format!("{date}-{lot}")));
            let refus = |regle: &str| format!("open_view : {} refusé — {regle}", chemin.display());
            // 1. Lucie's tree.
            let lucie = espace.join("rag3db");
            if chemin.starts_with(&lucie) || dossier == "rag3db" {
                return Err(refus(&format!("c'est l'arbre de Lucie ({}) : l'hôte n'y crée rien", lucie.display())));
            }
            // 2. sairen.
            let premier = chemin.strip_prefix(&espace).ok().and_then(|r| r.components().next()).map(|c| c.as_os_str().to_string_lossy().to_string());
            if dossier.starts_with("sairen") || premier.as_deref().is_some_and(|p| p.starts_with("sairen")) {
                return Err(refus("c'est sairen : l'hôte n'y crée rien"));
            }
            // 3. Another session's folder, or a folder on the disk the table does not know.
            match dossiers.get(&dossier).and_then(Value::as_str) {
                Some(autre) if autre != qui => return Err(refus(&format!("le dossier « {dossier} » est à la session « {autre} »"))),
                Some(_) => {}
                None if espace.join(&dossier).exists() => {
                    return Err(refus(&format!("le dossier « {dossier} » existe sans propriétaire inscrit dans {} : l'hôte ne devine pas", table.display())));
                }
                None => {}
            }
            // 4. Outside the session's folder: a lot that is not a plain name, or a path that leaves the folder.
            let nom_sain = !lot.is_empty() && lot.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
            if !nom_sain || chemin.parent() != Some(espace.join(&dossier).as_path()) {
                return Err(refus(&format!("hors du dossier de la session ({}) : le lot est un nom fait de lettres, de chiffres, de - et de _", espace.join(&dossier).display())));
            }
            // 5. A path already taken.
            if chemin.exists() {
                return Err(refus("chemin déjà pris"));
            }
            // The guards hold: the backend's repository, then git.
            let hosted = self.hosted(manifest)?;
            let depot = self.with_backend(&hosted, |b| b.prepared().workspace_root())?.ok_or("open_view : ce backend n'a pas de dépôt (pas de racine de travail)")?;
            let git = |dans: &Path, args: &[&str]| -> Result<String, String> {
                let o = std::process::Command::new("git").arg("-C").arg(dans).args(args).output().map_err(|e| format!("git : {e}"))?;
                if o.status.success() {
                    Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
                } else {
                    Err(format!("git {} : {}", args.join(" "), String::from_utf8_lossy(&o.stderr).trim()))
                }
            };
            let base = if git(&depot, &["rev-parse", "--verify", "-q", "origin/master"]).is_ok() { "origin/master" } else { "HEAD" };
            // The base as a commit: the worktree forks from it, and its layer sits on that fork.
            let base_commit = git(&depot, &["rev-parse", base])?;
            let branche = format!("{dossier}/{lot}");
            if dossiers.get(&dossier).is_none() {
                dossiers.insert(dossier.clone(), json!(qui));
                std::fs::write(&table, Value::Object(dossiers.clone()).to_string()).map_err(|e| format!("{} : {e}", table.display()))?;
            }
            std::fs::create_dir_all(espace.join(&dossier)).map_err(|e| format!("{} : {e}", espace.join(&dossier).display()))?;
            git(&depot, &["worktree", "add", "-q", "-b", &branche, &chemin.to_string_lossy(), &base_commit])?;
            git(&chemin, &["submodule", "update", "-q", "--init"]).map_err(|e| format!("open_view : {} créé, mais son sous-module : {e}", chemin.display()))?;
            let nom = format!("{dossier}/{date}-{lot}");
            let racine_des_cibles = self
                .views_target_root
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone()
                .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".cache/rag3weaver-build")));
            let target = racine_des_cibles.map(|r| r.join(format!("target-{dossier}/{date}-{lot}"))).unwrap_or_default();
            // O2: its work layer on its fork (Lucie's rule of 20 November, 18 h 47: no ref followed), then the view
            // active. A layer that cannot be written leaves the worktree opened, and the answer says why.
            let reel = chemin.canonicalize().unwrap_or_else(|_| chemin.clone());
            let couche = format!("worktree:{}", reel.display());
            // The layer is registered here; its fork and its gap are written in the background (page 03, O2 in the
            // background): open_view answers at once, and a read under the view says « index pas prêt » until then.
            #[cfg(feature = "code")]
            let indexee: Result<bool, String> = (|| {
                let (id, repo) = self.with_backend(&hosted, |b| -> Result<(String, String), String> {
                    let prepared = b.prepared();
                    let racine = prepared.workspace_root().ok_or("pas de racine de travail")?;
                    let repo = crate::suivies::repo_id(&racine, prepared.manifest.tracked.as_ref())?.ok_or("pas d'id de dépôt")?;
                    let cat = b.catalog.lock().map_err(|_| "catalogue empoisonné".to_string())?;
                    let tete = git(&reel, &["rev-parse", "HEAD"])?;
                    Ok((crate::suivies::register_layer(&cat, &repo, &couche, &tete)?, repo))
                })??;
                let ecrire = {
                    let (hosted, reel, base_commit) = (hosted.clone(), reel.clone(), base_commit.clone());
                    move |hote: &DaemonHost| -> Result<(), String> {
                        hote.with_backend(&hosted, |b| -> Result<i64, String> {
                            let mut cat = b.catalog.lock().map_err(|_| "catalogue empoisonné".to_string())?;
                            crate::history_layers::write_fork_work_generation(&mut cat, &reel, &id, &repo, &base_commit)
                        })?
                        .map(|_| ())
                    }
                };
                let Some(hote) = self.soi.get().and_then(std::sync::Weak::upgrade) else {
                    // A host that does not know itself writes in line, as before.
                    ecrire(self)?;
                    return Ok(false);
                };
                self.vues_en_ecriture.lock().unwrap_or_else(|e| e.into_inner()).insert(couche.clone(), (std::time::Instant::now(), 0));
                // Active before the writing starts: a writing that fails sends the session back to the backend after.
                self.set_session_view(&s.id, Some(json!({ "layer": couche })))?;
                let (couche_f, claude_f, nom_f, session_f) = (couche.clone(), claude.clone(), nom.clone(), s.id.clone());
                let reel_f = reel.clone();
                let arret: std::sync::Arc<(Mutex<FollowerSignal>, std::sync::Condvar)> = Default::default();
                let arret_f = arret.clone();
                let tours: std::sync::Arc<std::sync::atomic::AtomicUsize> = Default::default();
                let tours_f = tours.clone();
                let par_evenement: std::sync::Arc<std::sync::atomic::AtomicUsize> = Default::default();
                let par_releve: std::sync::Arc<std::sync::atomic::AtomicUsize> = Default::default();
                let (par_evenement_f, par_releve_f) = (par_evenement.clone(), par_releve.clone());
                let fil = std::thread::Builder::new()
                    .name("vue-en-fond".into())
                    .spawn(move || {
                        #[cfg(test)]
                        if let Some(p) = hote.porte_d_ecriture.lock().unwrap_or_else(|e| e.into_inner()).clone() {
                            p.attendre();
                        }
                        // **The kernel's watch first** (c7, 22 November 2026): posed before the first writing, so that a write
                        // in the worktree the moment the view is said written makes an event; posed after, such a write was
                        // only caught by the slow poll, 30 s later.
                        let sonnette = arret_f.clone();
                        let reel_m = reel_f.clone();
                        let _observateur = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
                            let Ok(ev) = res else { return };
                            // Only a change of the tree: a read (an access, an open, a close without writing) is not one —
                            // the signature and the layer's writing read the worktree, and would wake the thread again.
                            use notify::EventKind;
                            match ev.kind {
                                EventKind::Create(_) | EventKind::Remove(_) => {}
                                EventKind::Modify(notify::event::ModifyKind::Metadata(notify::event::MetadataKind::AccessTime)) => return,
                                EventKind::Modify(_) => {}
                                EventKind::Access(notify::event::AccessKind::Close(notify::event::AccessMode::Write)) => {}
                                _ => return,
                            }
                            // Git's own bookkeeping is not a change of the tree.
                            if ev.paths.iter().all(|p| p.strip_prefix(&reel_m).is_ok_and(|r| r.starts_with(".git"))) {
                                return;
                            }
                            let (etat, cv) = &*sonnette;
                            etat.lock().unwrap_or_else(|e| e.into_inner()).sonne = true;
                            cv.notify_all();
                        })
                        .and_then(|mut w| {
                            use notify::Watcher;
                            w.watch(&reel_f, notify::RecursiveMode::Recursive).map(|_| w)
                        })
                        .map_err(|e| eprintln!("[démon] la vue {couche_f} : pas d'événements du noyau ({e}) ; elle se relit toutes les 30 s"))
                        .ok();
                        // The worktree's signature before the first writing: a change made during it is written next.
                        let mut ecrite = worktree_signature(&reel_f);
                        if let Err(e) = ecrire(&hote) {
                            // The layer could not be written: said in the state, and the session reads the backend again.
                            let _ = hote.noter_l_ouverture(&claude_f, &nom_f, &json!({ "name": nom_f, "layer_refused": e }));
                            if hote.session_default_view(&session_f) == Some(json!({ "layer": couche_f })) {
                                let _ = hote.set_session_view(&session_f, None);
                            }
                            hote.vues_en_ecriture.lock().unwrap_or_else(|e| e.into_inner()).remove(&couche_f);
                            return;
                        }
                        hote.vues_en_ecriture.lock().unwrap_or_else(|e| e.into_inner()).remove(&couche_f);
                        #[cfg(test)]
                        if let Some(p) = hote.watch_window_gate.lock().unwrap_or_else(|e| e.into_inner()).clone() {
                            p.attendre();
                        }
                        // **Then the view follows its worktree** (Lucie, 21 November 2026, 12 h 28): the kernel's events on
                        // the worktree (inotify, not the backend's files bus) wake the thread; it waits 150 ms of quiet, then
                        // a change of the worktree's signature (its HEAD, its status, the time and size of each changed file)
                        // rewrites the layer's gap from the fork, deletions included. A slow poll every 30 s stands in when the
                        // kernel's events are missing. Measured on a rag3db worktree (about 9 500 tracked files): one signature
                        // costs 16 to 25 ms at luciepc, about 50 ms at the tablet — too much each second for each open view.
                        // The host is held weakly: a host that goes stops it; close_view stops it before the worktree goes.
                        let faible = std::sync::Arc::downgrade(&hote);
                        drop(hote);
                        let mut dit: Option<String> = None;
                        loop {
                            // Whether this turn was woken by a kernel event (the bell) or by the slow poll.
                            let sonne;
                            {
                                let (etat, cv) = &*arret_f;
                                let mut g = etat.lock().unwrap_or_else(|e| e.into_inner());
                                if !g.sonne && !g.arret {
                                    g = cv.wait_timeout(g, std::time::Duration::from_secs(30)).unwrap_or_else(|e| e.into_inner()).0;
                                }
                                if g.arret {
                                    return;
                                }
                                sonne = g.sonne;
                                g.sonne = false;
                            }
                            // 150 ms of quiet: an editor's burst of writes is one change.
                            std::thread::sleep(std::time::Duration::from_millis(150));
                            arret_f.0.lock().unwrap_or_else(|e| e.into_inner()).sonne = false;
                            let Some(hote) = faible.upgrade() else { return };
                            if !reel_f.is_dir() {
                                return;
                            }
                            tours_f.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let signature = worktree_signature(&reel_f);
                            if signature == ecrite {
                                continue;
                            }
                            match ecrire(&hote) {
                                Ok(()) => {
                                    ecrite = signature;
                                    dit = None;
                                    if sonne { &par_evenement_f } else { &par_releve_f }.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                }
                                Err(e) => {
                                    if dit.as_deref() != Some(e.as_str()) {
                                        eprintln!("[démon] la vue {couche_f} ne suit pas son worktree : {e}");
                                        dit = Some(e);
                                    }
                                }
                            }
                        }
                    })
                    .map_err(|e| format!("le fil d'écriture de la vue : {e}"))?;
                self.view_followers.lock().unwrap_or_else(|e| e.into_inner()).insert(couche.clone(), ViewFollower { stop: arret, thread: Some(fil), turns: tours, rewrites_by_event: par_evenement, rewrites_by_poll: par_releve });
                Ok(true)
            })();
            // Without the code feature, no layer of code: the worktree is opened all the same.
            #[cfg(not(feature = "code"))]
            let indexee: Result<bool, String> = Err(format!("la couche de travail de {} demande la feature « code » de rag3weaver", reel.display()));
            let mut ouverte = json!({ "name": nom, "path": chemin, "branch": branche, "target": target, "from": base, "fork": base_commit, "manifest": manifest });
            match &indexee {
                Ok(en_fond) => {
                    ouverte["layer"] = json!(couche);
                    ouverte["indexing"] = json!(*en_fond);
                }
                Err(e) => ouverte["layer_refused"] = json!(e),
            }
            self.noter_l_ouverture(&claude, &nom, &ouverte)?;
            if indexee.is_ok() {
                self.set_session_view(&s.id, Some(json!({ "layer": couche })))?;
            }
            let mut r = ouverte;
            r["ok"] = json!(true);
            Ok(r)
        });
        r.unwrap_or_else(|e| op_response(Err(e)))
    }

    /// The machine and the way to the landings (the witnesses give theirs).
    pub fn set_atterrissages(&self, poste: &str, voie: VoieDesAtterrissages) {
        *self.atterrissages.lock().unwrap_or_else(|e| e.into_inner()) = Some((poste.to_string(), voie));
    }

    /// **Close the views of the landed lots** (page 03 of 20 November 2026, O4): the landings of this machine (the 6th
    /// column of `landed.tsv`, `<machine>:<view>`), read by the way the configuration declares; each view the host opened
    /// and whose head stands at the lot's landed head (its 2nd column) or behind it is closed by its name, its
    /// generations purged (master holds its content). Gives the views closed, those kept (their head moved on: a
    /// worktree kept for the next lot) and those refused, with why.
    pub fn fermer_les_vues_atterries(&self) -> Value {
        let (poste, voie) = match self.atterrissages.lock().unwrap_or_else(|e| e.into_inner()).clone().map(Ok).unwrap_or_else(atterrissages_declares) {
            Ok(x) => x,
            Err(e) => return json!({ "ok": false, "error": e }),
        };
        let texte = match lire_les_atterrissages(&voie) {
            Ok(t) => t,
            Err(e) => return json!({ "ok": false, "error": e }),
        };
        let (mut fermees, mut refusees, mut gardees) = (Vec::new(), Vec::new(), Vec::new());
        for ligne in texte.lines() {
            let colonnes: Vec<&str> = ligne.split('\t').collect();
            let (Some(tete_deposee), Some(vue)) = (colonnes.get(1), colonnes.get(5)) else { continue };
            let Some((p, nom)) = vue.split_once(':') else { continue };
            if p != poste {
                continue;
            }
            // The Claude Code session that opened it: its state notes the view.
            let Some((claude, chemin)) = self.qui_a_ouvert(nom) else { continue };
            // **Its head at the landed head, or behind it** (c7, 20 November): a worktree kept for the next lot in a pile
            // has moved on, and is kept.
            if let Err(pourquoi) = tete_atterrie(&chemin, tete_deposee) {
                gardees.push(json!({ "name": nom, "why": pourquoi }));
                continue;
            }
            match self.fermer(&claude, None, nom, true) {
                Ok(_) => fermees.push(json!(nom)),
                Err(e) => refusees.push(json!({ "name": nom, "error": e })),
            }
        }
        json!({ "ok": true, "closed": fermees, "refused": refusees, "kept": gardees })
    }

    /// The Claude Code session whose state notes the view `nom` as opened, and the view's path, if any.
    fn qui_a_ouvert(&self, nom: &str) -> Option<(String, std::path::PathBuf)> {
        std::fs::read_dir(self.vues_dir()).ok()?.flatten().find_map(|e| {
            let p = e.path();
            let etat: Value = serde_json::from_str(&std::fs::read_to_string(&p).ok()?).ok()?;
            let chemin = etat["ouvertes"].get(nom).filter(|v| !v.is_null())?["path"].as_str()?.to_string();
            Some((p.file_stem()?.to_string_lossy().to_string(), chemin.into()))
        })
    }

    /// **The pulled closing, in the background** (O4): every `every`, the views of this machine's landed lots close.
    /// Only the host's service starts it, and only when `~/.config/rag3weaver/atterrissages.json` declares the way.
    pub fn demarrer_la_fermeture_tiree(self: &Arc<Self>, every: std::time::Duration) {
        if cfg!(test) || atterrissages_declares().is_err() {
            return;
        }
        let hote = Arc::downgrade(self);
        let _ = std::thread::Builder::new().name("fermeture-tiree".into()).spawn(move || loop {
            std::thread::sleep(every);
            let Some(h) = hote.upgrade() else { return };
            let r = h.fermer_les_vues_atterries();
            for refus in r["refused"].as_array().into_iter().flatten() {
                eprintln!("[vues] la vue atterrie « {} » ne se ferme pas : {}", refus["name"].as_str().unwrap_or("?"), refus["error"].as_str().unwrap_or("?"));
            }
            for g in r["kept"].as_array().into_iter().flatten() {
                eprintln!("[vues] la vue atterrie « {} » est gardée : {}", g["name"].as_str().unwrap_or("?"), g["why"].as_str().unwrap_or("?"));
            }
            for nom in r["closed"].as_array().into_iter().flatten() {
                eprintln!("[vues] vue atterrie fermée : {}", nom.as_str().unwrap_or("?"));
            }
        });
    }

    /// **`close_view <name>`** (page 03 of 20 November 2026, O3): a view the host opened for this session is forgotten,
    /// its worktree and its target removed. Refused, saying why: a view the host did not open for the session (Lucie's
    /// tree among them), a dirty tree (submodule included), commits no remote branch holds, a process working in it.
    pub fn close_view(&self, session: Option<&str>, manifest: &Path, name: &str, purge: bool) -> Value {
        let r = self.check_session(session).and_then(|s| {
            let claude = s.claude_session.clone().ok_or("close_view : la session Claude Code qui appelle n'est pas connue (son sessionId)")?;
            self.fermer(&claude, Some(manifest), name, purge)
        });
        r.unwrap_or_else(|e| op_response(Err(e)))
    }

    /// **Close a view the host opened for a Claude Code session** (`close_view`, and the landings): the guards, then the
    /// worktree and its target removed, the layer ended (or purged), the view forgotten. `manifest`: the backend of the
    /// layer; `None` takes the one noted at the opening.
    fn fermer(&self, claude: &str, manifest: Option<&Path>, name: &str, purge: bool) -> Result<Value, String> {
        {
            let fichier = self.fichier_de_vue(claude).ok_or_else(|| format!("session Claude Code illisible : « {claude} »"))?;
            let mut etat: Value = std::fs::read_to_string(&fichier).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({}));
            // 1. A view the host opened for this session, and no other (Lucie's tree among them).
            let ouverte = etat["ouvertes"].get(name).cloned().filter(|v| !v.is_null()).ok_or_else(|| {
                format!("close_view : la vue « {name} » n'est pas ouverte par l'hôte pour cette session ; une vue ouverte ailleurs se ferme au mot de Lucie")
            })?;
            let chemin = std::path::PathBuf::from(ouverte["path"].as_str().ok_or("close_view : la vue notée n'a pas de chemin")?);
            let reel = chemin.canonicalize().unwrap_or_else(|_| chemin.clone());
            // The thread that makes the view follow its worktree stops first: it writes no more in a layer being ended.
            #[cfg(feature = "code")]
            {
                let couche_suivie = ouverte["layer"].as_str().map(str::to_string).unwrap_or_else(|| format!("worktree:{}", reel.display()));
                if let Some(suiveur) = self.view_followers.lock().unwrap_or_else(|e| e.into_inner()).remove(&couche_suivie) {
                    suiveur.stop();
                }
            }
            let git = |dans: &Path, args: &[&str]| -> Result<String, String> {
                let o = std::process::Command::new("git").arg("-C").arg(dans).args(args).output().map_err(|e| format!("git : {e}"))?;
                if o.status.success() {
                    Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
                } else {
                    Err(format!("git {} : {}", args.join(" "), String::from_utf8_lossy(&o.stderr).trim()))
                }
            };
            if reel.exists() {
                // 2. A dirty tree, submodule included: nothing local is lost.
                let sale = git(&reel, &["status", "--porcelain", "--ignore-submodules=none"])?;
                if !sale.is_empty() {
                    return Err(format!("close_view : {} est sale ({} chemins) ; l'arbre reste", reel.display(), sale.lines().count()));
                }
                // 3. Commits since the fork that no remote branch holds.
                let fourche = ouverte["fork"].as_str().unwrap_or("HEAD");
                let seuls = git(&reel, &["rev-list", "--count", &format!("{fourche}..HEAD"), "--not", "--remotes"])?;
                if seuls != "0" {
                    return Err(format!("close_view : {} a {seuls} commit(s) non poussé(s) ; l'arbre reste", reel.display()));
                }
                // 4. A process working in it.
                let dedans = std::fs::read_dir("/proc")
                    .map(|d| d.flatten().filter(|e| std::fs::read_link(e.path().join("cwd")).is_ok_and(|c| c.starts_with(&reel))).count())
                    .unwrap_or(0);
                if dedans > 0 {
                    return Err(format!("close_view : {dedans} processus travaille(nt) dans {} ; l'arbre reste", reel.display()));
                }
                let commun = git(&reel, &["rev-parse", "--path-format=absolute", "--git-common-dir"])?;
                let depot = Path::new(&commun).parent().ok_or("close_view : dépôt introuvable")?.to_path_buf();
                git(&depot, &["worktree", "remove", "--force", &reel.to_string_lossy()])?;
                git(&depot, &["worktree", "prune"])?;
                // 5. Its local branch (tty's scenario 1, point 5): nothing on it that no remote holds — the guard above
                // said so for the tree, and it is checked again on the branch itself before `-D`.
                if let Some(branche) = ouverte["branch"].as_str().filter(|b| !b.is_empty()) {
                    let existe = git(&depot, &["rev-parse", "--verify", "-q", &format!("refs/heads/{branche}")]).is_ok();
                    if existe {
                        let seuls = git(&depot, &["rev-list", "--count", &format!("{fourche}..refs/heads/{branche}"), "--not", "--remotes"])?;
                        if seuls == "0" {
                            git(&depot, &["branch", "-D", branche])?;
                        } else {
                            eprintln!("[démon] close_view : la branche « {branche} » a {seuls} commit(s) qu'aucune branche distante ne tient ; elle reste");
                        }
                    }
                }
            }
            // Its target, only under a target folder of the build cache.
            if let Some(t) = ouverte["target"].as_str().map(std::path::PathBuf::from) {
                if t.components().any(|c| c.as_os_str().to_string_lossy().starts_with("target-")) && t.exists() {
                    std::fs::remove_dir_all(&t).map_err(|e| format!("close_view : le target {} : {e}", t.display()))?;
                }
            }
            // Closed by hand, not landed: the layer ends, its generations stay; landed or purged: they go.
            let couche = ouverte["layer"].as_str().map(str::to_string).unwrap_or_else(|| format!("worktree:{}", reel.display()));
            let manifeste = manifest.map(Path::to_path_buf).or_else(|| ouverte["manifest"].as_str().map(std::path::PathBuf::from));
            #[cfg(feature = "code")]
            if let Some(hosted) = manifeste.as_deref().and_then(|m| self.hosted(m).ok()) {
                let _ = self.with_backend(&hosted, |b| -> Result<bool, String> {
                    let prepared = b.prepared();
                    let racine = prepared.workspace_root().ok_or("pas de racine de travail")?;
                    let repo = crate::suivies::repo_id(&racine, prepared.manifest.tracked.as_ref())?.ok_or("pas d'id de dépôt")?;
                    let cat = b.catalog.lock().map_err(|_| "catalogue empoisonné".to_string())?;
                    let fin = if purge { crate::suivies::purge_layer(&cat, &repo, &couche) } else { crate::suivies::end_layer(&cat, &repo, &couche) };
                    // The fork's layer, once no other open view shares it (tty's scenario 1, point 5): it goes as the
                    // view's does, ended or purged.
                    if let Some(fourche) = ouverte["fork"].as_str().filter(|f| !f.is_empty()) {
                        if !self.fourche_partagee(fourche, claude, name) {
                            let nom = format!("fourche:{fourche}");
                            let _ = if purge { crate::suivies::purge_layer(&cat, &repo, &nom) } else { crate::suivies::end_layer(&cat, &repo, &nom) };
                        }
                    }
                    fin
                });
            }
            #[cfg(not(feature = "code"))]
            let _ = (&manifeste, purge);
            // Forgotten: the state, and every session that read it reads the backend again.
            if let Some(m) = etat["ouvertes"].as_object_mut() {
                m.remove(name);
            }
            if etat["active"] == json!({ "layer": couche }) {
                etat["active"] = Value::Null;
            }
            ecrire_par_renommage(&fichier, &etat)?;
            let lisaient: Vec<String> = self
                .sessions
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .values()
                .filter(|o| o.default_view == Some(json!({ "layer": couche })))
                .map(|o| o.id.clone())
                .collect();
            for id in lisaient {
                let _ = self.set_session_view(&id, None);
            }
            Ok(json!({ "ok": true, "closed": name, "layer": couche, "purged": purge }))
        }
    }

    /// Whether a view the host opened, other than `name` of the Claude Code session `claude`, comes from the fork `fourche`
    /// (every session's kept state is read): the fork's layer is shared while one does.
    #[cfg(feature = "code")]
    fn fourche_partagee(&self, fourche: &str, claude: &str, name: &str) -> bool {
        std::fs::read_dir(self.vues_dir()).into_iter().flatten().flatten().any(|e| {
            let session = e.path().file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let etat: Value = std::fs::read_to_string(e.path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({}));
            etat["ouvertes"]
                .as_object()
                .into_iter()
                .flatten()
                .any(|(nom, o)| !(session == claude && nom == name) && o["fork"].as_str() == Some(fourche))
        })
    }

    /// **Index on demand a folder attached without an index** (archi's page « un agent qui part neutre », arbre's part 2):
    /// its watches put back, its backend reopened, its first index launched.
    #[cfg(feature = "code")]
    pub fn index_folder(&self, chemin: &Path) -> Result<Value, String> {
        let dossier = chemin.canonicalize().map_err(|e| format!("indexer {} : {e}", chemin.display()))?;
        let racines = self.racines_de_code()?;
        let nom = crate::code_tree::name_of_tree(&dossier)?;
        let manifeste = racines.manifest(&nom);
        if !manifeste.is_file() {
            return Err(format!("indexer {} : ce dossier n'est pas attaché ; ouvrez-le d'abord (POST /dossiers/ouvrir)", dossier.display()));
        }
        let manifeste = manifeste.canonicalize().unwrap_or(manifeste);
        // Its watches back first; an open backend is closed so that it reopens with them.
        let etait_sans_index = worktrees::restore_watches(&manifeste)?;
        if etait_sans_index {
            if let Some(h) = self.hosted_existing(&manifeste) {
                let mut slot = h.backend.write().unwrap_or_else(|p| p.into_inner());
                self.close_slot(&h, &mut slot)?;
            }
        }
        let h = self.hosted(&manifeste)?;
        self.with_backend(&h, |_| ())?;
        let index = worktrees::lancer_l_index(self, &h, &manifeste);
        self.publier_l_etat_de_l_hote();
        Ok(json!({ "path": dossier, "manifest": manifeste, "was_without_index": etait_sans_index, "index": index }))
    }

    /// **Say no to the index of a folder** (archi's page « un agent qui part neutre »): the refusal is kept beside the
    /// folder's state, and the next opening no longer offers it.
    #[cfg(feature = "code")]
    pub fn decline_index(&self, chemin: &Path) -> Result<Value, String> {
        let dossier = chemin.canonicalize().map_err(|e| format!("{} : {e}", chemin.display()))?;
        let manifeste = self.racines_de_code()?.manifest(&crate::code_tree::name_of_tree(&dossier)?);
        if !manifeste.is_file() {
            return Err(format!("{} n'est pas attaché : il n'y a rien à refuser", dossier.display()));
        }
        worktrees::note_decline(&manifeste)?;
        Ok(json!({ "path": dossier, "index_offer": false, "index_offer_why": "refusé" }))
    }

    /// Whether the index of an opened folder is offered, and why (`index_offer` and `index_offer_why`): never for a
    /// folder with its index or one whose offer was refused; else by the markers the atelier declares.
    #[cfg(feature = "code")]
    fn index_offer_for(&self, atelier: &Arc<Hosted>, dossier: &Path) -> (bool, String) {
        let Ok(racines) = self.racines_de_code() else { return (false, "les racines de code sont illisibles".into()) };
        let Ok(nom) = crate::code_tree::name_of_tree(dossier) else { return (false, "le dossier n'a pas de nom d'arbre".into()) };
        let manifeste = racines.manifest(&nom);
        let Some(note) = worktrees::no_index_note(&manifeste) else { return (false, "ce dossier a déjà son index".into()) };
        if let Some(quand) = note["refused_ms"].as_u64() {
            return (false, format!("refusé le {}", rangement::iso_utc(quand)));
        }
        let offre = self.with_backend(atelier, |b| b.prepared().manifest.index_offer.clone()).ok().flatten();
        let Some(offre) = offre else { return (false, "l'atelier ne déclare pas index_offer".into()) };
        match offre.markers.iter().find(|m| dossier.join(m).exists()) {
            Some(m) => (true, format!("un projet de code ou de docs : {m}")),
            None => (false, "aucun marqueur d'un projet de code ou de docs".into()),
        }
    }

    /// **Open a folder** (Lucie's first step in the IDE, 21 November 2026; recherche makes `/ide/ouvrir`): a folder given
    /// by its path is attached to the atelier, and appears among the trees of this machine. A folder that does not
    /// exist, or an empty one, is created and gets `git init` (never a push); a folder with files that is not a git
    /// repository opens as it is (Lucie, 21 November 2026). Refused, saying why: Lucie's tree, sairen, another session's
    /// folder.
    pub fn ouvrir_un_dossier(&self, session: Option<&str>, chemin: &Path) -> Value {
        // **`~` is the user's home** (Lucie, 22 November 2026: a field made for a human): `~` and `~/…` unfold
        // towards the parent of the space of the worktrees (`~/git_workspaces`).
        let maison = self.espace_et_table().0.parent().map(Path::to_path_buf).unwrap_or_default();
        let deplie = deplier_le_tilde(chemin, &maison);
        let chemin = deplie.as_path();
        let r = self.check_session(session).and_then(|s| {
            if !chemin.is_absolute() {
                return Err(format!(
                    "ouvrir {} : un chemin absolu ou sous ~ est attendu, par exemple ~/{} ou {}",
                    chemin.display(),
                    chemin.display(),
                    maison.join(chemin).display()
                ));
            }
            let qui = s.claude_name.clone();
            let (espace, table) = self.espace_et_table();
            let dossiers = lire_la_table_des_dossiers(&table)?;
            let lettre = normaliser(chemin);
            let refus = |regle: &str| format!("ouvrir {} : refusé — {regle}", lettre.display());
            // The guards judge the path by the letter, and by the disk when it exists (a link into a guarded folder).
            for p in [Some(lettre.clone()), lettre.canonicalize().ok()].into_iter().flatten() {
                let lucie = espace.join("rag3db");
                if p.starts_with(&lucie) {
                    return Err(refus(&format!("c'est l'arbre de Lucie ({}) : l'hôte n'y ouvre rien", lucie.display())));
                }
                let premier = p.strip_prefix(&espace).ok().and_then(|r| r.components().next()).map(|c| c.as_os_str().to_string_lossy().to_string());
                if let Some(d) = premier {
                    if d.starts_with("sairen") {
                        return Err(refus("c'est sairen : l'hôte n'y ouvre rien"));
                    }
                    if let Some(autre) = dossiers.get(&d).and_then(Value::as_str).filter(|_| d != "_") {
                        if Some(autre) != qui.as_deref() {
                            return Err(refus(&format!("le dossier « {d} » est à la session « {autre} »")));
                        }
                    }
                }
            }
            let git = |dans: &Path, args: &[&str]| -> Result<String, String> {
                let o = std::process::Command::new("git").arg("-C").arg(dans).args(args).output().map_err(|e| format!("git : {e}"))?;
                if o.status.success() {
                    Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
                } else {
                    Err(format!("git {} : {}", args.join(" "), String::from_utf8_lossy(&o.stderr).trim()))
                }
            };
            // A new folder, or an empty one, is created and gets git init (never a remote, never a push), and a first
            // empty commit by rag3weaver's identity (archi for tty's path B, 22 November 2026): a task starts from a
            // commit, and was refused in a repository without one. Never the machine's git config.
            let premier_commit = |dans: &Path| -> Result<String, String> {
                git(dans, &["-c", "user.name=rag3weaver", "-c", "user.email=rag3weaver@localhost", "commit", "-q", "--allow-empty", "-m", "premier commit par rag3weaver (dossier neuf)"])
            };
            let mut cree = false;
            if !lettre.exists() {
                std::fs::create_dir_all(&lettre).map_err(|e| format!("{} : {e}", lettre.display()))?;
                git(&lettre, &["init", "-q"])?;
                cree = true;
            } else if git(&lettre, &["rev-parse", "--is-inside-work-tree"]).is_err() {
                // **A folder with files that is not a git repository opens as it is** (Lucie, 21 November 2026,
                // 9 h 5x): no git init, no index; the access to its root is the gate's to decide. An empty one is a new
                // project, and gets git init.
                let vide = std::fs::read_dir(&lettre).map_err(|e| format!("{} : {e}", lettre.display()))?.next().is_none();
                if vide {
                    git(&lettre, &["init", "-q"])?;
                    cree = true;
                }
            }
            let est_git = git(&lettre, &["rev-parse", "--is-inside-work-tree"]).is_ok();
            // A repository without a commit (made here, or a git init left as it was) gets its first empty commit, and
            // the answer says it in one line (c7, 23 November 2026).
            let first_commit = if est_git && git(&lettre, &["rev-parse", "--verify", "-q", "HEAD"]).is_err() {
                premier_commit(&lettre)?;
                Some(format!(
                    "{} : premier commit vide fait par rag3weaver <rag3weaver@localhost> (un dépôt sans commit n'ouvre pas de tâche)",
                    lettre.display()
                ))
            } else {
                None
            };
            // **A folder the host created is a new project** (23 Nov 2026): marked in its git folder, out of the tree,
            // so that its first landing of code indexes it without anyone asking.
            if cree {
                if let Ok(p) = git(&lettre, &["rev-parse", "--git-path", NEW_PROJECT_MARK]) {
                    let _ = std::fs::write(lettre.join(p), "");
                }
            }
            // The atelier: a hosted one, else the one the service poses.
            let atelier = self
                .backends
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .keys()
                .find(|m| m.ends_with("backends/atelier/backend.json"))
                .cloned()
                .or_else(|| {
                    self.racines_de_code().ok().map(|r| r.config.join("atelier/templates/backends/atelier/backend.json")).filter(|m| m.is_file())
                });
            // **Absent, the host poses it** (21 November 2026: Lucie's first step in the IDE stopped on « l'atelier
            // n'est pas posé »), as `rag3weaver-backend atelier` does, its root the space of worktrees.
            let atelier = match atelier {
                Some(m) => m,
                None => {
                    let racines = self.racines_de_code()?;
                    let (espace, _) = self.espace_et_table();
                    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
                    let (manifeste, _, racine) = crate::code_tree::poser_l_atelier(&racines, &espace, home.as_deref())
                        .map_err(|e| format!("ouvrir un dossier : l'hôte n'a pas pu poser de quoi attacher des dépôts : {e}"))?;
                    eprintln!(
                        "[démon] dossier ouvert sur un poste neuf : de quoi attacher des dépôts est posé, {} (racine {})",
                        manifeste.display(),
                        racine.map(|r| r.display().to_string()).unwrap_or_else(|| "non posée".into())
                    );
                    manifeste
                }
            };
            let hosted = self.hosted(&atelier)?;
            self.with_backend(&hosted, |_| ())?;
            // **Attached without an index** (archi's page « un agent qui part neutre »): the folder is served by the
            // standard file tools; its index is an offer, made on demand.
            #[cfg(feature = "code")]
            let dit = {
                let soi = self.soi.get().cloned().ok_or("ouvrir un dossier : l'hôte ne se connaît pas encore (se_connaitre)")?;
                worktrees::HoteDesWorktrees { hote: soi, backend: hosted.id.clone() }.attach_with(&lettre, false)?.text
            };
            // Without the code feature, no index exists: the atelier's tool attaches.
            #[cfg(not(feature = "code"))]
            let dit = self.with_backend(&hosted, |b| b.call("attach_worktree", json!({ "path": lettre })))??["result"].to_string();
            #[cfg(feature = "code")]
            let (offre, pourquoi) = self.index_offer_for(&hosted, &lettre.canonicalize().unwrap_or_else(|_| lettre.clone()));
            #[cfg(not(feature = "code"))]
            let (offre, pourquoi) = (false, "sans la feature code, aucun index".to_string());
            Ok(json!({ "ok": true, "path": lettre, "created": cree, "git": est_git, "first_commit": first_commit, "attached": dit, "indexed": false, "index_offer": offre, "index_offer_why": pourquoi }))
        });
        r.unwrap_or_else(|e| op_response(Err(e)))
    }

    fn espace_et_table(&self) -> (std::path::PathBuf, std::path::PathBuf) {
        if let Some(x) = self.espace.lock().unwrap_or_else(|p| p.into_inner()).clone() {
            return x;
        }
        let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
        (home.join("git_workspaces"), home.join(".config/rag3weaver/dossiers-des-sessions.json"))
    }

    /// Notes a view opened by the host for a Claude Code session, beside its active one.
    fn noter_l_ouverture(&self, claude: &str, nom: &str, ouverte: &Value) -> Result<(), String> {
        let chemin = self.fichier_de_vue(claude).ok_or_else(|| format!("session Claude Code illisible : « {claude} »"))?;
        let mut etat: Value = std::fs::read_to_string(&chemin).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({}));
        etat["ouvertes"][nom] = ouverte.clone();
        ecrire_par_renommage(&chemin, &etat)
    }

    /// The signatures computed by the thread that makes the view of `layer` follow its worktree, since its first writing
    /// (`None` for a view that does not follow): the witness of a view at rest that costs nothing.
    #[cfg(feature = "code")]
    pub fn view_follower_turns(&self, layer: &str) -> Option<usize> {
        self.view_followers.lock().unwrap_or_else(|e| e.into_inner()).get(layer).map(|f| f.turns.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// The rewrites of the view's layer by the thread that makes it follow its worktree: `(by a kernel event, by the
    /// slow poll)`, `None` for a view that does not follow. The witness that a write is followed by the kernel's events,
    /// without a bound in time that a loaded machine breaks.
    #[cfg(feature = "code")]
    pub fn view_follower_rewrites(&self, layer: &str) -> Option<(usize, usize)> {
        use std::sync::atomic::Ordering::Relaxed;
        self.view_followers.lock().unwrap_or_else(|e| e.into_inner()).get(layer).map(|f| (f.rewrites_by_event.load(Relaxed), f.rewrites_by_poll.load(Relaxed)))
    }

    /// The view by default of a session, `None` without one.
    pub fn session_default_view(&self, session: &str) -> Option<Value> {
        self.sessions.lock().unwrap_or_else(|p| p.into_inner()).get(session).and_then(|s| s.default_view.clone())
    }

    fn vues_dir(&self) -> std::path::PathBuf {
        if let Some(d) = self.vues_dir.lock().unwrap_or_else(|p| p.into_inner()).clone() {
            return d;
        }
        let etat = std::env::var_os("XDG_STATE_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".local/state")))
            .unwrap_or_else(std::env::temp_dir);
        etat.join("rag3weaver/vues")
    }

    /// The file of a Claude Code session's view; `None` for an id that is not a plain name (never a path).
    fn fichier_de_vue(&self, claude: &str) -> Option<std::path::PathBuf> {
        let sain = !claude.is_empty() && claude.len() <= 128 && claude.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        sain.then(|| self.vues_dir().join(format!("{claude}.json")))
    }

    fn vue_gardee(&self, claude: &str) -> Option<Value> {
        let texte = std::fs::read_to_string(self.fichier_de_vue(claude)?).ok()?;
        serde_json::from_str::<Value>(&texte).ok()?.get("active").cloned().filter(|v| !v.is_null())
    }

    fn garder_la_vue(&self, claude: &str, view: Option<&Value>) -> Result<(), String> {
        let Some(chemin) = self.fichier_de_vue(claude) else { return Err(format!("session Claude Code illisible : « {claude} »")) };
        // The views the host opened stay noted beside the active one.
        let mut etat: Value = std::fs::read_to_string(&chemin).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({}));
        etat["active"] = view.cloned().unwrap_or(Value::Null);
        etat["at_ms"] = json!(crate::catalog::retard::now_ms());
        ecrire_par_renommage(&chemin, &etat)
    }

    /// The name a view value is known by: its layer, or `worktree:<path>`.
    fn nom_de_vue(v: &Value) -> String {
        v["layer"].as_str().map(str::to_string).or_else(|| v["worktree"].as_str().map(|w| format!("worktree:{w}"))).unwrap_or_default()
    }

    /// **The views the host opened for a session, by the name `open_view` gave** (tty's scenario 1, its point 2):
    /// `(name, layer)`, the layer being `worktree:<real path>`. Empty for a session without a Claude Code id.
    fn vues_ouvertes_de(&self, claude: Option<&str>) -> Vec<(String, String)> {
        let Some(chemin) = claude.and_then(|c| self.fichier_de_vue(c)) else { return Vec::new() };
        let etat: Value = std::fs::read_to_string(&chemin).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({}));
        etat["ouvertes"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(nom, o)| {
                let couche = o["layer"].as_str().map(str::to_string).or_else(|| {
                    let p = std::path::Path::new(o["path"].as_str()?).canonicalize().ok()?;
                    Some(format!("worktree:{}", p.display()))
                })?;
                Some((nom.clone(), couche))
            })
            .collect()
    }

    /// The name a session knows a layer by: the name `open_view` gave it, else the layer's own.
    fn nom_pour_la_session(ouvertes: &[(String, String)], couche: &str) -> String {
        ouvertes.iter().find(|(_, c)| c == couche).map(|(n, _)| n.clone()).unwrap_or_else(|| couche.to_string())
    }

    /// **The worktree a session writes in** (tty's scenario 1, 21 November 2026, its point 1): its active view, when it
    /// is a view the host opened for this Claude Code session (`open_view`) — never a worktree named by hand, never the
    /// main tree. Guards: the worktree still exists and is still on the branch `open_view` gave it; otherwise the call
    /// is refused, saying why. `None` without such a view: the call writes as before (the main tree, refused to the agent
    /// under `task_writes`).
    /// The worktree the session writes in, and the cargo target `open_view` noted for that view (`None` for a view noted
    /// before the target was).
    fn vue_en_ecriture_de(&self, s: &Session) -> Result<Option<(std::path::PathBuf, Option<std::path::PathBuf>)>, String> {
        let Some(couche) = s.default_view.as_ref().map(Self::nom_de_vue) else { return Ok(None) };
        let Some(racine) = couche.strip_prefix("worktree:").map(std::path::PathBuf::from) else { return Ok(None) };
        let Some(fichier) = s.claude_session.as_deref().and_then(|c| self.fichier_de_vue(c)) else { return Ok(None) };
        let etat: Value = std::fs::read_to_string(&fichier).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({}));
        let ouverte = etat["ouvertes"].as_object().into_iter().flatten().map(|(_, o)| o).find(|o| {
            o["layer"].as_str() == Some(couche.as_str())
                || o["path"].as_str().and_then(|p| std::path::Path::new(p).canonicalize().ok()).is_some_and(|p| p == racine)
        });
        let Some(ouverte) = ouverte else { return Ok(None) };
        if !racine.is_dir() {
            return Err(format!("la vue « {} » n'a plus son worktree ({}) : rouvrez-la (open_view)", ouverte["name"].as_str().unwrap_or_default(), racine.display()));
        }
        let attendue = ouverte["branch"].as_str().unwrap_or_default();
        let branche = std::process::Command::new("git")
            .arg("-C")
            .arg(&racine)
            .args(["symbolic-ref", "--short", "-q", "HEAD"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        if attendue.is_empty() || branche != attendue {
            return Err(format!(
                "la vue « {} » n'est plus sur sa branche « {attendue} » (son worktree est sur « {} ») : l'agent n'y écrit pas",
                ouverte["name"].as_str().unwrap_or_default(),
                if branche.is_empty() { "une tête détachée" } else { branche.as_str() }
            ));
        }
        let cible = ouverte["target"].as_str().filter(|t| !t.is_empty()).map(std::path::PathBuf::from);
        Ok(Some((racine, cible)))
    }

    fn noms_des_vues(&self, manifest: &Path) -> Result<Vec<String>, String> {
        let hosted = self.hosted(manifest)?;
        self.with_backend(&hosted, |b| b.view_names())?
    }

    /// **`views`**: the views a session can read on a backend (`backend`, then the live layers by their name), and the
    /// active one with its source (« session », or « défaut »).
    pub fn views(&self, session: Option<&str>, manifest: &Path) -> Value {
        let r = self.check_session(session).and_then(|s| {
            let ouvertes = self.vues_ouvertes_de(s.claude_session.as_deref());
            let noms: Vec<String> = self.noms_des_vues(manifest)?.iter().map(|n| Self::nom_pour_la_session(&ouvertes, n)).collect();
            let active = match &s.default_view {
                Some(v) => json!({ "name": Self::nom_pour_la_session(&ouvertes, &Self::nom_de_vue(v)), "source": "session" }),
                None => json!({ "name": crate::generations::COUCHE_DU_BACKEND, "source": "défaut" }),
            };
            Ok(json!({ "ok": true, "views": noms.iter().map(|n| json!({ "name": n })).collect::<Vec<_>>(), "active": active }))
        });
        r.unwrap_or_else(|e| op_response(Err(e)))
    }

    /// **`use_view <name>`**: the view `name` becomes the active one of the session (and of every thin client of the same
    /// Claude Code session), kept on disk; an unknown name is refused, listing the known ones.
    pub fn use_view(&self, session: Option<&str>, manifest: &Path, name: &str) -> Value {
        let r = self.check_session(session).and_then(|s| {
            let noms = self.noms_des_vues(manifest)?;
            // A worktree by its path: its layer is `worktree:<real path>`.
            let par_chemin = std::path::Path::new(name)
                .is_absolute()
                .then(|| std::path::Path::new(name).canonicalize().ok())
                .flatten()
                .map(|p| format!("worktree:{}", p.display()));
            // A view the host opened, by the name open_view gave: its layer.
            let ouvertes = self.vues_ouvertes_de(s.claude_session.as_deref());
            let par_nom_ouvert = ouvertes.iter().find(|(n, _)| n == name).map(|(_, c)| c.clone());
            let couche = [Some(name.to_string()), par_chemin, par_nom_ouvert].into_iter().flatten().find(|n| noms.contains(n)).ok_or_else(|| {
                let connues: Vec<String> = noms.iter().map(|n| Self::nom_pour_la_session(&ouvertes, n)).collect();
                format!("vue « {name} » inconnue de ce backend ; vues connues : {}", connues.join(", "))
            })?;
            let vue = json!({ "layer": couche });
            self.set_session_view(&s.id, Some(vue))?;
            Ok(json!({ "ok": true, "active": { "name": Self::nom_pour_la_session(&ouvertes, &couche), "source": "session" } }))
        });
        r.unwrap_or_else(|e| op_response(Err(e)))
    }

    /// **Pose (or withdraws, with `None`) the view by default of a session**, checked as a call's `view` is: an unknown
    /// session or a malformed view is refused, naming it. A layer unknown to a backend is refused at the call.
    pub fn set_session_view(&self, session: &str, view: Option<Value>) -> Result<(), String> {
        if let Some(v) = &view {
            crate::backend::parse_view(v).map_err(|e| format!("la vue par défaut de la session : {e}"))?;
        }
        let mut sessions = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
        let s = sessions.get_mut(session).ok_or_else(|| format!("session inconnue : {session}"))?;
        s.default_view = view.clone();
        // One Claude Code session, one view: every thin client of it follows, and the view is kept on disk.
        if let Some(claude) = s.claude_session.clone() {
            for autre in sessions.values_mut().filter(|o| o.claude_session.as_deref() == Some(claude.as_str())) {
                autre.default_view = view.clone();
            }
            drop(sessions);
            self.garder_la_vue(&claude, view.as_ref())?;
        }
        Ok(())
    }

    /// **Fermer les sessions dont le client est mort** (ticket du 11 octobre
    /// 2026) : un client tué ne fait pas `DELETE /session`. Une session dont
    /// le pid ne vit plus se ferme, et se dit ; une session sans pid (un
    /// client qui ne le donne pas) n'est jamais fermée ainsi. Rend les
    /// sessions fermées.
    pub fn reap_dead_sessions(&self) -> Vec<Session> {
        let mut sessions = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
        let mortes: Vec<String> = sessions
            .values()
            .filter(|s| match (s.pid, s.pid_started) {
                (Some(pid), Some(debut)) => !crate::daemon_lifecycle::process_alive(pid, debut),
                _ => false,
            })
            .map(|s| s.id.clone())
            .collect();
        let fermees: Vec<Session> = mortes.iter().filter_map(|id| sessions.remove(id)).collect();
        drop(sessions);
        for s in &fermees {
            eprintln!(
                "[démon] session {} fermée : son client « {} » (pid {}) n'existe plus",
                s.id,
                s.client,
                s.pid.unwrap_or(0)
            );
        }
        self.closed_dead.fetch_add(fermees.len(), std::sync::atomic::Ordering::SeqCst);
        fermees
    }

    /// Le client part. Rend vrai si la session existait.
    pub fn close_session(&self, id: &str) -> bool {
        self.sessions.lock().unwrap_or_else(|p| p.into_inner()).remove(id).is_some()
    }

    fn check_session(&self, id: Option<&str>) -> Result<Session, String> {
        let id = id.ok_or_else(|| format!("aucune session : POST /session d'abord, puis l'en-tête {SESSION_HEADER}"))?;
        self.sessions
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(id)
            .cloned()
            .ok_or_else(|| format!("session inconnue « {id} » : fermée, ou d'un autre démon — POST /session d'abord"))
    }

    /// Le backend hébergé de ce manifeste, créé vide au premier nom.
    /// The steps of the last opening of this backend ([`OpeningReport`]), if it was opened.
    pub fn last_opening(&self, manifest: &Path) -> Option<OpeningReport> {
        self.hosted(manifest).ok()?.last_opening.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }

    fn hosted(&self, manifest: &Path) -> Result<Arc<Hosted>, String> {
        let canonical = std::fs::canonicalize(manifest).map_err(|e| format!("manifeste {} : {e}", manifest.display()))?;
        let mut backends = self.backends.lock().unwrap_or_else(|p| p.into_inner());
        Ok(backends
            .entry(canonical.clone())
            .or_insert_with(|| {
                let id = blake3::hash(canonical.to_string_lossy().as_bytes()).to_hex()[..12].to_string();
                // **La fermeture et la file d'un hôte d'avant** : un redémarrage ne rouvre pas la
                // base qu'on avait fermée, ni ne perd les écritures rangées.
                let disque: FermetureSurDisque = std::fs::read(fichier_de_fermeture(&canonical))
                    .ok()
                    .and_then(|b| serde_json::from_slice(&b).ok())
                    .unwrap_or_default();
                let tenue = disque.fermeture.as_ref().and_then(Fermeture::de_json);
                if let Some(f) = &tenue {
                    eprintln!("[démon] {} : {} (reprise d'un hôte d'avant, {} écriture(s) en file)", canonical.display(), f.dire(), disque.file.len());
                }
                Arc::new(Hosted {
                    id,
                    manifest: canonical,
                    backend: std::sync::RwLock::new(None),
                    #[cfg(feature = "code")]
                    rattrapage: Default::default(),
                    opened: Default::default(),
                    closed: Default::default(),
                    held_closed: Mutex::new(tenue),
                    file: Mutex::new(FileDesEcritures { attente: disque.file.into(), ..Default::default() }),
                    print: Mutex::new(None),
                    refused: Mutex::new(None),
                    opening: Mutex::new(None),
                    last_opening: Mutex::new(None),
                })
            })
            .clone())
    }

    /// **Le slot en écriture**, sans attendre les appels en vol plus de
    /// [`SLOT_WRITE_WAIT`] : au-delà, un refus qui le dit, et rien n'est fait.
    fn ecrire_le_slot<'a>(&self, hosted: &'a Hosted) -> Result<std::sync::RwLockWriteGuard<'a, Option<Backend>>, String> {
        let debut = std::time::Instant::now();
        loop {
            match hosted.backend.try_write() {
                Ok(slot) => return Ok(slot),
                Err(std::sync::TryLockError::Poisoned(p)) => return Ok(p.into_inner()),
                Err(std::sync::TryLockError::WouldBlock) if debut.elapsed() >= SLOT_WRITE_WAIT => {
                    return Err(format!(
                        "{CALLS_IN_FLIGHT} après {} s pour {} : rien n'a été fait, recommencez quand ils auront fini",
                        SLOT_WRITE_WAIT.as_secs(),
                        hosted.manifest.display()
                    ))
                }
                Err(std::sync::TryLockError::WouldBlock) => std::thread::sleep(std::time::Duration::from_millis(20)),
            }
        }
    }

    /// **Le slot en lecture**, sans attendre plus de [`SLOT_READ_WAIT`] une
    /// ouverture, une fermeture ou une réouverture qui le tient : au-delà, un
    /// refus qui dit ce qui le tient, et depuis quand quand c'est une ouverture.
    /// Cet appel n'a alors rien fait.
    fn lire_le_slot<'a>(&self, hosted: &'a Hosted) -> Result<std::sync::RwLockReadGuard<'a, Option<Backend>>, String> {
        let debut = std::time::Instant::now();
        loop {
            match hosted.backend.try_read() {
                Ok(slot) => return Ok(slot),
                Err(std::sync::TryLockError::Poisoned(p)) => return Ok(p.into_inner()),
                Err(std::sync::TryLockError::WouldBlock) if debut.elapsed() >= SLOT_READ_WAIT => {
                    let depuis = *hosted.opening.lock().unwrap_or_else(|p| p.into_inner());
                    return Err(match depuis {
                        Some(t) => format!(
                            "{} {OPENING} {} s (son schéma et ses index se chargent) : {SLOT_BUSY}",
                            hosted.manifest.display(),
                            t.elapsed().as_secs()
                        ),
                        None => format!(
                            "{} : une fermeture ou une réouverture tient ce backend depuis plus de {} s : {SLOT_BUSY}",
                            hosted.manifest.display(),
                            SLOT_READ_WAIT.as_secs()
                        ),
                    });
                }
                Err(std::sync::TryLockError::WouldBlock) => std::thread::sleep(std::time::Duration::from_millis(20)),
            }
        }
    }

    /// **Le backend ouvert, partagé** : l'ouvre s'il ne l'est pas (le seul
    /// temps exclusif d'un appel), puis l'appelle sous le slot en lecture, en
    /// parallèle des autres appels de ce backend.
    fn with_backend<T>(&self, hosted: &Hosted, f: impl FnOnce(&Backend) -> T) -> Result<T, String> {
        let ferme = self.lire_le_slot(hosted)?.is_none();
        if ferme {
            let mut slot = self.ecrire_le_slot(hosted)?;
            self.open_slot(hosted, &mut slot)?;
        }
        // **Le service d'embarquement manquant à l'ouverture répond de
        // nouveau** : le backend est fermé proprement et rouvert avant de
        // servir cet appel, qui part ainsi avec l'embarqueur (un index ne
        // repart pas sur l'absent). Une seule fois par appel ; une
        // indexation en cours refuse la fermeture, et la réouverture attend
        // l'appel suivant. Ticket du 11 octobre 2026.
        let mut rouvert = false;
        let slot = loop {
            let slot = self.lire_le_slot(hosted)?;
            let revenu = slot.as_ref().is_some_and(|b| b.embarqueur_revenu());
            if !revenu || rouvert {
                break slot;
            }
            rouvert = true;
            let instance = hosted.opened.load(std::sync::atomic::Ordering::SeqCst);
            drop(slot);
            let mut ecrit = self.ecrire_le_slot(hosted)?;
            if ecrit.is_some() && hosted.opened.load(std::sync::atomic::Ordering::SeqCst) == instance {
                match self.close_slot(hosted, &mut ecrit) {
                    Ok(_) => {
                        eprintln!("[démon] {} : le service d'embarquement répond — le backend est rouvert pour le prendre", hosted.manifest.display());
                        self.open_slot(hosted, &mut ecrit)?;
                    }
                    Err(e) => eprintln!("[démon] {} : le service d'embarquement répond, réouverture remise ({e})", hosted.manifest.display()),
                }
            }
        };
        let Some(backend) = slot.as_ref() else {
            return Err(format!("{NOT_HOSTED} : {} a été fermé pendant cet appel ; recommencez", hosted.manifest.display()));
        };
        // L'instance de cet appel : seule celle-là se lâche plus bas.
        let instance = hosted.opened.load(std::sync::atomic::Ordering::SeqCst);
        let out = f(backend);
        let raison = backend.must_reopen();
        drop(slot);
        // **Une base à rouvrir lâche ce backend, et lui seul** : sans
        // `shutdown`, qui demanderait un point de reprise que le moteur
        // refuse. Le prochain appel le rouvre. L'écriture attend les autres
        // appels en vol, et ne lâche que l'instance de cet appel (un autre a
        // pu la lâcher et en rouvrir une, saine).
        if let Some(raison) = raison {
            eprintln!("[démon] {} : la base doit être rouverte ({raison}) — le backend est lâché, le prochain appel le rouvre", hosted.manifest.display());
            let mut slot = hosted.backend.write().unwrap_or_else(|p| p.into_inner());
            if hosted.opened.load(std::sync::atomic::Ordering::SeqCst) == instance {
                // Ses réactions et ses indexations s'arrêtent d'abord : leurs
                // fils tiennent le catalogue, et donc la base, que la
                // réouverture veut.
                if let Some(lache) = slot.take() {
                    for erreur in lache.stop_reactions() {
                        eprintln!("[réaction] {erreur}");
                    }
                    #[cfg(feature = "code")]
                    crate::dataflow::index_nodes::stop_indexings_of(&lache.catalog);
                    drop(lache);
                }
            }
            return Err(format!("{REOPENED} ({raison}) : cet appel n'a pas abouti et n'est pas rejoué ; recommencez"));
        }
        Ok(out)
    }

    /// Ouvrir le backend de cet emplacement s'il ne l'est pas, et noter
    /// l'empreinte du manifeste lu.
    fn open_slot(&self, hosted: &Hosted, slot: &mut Option<Backend>) -> Result<(), String> {
        if slot.is_none() {
            // Le début de l'ouverture, pour les appels qui attendent le slot ; effacé à toute sortie.
            struct Ouverture<'a>(&'a Mutex<Option<std::time::Instant>>);
            impl Drop for Ouverture<'_> {
                fn drop(&mut self) {
                    *self.0.lock().unwrap_or_else(|p| p.into_inner()) = None;
                }
            }
            *hosted.opening.lock().unwrap_or_else(|p| p.into_inner()) = Some(std::time::Instant::now());
            let _ouverture = Ouverture(&hosted.opening);
            crate::opening_clock::start();
            if let Some(f) = hosted.held_closed.lock().unwrap_or_else(|p| p.into_inner()).clone() {
                return Err(format!("{} : {} — rien ne le rouvre avant un POST /backend/open explicite", hosted.manifest.display(), f.dire()));
            }
            // **Le gabarit livré suit le binaire** (Lucie, 8 novembre 2026, 16 h 12) : un
            // manifeste posé d'après un gabarit livré et resté tel quel prend celui de ce
            // binaire avant d'être lu ; un manifeste modifié à la main est gardé. Une
            // remise à jour impossible n'empêche pas d'ouvrir : elle se dit.
            match crate::builtin_templates::refresh(&hosted.manifest) {
                Ok(crate::builtin_templates::Refresh::Refreshed { added, removed }) => {
                    eprintln!("[hôte] {} : remis au gabarit livré (outils venus : {added:?}, partis : {removed:?})", hosted.manifest.display());
                    self.ide.publier(
                        "repos",
                        &hosted.manifest.display().to_string(),
                        json!({ "kind": "TemplateRefreshed", "manifest": hosted.manifest, "added": added, "removed": removed }),
                    );
                }
                Err(e) => eprintln!("[hôte] {} : la remise au gabarit livré a échoué ({e}) ; le manifeste est lu tel quel", hosted.manifest.display()),
                Ok(_) => {}
            }
            let print = manifest_print(&hosted.manifest)?;
            // **Une tâche** : le socle d'un agent de code greffé au chargement (page 09 du 15
            // novembre 2026), puis sa base copiée et son mode, par-dessus le manifeste.
            let prepared = match self.surcharges_de(&hosted.manifest) {
                Some(s) => {
                    let ecrit = s.workspace.as_ref().is_some_and(|(_, ecrit)| *ecrit);
                    PreparedBackend::load_pour_une_tache(&hosted.manifest, ecrit)?.avec_surcharges(s)
                }
                None => PreparedBackend::load(&hosted.manifest)?,
            };
            // **The browser bridge listens from the first manifest that declares `teammate.browser`** (tty, 21 November
            // 2026): the extension links to the host before a teammate reads.
            if prepared.manifest.teammate.as_ref().is_some_and(|t| t.browser.is_some()) {
                let _ = self.browser_listening();
            }
            // **Une copie locale qui diffère du livré se dit au journal à l'ouverture** : elle est servie à la place
            // du gabarit du binaire, et ne suit plus ses bâtis (le banc, 20 novembre 2026).
            if !prepared.template_drift().is_empty() {
                let noms: Vec<&str> = prepared.template_drift().iter().map(|d| d.builtin.as_str()).collect();
                eprintln!(
                    "[gabarits] {} : {} copie(s) locale(s) diffèrent du gabarit livré et sont servies à sa place : {}",
                    hosted.id,
                    noms.len(),
                    noms.join(", ")
                );
            }
            // **Un écrivain autonome tient la base** : l'ouvrir attendrait le
            // verrou du moteur pour échouer ; le refus le nomme tout de suite,
            // et `/etat` le garde jusqu'à l'ouverture suivante.
            let base = prepared.path(&prepared.manifest.database);
            if let Some(m) = crate::marque_d_ecrivain::ecrivain_autonome_vivant(&base) {
                let refus = crate::marque_d_ecrivain::refus(&base, &m);
                *hosted.refused.lock().unwrap_or_else(|p| p.into_inner()) = Some(refus.clone());
                return Err(refus);
            }
            *hosted.refused.lock().unwrap_or_else(|p| p.into_inner()) = None;
            let warn_after_ms = prepared.manifest.opening.warn_after_ms;
            crate::opening_clock::mark("gabarit et manifeste");
            *slot = Some((self.opener)(prepared)?);
            // **The opening, said** (2 December 2026): each step with its milliseconds, the total, and past the
            // manifest's `opening.warn_after_ms` an alert naming the longest step — a slow opening found without
            // reading the whole journal.
            if let Some((steps, total_ms)) = crate::opening_clock::finish() {
                let manifeste = hosted.manifest.display().to_string();
                for (step, ms) in &steps {
                    eprintln!("[ouverture] {manifeste} : {step} {ms} ms");
                }
                eprintln!("[ouverture] {manifeste} : ouverte en {total_ms} ms");
                let alert = (total_ms > warn_after_ms).then(|| {
                    let (longest, ms) = steps.iter().max_by_key(|(_, ms)| *ms).cloned().unwrap_or_default();
                    format!(
                        "[ouverture] LENTE {manifeste} : {total_ms} ms, au-delà des {warn_after_ms} ms déclarés \
                         (opening.warn_after_ms) — étape la plus longue : {longest} ({ms} ms)"
                    )
                });
                if let Some(a) = &alert {
                    eprintln!("{a}");
                }
                *hosted.last_opening.lock().unwrap_or_else(|p| p.into_inner()) = Some(OpeningReport { steps, total_ms, alert });
            }
            self.etats_d_index.lock().unwrap_or_else(|p| p.into_inner()).remove(&hosted.manifest.display().to_string());
            // **Its graphs launch into the host's registry** (2 December 2026): a host that stops cancels its runs only.
            if let Some(b) = slot.as_ref() {
                b.set_background(self.background.clone());
            }
            // L'hôte des worktrees de l'atelier, s'il se connaît.
            #[cfg(feature = "code")]
            if let Some(soi) = self.soi.get() {
                if let Some(b) = slot.as_ref() {
                    b.poser_l_hote_des_worktrees(Arc::new(worktrees::HoteDesWorktrees { hote: soi.clone(), backend: hosted.id.clone() }));
                    b.poser_l_hote_des_invocations(Arc::new(invocation::HostedInvocations { host: soi.clone() }));
                }
            }
            // Son bus, relayé au flux de l'IDE ; un backend rouvert a un bus
            // neuf, relayé à son tour, et l'ancien relais finit avec l'ancien bus.
            let bus = slot.as_ref().expect("ouvert juste au-dessus").catalog.lock().unwrap_or_else(|p| p.into_inner()).event_bus();
            self.ide.relayer(&hosted.manifest.display().to_string(), &bus);
            // Et suivi par le journal des runs, sous l'id du backend.
            self.journal.suivre(&hosted.id, &bus);
            // Un premier index coupé, ou des vecteurs dus quand le manifeste déclare le
            // rattrapage : l'index repart en fond (c7, 8 novembre 2026, 16 h 09 et 16 h 30).
            #[cfg(feature = "code")]
            if let Some(b) = slot.as_ref() {
                worktrees::a_l_ouverture(self, hosted, b);
            }
            *hosted.print.lock().unwrap_or_else(|p| p.into_inner()) = Some(print);
            hosted.opened.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        Ok(())
    }

    /// **Fermer proprement** le backend de cet emplacement : ses réactions
    /// (et la montre), ses indexations, son catalogue ; la base est lâchée.
    /// Refusé, en le nommant, quand une indexation le tient : la fermer
    /// couperait un premier index de plusieurs minutes, que `index` arrête
    /// lui-même entre deux paquets. Rend vrai si un backend était ouvert.
    fn close_slot(&self, hosted: &Hosted, slot: &mut Option<Backend>) -> Result<bool, String> {
        let Some(backend) = slot.as_ref() else { return Ok(false) };
        #[cfg(feature = "code")]
        {
            let n = crate::dataflow::index_nodes::indexings_running(&backend.catalog);
            if n > 0 && hosted.rattrapage.load(std::sync::atomic::Ordering::SeqCst) {
                // Reparti de lui-même : arrêté au paquet suivant ; la dette reste, et la
                // prochaine ouverture la reprend.
                crate::dataflow::index_nodes::stop_indexings_of(&backend.catalog);
            } else if n > 0 {
                return Err(format!(
                    "{BUSY_INDEXING} ({n} en cours) pour {} : arrêtez-la (outil index, action stop) ou attendez sa fin, puis recommencez",
                    hosted.manifest.display()
                ));
            }
            hosted.rattrapage.store(false, std::sync::atomic::Ordering::SeqCst);
        }
        #[cfg(not(feature = "code"))]
        let _ = backend;
        let mut backend = slot.take().expect("vu ouvert juste au-dessus");
        let fermeture = backend.shutdown();
        drop(backend);
        *hosted.print.lock().unwrap_or_else(|p| p.into_inner()) = None;
        hosted.closed.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        // Un backend fermé libère sa base, son tampon et ses caches : ce que
        // glibc en garde revient au système tout de suite (la mesure du banc,
        // 19 octobre 2026 : 1,2 Go restaient tenus jusqu'au repos suivant).
        crate::allocateur::rendre_au_systeme("backend fermé");
        fermeture.map(|_| true).map_err(|e| format!("fermeture de {} : {e}", hosted.manifest.display()))
    }

    /// Le manifeste a-t-il changé depuis l'ouverture ? `false` pour un
    /// backend fermé, ou un manifeste illisible (l'appel le dira lui-même).
    fn manifest_changed(&self, hosted: &Hosted) -> bool {
        let lu = hosted.print.lock().unwrap_or_else(|p| p.into_inner()).clone();
        match (lu, manifest_print(&hosted.manifest)) {
            (Some(lu), Ok(maintenant)) => lu != maintenant,
            _ => false,
        }
    }

    /// Le backend hébergé de ce chemin, sans le créer : par le chemin
    /// canonique quand le fichier existe, sinon par le chemin tel quel (un
    /// manifeste effacé se ferme encore).
    /// **Un backend hébergé, par son id** (l'empreinte de son manifeste, celle
    /// de `/etat`) : ouvert au besoin, prêté le temps de `f`. L'IDE nomme ses
    /// backends ainsi dans ses URL.
    pub fn with_backend_id<T>(&self, id: &str, f: impl FnOnce(&Backend) -> T) -> Result<T, String> {
        let hosted = self.hosted_by_id(id)?;
        self.with_backend(&hosted, f)
    }

    /// **« Enregistrer les réglages »** (29 November 2026): the values written into the instance of `tool` in the backend
    /// `id`, then the backend reread — its print covers `instances/` — so the next look and the next call take them.
    pub fn save_instance_values(&self, id: &str, tool: &str, values: &serde_json::Map<String, Value>) -> Value {
        // By the backend's one checked writer (29 November 2026): committed with the backend, in service at once —
        // `reread` says the backend serves the new values, without being closed and opened again.
        match self.with_backend_id(id, |b| b.save_instance_values(tool, values)).and_then(|r| r) {
            Ok(result) => json!({ "ok": true, "result": result, "reread": true }),
            Err(e) => json!({ "ok": false, "error": e }),
        }
    }

    /// **The index of the instances** (29 November 2026): the instances of the hosted backends (one manifest's, when
    /// it is given), rebuilt from their files at each look — no base opened — each record with its backend's id.
    pub fn instances(&self, manifest: Option<&str>) -> Value {
        let hosted: Vec<Arc<Hosted>> = self.backends.lock().unwrap_or_else(|p| p.into_inner()).values().cloned().collect();
        let mut records = Vec::new();
        let mut errors = Vec::new();
        for h in hosted.iter().filter(|h| manifest.is_none_or(|m| h.manifest == Path::new(m))) {
            match crate::backend::instances_of_manifest(&h.manifest) {
                Ok(found) => records.extend(found.into_iter().map(|mut r| {
                    r["backend"] = json!(h.id);
                    r
                })),
                Err(e) => errors.push(e),
            }
        }
        json!({ "ok": true, "result": records, "errors": errors })
    }

    /// Le backend hébergé de cet id, sans l'ouvrir.
    fn hosted_by_id(&self, id: &str) -> Result<Arc<Hosted>, String> {
        self.backends
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .values()
            .find(|h| h.id == id)
            .cloned()
            .ok_or_else(|| format!("l'hôte ne connaît pas le backend {id}"))
    }

    /// **Les outils de recherche d'un backend, sans ouvrir sa base** (relecture
    /// d'everything declarative, 8 novembre 2026) : lus sur le backend s'il est
    /// ouvert, sinon sur son manifeste préparé — une vue de lecture (« mes
    /// recherches ») n'ouvre pas une base pour savoir quels outils cherchent.
    fn search_tools_of(&self, id: &str) -> Result<Vec<String>, String> {
        let hosted = self.hosted_by_id(id)?;
        if let Some(b) = hosted.backend.read().unwrap_or_else(|p| p.into_inner()).as_ref() {
            return Ok(b.prepared().search_tools().to_vec());
        }
        PreparedBackend::load(&hosted.manifest).map(|p| p.search_tools().to_vec())
    }

    fn hosted_existing(&self, manifest: &Path) -> Option<Arc<Hosted>> {
        let backends = self.backends.lock().unwrap_or_else(|p| p.into_inner());
        let canonique = std::fs::canonicalize(manifest).ok();
        let absolu = std::path::absolute(manifest).ok();
        backends
            .values()
            .find(|h| Some(&h.manifest) == canonique.as_ref() || Some(&h.manifest) == absolu.as_ref())
            .cloned()
    }

    /// **`POST /backend/open`** (et `/open`, son ancien nom) : ouvre le
    /// backend de ce manifeste ; déjà ouvert, le rend tel quel, **sauf si le
    /// manifeste a changé** : il le ferme proprement et le rouvre sur le
    /// fichier d'aujourd'hui (ticket « l'hôte ne relit pas un manifeste
    /// modifié »). Refus nommés : le manifeste absent, une indexation qui
    /// tient le backend à relire.
    pub fn open(&self, session: Option<&str>, manifest: &Path) -> Value {
        self.open_avec(session, manifest, true)
    }

    /// [`Self::open`] ; `explicite` (la route `/backend/open`) lève une fermeture qui tient,
    /// l'ancienne route `/open` (qu'un client prend en s'attachant) non.
    fn open_avec(&self, session: Option<&str>, manifest: &Path, explicite: bool) -> Value {
        let result = self.check_session(session).and_then(|_| {
            if !manifest.is_file() {
                return Err(format!("{MANIFEST_MISSING} : {}", manifest.display()));
            }
            let hosted = self.hosted(manifest)?;
            // Lever la fermeture et marquer le rejeu sous le verrou de la file : une écriture qui
            // arrive voit l'un ou l'autre, et se range derrière celles qui attendent.
            let a_rejouer = explicite && {
                let mut file = hosted.file.lock().unwrap_or_else(|p| p.into_inner());
                if hosted.held_closed.lock().unwrap_or_else(|p| p.into_inner()).take().is_some() {
                    eprintln!("[démon] {} : la fermeture est levée par POST /backend/open", hosted.manifest.display());
                }
                file.rejeu = !file.attente.is_empty();
                persister_la_fermeture(&hosted, &file);
                file.rejeu
            };
            let relu = {
                let mut slot = self.ecrire_le_slot(&hosted)?;
                let relu = slot.is_some() && self.manifest_changed(&hosted);
                if relu {
                    eprintln!("[démon] {} : le manifeste a changé — le backend est fermé et rouvert", hosted.manifest.display());
                    self.close_slot(&hosted, &mut slot)?;
                }
                self.open_slot(&hosted, &mut slot)?;
                relu
            };
            if a_rejouer {
                self.rejouer_la_file(&hosted);
            }
            self.with_backend(&hosted, |b| {
                json!({
                    "id": hosted.id,
                    "manifest": hosted.manifest,
                    "reread": relu,
                    "describe": b.describe(),
                    "reactions": b.prepared().reaction_graphs().keys().cloned().collect::<Vec<_>>(),
                })
            })
        });
        op_response(result)
    }

    /// **`POST /backend/close`** : ferme proprement le backend de ce
    /// manifeste et lâche sa base ; le prochain appel le rouvrirait. Un
    /// backend jamais hébergé est un refus nommé ; un backend déjà fermé
    /// rend `closed: false`.
    pub fn close(&self, session: Option<&str>, manifest: &Path) -> Value {
        self.close_avec(session, manifest, None, None, None)
    }

    /// [`Self::close`] ; une `raison` (et un `jusqu_a` facultatif) fait tenir la fermeture
    /// jusqu'à un `POST /backend/open` explicite (c7, 14 novembre 2026 : « l'annonce n'est pas un
    /// verrou »). Sans raison, le prochain appel rouvre, comme avant.
    /// `max_age_s` (`queue_max_age_s`) borne l'âge des écritures rangées sous elle.
    pub fn close_avec(&self, session: Option<&str>, manifest: &Path, raison: Option<&str>, jusqu_a: Option<&str>, max_age_s: Option<u64>) -> Value {
        let result = self.check_session(session).and_then(|_| {
            let hosted = self
                .hosted_existing(manifest)
                .ok_or_else(|| format!("{NOT_HOSTED} : {}", manifest.display()))?;
            let mut slot = self.ecrire_le_slot(&hosted)?;
            // La fermeture tient avant même que le slot soit rendu : rien ne s'y glisse entre deux.
            let par = session
                .and_then(|id| self.sessions.lock().unwrap_or_else(|p| p.into_inner()).get(id).map(|s| format!("{} (session {id})", s.client)))
                .unwrap_or_else(|| "un appel sans session".to_string());
            let tenue = raison.map(str::trim).filter(|r| !r.is_empty()).map(|r| {
                let jusqu_a = jusqu_a.map(str::trim).filter(|j| !j.is_empty()).map(str::to_string);
                Fermeture {
                    raison: r.to_string(),
                    jusqu_a_instant: jusqu_a.as_deref().and_then(instant_annonce),
                    jusqu_a,
                    par,
                    depuis: jiff::Timestamp::now(),
                    max_age_s: max_age_s.unwrap_or(QUEUE_MAX_AGE),
                }
            });
            let tenue = tenue.map(|f| {
                let dit = f.dire();
                *hosted.held_closed.lock().unwrap_or_else(|p| p.into_inner()) = Some(f);
                eprintln!("[démon] {} : {dit}", hosted.manifest.display());
                dit
            });
            if tenue.is_some() {
                let file = hosted.file.lock().unwrap_or_else(|p| p.into_inner());
                persister_la_fermeture(&hosted, &file);
            }
            let ferme = self.close_slot(&hosted, &mut slot)?;
            Ok(json!({ "id": hosted.id, "manifest": hosted.manifest, "closed": ferme, "held_closed": tenue }))
        });
        op_response(result)
    }

    /// **`POST /backend/fts-live-ids`** : les documents vivants du plein texte
    /// d'une table d'un backend ouvert, et le jeton du même lecteur
    /// (`fts_maintenance`). Le premier temps d'une maintenance : **d'abord ce
    /// relevé, ensuite la lecture du graphe, puis `POST /backend/maintain`**.
    /// N'ouvre pas un backend fermé.
    pub fn fts_live_ids(&self, session: Option<&str>, manifest: &Path, table: &str) -> Value {
        let result = self.check_session(session).and_then(|_| {
            let hosted = self.hosted_existing(manifest).ok_or_else(|| format!("{NOT_HOSTED} : {}", manifest.display()))?;
            let slot = hosted.backend.read().unwrap_or_else(|p| p.into_inner());
            let backend = slot.as_ref().ok_or_else(|| format!("le backend {} est fermé : l'ouvrir d'abord", hosted.id))?;
            let (ids, jeton) = backend.catalog.lock().unwrap_or_else(|p| p.into_inner()).fts_live_ids(table)?;
            Ok(json!({ "table": table, "count": ids.len(), "ids": ids, "token": jeton }))
        });
        op_response(result)
    }

    /// **`POST /backend/maintain`** : la purge d'une liste de `_node_id` et la
    /// compaction du plein texte d'une table, si elle n'a pas changé depuis le
    /// relevé dont `token` vient (`fts_maintenance`). **Ordre des verrous : le
    /// slot du backend en écriture (plus aucun appel, migration ou nœud d'un
    /// graphe déclaré), puis le catalogue (plus aucun fil de fond)** — l'ordre de
    /// tout l'hôte, qui ne prend jamais le slot catalogue tenu. Les appels de ce
    /// backend attendent pendant ce temps (une vingtaine de secondes sur un
    /// grand index).
    pub fn fts_maintain(&self, session: Option<&str>, manifest: &Path, v: &Value) -> Value {
        let result = self.check_session(session).and_then(|_| {
            let table = v["table"].as_str().ok_or("« table » manque : la table du plein texte (Scope, ou Lucivy_Scope)")?;
            if v["dry_run"].as_bool().unwrap_or(false) {
                // Le relevé à blanc lit sans écrire : le slot en lecture, puis le catalogue (aucun fil
                // de fond n'écrit pendant la lecture des lignes) ; le jeton relu juge le reste.
                let hosted = self.hosted_existing(manifest).ok_or_else(|| format!("{NOT_HOSTED} : {}", manifest.display()))?;
                let slot = hosted.backend.read().unwrap_or_else(|p| p.into_inner());
                let backend = slot.as_ref().ok_or_else(|| format!("le backend {} est fermé : l'ouvrir d'abord", hosted.id))?;
                return backend.catalog.lock().unwrap_or_else(|p| p.into_inner()).fts_releve_a_blanc(table);
            }
            let jeton = v["token"].as_str().ok_or("« token » manque : celui que rend /backend/fts-live-ids, pris avant la lecture du graphe")?;
            let purge: Vec<u64> = match v.get("purge_ids") {
                None | Some(Value::Null) => Vec::new(),
                Some(Value::Array(a)) => a.iter().map(|x| x.as_u64().ok_or_else(|| format!("« purge_ids » : {x} n'est pas un _node_id"))).collect::<Result<_, _>>()?,
                Some(x) => return Err(format!("« purge_ids » doit être une liste de _node_id, pas {x}")),
            };
            let demande = crate::fts_maintenance::Demande {
                purge,
                compact: v["compact"].as_bool().unwrap_or(false),
                max_purge_ratio: v["max_purge_ratio"].as_f64(),
                jeton: jeton.to_string(),
            };
            let hosted = self.hosted_existing(manifest).ok_or_else(|| format!("{NOT_HOSTED} : {}", manifest.display()))?;
            let slot = self.ecrire_le_slot(&hosted)?;
            let backend = slot.as_ref().ok_or_else(|| format!("le backend {} est fermé : l'ouvrir d'abord", hosted.id))?;
            let mut catalog = backend.catalog.lock().unwrap_or_else(|p| p.into_inner());
            let rendu = catalog.fts_maintain(table, &demande)?;
            eprintln!("[démon] {} : maintenance de {table} — {}", hosted.manifest.display(), rendu["summary"].as_str().unwrap_or(""));
            Ok(rendu)
        });
        op_response(result)
    }

    /// **`describe`** : la description du backend.
    pub fn describe(&self, session: Option<&str>, manifest: &Path) -> Value {
        let result = self
            .check_session(session)
            .and_then(|_| self.hosted(manifest))
            .and_then(|hosted| self.with_backend(&hosted, |b| b.describe()));
        op_response(result)
    }

    /// **`call`** : un outil du backend, en parallèle des autres appels de ce
    /// backend (lot L5) ; les écritures, elles, se sérialisent au catalogue.
    pub fn call(&self, session: Option<&str>, manifest: &Path, name: &str, arguments: Value) -> Value {
        self.call_with_deadline(session, manifest, name, arguments, None)
    }

    /// **`call` avec un délai** (`deadline_ms` du corps de `/call`) : passé ce
    /// délai, l'hôte arrête lui-même le run du graphe (`cancelled_by:
    /// "deadline"`) et rend « délai dépassé (N ms) », `error_kind: "deadline"` —
    /// un client parti (le hook de Claude Code, à un ou cinq secondes) ne fait
    /// plus tourner une recherche que personne n'attend. Sans délai, `call`.
    pub fn call_with_deadline(&self, session: Option<&str>, manifest: &Path, name: &str, arguments: Value, deadline_ms: Option<u64>) -> Value {
        let echeance = deadline_ms.map(|ms| crate::backend::CallDeadline {
            at: std::time::Instant::now() + std::time::Duration::from_millis(ms),
            ms,
            fired: Default::default(),
            waiting: Default::default(),
        });
        let frappe = echeance.as_ref().map(|d| d.fired.clone());
        let attente = echeance.as_ref().map(|d| d.waiting.clone());
        // A tool whose graph asks gives the hand back at its question (the MCP path of a graph's questions).
        let mut reponse = crate::backend::with_call_deadline(echeance, || {
            if self.tool_asks(manifest, name) {
                self.call_with_questions(session, manifest, name, arguments)
            } else {
                self.call_sans_delai(session, manifest, name, arguments)
            }
        });
        if let (Some(ms), Some(frappe)) = (deadline_ms, frappe) {
            if frappe.load(std::sync::atomic::Ordering::SeqCst) {
                // Ce que l'appel attendait à l'échéance, s'il le sait.
                let attendait = attente.and_then(|a| a.lock().unwrap_or_else(|p| p.into_inner()).clone());
                reponse = json!({
                    "ok": false,
                    "error": match &attendait {
                        Some(a) => format!("délai dépassé ({ms} ms) : l'hôte attendait {a} ; il a arrêté « {name} » à son échéance (cancelled_by « deadline »)"),
                        None => format!("délai dépassé ({ms} ms) : l'hôte a arrêté « {name} » à son échéance (cancelled_by « deadline »)"),
                    },
                    "error_kind": "deadline",
                    "transient": true,
                    "waiting_on": attendait,
                });
            }
        }
        reponse
    }

    fn call_sans_delai(&self, session: Option<&str>, manifest: &Path, name: &str, arguments: Value) -> Value {
        let result = self.check_session(session).and_then(|s| {
            let cell = cell_of(&s)?;
            let hosted = self.hosted(manifest)?;
            let (client, appel) = (s.client.clone(), arguments.clone());
            // L'IDE appelle au nom de l'humain : `task_writes` ne vise que l'agent.
            let humain = self.ide_session.get().is_some_and(|ide| *ide == s.id);
            // L'auteur des lignes du journal que cet appel fait naître (le crochet).
            let _appelant = crate::host_log::enter_call(&client, &s.id, &hosted.id);
            // **A view whose layer is being written** (open_view in the background): not ready, at once.
            let vue_de_l_appel = arguments.get("view").filter(|v| !v.is_null()).cloned();
            let source = if vue_de_l_appel.is_some() { "appel" } else { "session" };
            if let Some(v) = vue_de_l_appel.or_else(|| s.default_view.clone()) {
                let nom = Self::nom_de_vue(&v);
                if let Some((debut, _)) = self.vues_en_ecriture.lock().unwrap_or_else(|e| e.into_inner()).get(&nom).cloned() {
                    return Ok(json!({
                        "result": format!("index pas prêt : la couche de la vue « {nom} » s'écrit depuis {} s (sa fourche, puis son écart) ; réessayez dans un moment, ou lisez une autre vue", debut.elapsed().as_secs()),
                        "index_state": { "ready": false, "indexing": true, "eta_s": null },
                        "view": { "layer": nom, "source": source },
                    }));
                }
            }
            if let Some(rangee) = self.ranger_une_ecriture(&hosted, &s, humain, name, &arguments)? {
                return Ok(rangee);
            }
            let vue = s.default_view.clone();
            // The agent writes in a view the host opened for it, on its branch (point 1 of tty's scenario 1).
            // The view's own target goes with it (ticket « sous une vue, cargo écrit le target partagé du dépôt »).
            let (en_ecriture, cible_de_la_vue) = match self.vue_en_ecriture_de(&s)? {
                Some((racine, cible)) => (Some(racine), cible),
                None => (None, None),
            };
            // The sandbox of the call: the roots granted to the agent of this backend and to every agent, the v1
            // defaults (the creation root, the caches, the network), the protected folders.
            let bac = self.call_sandbox_for(&hosted.id);
            crate::backend::with_call_sandbox(bac, || crate::backend::with_writable_view_target(cible_de_la_vue, || crate::backend::with_writable_view(en_ecriture, || crate::backend::with_session_view(vue, || self.with_backend(&hosted, |b| match (&cell, humain) {
                // La cellule de la session (marche 1 bis) : elle passe par la
                // requête, jamais par le catalogue.
                (Some(cell), false) => b.call_in(cell, name, arguments),
                (Some(cell), true) => b.call_in_humain(cell, name, arguments),
                (None, false) => b.call(name, arguments),
                (None, true) => b.call_humain(name, arguments),
            })))))
            .and_then(|r| r)
            .inspect(|r| self.journaliser_l_appel(&hosted.id, &client, humain, name, &appel, r))
        });
        // **A command stopped outside its roots becomes an open_root request** (RootGrants, lot B): the root to grant,
        // proposed by the host, and the command to replay once it is granted.
        #[cfg(feature = "code")]
        if let Err(e) = &result {
            if let Some(demande) = self.open_root_request(e) {
                return demande;
            }
        }
        match result {
            // Une écriture rangée : un refus qui dit son rang, `queued: true`.
            Ok(v) if v.get("queued") == Some(&json!(true)) => v,
            autre => op_response(autre),
        }
    }

    /// **Ranger une écriture sous une fermeture qui tient** (c7, 15 novembre 2026), ou pendant le
    /// rejeu de la file : `Some(refus)` qui dit son rang, `None` pour un appel qui suit son cours
    /// (aucune fermeture, ou une lecture, que la fermeture refuse comme avant). Une écriture est un
    /// appel que [`PreparedBackend::reads_only`] ne prouve pas en lecture.
    fn ranger_une_ecriture(&self, hosted: &Hosted, s: &Session, humain: bool, name: &str, arguments: &Value) -> Result<Option<Value>, String> {
        let tient = |file: &FileDesEcritures| file.rejeu || hosted.held_closed.lock().unwrap_or_else(|p| p.into_inner()).is_some();
        if !tient(&hosted.file.lock().unwrap_or_else(|p| p.into_inner())) {
            return Ok(None);
        }
        // Le manifeste se lit sans ouvrir la base (fermée) ; illisible, l'appel est une écriture.
        if PreparedBackend::load(&hosted.manifest).is_ok_and(|p| p.reads_only(name, arguments)) {
            return Ok(None);
        }
        let mut file = hosted.file.lock().unwrap_or_else(|p| p.into_inner());
        if !tient(&file) {
            return Ok(None);
        }
        let fermeture = hosted.held_closed.lock().unwrap_or_else(|p| p.into_inner()).clone();
        if file.attente.len() >= QUEUE_MAX_LEN {
            return Err(format!(
                "{} : {} — la file des écritures est pleine ({QUEUE_MAX_LEN}) ; « {name} » n'est pas rangé",
                hosted.manifest.display(),
                fermeture.as_ref().map(Fermeture::dire).unwrap_or_else(|| "rejeu en cours".into())
            ));
        }
        file.attente.push_back(EcritureEnFile {
            outil: name.to_string(),
            arguments: arguments.clone(),
            cellule: s.cell.clone(),
            humain,
            client: s.client.clone(),
            session: s.id.clone(),
            recue: jiff::Timestamp::now().to_string(),
            max_age_s: fermeture.as_ref().map_or(QUEUE_MAX_AGE, |f| f.max_age_s),
            agent: crate::backend::current_agent(),
        });
        let rang = file.attente.len();
        persister_la_fermeture(hosted, &file);
        let pourquoi = match &fermeture {
            Some(f) => f.dire(),
            None => "le rejeu de la file est en cours".to_string(),
        };
        let dit = format!("{} : {pourquoi} ; ton écriture « {name} » est en attente, rang {rang} — elle se rejoue à POST /backend/open", hosted.manifest.display());
        eprintln!("[démon] {dit}");
        Ok(Some(json!({ "ok": false, "queued": true, "rank": rang, "error": dit })))
    }

    /// **Rejouer la file dans l'ordre** sur la base rouverte : chaque écriture dit son sort au
    /// journal de l'hôte ; une trop vieille (sa borne d'âge) ne s'applique pas ; un échec n'arrête
    /// pas les suivantes. Celles reçues pendant le rejeu passent derrière, dans la même boucle.
    fn rejouer_la_file(&self, hosted: &Hosted) {
        {
            let mut file = hosted.file.lock().unwrap_or_else(|p| p.into_inner());
            file.echecs.clear();
        }
        loop {
            let ecriture = {
                let mut file = hosted.file.lock().unwrap_or_else(|p| p.into_inner());
                match file.attente.front().cloned() {
                    Some(e) => e,
                    None => {
                        file.rejeu = false;
                        persister_la_fermeture(hosted, &file);
                        return;
                    }
                }
            };
            let age = ecriture
                .recue
                .parse::<jiff::Timestamp>()
                .map(|t| jiff::Timestamp::now().duration_since(t).as_secs())
                .unwrap_or(0);
            let sort = if age > ecriture.max_age_s as i64 {
                Err(format!("trop vieille ({age} s, borne {} s) : elle ne s'applique pas", ecriture.max_age_s))
            } else {
                let cellule = match &ecriture.cellule {
                    Some(v) => serde_json::from_value::<crate::scope::Scope>(v.clone()).map(Some).map_err(|e| format!("la cellule de sa session : {e}")),
                    None => Ok(None),
                };
                cellule.and_then(|cell| {
                    let _appelant = crate::host_log::enter_call(&ecriture.client, &ecriture.session, &hosted.id);
                    let (name, args) = (ecriture.outil.as_str(), ecriture.arguments.clone());
                    crate::backend::as_agent(ecriture.agent.as_deref(), || self.with_backend(hosted, |b| match (&cell, ecriture.humain) {
                        (Some(cell), false) => b.call_in(cell, name, args),
                        (Some(cell), true) => b.call_in_humain(cell, name, args),
                        (None, false) => b.call(name, args),
                        (None, true) => b.call_humain(name, args),
                    }))
                    .and_then(|r| r)
                    .and_then(|r| if r["ok"] == json!(false) { Err(r["error"].as_str().unwrap_or("refusé").to_string()) } else { Ok(r) })
                })
            };
            let mut file = hosted.file.lock().unwrap_or_else(|p| p.into_inner());
            file.attente.pop_front();
            match sort {
                Ok(_) => {
                    file.rejouees += 1;
                    eprintln!("[démon] {} : rejouée, « {} » de {} reçue à {}", hosted.manifest.display(), ecriture.outil, ecriture.client, ecriture.recue);
                }
                Err(e) => {
                    if e.starts_with("trop vieille") {
                        file.perimees += 1;
                    }
                    let dit = format!("« {} » de {} reçue à {} : {e}", ecriture.outil, ecriture.client, ecriture.recue);
                    eprintln!("[démon] {} : rejeu refusé, {dit}", hosted.manifest.display());
                    file.echecs.push(dit);
                }
            }
            persister_la_fermeture(hosted, &file);
        }
    }

    /// **Ce qu'un appel d'outil a rendu à son appelant**, dans le journal de son
    /// run (page 04 du 25 octobre 2026) : le client (un Claude Code, l'IDE),
    /// l'outil, ses arguments et le résultat tel qu'il l'a reçu, **entier**. Le
    /// run garde ce que l'écran a montré : une borne coupe les événements
    /// intermédiaires (page 06), jamais le rendu final ni les arguments (c7, 25
    /// octobre 2026 : deux recherches journalisées à 4 et 12 rendus sur 30 par
    /// une borne de 64 Kio qui vivait ici). C'est ce que le juge regarde quand
    /// l'agent n'est pas notre chat.
    /// `humain` : l'appel vient de l'IDE, au nom de la personne (« ma recherche »).
    fn journaliser_l_appel(&self, backend: &str, client: &str, humain: bool, outil: &str, arguments: &Value, reponse: &Value) {
        let Some(run) = reponse["run"].as_str() else { return };
        let mut ajouts = serde_json::Map::new();
        ajouts.insert("appel".into(), json!({ "client": client, "humain": humain, "outil": outil, "arguments": arguments, "rendu": reponse["result"].clone() }));
        self.journal.ajouter(backend, run, ajouts);
        if journal_des_runs::declare_un_outil(outil, arguments) && reponse["ok"] != false {
            self.journal.epingler(backend, run, &format!("déclaration d'un outil ({outil}, par {client})"));
        }
    }

    /// **Dépose un run venu de dehors** dans le journal des runs : `backend`
    /// est le nom du client (`claude-code`), `run` son identifiant, `genre`
    /// dit ce que c'est (`claude_code_turn`) ; le reste est gardé tel quel.
    pub fn deposer_un_run_externe(&self, v: &Value) -> Result<Value, String> {
        let nom_sur = |s: &str, quoi: &str| -> Result<String, String> {
            if !s.is_empty() && !s.starts_with('.') && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) {
                Ok(s.to_string())
            } else {
                Err(format!("« {quoi} » : un nom en [A-Za-z0-9._-] attendu, pas « {s} »"))
            }
        };
        let run = nom_sur(v["run"].as_str().unwrap_or(""), "run")?;
        let genre = v["genre"].as_str().filter(|g| !g.is_empty()).ok_or("« genre » manque (claude_code_turn)")?.to_string();
        // **Le run porte pour backend celui que le hook désigne** (c7, 7 novembre) :
        // un manifeste ouvert chez l'hôte, et le run entre dans la file des
        // bilans comme un tour du chat, si ce backend déclare `bilans`. Sans
        // manifeste, un nom nu : le run est gardé, personne ne le juge.
        let (backend, hosted) = match v["manifest"].as_str().map(PathBuf::from) {
            Some(m) => {
                let h = self.hosted_existing(&m).ok_or_else(|| format!("le backend {} n'est pas ouvert chez l'hôte : POST /open d'abord", m.display()))?;
                (h.id.clone(), Some(h))
            }
            None => (nom_sur(v["backend"].as_str().unwrap_or(""), "backend")?, None),
        };
        let fichier = self.journal.deposer(&backend, &run, v.clone())?;
        if let Some(h) = &hosted {
            self.demander_un_bilan(h, &run);
        }
        Ok(json!({ "ok": true, "backend": backend, "run": run, "genre": genre, "fichier": fichier, "juge": hosted.is_some() }))
    }

    /// **Les recherches d'un backend** (vue « mes recherches », 8 novembre 2026,
    /// décision de Lucie du 11 octobre) : les appels journalisés de ses outils de
    /// recherche (`SEARCH_NODES`), de l'IDE comme des agents, du plus récent au
    /// plus ancien. `qui` : `ide`, `agents`, ou tout (vide ou `tout`). La lecture
    /// remonte le journal et s'arrête à `limite` lignes : 90 jours de runs ne se
    /// lisent pas en entier ; `suite` est le run d'où repartir (`avant`). Chaque
    /// ligne : le run, son âge (`at`, en ms), qui (`client`, `humain`), l'outil,
    /// la requête et le dossier, la durée, le nombre de résultats, les dix
    /// premiers et ceux qu'on a cliqués (`chemin`, `ligne`, `nom`, `bestSignal`),
    /// et les clics. Les recherches finies seulement : un run en vol n'a pas
    /// encore de journal.
    pub fn recent_searches(&self, backend_id: &str, qui: &str, limite: usize, avant: Option<&str>) -> Result<Value, String> {
        let outils = self.search_tools_of(backend_id)?;
        let qui = match qui {
            "" | "tout" => None,
            "ide" => Some(true),
            "agents" => Some(false),
            autre => return Err(format!("« qui » : ide, agents ou tout, pas « {autre} »")),
        };
        let limite = limite.clamp(1, 200);
        let mut runs = self.journal.runs_de(backend_id);
        runs.reverse();
        let depart = match avant {
            Some(a) => runs.iter().position(|r| r == a).map(|p| p + 1).ok_or_else(|| format!("le run {a} n'est pas dans le journal de {backend_id}"))?,
            None => 0,
        };
        let mut lignes: Vec<Value> = Vec::new();
        let mut suite = None;
        // Le dernier run lu : `suite` y repart, que la page soit pleine ou que
        // la borne des runs lus soit atteinte avant (des recherches rares parmi
        // beaucoup de runs ne décompressent pas tout le journal d'un coup).
        let mut dernier_lu: Option<&String> = None;
        let mut lus = 0;
        for run in &runs[depart..] {
            if lus == RUNS_READ_PER_PAGE {
                suite = dernier_lu.map(|r| json!(r));
                break;
            }
            lus += 1;
            let lu = std::mem::replace(&mut dernier_lu, Some(run));
            let Some(v) = self.journal.lire(backend_id, run) else { continue };
            let appel = &v["appel"];
            let Some(outil) = appel["outil"].as_str() else { continue };
            if !outils.iter().any(|t| t == outil) {
                continue;
            }
            let client = appel["client"].as_str().unwrap_or_default();
            let humain = appel["humain"].as_bool().unwrap_or(client == "ide");
            if qui.is_some_and(|h| h != humain) {
                continue;
            }
            if lignes.len() == limite {
                // Ce run sera le premier de la page suivante.
                suite = lu.map(|r| json!(r));
                break;
            }
            let rendu = lignes_du_rendu(&appel["rendu"]);
            let clics = v["clics"].as_array().cloned().unwrap_or_default();
            let clique = |r: &Value| clics.iter().any(|c| c["uuid"] == r["uuid"]);
            let resultats: Vec<Value> = rendu
                .iter()
                .enumerate()
                .filter(|(k, r)| *k < 10 || clique(*r))
                .map(|(k, r)| json!({ "rang": k + 1, "uuid": r["uuid"], "chemin": r["data"]["file_path"], "ligne": r["data"]["start_line"], "nom": r["data"]["name"], "bestSignal": r["bestSignal"] }))
                .collect();
            let at = self
                .journal
                .fichier(backend_id, run)
                .and_then(|f| std::fs::metadata(f).ok())
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64);
            lignes.push(json!({
                "run": run, "at": at, "client": client, "humain": humain, "outil": outil,
                "query": appel["arguments"]["query"], "scope": appel["arguments"]["scope"],
                "ms": v["fin"]["ms"], "ok": v["fin"]["ok"], "nombre": rendu.len(),
                "resultats": resultats, "clics": clics,
                // La vue recherche sait-elle la rejouer ? Elle appelle un seul outil.
                "relancable": outil == crate::ide::SEARCH_VIEW_TOOL && appel["arguments"]["query"].is_string(),
            }));
        }
        Ok(json!({ "recherches": lignes, "suite": suite, "lus": lus }))
    }

    /// **Un clic sur un résultat d'une recherche** (vue « mes recherches ») : rangé
    /// dans le journal du run de la recherche, sous `clics: [{uuid, rang, at}]`.
    /// Refusé en disant pourquoi, jamais avalé : un run sans journal, un run qui
    /// n'est pas une recherche du backend, un résultat qu'elle n'a pas rendu.
    pub fn record_click(&self, backend_id: &str, run: &str, uuid: &str, rang: Option<u64>) -> Result<Value, String> {
        let outils = self.search_tools_of(backend_id)?;
        if uuid.is_empty() {
            return Err("« uuid » manque : le résultat cliqué".into());
        }
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or_default();
        let element = json!({ "uuid": uuid, "rang": rang, "at": at });
        let n = self.journal.append_to_list(backend_id, run, "clics", element, |o| {
            let appel = o.get("appel").ok_or_else(|| format!("le run {run} n'est pas une recherche : aucun appel d'outil n'y est journalisé"))?;
            let outil = appel["outil"].as_str().unwrap_or_default();
            if !outils.iter().any(|t| t == outil) {
                return Err(format!("le run {run} n'est pas une recherche : « {outil} » n'est pas un outil de recherche de {backend_id}"));
            }
            if !lignes_du_rendu(&appel["rendu"]).iter().any(|r| r["uuid"] == uuid) {
                return Err(format!("le résultat {uuid} n'est pas dans ce que la recherche {run} a rendu"));
            }
            Ok(())
        })?;
        Ok(json!({ "run": run, "clics": n }))
    }

    /// **Épingle un run** d'un backend hébergé (page 06) : son journal ne tombera
    /// jamais, ni par le poids ni par l'âge. Un run sans journal est un refus.
    pub fn epingler_un_run(&self, backend_id: &str, run: &str, raison: &str) -> Result<Value, String> {
        if self.journal.fichier(backend_id, run).is_none() {
            return Err(format!("le run {run} de {backend_id} n'a pas de journal (pas fini, effacé, ou le journal ne suit rien)"));
        }
        let raison = if raison.trim().is_empty() { "épinglé à la demande" } else { raison };
        self.journal.epingler(backend_id, run, raison);
        Ok(json!({ "run": run, "backend": backend_id, "epingle": raison }))
    }

    /// **Arrête un run** d'un backend hébergé, au nom de `by` (C4) : un run
    /// en vol du backend (appel d'outil, réaction, sous-graphe), sinon un run
    /// en fond de l'hôte. Un run qui n'est ni l'un ni l'autre — fini, ou
    /// inconnu — est un refus nommé, et rien ne bouge.
    pub fn stop_run(&self, backend_id: &str, run: &str, by: &str) -> Result<Value, String> {
        let en_vol = self.with_backend_id(backend_id, |b| b.stop_run(run, by))?;
        match en_vol {
            Ok(()) => Ok(json!({ "run": run, "arrete_par": by, "en": "vol" })),
            Err(e) => match self.background.cancel_on_behalf(run, by) {
                Ok(()) => Ok(json!({ "run": run, "arrete_par": by, "en": "fond" })),
                Err(_) => Err(e),
            },
        }
    }

    /// **L'état du démon** : ses backends (ouverts ou non, combien de fois)
    /// et ses sessions. C'est ce que l'outil « état du démon » dira.
    /// **La version des gabarits servis et leur dérive**, par backend enregistré
    /// ([`crate::builtin_templates::health`]) : les manifestes relus sur le disque, sans attendre aucun backend.
    fn templates_health(&self) -> Value {
        let manifestes: Vec<(String, PathBuf)> =
            self.backends.lock().unwrap_or_else(|p| p.into_inner()).values().map(|h| (h.id.clone(), h.manifest.clone())).collect();
        crate::builtin_templates::health(manifestes)
    }

    /// **One name for a repository, everywhere** (21 November 2026, tty's scenario 2): a repository attached to this host
    /// is found by its id, its short name (`repo`, the git repository's folder: `compteur`), its full name (the folder of
    /// its manifest: `code-compteur`), its manifest's path, its root (as given to `code-tree add`) or its manifest's
    /// folder; an unknown name is refused listing the attached ones in both forms. Tasks are not repositories. Gives `{id, repo, name, manifest}`.
    pub fn resoudre_un_depot(&self, nom: &str) -> Value {
        // The full name: the folder of the manifest, the one above its `templates`.
        let complet = |m: &str| {
            Path::new(m)
                .ancestors()
                .find(|a| a.file_name().is_some_and(|n| n == "templates"))
                .and_then(Path::parent)
                .and_then(Path::file_name)
                .map(|n| n.to_string_lossy().to_string())
        };
        // From the table of the hosted backends, not the host's whole state (a measure on 23 November 2026: with 84
        // backends, `state()` read each one's index, 6.5 s per resolution): the id, the manifest, the repository and the
        // branch, the way `state()` finds them, nothing that waits on a backend.
        let hotes: Vec<Arc<Hosted>> = self.backends.lock().unwrap_or_else(|p| p.into_inner()).values().cloned().collect();
        let depots: Vec<Value> = hotes
            .iter()
            .filter(|h| self.tache_de(&h.manifest).is_null())
            .map(|h| {
                let m = h.manifest.to_string_lossy().into_owned();
                let espace = espace_du_manifeste(&h.manifest);
                let dossier = h.manifest.parent().map(Path::to_path_buf);
                let repo = espace
                    .as_deref()
                    .and_then(repo_of)
                    .or_else(|| dossier.as_deref().and_then(repo_of))
                    .or_else(|| espace.as_deref().and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned()));
                let branche = espace.as_deref().and_then(branch_of).or_else(|| dossier.as_deref().and_then(branch_of));
                json!({ "id": h.id, "repo": repo, "name": complet(&m), "manifest": m, "branch": branche })
            })
            .collect();
        // By its paths too (tty, 21 November): the repository's root (its manifest's workspace.root) and the manifest's
        // folder, both canonical; a name that is a path is canonicalized first.
        let canon = |p: &Path| p.canonicalize().ok();
        let chemin_donne = (nom.contains('/')).then(|| canon(Path::new(nom))).flatten();
        let chemins = |d: &Value| -> Vec<std::path::PathBuf> {
            let m = Path::new(d["manifest"].as_str().unwrap_or_default());
            let racine = std::fs::read_to_string(m)
                .ok()
                .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                .and_then(|v| v["workspace"]["root"].as_str().map(std::path::PathBuf::from))
                .and_then(|r| canon(&r));
            let dossier = m.ancestors().find(|a| a.file_name().is_some_and(|n| n == "templates")).and_then(Path::parent).and_then(canon);
            [racine, dossier].into_iter().flatten().collect()
        };
        let trouves: Vec<&Value> = depots
            .iter()
            .filter(|d| {
                [&d["id"], &d["repo"], &d["name"], &d["manifest"]].iter().any(|v| v.as_str() == Some(nom))
                    || chemin_donne.as_ref().is_some_and(|c| chemins(d).contains(c))
            })
            .collect();
        let dire = |d: &Value| match (d["repo"].as_str(), d["name"].as_str()) {
            (Some(r), Some(n)) if r != n => format!("{r} ({n})"),
            (Some(r), _) => r.to_string(),
            (None, Some(n)) => n.to_string(),
            _ => d["id"].as_str().unwrap_or("?").to_string(),
        };
        match trouves.as_slice() {
            [un] => {
                let mut r = (*un).clone();
                r["ok"] = json!(true);
                r
            }
            [] => json!({
                "ok": false,
                "error": format!("aucun dépôt attaché ne s'appelle « {nom} » ; attachés : {}", depots.iter().map(dire).collect::<Vec<_>>().join(", ")),
            }),
            plusieurs => json!({
                "ok": false,
                "error": format!("« {nom} » désigne plusieurs dépôts : {}", plusieurs.iter().map(|d| dire(d)).collect::<Vec<_>>().join(", ")),
            }),
        }
    }

    /// **The machine at a glance** (21 November 2026, recherche's scenario 1: the IDE's overview had neither the agents nor
    /// their folders): the sessions with their Claude name and active view, the table of the folders with the worktrees
    /// found under each, the views opened, the repositories attached, those available, and the tasks.
    /// **What a view has not pushed yet** (`GET /views/diff`, `/vues/diff` its alias, Lucie, 21 November 2026): the commits not pushed and the
    /// uncommitted diff of a view, by its name, of the calling session or of `session=<id>` (read only, for the IDE).
    pub fn view_diff(&self, appelant: Option<&str>, parametres: &std::collections::HashMap<String, String>) -> Result<Value, String> {
        const BORNE: usize = 64 * 1024;
        let p = |k: &str| parametres.get(k).map(String::as_str).filter(|v| !v.is_empty());
        let vue = p("view").or_else(|| p("vue")).ok_or("« view » manque : le nom de la vue (celui qu'open_view rend), ou « backend » avec « manifest »")?;
        // The worktree: the main tree of a repository, or a view the host opened for a session (the caller's, or
        // `session=<id>` for the IDE, read only).
        let (racine, fourche) = if vue == crate::generations::COUCHE_DU_BACKEND {
            let m = p("manifest").ok_or("view=backend demande « manifest » : le dépôt dont l'arbre principal se lit")?;
            let h = self.hosted(Path::new(m))?;
            (self.with_backend(&h, |b| b.prepared().workspace_root())?.ok_or("ce dépôt n'a pas de racine de travail")?, None)
        } else {
            let claude = match p("session") {
                Some(c) => c.to_string(),
                None => self
                    .check_session(appelant)?
                    .claude_session
                    .ok_or("la session qui appelle n'est pas une session Claude Code : donnez « session »")?,
            };
            let fichier = self.fichier_de_vue(&claude).ok_or_else(|| format!("session illisible : « {claude} »"))?;
            let etat: Value = std::fs::read_to_string(&fichier).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({}));
            let ouverte = etat["ouvertes"]
                .as_object()
                .into_iter()
                .flatten()
                .find(|(nom, o)| nom.as_str() == vue || o["layer"].as_str() == Some(vue))
                .map(|(_, o)| o.clone())
                .ok_or_else(|| format!("la session « {claude} » n'a pas de vue ouverte « {vue} »"))?;
            let chemin = ouverte["path"].as_str().map(std::path::PathBuf::from).ok_or("la vue notée n'a pas de chemin")?;
            (chemin, ouverte["fork"].as_str().map(str::to_string))
        };
        let git = |args: &[&str]| -> Result<String, String> {
            let o = std::process::Command::new("git").arg("-C").arg(&racine).args(args).output().map_err(|e| format!("git : {e}"))?;
            // `git diff --no-index` says « different » by its code 1.
            if o.status.success() || (o.status.code() == Some(1) && args.contains(&"--no-index")) {
                Ok(String::from_utf8_lossy(&o.stdout).into_owned())
            } else {
                Err(format!("git {} : {}", args.join(" "), String::from_utf8_lossy(&o.stderr).trim()))
            }
        };
        let borner = |t: String| -> (String, bool) {
            if t.len() <= BORNE {
                return (t, false);
            }
            let mut fin = BORNE;
            while !t.is_char_boundary(fin) {
                fin -= 1;
            }
            (t[..fin].to_string(), true)
        };
        // `--numstat -z -M`: `a\tb\tpath\0`, or `a\tb\t\0old\0new\0` for a rename; `-` for a binary.
        let stat = |sortie: &str| -> Vec<Value> {
            let mut out = Vec::new();
            let mut morceaux = sortie.split('\0').filter(|m| !m.is_empty()).peekable();
            while let Some(m) = morceaux.next() {
                let mut c = m.splitn(3, '\t');
                let (a, r, chemin) = (c.next().unwrap_or_default(), c.next().unwrap_or_default(), c.next().unwrap_or_default());
                let binaire = a == "-" && r == "-";
                let nombre = |x: &str| x.parse::<u64>().ok();
                let mut e = json!({ "path": chemin, "added": nombre(a), "removed": nombre(r) });
                if chemin.is_empty() {
                    let ancien = morceaux.next().unwrap_or_default();
                    e["path"] = json!(morceaux.next().unwrap_or_default());
                    e["from"] = json!(ancien);
                }
                if binaire {
                    e["binary"] = json!(true);
                }
                out.push(e);
            }
            out
        };
        // The commits not pushed: `@{u}..HEAD` when the branch has an upstream, else since its fork.
        let amont = git(&["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"]).ok().map(|a| a.trim().to_string()).filter(|a| !a.is_empty());
        let intervalle = match (&amont, &fourche) {
            (Some(_), _) => Some("@{u}..HEAD".to_string()),
            (None, Some(f)) => Some(format!("{f}..HEAD")),
            (None, None) => None,
        };
        let shas: Vec<(String, String, String)> = match &intervalle {
            Some(i) => git(&["log", "--format=%H%x1f%s%x1f%cI", i])?
                .lines()
                .filter_map(|l| {
                    let mut c = l.split('\u{1f}');
                    Some((c.next()?.to_string(), c.next()?.to_string(), c.next()?.to_string()))
                })
                .collect(),
            None => Vec::new(),
        };
        if let Some(sha) = p("commit") {
            let (sha, _, _) = shas
                .iter()
                .find(|(s, _, _)| s == sha || (sha.len() >= 7 && s.starts_with(sha)))
                .ok_or_else(|| format!("« {sha} » n'est pas un commit non poussé de cette vue"))?;
            let mut args = vec!["show", "--format=", "-M", sha.as_str()];
            if let Some(f) = p("path") {
                args.extend(["--", f]);
            }
            let (patch, truncated) = borner(git(&args)?);
            return Ok(json!({ "sha": sha, "path": p("path"), "patch": patch, "truncated": truncated }));
        }
        let neufs: Vec<String> = git(&["ls-files", "--others", "--exclude-standard"])?.lines().map(str::to_string).filter(|l| !l.is_empty()).collect();
        if let Some(f) = p("path") {
            let (patch, truncated) = if neufs.iter().any(|n| n == f) {
                borner(git(&["diff", "--no-index", "--", "/dev/null", f])?)
            } else {
                borner(git(&["diff", "-M", "HEAD", "--", f])?)
            };
            return Ok(json!({ "path": f, "patch": patch, "truncated": truncated }));
        }
        let mut non_commite = stat(&git(&["diff", "--numstat", "-z", "-M", "HEAD"])?);
        for n in &neufs {
            let lignes = std::fs::read_to_string(racine.join(n)).map(|t| t.lines().count() as u64).ok();
            let mut e = json!({ "path": n, "added": lignes, "removed": 0, "new": true });
            if lignes.is_none() {
                e["binary"] = json!(true);
                e["added"] = Value::Null;
            }
            non_commite.push(e);
        }
        let non_commite = json!({ "stat": non_commite });
        if p("only") == Some("uncommitted") || p("seulement") == Some("non_commite") {
            return Ok(json!({ "path": racine, "uncommitted": non_commite }));
        }
        let mut commits = Vec::new();
        for (sha, sujet, date) in &shas {
            commits.push(json!({ "sha": sha, "subject": sujet, "date": date, "stat": stat(&git(&["show", "--numstat", "-z", "-M", "--format=", sha])?) }));
        }
        Ok(json!({ "path": racine, "upstream": amont, "base": intervalle, "commits": commits, "uncommitted": non_commite }))
    }

    pub fn poste(&self) -> Value {
        let etat = self.state();
        let machine = std::fs::read_to_string("/proc/sys/kernel/hostname").map(|h| h.trim().to_string()).unwrap_or_default();
        // The sessions, each with its Claude name and its active view.
        let sessions: Vec<Value> = self
            .sessions
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .values()
            .map(|s| {
                let active = match &s.default_view {
                    Some(v) => json!({ "name": Self::nom_de_vue(v), "source": "session" }),
                    None => json!({ "name": crate::generations::COUCHE_DU_BACKEND, "source": "default" }),
                };
                json!({
                    "id": s.id,
                    "client": s.client,
                    "pid": s.pid,
                    "opened_at": s.opened_at as u64,
                    "claude": s.claude_session.as_ref().map(|c| json!({ "session_id": c, "name": s.claude_name })),
                    "active_view": active,
                })
            })
            .collect();
        // The table of the folders, with the git worktrees found one level under each.
        let (espace, table) = self.espace_et_table();
        let folders: Vec<Value> = lire_la_table_des_dossiers(&table)
            .unwrap_or_default()
            .into_iter()
            .filter(|(k, _)| k != "_")
            .map(|(dossier, session)| {
                let chemin = espace.join(&dossier);
                let mut worktrees: Vec<String> = std::fs::read_dir(&chemin)
                    .map(|d| d.flatten().map(|e| e.path()).filter(|p| p.join(".git").exists()).map(|p| p.display().to_string()).collect())
                    .unwrap_or_default();
                worktrees.sort();
                json!({ "folder": dossier, "session": session, "exists": chemin.is_dir(), "worktrees": worktrees })
            })
            .collect();
        // The views open_view opened, for every session, read in the kept states.
        let en_ecriture: Vec<String> = self.vues_en_ecriture.lock().unwrap_or_else(|e| e.into_inner()).keys().cloned().collect();
        let mut open_views = Vec::new();
        for e in std::fs::read_dir(self.vues_dir()).into_iter().flatten().flatten() {
            let Some(etat_vue) = std::fs::read_to_string(e.path()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { continue };
            let session_id = e.path().file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            for (nom, o) in etat_vue["ouvertes"].as_object().into_iter().flatten() {
                let couche = o["layer"].as_str();
                open_views.push(json!({
                    "session_id": session_id,
                    "name": nom,
                    "path": o["path"],
                    "branch": o["branch"],
                    "from": o["from"],
                    "fork": o["fork"],
                    "layer": couche,
                    "active": couche.is_some() && etat_vue["active"]["layer"].as_str() == couche,
                    "writing": couche.is_some_and(|c| en_ecriture.iter().any(|x| x == c)),
                }));
            }
        }
        // The repositories attached (tasks are not), with their root.
        let repositories: Vec<Value> = etat["backends"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|b| b["tache"].is_null())
            .map(|b| {
                let m = b["manifest"].as_str().unwrap_or_default();
                let racine = std::fs::read_to_string(m).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v["workspace"]["root"].as_str().map(str::to_string));
                let nom = Path::new(m)
                    .ancestors()
                    .find(|a| a.file_name().is_some_and(|n| n == "templates"))
                    .and_then(Path::parent)
                    .and_then(Path::file_name)
                    .map(|n| n.to_string_lossy().to_string());
                json!({ "id": b["id"], "repo": b["repo"], "name": nom, "manifest": m, "root": racine })
            })
            .collect();
        json!({
            "machine": machine,
            // The chat sessions whose manifest went (plumbing: « Avancé » says them, the chat no more).
            "orphan_tasks": self.orphan_chats.lock().unwrap_or_else(|p| p.into_inner()).clone(),
            "sessions": sessions,
            "folders": folders,
            "open_views": open_views,
            "repositories": repositories,
            "available": etat["available_repos"],
            "tasks": etat["tasks"],
        })
    }

    pub fn state(&self) -> Value {
        #[cfg(test)]
        std::thread::sleep(std::time::Duration::from_millis(self.etat_lent_ms.load(std::sync::atomic::Ordering::SeqCst)));
        self.reap_dead_sessions();
        let hotes: Vec<Arc<Hosted>> = self.backends.lock().unwrap_or_else(|p| p.into_inner()).values().cloned().collect();
        let backends: Vec<Value> = hotes
            .iter()
            .map(|h| {
                // **Sans attendre** : une ouverture ou une fermeture tient le
                // slot en écriture, et l'état de l'hôte ne fait jamais la queue
                // derrière elle ; les appels, eux, le tiennent en lecture et ne
                // l'empêchent pas (lot L5). Ouvert,
                // l'état de ses index (le retard, la reconstruction, les
                // montres, le lot en cours, les morceaux sans texte), lu par
                // `index_states`, qui sait lui-même dire un catalogue occupé.
                // Et les copies locales de gabarits livrés qui en diffèrent
                // (`crate::builtin_templates::drift`), que la page montre.
                let (ouvert, index, derive) = match h.backend.try_read() {
                    Ok(slot) => match slot.as_ref() {
                        Some(b) => {
                            // Kept until an event for this backend, or another instance of it (23 November 2026).
                            let cle = h.manifest.display().to_string();
                            let instance = b as *const _ as *const () as usize;
                            let garde = self.etats_d_index.lock().unwrap_or_else(|p| p.into_inner()).get(&cle).filter(|(i, _, _)| *i == instance).map(|(_, x, d)| (x.clone(), d.clone()));
                            let (index, derive) = match garde {
                                Some(t) => t,
                                None => {
                                    #[cfg(test)]
                                    self.lectures_d_index.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                                    #[cfg(test)]
                                    {
                                        *self.lectures_par_manifeste.lock().unwrap_or_else(|p| p.into_inner()).entry(cle.clone()).or_default() += 1;
                                    }
                                    let index = b.index_states().unwrap_or_else(|e| json!({ "error": e }));
                                    #[cfg(test)]
                                    let index = self.index_force.lock().unwrap_or_else(|p| p.into_inner()).clone().unwrap_or(index);
                                    let t = (index, json!(b.prepared().template_drift()));
                                    // Only a settled index part is kept: one in progress, busy or failing is read again
                                    // at each read, so its progress and its end are never hidden (23 Nov. 2026).
                                    if index_pose(&t.0) {
                                        self.etats_d_index.lock().unwrap_or_else(|p| p.into_inner()).insert(cle, (instance, t.0.clone(), t.1.clone()));
                                    }
                                    t
                                }
                            };
                            (json!(true), index, derive)
                        }
                        None => (json!(false), Value::Null, Value::Null),
                    },
                    Err(_) => (json!(true), json!({ "busy": true, "why": "une ouverture ou une fermeture tient ce backend" }), Value::Null),
                };
                // **Le lieu que tient le backend** : la racine de son espace de
                // travail quand il en déclare une (un manifeste de configuration,
                // hors dépôt, qui indexe un dépôt — la forme de celui de Lucie,
                // vue à la pose du 7 novembre), sinon le dossier de son manifeste.
                let espace = espace_du_manifeste(&h.manifest);
                // Le dépôt git de l'espace de travail, sinon celui du manifeste
                // (une tâche, un banc), sinon le nom du dossier de l'espace.
                let dossier_du_manifeste = h.manifest.parent().map(Path::to_path_buf);
                let repo = espace
                    .as_deref()
                    .and_then(repo_of)
                    .or_else(|| dossier_du_manifeste.as_deref().and_then(repo_of))
                    .or_else(|| espace.as_deref().and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned()));
                let branche = espace.as_deref().and_then(branch_of).or_else(|| dossier_du_manifeste.as_deref().and_then(branch_of));
                // La nature : celle que le manifeste déclare (son gabarit), sinon
                // le repli de l'hôte d'après ce qu'il voit.
                let declare = h
                    .backend
                    .try_read()
                    .ok()
                    .and_then(|s| s.as_ref().map(|b| b.prepared().manifest.kind))
                    .unwrap_or_else(|| kind_du_manifeste(&h.manifest));
                let repli = if espace.is_some() || repo.is_some() { "code" } else { "project" };
                // La racine que sert le backend ouvert (surcharge comprise), sinon celle
                // du fichier. Le slot tenu en écriture (une ouverture ou une fermeture en
                // cours) retombe aussi sur le fichier, comme un backend fermé : pendant cet
                // instant, une surcharge de racine (une vue sur un worktree) n'est pas vue,
                // d'où un faux « racine absente » possible si le fichier nomme un dossier
                // effacé ; jamais un faux silence en régime établi.
                let racine_espace = h
                    .backend
                    .try_read()
                    .ok()
                    .and_then(|s| s.as_ref().and_then(|b| b.prepared().workspace_root()))
                    .or_else(|| espace.clone());
                let racine_absente = racine_espace
                    .as_ref()
                    .filter(|r| !r.is_dir())
                    .map(|r| format!("racine absente : {}", r.display()));
                // La file des écritures rangées sous une fermeture (c7, 15 novembre 2026).
                let file_des_ecritures = {
                    let file = h.file.lock().unwrap_or_else(|p| p.into_inner());
                    json!({
                        "pending": file.attente.len(),
                        "oldest": file.attente.front().map(|e| e.recue.clone()),
                        "replaying": file.rejeu,
                        "replayed": file.rejouees,
                        "expired": file.perimees,
                        "last_replay_failures": file.echecs,
                    })
                };
                let mut b_json = json!({
                    "id": h.id,
                    "manifest": h.manifest,
                    "open": ouvert,
                    "index": index,
                    "template_drift": derive,
                    "opened": h.opened.load(std::sync::atomic::Ordering::SeqCst),
                    "closed": h.closed.load(std::sync::atomic::Ordering::SeqCst),
                    "held_closed": h.held_closed.lock().unwrap_or_else(|p| p.into_inner()).as_ref().map(Fermeture::dire),
                    "write_queue": file_des_ecritures,
                    "manifest_changed": self.manifest_changed(h),
                    "refused": *h.refused.lock().unwrap_or_else(|p| p.into_inner()),
                    "tache": self.tache_de(&h.manifest),
                    // Ce que les gens nomment (Lucie, 7 novembre 2026 : « les gens qui
                    // bossent parlent en branches, PR, worktrees, repos attachés ») :
                    // le dépôt git qui contient le manifeste, et sa branche.
                    // `kind` (Lucie : « séparer les deux notions ») : `memory` pour la
                    // mémoire déclarée, `code` pour un dépôt git, `project` pour un
                    // projet rag3weaver déclaratif sans dépôt (le deck builder).
                    "repo": repo,
                    // **The place it holds** (its workspace root, else none): the page finds a folder it just opened by
                    // this path, since `repo` names the git repository that holds the manifest, not the folder.
                    "root": espace.as_deref().map(|r| r.to_string_lossy().into_owned()),
                    "branch": branche,
                    "kind": declare.map(crate::backend::BackendKind::as_str).unwrap_or(repli),
                    // D'où vient `kind` : le manifeste (son gabarit) ou le repli de
                    // l'hôte, que la page dit (« nature inconnue »).
                    "kind_source": if declare.is_some() { "manifest" } else { "fallback" },
                });
                if let Some(absente) = racine_absente {
                    b_json["racine_absente"] = json!(absente);
                }
                b_json
            })
            .collect();
        let sessions: Vec<Session> = self.sessions.lock().unwrap_or_else(|p| p.into_inner()).values().cloned().collect();
        let (chat_sessions, tasks, available_repos) = self.chat_sessions(&hotes, &backends);
        json!({
            "service": SERVICE,
            "pid": std::process::id(),
            "backends": backends,
            "chat_sessions": chat_sessions,
            "tasks": tasks,
            "available_repos": available_repos,
            "sessions": sessions,
            "closed_dead_sessions": self.closed_dead.load(std::sync::atomic::Ordering::SeqCst),
            "background": self.background_state(),
            // The roles that name no model that resolves (29 November 2026), for « À intervenir », with their choice.
            "roles": { "unresolved": self.unresolved_roles() },
            // The spending of the month (22 November 2026): its alert, for « À intervenir », and its line.
            "spending": {
                "alert": crate::usage_ledger::user_ledger().alert(),
                "line": crate::usage_ledger::user_ledger().summary_line(),
                // The models refused for want of a price: « À intervenir » offers their price card (28 November 2026).
                "unpriced": crate::usage_ledger::user_ledger().waiting_prices(),
            },
        })
    }

    /// **La barre du chat** (ticket « la barre du chat ne se lit pas par
    /// session », modèle tranché par c7 avec Lucie, forme accordée avec everything
    /// declarative, page 02) : trois listes à plat.
    /// - `chat_sessions` : les backends principaux qui ont une conversation ou
    ///   sont ouverts (une mémoire seulement si on lui parle), leur modèle, leur mémoire déclarée
    ///   (`bilans.memoire`) et leur espace (le dépôt de la session) ;
    /// - `tasks` : les tâches (`session` = le backend qui les a ouvertes,
    ///   `parent_task` null tant qu'aucune tâche n'en délègue), l'état de leur
    ///   équipier et `awaits_answer`, leurs espaces (le worktree, et le second
    ///   worktree `code` quand le code est dans un autre dépôt) ;
    /// - `available_repos` : les backends de code ni ouverts, ni tenus par une
    ///   session ou une tâche.
    /// Un espace dit son dépôt, sa branche, sa racine, s'il est chargé, son rag
    /// (`indexed`, `indexing` avec `percent`, `absent`) et, pour une tâche, sa
    /// proposition. Lu sans ouvrir ni attendre de backend.
    fn chat_sessions(&self, hotes: &[Arc<Hosted>], backends: &[Value]) -> (Value, Value, Value) {
        let par_id: HashMap<&str, &Value> = backends.iter().filter_map(|b| Some((b["id"].as_str()?, b))).collect();
        let rag = |b: &Value| -> Value {
            let index = &b["index"];
            let entites: Vec<&Value> = index.as_object().map(|o| o.values().filter(|v| v.is_object()).collect()).unwrap_or_default();
            let en_cours: Option<f64> = entites
                .iter()
                .filter_map(|e| e["text_percent"].as_f64().or_else(|| e["vectors_percent"].as_f64()).filter(|p| *p > 0.0 && *p < 100.0))
                .reduce(f64::min);
            if index["busy"] == true || en_cours.is_some() {
                json!({ "state": "indexing", "percent": en_cours.map(|p| p.round()) })
            } else if entites.iter().any(|e| e["text"].as_str().is_some_and(|t| t != "never")) {
                json!({ "state": "indexed" })
            } else {
                json!({ "state": "absent" })
            }
        };
        let racine = |b: &Value| -> Value {
            let manifest = Path::new(b["manifest"].as_str().unwrap_or_default());
            json!(espace_du_manifeste(manifest).or_else(|| manifest.parent().map(Path::to_path_buf)))
        };
        let espace = |b: &Value, proposal: Option<&str>| -> Value {
            json!({
                "backend": b["id"],
                "repo": b["repo"],
                "branch": b["branch"],
                "path": racine(b),
                "loaded": b["open"] == true,
                "rag": rag(b),
                "proposal": proposal.map(|s| json!({ "state": s })),
            })
        };
        // Ce qu'un backend ouvert déclare, sans attendre son verrou.
        let declare = |id: &str| -> (Value, Option<PathBuf>) {
            hotes
                .iter()
                .find(|h| h.id == id)
                .and_then(|h| {
                    let slot = h.backend.try_read().ok()?;
                    let p = slot.as_ref()?.prepared();
                    let modele = p.manifest.models.get(&crate::model_source::Capability::Llm).map(|m| json!(m.model)).unwrap_or(Value::Null);
                    let memoire = p.manifest.bilans.as_ref().map(|d| {
                        let m = if d.memoire.is_absolute() { d.memoire.clone() } else { p.directory.join(&d.memoire) };
                        m.canonicalize().unwrap_or(m)
                    });
                    Some((modele, memoire))
                })
                .unwrap_or((Value::Null, None))
        };
        let etats = self.teammate_states();
        let taches: Vec<taches::Tache> = self.taches.lock().unwrap_or_else(|p| p.into_inner()).values().cloned().collect();
        let mut tenus: std::collections::HashSet<String> = taches.iter().map(|t| t.id.clone()).collect();
        // Une session : un backend principal qui a une conversation, ou qui est
        // ouvert (une mémoire ouverte n'en est une que si on lui parle : elle est
        // l'enfant des sessions qui la déclarent).
        let occupes: HashMap<String, bool> = self.chats_busy().into_iter().collect();
        let mut sessions = Vec::new();
        for b in backends {
            let Some(id) = b["id"].as_str().map(str::to_string) else { continue };
            let parle = occupes.contains_key(&id);
            if tenus.contains(&id) || !b["tache"].is_null() || !(parle || (b["open"] == true && b["kind"] != "memory")) {
                continue;
            }
            let occupe = occupes.get(&id).copied().unwrap_or(false);
            let (modele, memoire) = declare(&id);
            let memoire = memoire.and_then(|m| backends.iter().find(|b| b["manifest"].as_str().map(Path::new) == Some(m.as_path())));
            sessions.push(json!({
                "id": id,
                "name": session_name(b),
                "model": modele,
                "state": if occupe { json!("running") } else { Value::Null },
                "awaits_answer": false,
                "memory": match memoire {
                    Some(m) => json!({ "backend": m["id"], "rag": m["open"] == true && rag(m)["state"] == "indexed" }),
                    None => json!({ "backend": null, "rag": false }),
                },
                "spaces": [espace(b, None)],
            }));
            tenus.insert(id);
        }
        let mut tasks = Vec::new();
        for t in &taches {
            let Some(b) = par_id.get(t.id.as_str()) else { continue };
            // Le dépôt de la tâche par son dépôt (pas par le dossier du worktree),
            // sa branche, sa racine.
            let mut premier = espace(b, Some("open"));
            premier["repo"] = json!(repo_of(&t.depot));
            premier["branch"] = if t.branche.is_empty() { Value::Null } else { json!(t.branche) };
            premier["path"] = json!(t.workspace.as_ref().filter(|w| w.code.is_none()).map(|w| w.racine.clone()).unwrap_or_else(|| t.arbre.clone()));
            let mut spaces = vec![premier];
            if let Some(c) = t.workspace.as_ref().and_then(|w| w.code.as_ref()) {
                spaces.push(json!({
                    "backend": t.id,
                    "repo": repo_of(&c.depot),
                    // In place, the agent is on her branch: the task has none.
                    "branch": if c.en_place { Value::Null } else { json!(t.branche) },
                    "path": c.arbre,
                    "loaded": b["open"] == true,
                    "rag": rag(b),
                    "proposal": { "state": "open" },
                }));
            }
            let (state, attend) = etats.get(&t.id).copied().map(|(s, a)| (Some(s), a)).unwrap_or((None, false));
            tasks.push(json!({
                "id": t.id,
                "session": t.parent,
                "parent_task": null,
                "name": t.nom,
                "state": state,
                "awaits_answer": attend,
                "spaces": spaces,
            }));
        }
        let disponibles: Vec<Value> = backends
            .iter()
            .filter(|b| b["kind"] == "code" && b["tache"].is_null() && !b["id"].as_str().is_some_and(|i| tenus.contains(i)))
            .map(|b| {
                let mut e = espace(b, None);
                e.as_object_mut().map(|o| o.remove("proposal"));
                e
            })
            .collect();
        (Value::Array(sessions), Value::Array(tasks), Value::Array(disponibles))
    }

    /// **Les runs vivants en fond**, du plus ancien au plus récent : le `--qui`
    /// du registre, en lignes pour l'état du démon.
    fn background_state(&self) -> Value {
        use crate::dataflow::background::Kind;
        Value::Array(
            self.background
                .alive()
                .into_iter()
                .map(|a| {
                    json!({
                        "handle": a.handle,
                        "run": a.run,
                        "kind": match a.kind { Kind::Command => "commande", Kind::Graph => "graphe", Kind::Question => "question" },
                        "parent": a.parent,
                        "caller": a.caller,
                        "tool": a.tool,
                        "message": a.message,
                        "age_s": (a.age.as_secs_f64() * 10.0).round() / 10.0,
                    })
                })
                .collect(),
        )
    }

    /// **Fermer tous les backends** proprement : d'abord les runs en fond,
    /// annulés (cause `host_stopped`) et attendus un temps borné (ils tiennent un
    /// catalogue, qu'un backend fermé sous eux leur retirerait) ; puis leurs
    /// indexations au prochain paquet, leurs réactions, leur catalogue.
    pub fn shutdown(&self) -> Vec<String> {
        self.shut_down.store(true, std::sync::atomic::Ordering::SeqCst);
        let mut erreurs = Vec::new();
        // **Le juge d'abord** (13 novembre 2026) : il appelle les backends, et ses
        // appels écrivaient encore des runs après l'arrêt.
        if let Some(e) = self.arreter_le_juge() {
            erreurs.push(e);
        }
        // La cause est celle du registre : `host_stopped`.
        let annules = self.background.cancel_all();
        if annules > 0 {
            eprintln!("[démon] arrêt : {annules} run(s) en fond annulé(s)");
            let debut = std::time::Instant::now();
            while !self.background.alive().is_empty() && debut.elapsed() < BACKGROUND_STOP_WAIT {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            let restants = self.background.alive();
            if !restants.is_empty() {
                erreurs.push(format!(
                    "{} run(s) en fond encore vivant(s) après {} s d'attente, les backends sont fermés quand même : {}",
                    restants.len(),
                    BACKGROUND_STOP_WAIT.as_secs(),
                    restants.iter().map(|a| format!("{} ({})", a.handle, a.tool)).collect::<Vec<_>>().join(", ")
                ));
            }
        }
        let hosted: Vec<Arc<Hosted>> = self.backends.lock().unwrap_or_else(|p| p.into_inner()).values().cloned().collect();
        for h in hosted {
            let mut slot = match self.ecrire_le_slot(&h) {
                Ok(slot) => slot,
                Err(e) => {
                    erreurs.push(e);
                    continue;
                }
            };
            if let Some(mut backend) = slot.take() {
                if let Err(e) = backend.shutdown() {
                    erreurs.push(format!("{} : {e}", h.manifest.display()));
                }
            }
        }
        // **Le journal des runs, en dernier** (13 novembre 2026) : les journaux des
        // runs finis juste avant s'écrivent maintenant, et rien ne s'écrit après.
        self.journal.vider();
        erreurs
    }

    /// **Le routage HTTP**, en fonction pure : la méthode, le chemin, la
    /// session (l'en-tête), le corps ; rend le statut et le JSON.
    ///
    /// | route | corps | réponse |
    /// |---|---|---|
    /// | `GET /sante` | | le service et son pid |
    /// | `GET /etat` | | backends, sessions et runs en fond |
    /// | `POST /session` | `{client, cell?, keys?}` | `{session}` |
    /// | `DELETE /session` | | `{closed}` |
    /// | `POST /backend/open` (ou `/open`) | `{manifest}` | `{ok, result: {id, reread, describe, reactions}}` ; un manifeste modifié est relu |
    /// | `POST /backend/close` | `{manifest, reason?, until?}` | `{ok, result: {id, closed, held_closed}}` ; la base est lâchée ; avec une raison, la fermeture tient jusqu'à `POST /backend/open` |
    /// | `POST /backend/fts-live-ids` | `{manifest, table}` | `{ok, result: {table, count, ids, token}}` ; les vivants du plein texte et le jeton du même lecteur ; **d'abord ce relevé, ensuite la lecture du graphe, puis maintain** |
    /// | `POST /backend/maintain` avec `dry_run: true` | `{manifest, table, dry_run}` | `{ok, result: {live_docs, graph_docs, orphans, dictionary_texts, token, retries}}` ; le relevé à blanc : la route lit les lignes de la table, rend les orphelins et ne purge rien ; son jeton sert à la purge qui suit ; `retries` dit les lectures reprises parce que la table changeait, et après cinq, le refus « base en écriture continue, relevé impossible à cet instant » n'est pas une panne |
    /// | `POST /backend/maintain` | `{manifest, table, token, purge_ids?, compact?, max_purge_ratio?}` | `{ok, result: {live_docs, requested, purged, absent, merge_rounds, dictionary_texts, before, after, summary}}` ; refusé si la table a changé depuis le relevé, ou si la purge dépasse `max_purge_ratio` (0,5) des vivants ; ordre des verrous : slot, puis catalogue |
    /// | `POST /describe` | `{manifest}` | `{ok, result}` |
    /// | `POST /call` | `{manifest, name, arguments}` | `{ok, result}` ou `{ok: false, error}` |
    pub fn handle(&self, method: &str, path: &str, session: Option<&str>, body: &[u8]) -> (u16, Value) {
        let corps = || -> Result<Value, String> {
            if body.is_empty() {
                return Ok(json!({}));
            }
            serde_json::from_slice(body).map_err(|e| format!("corps JSON illisible : {e}"))
        };
        let manifeste = |v: &Value| -> Result<PathBuf, String> {
            v["manifest"].as_str().map(PathBuf::from).ok_or_else(|| "« manifest » manque : le chemin du backend.json".to_string())
        };
        let statut = |v: &Value| if v["ok"] == json!(true) { 200 } else if v["unknownSession"] == json!(true) { 401 } else { 422 };
        match (method, path) {
            ("GET", "/sante") => (
                200,
                json!({
                    "service": SERVICE,
                    "pid": std::process::id(),
                    // A new epoch at each start: a client resuming the stream sees the host was restarted.
                    "epoch": self.ide_flux().epoch(),
                    "build": crate::daemon_lifecycle::build_id(),
                    "fils_du_moteur": fils_du_moteur(),
                    "gabarits": self.templates_health(),
                    "browser": self.browser_listen.get().map(|r| match r {
                        Ok(e) => json!({ "socket": e.chemin().display().to_string(), "browsers": e.navigateurs() }),
                        Err(e) => json!({ "error": e }),
                    }),
                }),
            ),
            // **What a view has not pushed yet** (Lucie, 21 November 2026, 8 h 2x): read only, for the IDE and every agent.
            // `/vues/diff`: its former name, an alias while the IDE moves over (21 November 2026).
            ("GET", p) if ["/views/diff", "/vues/diff"].iter().any(|r| p == *r || p.starts_with(&format!("{r}?"))) => {
                let r = op_response(self.view_diff(session, &query_params(p)));
                (statut(&r), r)
            }
            // **The pull requests of an agent** (read only): its views' and tasks' branches crossed with `gh pr list`.
            ("GET", p) if p == "/agents/prs" || p.starts_with("/agents/prs?") => {
                let r = op_response(self.agent_prs(&query_params(p)));
                (statut(&r), r)
            }
            ("GET", p) if p == "/agents/prs/diff" || p.starts_with("/agents/prs/diff?") => {
                let r = op_response(self.agent_pr_diff(&query_params(p)));
                (statut(&r), r)
            }
            ("GET", "/poste") => {
                (200, self.poste())
            }
            ("GET", "/etat") => {
                let mut etat = self.state();
                etat["build"] = json!(crate::daemon_lifecycle::build_id());
                // Les fenêtres qui écoutent le flux de l'IDE : une par navigateur quand ses
                // onglets le partagent (`flux-worker.js`), une par page sinon.
                etat["fenetres_du_flux"] = json!(self.ide_flux().fenetres());
                (200, etat)
            }
            ("POST", "/session") => match corps() {
                Ok(v) => {
                    let client = v["client"].as_str().unwrap_or("anonyme").to_string();
                    let cell = v.get("cell").cloned().filter(|c| !c.is_null());
                    let keys = v["keys"].as_array().map(|a| a.iter().filter_map(|k| k.as_str().map(str::to_string)).collect()).unwrap_or_default();
                    // Le démarrage se lit ici, sur la même machine ; un pid sans
                    // /proc lisible ne compte pas : la session n'est pas relevée.
                    let process = v["pid"]
                        .as_u64()
                        .map(|p| p as u32)
                        .and_then(|p| crate::daemon_lifecycle::process_start(p).map(|d| (p, d)));
                    let id = self.open_session(&client, cell, keys, process);
                    // The Claude Code session that calls (its `sessionId`): its view, kept on disk, is found again.
                    if let Some(claude) = v["claude"]["session_id"].as_str().filter(|c| !c.is_empty()) {
                        let gardee = self.vue_gardee(claude);
                        if let Some(s) = self.sessions.lock().unwrap_or_else(|p| p.into_inner()).get_mut(&id) {
                            s.claude_session = Some(claude.to_string());
                            s.claude_name = v["claude"]["name"].as_str().filter(|n| !n.is_empty()).map(str::to_string);
                            if s.default_view.is_none() {
                                s.default_view = gardee;
                            }
                        }
                    }
                    match v.get("view").filter(|w| !w.is_null()).map(|w| self.set_session_view(&id, Some(w.clone()))) {
                        Some(Err(e)) => {
                            self.close_session(&id);
                            (400, json!({ "ok": false, "error": e }))
                        }
                        _ => (200, json!({ "session": id })),
                    }
                }
                Err(e) => (400, json!({ "ok": false, "error": e })),
            },
            // **La coloration par les grammaires** (coloration B, page 12 de
            // codeparsers) : l'écran colore, pas l'agent ; aucun backend n'est ouvert.
            ("POST", "/highlight") => match corps() {
                Ok(v) => (200, highlight(&v)),
                Err(e) => (400, json!({ "ok": false, "error": e })),
            },
            ("DELETE", "/session") => (200, json!({ "closed": session.is_some_and(|s| self.close_session(s)) })),
            // **Un run venu de dehors** (lot 3 des hooks de Claude Code) : un tour
            // d'un agent qui n'est pas le nôtre, journalisé pour que le juge le
            // lise comme un tour du chat. Sous session et jeton, comme un appel.
            ("POST", "/journal/run") => {
                if let Err(e) = self.check_session(session) {
                    return (401, json!({ "ok": false, "unknownSession": true, "error": e }));
                }
                match corps().and_then(|v| self.deposer_un_run_externe(&v)) {
                    Ok(r) => (200, r),
                    Err(e) => (422, json!({ "ok": false, "error": e })),
                }
            }
            ("POST", "/backend/fts-live-ids" | "/backend/maintain") => {
                let (v, m) = match corps().and_then(|v| manifeste(&v).map(|m| (v, m))) {
                    Ok(x) => x,
                    Err(e) => return (400, json!({ "ok": false, "error": e })),
                };
                let reponse = if path == "/backend/maintain" {
                    self.fts_maintain(session, &m, &v)
                } else {
                    match v["table"].as_str() {
                        Some(table) => self.fts_live_ids(session, &m, table),
                        None => json!({ "ok": false, "error": "« table » manque : la table du plein texte (Scope, ou Lucivy_Scope)" }),
                    }
                };
                (statut(&reponse), reponse)
            }
            // **The state of the session's view, now** (the thin client's watch of a view that answered « not
            // ready »): never waits, never reads the catalogue's mutex but by a try.
            ("POST", "/index_state") => {
                let (v, m) = match corps().and_then(|v| manifeste(&v).map(|m| (v, m))) {
                    Ok(x) => x,
                    Err(e) => return (400, json!({ "ok": false, "error": e })),
                };
                let etat = self.check_session(session).and_then(|s| {
                    let cell = cell_of(&s)?;
                    let hosted = self.hosted(&m)?;
                    self.with_backend(&hosted, |b| b.index_state_now(cell.as_ref(), v.get("view"), v["vectors"] == json!(true)))
                        .and_then(|r| r)
                });
                let reponse = op_response(etat);
                (statut(&reponse), reponse)
            }
            ("POST", "/open" | "/backend/open" | "/backend/close" | "/describe" | "/call") => {
                let v = match corps().and_then(|v| manifeste(&v).map(|m| (v, m))) {
                    Ok(x) => x,
                    Err(e) => return (400, json!({ "ok": false, "error": e })),
                };
                let (v, m) = v;
                let mut reponse = match path {
                    "/open" => self.open_avec(session, &m, false),
                    "/backend/open" => self.open(session, &m),
                    "/backend/close" => self.close_avec(session, &m, v["reason"].as_str(), v["until"].as_str(), v["queue_max_age_s"].as_u64()),
                    "/describe" => self.describe(session, &m),
                    _ => match v["name"].as_str() {
                        // `agent`: the agent the client calls for (the Claude Code hook, M7); outside the tool's
                        // arguments, so a tool's caller never reaches it. Absent, the rows carry no author.
                        Some(name) => crate::backend::as_agent(v["agent"].as_str().filter(|a| !a.is_empty()), || {
                            self.call_with_deadline(session, &m, name, v.get("arguments").cloned().unwrap_or(json!({})), v["deadline_ms"].as_u64())
                        }),
                        None => json!({ "ok": false, "error": "« name » manque : l'outil à appeler" }),
                    },
                };
                // Un backend servi sur un manifeste modifié depuis : la réponse
                // le dit, plutôt que de répondre selon l'ancien sans un mot.
                if matches!(path, "/describe" | "/call") && self.hosted_existing(&m).is_some_and(|h| self.manifest_changed(&h)) {
                    reponse["warnings"] = json!([MANIFEST_CHANGED]);
                }
                (statut(&reponse), reponse)
            }
            // **The views of a session** (page 02 of 20 November 2026): on the backend of `manifest`.
            ("POST", "/dossiers/ouvrir") => match corps() {
                Ok(v) => match v["path"].as_str() {
                    Some(p) => {
                        let r = self.ouvrir_un_dossier(session, Path::new(p));
                        let r = if r["ok"] == json!(true) { json!({ "ok": true, "result": r }) } else { r };
                        (statut(&r), r)
                    }
                    None => (400, json!({ "ok": false, "error": "« path » manque : le dossier à ouvrir" })),
                },
                Err(e) => (400, json!({ "ok": false, "error": e })),
            },
            // **Remove a repository** (`code-tree remove`, tty's ticket of 21 November 2026): refused while a task is
            // open, naming it, unless `close_tasks` rejects them first; then it leaves the host's state.
            ("POST", "/depots/retirer") => match corps() {
                Ok(v) => match v["manifest"].as_str() {
                    Some(m) => {
                        let r = op_response(self.retirer_un_depot(Path::new(m), v["close_tasks"] == json!(true)));
                        (statut(&r), r)
                    }
                    None => (400, json!({ "ok": false, "error": "« manifest » manque : le manifeste du dépôt à retirer" })),
                },
                Err(e) => (400, json!({ "ok": false, "error": e })),
            },
            // **Index on demand a folder attached without an index** (archi's page « un agent qui part neutre »).
            #[cfg(feature = "code")]
            ("POST", "/folders/index") => match corps() {
                Ok(v) => match v["path"].as_str() {
                    Some(p) => {
                        let r = op_response(self.index_folder(Path::new(p)));
                        (statut(&r), r)
                    }
                    None => (400, json!({ "ok": false, "error": "« path » manque : le dossier attaché à indexer" })),
                },
                Err(e) => (400, json!({ "ok": false, "error": e })),
            },
            // **« Non merci » to the index of a folder** (archi's page « un agent qui part neutre »).
            #[cfg(feature = "code")]
            ("POST", "/folders/decline-index") => match corps() {
                Ok(v) => match v["path"].as_str() {
                    Some(p) => {
                        let r = op_response(self.decline_index(Path::new(p)));
                        (statut(&r), r)
                    }
                    None => (400, json!({ "ok": false, "error": "« path » manque : le dossier dont l'index est refusé" })),
                },
                Err(e) => (400, json!({ "ok": false, "error": e })),
            },
            ("POST", "/depots/resoudre") => match corps() {
                Ok(v) => match v["name"].as_str() {
                    Some(n) => {
                        let r = self.resoudre_un_depot(n);
                        let r = if r["ok"] == json!(true) { json!({ "ok": true, "result": r }) } else { r };
                        (statut(&r), r)
                    }
                    None => (400, json!({ "ok": false, "error": "« name » manque : le nom du dépôt" })),
                },
                Err(e) => (400, json!({ "ok": false, "error": e })),
            },
            // **The roots granted to the agents** (RootGrants, 21 November 2026): read, and withdrawn.
            ("GET", "/ide/root-grants") => (200, self.root_grants_route()),
            ("POST", "/ide/root-grants/revoke") => match corps() {
                Ok(v) => match (v["agent"].as_str(), v["root"].as_str()) {
                    (Some(agent), Some(root)) => {
                        let r = op_response(self.revoke_root(agent, Path::new(root)).map(|_| json!({ "withdrawn": root, "agent": agent })));
                        (statut(&r), r)
                    }
                    _ => (400, json!({ "ok": false, "error": "« agent » et « root » sont attendus : l'accord à retirer" })),
                },
                Err(e) => (400, json!({ "ok": false, "error": e })),
            },
            ("POST", "/views/close") => {
                let v = match corps().and_then(|v| manifeste(&v).map(|m| (v, m))) {
                    Ok(x) => x,
                    Err(e) => return (400, json!({ "ok": false, "error": e })),
                };
                let (v, m) = v;
                let reponse = match v["name"].as_str() {
                    // A closed view leaves nothing behind by default (c7 for Lucie, 21 November 2026): its generations
                    // are purged, unless `keep: true` (or the former `purge: false`) keeps them.
                    Some(name) => self.close_view(session, &m, name, v["keep"] != json!(true) && v["purge"] != json!(false)),
                    None => json!({ "ok": false, "error": "« name » manque : la vue à fermer" }),
                };
                let reponse = if reponse["ok"] == json!(true) { json!({ "ok": true, "result": reponse }) } else { reponse };
                (statut(&reponse), reponse)
            }
            ("POST", "/views/open") => {
                let v = match corps().and_then(|v| manifeste(&v).map(|m| (v, m))) {
                    Ok(x) => x,
                    Err(e) => return (400, json!({ "ok": false, "error": e })),
                };
                let (v, m) = v;
                let reponse = match v["lot"].as_str() {
                    Some(lot) => self.open_view(session, &m, lot, v["session_dir"].as_str()),
                    None => json!({ "ok": false, "error": "« lot » manque : le nom du lot, qui nomme le worktree" }),
                };
                let reponse = if reponse["ok"] == json!(true) { json!({ "ok": true, "result": reponse }) } else { reponse };
                (statut(&reponse), reponse)
            }
            // **An answer to a call's question** (the MCP path of a graph's questions, 1 December 2026).
            ("POST", "/questions/answer") => {
                let v = match corps() {
                    Ok(v) => v,
                    Err(e) => return (400, json!({ "ok": false, "error": e })),
                };
                if let Err(e) = self.check_session(session) {
                    return (401, json!({ "ok": false, "error": e }));
                }
                let answered = self.answer_question_call(&v);
                (if answered["ok"] == json!(true) { 200 } else { 400 }, answered)
            }
            // **A backend created from a shipped template** (the catalogue's lot 10d2a, 30 November 2026): posed under the
            // host's code roots and opened at once; a name already taken is refused, never overwritten.
            ("POST", "/backends/create") => {
                let v = match corps() {
                    Ok(v) => v,
                    Err(e) => return (400, json!({ "ok": false, "error": e })),
                };
                match (v["template"].as_str(), v["name"].as_str()) {
                    (Some(template), Some(name)) => match self.create_backend(template, name) {
                        Ok(created) => (200, json!({ "ok": true, "result": created })),
                        Err(e) => (400, json!({ "ok": false, "error": e })),
                    },
                    _ => (400, json!({ "ok": false, "error": "« template » and « name » are expected: the shipped template, the new backend's name" })),
                }
            }
            // **The index of the instances**, for the MCP tool `list_instances` (29 November 2026).
            ("POST", "/instances") => {
                let v = match corps() {
                    Ok(v) => v,
                    Err(e) => return (400, json!({ "ok": false, "error": e })),
                };
                (200, self.instances(v["manifest"].as_str()))
            }
            ("POST", "/views" | "/views/use") => {
                let v = match corps().and_then(|v| manifeste(&v).map(|m| (v, m))) {
                    Ok(x) => x,
                    Err(e) => return (400, json!({ "ok": false, "error": e })),
                };
                let (v, m) = v;
                let reponse = if path == "/views" {
                    self.views(session, &m)
                } else {
                    match v["name"].as_str() {
                        Some(name) => self.use_view(session, &m, name),
                        None => json!({ "ok": false, "error": "« name » manque : la vue à rendre active" }),
                    }
                };
                // As `/call`: an answer that holds is under `result`.
                let reponse = if reponse["ok"] == json!(true) { json!({ "ok": true, "result": reponse }) } else { reponse };
                (statut(&reponse), reponse)
            }
            _ => (404, json!({ "ok": false, "error": format!("route inconnue : {method} {path}") })),
        }
    }
}

impl Default for DaemonHost {
    fn default() -> Self {
        Self::new()
    }
}

/// **The machine and the way to its landings, as declared** (O4): `~/.config/rag3weaver/atterrissages.json`,
/// `{"poste"?: …, "chemin": …}` or `{"poste"?: …, "commande": [...]}`; the machine is the hostname unless named.
fn atterrissages_declares() -> Result<(String, VoieDesAtterrissages), String> {
    let home = std::env::var_os("HOME").ok_or("pas de HOME")?;
    let chemin = Path::new(&home).join(".config/rag3weaver/atterrissages.json");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&chemin).map_err(|e| format!("{} : {e}", chemin.display()))?)
        .map_err(|e| format!("{} : {e}", chemin.display()))?;
    let voie = match (v["chemin"].as_str(), v["commande"].as_array()) {
        (Some(c), _) => VoieDesAtterrissages::Fichier(c.into()),
        (None, Some(a)) if !a.is_empty() => VoieDesAtterrissages::Commande(a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()),
        _ => return Err(format!("{} : « chemin » ou « commande » attendu", chemin.display())),
    };
    let poste = match v["poste"].as_str() {
        Some(p) => p.to_string(),
        None => std::fs::read_to_string("/proc/sys/kernel/hostname").map(|h| h.trim().to_string()).map_err(|e| format!("le hostname : {e}"))?,
    };
    Ok((poste, voie))
}

/// **Whether a worktree stands at a landed head, or behind it**: `Err(why)` when its head moved on past it (a worktree
/// kept for the next lot), or when the landed head is unknown here.
fn tete_atterrie(chemin: &Path, tete_deposee: &str) -> Result<(), String> {
    if !chemin.exists() {
        return Ok(());
    }
    let git = |args: &[&str]| std::process::Command::new("git").arg("-C").arg(chemin).args(args).output();
    let tete = git(&["rev-parse", "HEAD"]).ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    match tete {
        Some(t) if t == tete_deposee => Ok(()),
        Some(t) => match git(&["merge-base", "--is-ancestor", &t, tete_deposee]) {
            Ok(o) if o.status.success() => Ok(()),
            Ok(o) if o.status.code() == Some(1) => Err(format!("sa tête {t} a avancé au-delà de la tête atterrie {tete_deposee} : gardée pour le lot suivant")),
            _ => Err(format!("la tête atterrie {tete_deposee} est inconnue ici : gardée")),
        },
        None => Err("sa tête est illisible : gardée".into()),
    }
}

/// The text of the landings, by its way.
fn lire_les_atterrissages(voie: &VoieDesAtterrissages) -> Result<String, String> {
    match voie {
        VoieDesAtterrissages::Fichier(p) => std::fs::read_to_string(p).map_err(|e| format!("les atterrissages {} : {e}", p.display())),
        VoieDesAtterrissages::Commande(c) => {
            let (prog, args) = c.split_first().ok_or("une commande vide")?;
            let o = std::process::Command::new(prog).args(args).output().map_err(|e| format!("les atterrissages par {prog} : {e}"))?;
            if !o.status.success() {
                return Err(format!("les atterrissages par {} : {}", c.join(" "), String::from_utf8_lossy(&o.stderr).trim()));
            }
            Ok(String::from_utf8_lossy(&o.stdout).to_string())
        }
    }
}

/// **The way to this machine's landings** (O4): a file read here, or a command whose output is the file (`ssh`, `cat`…),
/// as the configuration declares; nothing is written in the code about which machine holds the pusher.
#[derive(Debug, Clone)]
pub enum VoieDesAtterrissages {
    Fichier(std::path::PathBuf),
    Commande(Vec<String>),
}

/// A root for the views' targets of a host under test: under the temporary folder, unique to the host.
#[cfg(test)]
fn test_views_target_root() -> std::path::PathBuf {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    std::env::temp_dir().join(format!("rag3weaver-views-targets-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)))
}

/// The gate of the views' background writing (the witnesses): shut until [`PorteDEcriture::relacher`].
#[cfg(test)]
#[derive(Clone, Default)]
pub struct PorteDEcriture(Arc<(Mutex<bool>, std::sync::Condvar)>);

#[cfg(test)]
impl PorteDEcriture {
    pub fn relacher(&self) {
        *self.0 .0.lock().unwrap_or_else(|e| e.into_inner()) = true;
        self.0 .1.notify_all();
    }

    // Waited on by the background writing, which needs the code feature.
    #[cfg_attr(not(feature = "code"), allow(dead_code))]
    fn attendre(&self) {
        let mut ouverte = self.0 .0.lock().unwrap_or_else(|e| e.into_inner());
        while !*ouverte {
            ouverte = self.0 .1.wait(ouverte).unwrap_or_else(|e| e.into_inner());
        }
    }
}

/// The thread that makes a view follow its worktree, and its stop (see `DaemonHost::view_followers`).
/// What wakes the thread of a view that follows its worktree: a kernel event (`sonne`), or its stop (`arret`).
#[cfg(feature = "code")]
#[derive(Default)]
pub(crate) struct FollowerSignal {
    sonne: bool,
    arret: bool,
}

#[cfg(feature = "code")]
pub(crate) struct ViewFollower {
    stop: std::sync::Arc<(Mutex<FollowerSignal>, std::sync::Condvar)>,
    thread: Option<std::thread::JoinHandle<()>>,
    /// The signatures the thread computed since the first writing (each one a `git status`).
    turns: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    /// The rewrites of the layer on a turn woken by a kernel event.
    rewrites_by_event: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    /// The rewrites of the layer on a turn of the slow poll.
    rewrites_by_poll: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

#[cfg(feature = "code")]
impl ViewFollower {
    /// Stops the thread and waits for it (woken: no wait for its second).
    fn stop(mut self) {
        let (etat, cv) = &*self.stop;
        etat.lock().unwrap_or_else(|e| e.into_inner()).arret = true;
        cv.notify_all();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// **The signature of a worktree**: its HEAD, its `git status` (untracked files included), and the time and size of each
/// file the status names. A change of it is a change the view's layer has not written.
#[cfg(feature = "code")]
fn worktree_signature(worktree: &Path) -> String {
    let git = |args: &[&str]| -> String {
        std::process::Command::new("git")
            .arg("-C")
            .arg(worktree)
            .args(args)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
    };
    let tete = git(&["rev-parse", "HEAD"]);
    let statut = git(&["status", "--porcelain=v1", "-z", "--untracked-files=all"]);
    let mut signature = format!("{tete}\u{1f}{statut}");
    for entree in statut.split('\0').filter(|e| e.len() > 3) {
        let chemin = worktree.join(&entree[3..]);
        if let Ok(m) = std::fs::metadata(&chemin) {
            let quand = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_nanos()).unwrap_or(0);
            signature.push_str(&format!("\u{1f}{}:{quand}:{}", entree, m.len()));
        }
    }
    signature
}

/// Writes `v` at `chemin` by a temporary file and a rename, its folder created.
pub(super) fn ecrire_par_renommage(chemin: &Path, v: &Value) -> Result<(), String> {
    let dir = chemin.parent().ok_or_else(|| format!("{} : sans dossier", chemin.display()))?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{} : {e}", dir.display()))?;
    let tmp = chemin.with_extension("json.tmp");
    std::fs::write(&tmp, v.to_string()).and_then(|_| std::fs::rename(&tmp, chemin)).map_err(|e| format!("{} : {e}", chemin.display()))
}

/// The table of the folders (`{folder: session name}`, `_` a comment); absent, it is empty; unreadable, a refusal.
fn lire_la_table_des_dossiers(table: &Path) -> Result<serde_json::Map<String, Value>, String> {
    match std::fs::read_to_string(table) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(serde_json::Map::new()),
        Err(e) => Err(format!("{} : {e}", table.display())),
        Ok(t) => match serde_json::from_str::<Value>(&t) {
            Ok(Value::Object(m)) => Ok(m),
            Ok(_) => Err(format!("{} : un objet {{dossier: session}} attendu", table.display())),
            Err(e) => Err(format!("{} : {e}", table.display())),
        },
    }
}

/// Today's local date, `dd-mm-yyyy`, as the worktrees of the sessions are named.
fn date_locale() -> String {
    std::process::Command::new("date")
        .arg("+%d-%m-%Y")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|d| d.len() == 10)
        .unwrap_or_else(|| "00-00-0000".to_string())
}

/// A path with its `.` and `..` resolved by the letter, without the disk (a guard looks before anything exists).
fn normaliser(p: &Path) -> std::path::PathBuf {
    let mut out = std::path::PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            autre => out.push(autre),
        }
    }
    out
}

/// La cellule d'une session : `{org, project}`, validée. Sans cellule, la
/// cellule par défaut du catalogue.
fn cell_of(session: &Session) -> Result<Option<crate::scope::Scope>, String> {
    let Some(v) = &session.cell else { return Ok(None) };
    let cell: crate::scope::Scope =
        serde_json::from_value(v.clone()).map_err(|e| format!("la cellule de la session « {} » : {e} (attendu {{org, project}})", session.id))?;
    cell.validate()?;
    Ok(Some(cell))
}

/// La réponse d'un message `op` : `{ok, result}` ou `{ok: false, error}`. Une
/// session manquante ou inconnue se marque, pour le statut 401.
/// **La fermeture et sa file sur disque** ; rien à garder, le fichier part. Appelé sous le verrou de
/// la file. Une écriture impossible se dit, et la file reste en mémoire.
fn persister_la_fermeture(hosted: &Hosted, file: &FileDesEcritures) {
    let chemin = fichier_de_fermeture(&hosted.manifest);
    let fermeture = hosted.held_closed.lock().unwrap_or_else(|p| p.into_inner()).as_ref().map(Fermeture::en_json);
    if fermeture.is_none() && file.attente.is_empty() {
        let _ = std::fs::remove_file(&chemin);
        return;
    }
    let disque = FermetureSurDisque { fermeture, file: file.attente.iter().cloned().collect() };
    let ecrit = (|| -> std::io::Result<()> {
        if let Some(d) = chemin.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp = chemin.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(&disque).map_err(std::io::Error::other)?)?;
        std::fs::rename(&tmp, &chemin)
    })();
    if let Err(e) = ecrit {
        eprintln!("[démon] {} : la fermeture et sa file ne s'écrivent pas ({}) : {e} — elles tiennent en mémoire seulement", hosted.manifest.display(), chemin.display());
    }
}

fn op_response(result: Result<Value, String>) -> Value {
    match result {
        Ok(v) => json!({ "ok": true, "result": v }),
        Err(e) if e.starts_with("aucune session") || e.starts_with("session inconnue") => {
            json!({ "ok": false, "error": e, "unknownSession": true })
        }
        Err(e) => {
            // A reopening crossed, or a slot held past its wait: nothing was done, the call may be made again.
            let transient = e.starts_with(REOPENED) || e.ends_with(SLOT_BUSY);
            json!({ "ok": false, "error": e, "transient": transient })
        }
    }
}

/// Ouvrir un backend sur disque, comme `rag3weaver-backend serve`.
fn open_on_disk(prepared: PreparedBackend) -> Result<Backend, String> {
    prepared.open_on_disk()
}

/// Les fils du moteur qu'aura chaque base ouverte, dit au `/sante` : `RAG3WEAVER_DB_THREADS`, sinon le quota du
/// cgroup (sans le moteur natif, rien à dire).
fn fils_du_moteur() -> Value {
    #[cfg(feature = "rag3db-native")]
    return json!(crate::rag3db_connection::db_threads());
    #[cfg(not(feature = "rag3db-native"))]
    return Value::Null;
}

/// **Servir l'hôte** sur un écouteur déjà ouvert, jusqu'à `POST /arret`,
/// puis fermer tous ses backends proprement. Sans jeton : les témoins qui
/// lancent un hôte à la main ; le binaire passe par [`DaemonServer`].
pub fn serve_daemon(host: Arc<DaemonHost>, server: tiny_http::Server, threads: usize) {
    DaemonServer::new(server, threads).serve(host, None)
}

/// Le pas du relevé des sessions dont le client est mort.
const REAP_EVERY: std::time::Duration = std::time::Duration::from_secs(10);
/// Le repos (sans requête ni travail) après lequel l'hôte rend au système la
/// mémoire que l'allocateur garde ([`crate::allocateur::rendre_au_systeme`]).
const REPOS_AVANT_RENDU: std::time::Duration = std::time::Duration::from_secs(60);

/// La réponse à une requête sans le jeton local, ou avec un faux. **403, et
/// pas 401** : 401 dit une session inconnue, que le client rouvre et rejoue.
pub const BAD_TOKEN: &str = "badToken";

/// **L'écoute de l'hôte et sa poignée d'arrêt.** La poignée se prend avant de
/// servir, pour qu'un fil SIGTERM arrête l'hôte sans passer par une requête —
/// qui attendrait un fil libre si tous servent des appels longs.
pub struct DaemonServer {
    server: Arc<tiny_http::Server>,
    stopping: Arc<std::sync::atomic::AtomicBool>,
    threads: usize,
    /// **L'arrêt après inactivité** (18 octobre 2026) : sans requête ni travail en
    /// cours depuis ce délai, l'hôte s'arrête seul et rend sa mémoire. `None` :
    /// jamais. Sous l'unité systemd à socket, l'appel suivant le relance.
    idle: Option<std::time::Duration>,
    activity: Arc<Activite>,
    /// **The public entry** (2 December 2026): `/public/…` without the local token, under its declared table; `None`,
    /// nothing is public.
    public: Option<Arc<crate::public_entry::PublicEntry>>,
}

/// L'activité de l'hôte : l'instant de la dernière requête, et les requêtes en vol
/// (un appel d'outil, un flux de l'IDE ouvert). `GET /sante` n'en est pas : une
/// sonde ne garde pas un hôte en vie.
struct Activite {
    derniere_ms: std::sync::atomic::AtomicU64,
    en_vol: std::sync::atomic::AtomicUsize,
}

impl Activite {
    fn new() -> Self {
        Self { derniere_ms: std::sync::atomic::AtomicU64::new(maintenant_ms()), en_vol: std::sync::atomic::AtomicUsize::new(0) }
    }
    /// Waits until no request is in flight, at most `limit`: the IDE's requests run on threads of their own, and the
    /// host closes its backends only after them (29 November 2026), as it did when they held a worker.
    fn attendre_le_repos(&self, limit: std::time::Duration) {
        let until = std::time::Instant::now() + limit;
        while self.en_vol.load(std::sync::atomic::Ordering::SeqCst) > 0 && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }

    fn entrer(self: &Arc<Self>) -> EnVol {
        self.en_vol.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.derniere_ms.store(maintenant_ms(), std::sync::atomic::Ordering::SeqCst);
        EnVol(self.clone())
    }
    /// Inactif depuis combien de temps, ou `None` s'il y a une requête en vol.
    fn inactif_depuis(&self) -> Option<std::time::Duration> {
        if self.en_vol.load(std::sync::atomic::Ordering::SeqCst) > 0 {
            return None;
        }
        let depuis = maintenant_ms().saturating_sub(self.derniere_ms.load(std::sync::atomic::Ordering::SeqCst));
        Some(std::time::Duration::from_millis(depuis))
    }
}

/// Une requête en vol : la fin de la requête (sa sortie de portée, quel que soit le
/// chemin) la retire et horodate.
struct EnVol(Arc<Activite>);

impl Drop for EnVol {
    fn drop(&mut self) {
        self.0.derniere_ms.store(maintenant_ms(), std::sync::atomic::Ordering::SeqCst);
        self.0.en_vol.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

fn maintenant_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Le délai d'inactivité de l'hôte : `RAG3WEAVER_DAEMON_IDLE_MIN` minutes, 30 par
/// défaut ; 0 : jamais.
pub fn idle_from_env() -> Option<std::time::Duration> {
    let minutes = std::env::var("RAG3WEAVER_DAEMON_IDLE_MIN").ok().and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(30.0);
    (minutes > 0.0).then(|| std::time::Duration::from_secs_f64(minutes * 60.0))
}

/// **Arrêter l'hôte** : plus aucune requête n'est prise, les fils en attente
/// sont débloqués ; un appel en cours finit, puis les backends se ferment.
#[derive(Clone)]
pub struct Stopper {
    server: Arc<tiny_http::Server>,
    stopping: Arc<std::sync::atomic::AtomicBool>,
    threads: usize,
}

impl Stopper {
    pub fn stop(&self) {
        self.stopping.store(true, std::sync::atomic::Ordering::SeqCst);
        for _ in 0..self.threads {
            self.server.unblock();
        }
    }
}

/// Le jeton comparé **à temps constant** : la durée ne dit pas jusqu'où il
/// était juste.
pub(crate) fn same_token(given: &str, expected: &str) -> bool {
    let (a, b) = (given.as_bytes(), expected.as_bytes());
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

impl DaemonServer {
    pub fn new(server: tiny_http::Server, threads: usize) -> Self {
        Self {
            server: Arc::new(server),
            stopping: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            threads: threads.max(1),
            idle: None,
            activity: Arc::new(Activite::new()),
            public: None,
        }
    }

    /// Serve the public entry declared by `entry` (`None`: every public path answers 404).
    pub fn with_public(mut self, entry: Option<Arc<crate::public_entry::PublicEntry>>) -> Self {
        self.public = entry;
        self
    }

    /// S'arrêter seul après `idle` sans requête ni travail en cours (`None` : jamais).
    pub fn with_idle(mut self, idle: Option<std::time::Duration>) -> Self {
        self.idle = idle;
        self
    }

    pub fn stopper(&self) -> Stopper {
        Stopper { server: self.server.clone(), stopping: self.stopping.clone(), threads: self.threads }
    }

    /// **Servir, le jeton local exigé** s'il est donné (marche 4, page C §6) :
    /// chaque requête porte `Authorization: Bearer <jeton>`, sauf
    /// `GET /sante`, que les clients sondent avant de connaître le jeton.
    pub fn serve(self, host: Arc<DaemonHost>, token: Option<String>) {
        use std::sync::atomic::Ordering;
        let stopper = self.stopper();
        // Les bilans de session des backends qui les déclarent (page 04).
        host.se_connaitre();
        host.servir_les_bilans();
        // The views of this machine's landed lots close, every five minutes, when the way is declared (O4).
        host.demarrer_la_fermeture_tiree(std::time::Duration::from_secs(300));
        // Les équipiers que l'arrêt de l'hôte a interrompus reprennent (page
        // 07-novembre-2026-everything-declarative/01, § 1).
        for l in host.reprendre_les_equipiers() {
            eprintln!("[équipier] {l}");
        }
        // Les premiers index des worktrees attachés que l'arrêt de l'hôte a laissés en
        // plan reprennent (c7, 8 novembre 2026, 16 h 09), dans un fil : l'hôte répond
        // pendant que leurs bases s'ouvrent.
        #[cfg(feature = "code")]
        {
            let h = host.clone();
            let _ = std::thread::Builder::new().name("reprise-premiers-index".into()).spawn(move || {
                for l in h.reprendre_les_premiers_index() {
                    eprintln!("[atelier] premier index repris : {l}");
                }
            });
        }
        // Les lignes de boîte pour Codex, livrées par `codex queue` (page 07 § 4).
        host.servir_les_livraisons_codex();
        // **Le relevé des sessions mortes, à un pas régulier** : sans lui, une
        // session de client mort ne se fermerait qu'à la lecture de l'état.
        let releve = {
            let (host, stopping, stopper, activite, idle) =
                (host.clone(), self.stopping.clone(), stopper.clone(), self.activity.clone(), self.idle);
            std::thread::Builder::new()
                .name("demon-releve".into())
                .spawn(move || {
                    let mut ecoule = std::time::Duration::ZERO;
                    let pas = idle.map_or(REAP_EVERY, |d| d.min(REAP_EVERY));
                    let mut retenu: Option<String> = None;
                    // Rendue une fois par entrée au repos ; une requête la réarme.
                    let mut rendue_au_repos = false;
                    while !stopping.load(Ordering::SeqCst) {
                        std::thread::sleep(std::time::Duration::from_millis(200));
                        ecoule += std::time::Duration::from_millis(200);
                        if ecoule >= pas {
                            ecoule = std::time::Duration::ZERO;
                            host.reap_dead_sessions();
                            // **La mémoire rendue au repos** : ce que glibc garde d'un
                            // travail fini revient au système dès que l'hôte se repose,
                            // sans attendre son arrêt (ticket « l'hôte ne rend pas la
                            // mémoire d'un gros index », 19 octobre 2026).
                            match activite.inactif_depuis() {
                                Some(depuis) if depuis >= REPOS_AVANT_RENDU => {
                                    if !rendue_au_repos && host.travail_en_cours().is_none() {
                                        crate::allocateur::rendre_au_systeme("hôte au repos");
                                        rendue_au_repos = true;
                                    }
                                }
                                _ => rendue_au_repos = false,
                            }
                            // **L'arrêt après inactivité** : aucune requête depuis le
                            // délai, aucune en vol, et rien qui retienne (index, montre,
                            // runs en fond). Ce qui retient se dit une fois par cause.
                            if let (Some(delai), Some(depuis)) = (idle, activite.inactif_depuis()) {
                                if depuis >= delai {
                                    match host.travail_en_cours() {
                                        Some(cause) => {
                                            if retenu.as_deref() != Some(cause.as_str()) {
                                                eprintln!("[démon] inactif depuis {} s, mais retenu : {cause}", depuis.as_secs());
                                                retenu = Some(cause);
                                            }
                                        }
                                        None => {
                                            eprintln!(
                                                "[démon] inactif depuis {} s sans travail en cours (délai {} s) : arrêt, la mémoire est rendue",
                                                depuis.as_secs(),
                                                delai.as_secs()
                                            );
                                            stopper.stop();
                                        }
                                    }
                                }
                            }
                        }
                    }
                })
                .expect("le fil du relevé")
        };
        // **La maintenance nocturne du plein texte**, dans un fil à elle : une compaction de grande
        // table ne retarde pas le relevé des sessions. The declared schedules tick there too, every minute.
        let _entretien = {
            let (host, stopping) = (host.clone(), self.stopping.clone());
            std::thread::Builder::new()
                .name("demon-entretien".into())
                .spawn(move || {
                    let mut ecoule = std::time::Duration::ZERO;
                    while !stopping.load(Ordering::SeqCst) {
                        std::thread::sleep(std::time::Duration::from_millis(500));
                        ecoule += std::time::Duration::from_millis(500);
                        if ecoule >= std::time::Duration::from_secs(60) {
                            ecoule = std::time::Duration::ZERO;
                            host.maintenance_periodique(jiff::Zoned::now().datetime());
                            host.scheduled_rendezvous_due(jiff::Timestamp::now());
                        }
                    }
                })
                .expect("le fil de l'entretien")
        };
        // **Receiving never waits behind handling** (30 November 2026, ticket « app.js jamais demandé au premier
        // rendu »): the workers only receive — an IDE request on a thread of its own, the token and the stop checked at
        // once —, and every other request goes by a channel to as many handlers, which read its body and answer it. A
        // request that holds its handler (a body slow to come, a long call) no longer keeps the host from receiving: a
        // page's script is answered while every handler is busy.
        let (envoi, recu) = std::sync::mpsc::channel::<(tiny_http::Request, String, String)>();
        let recu = Arc::new(Mutex::new(recu));
        let traitants: Vec<_> = (0..self.threads)
            .map(|i| {
                let (recu, host, activite) = (recu.clone(), host.clone(), self.activity.clone());
                std::thread::Builder::new()
                    .name(format!("demon-traite-{i}"))
                    .spawn(move || loop {
                        let suivante = recu.lock().unwrap_or_else(|p| p.into_inner()).recv();
                        let Ok((mut request, method, path)) = suivante else { break };
                        let session = request
                            .headers()
                            .iter()
                            .find(|h| h.field.equiv(SESSION_HEADER))
                            .map(|h| h.value.as_str().to_string());
                        let mut body = Vec::new();
                        // In flight once its body is read: a body that never comes holds a handler, never the host's
                        // rest nor its stop.
                        let (status, answer) = match request.as_reader().read_to_end(&mut body) {
                            Err(e) => (400, json!({ "ok": false, "error": format!("corps illisible : {e}") })),
                            Ok(_) => {
                                let _en_vol = (!(method == "GET" && path == "/sante")).then(|| activite.entrer());
                                host.handle(&method, &path, session.as_deref(), &body)
                            }
                        };
                        let _ = request.respond(json_response(status, &answer));
                    })
                    .expect("un fil de traitement du démon")
            })
            .collect();
        let workers: Vec<_> = (0..self.threads)
            .map(|i| {
                let envoi = envoi.clone();
                let (server, host, stopping, stopper, activite) =
                    (self.server.clone(), host.clone(), self.stopping.clone(), stopper.clone(), self.activity.clone());
                let attendu = token.as_ref().map(|t| format!("Bearer {t}"));
                let public = self.public.clone();
                std::thread::Builder::new()
                    .name(format!("demon-{i}"))
                    .spawn(move || {
                        // **The trace of the requests** (30 November 2026, ticket « app.js jamais demandé au premier
                        // rendu »): with RAG3WEAVER_TRACE_REQUETES set, each worker says when it waits, each
                        // request when it is received and by which worker, each IDE request when it is served.
                        let trace = std::env::var_os("RAG3WEAVER_TRACE_REQUETES").is_some();
                        let ms = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
                        while !stopping.load(Ordering::SeqCst) {
                            if trace {
                                eprintln!("[trace] {} fil {i} attend", ms());
                            }
                            let Ok(request) = server.recv() else { break };
                            if stopping.load(Ordering::SeqCst) {
                                let _ = request.respond(json_response(503, &json!({ "ok": false, "error": "l'hôte s'arrête" })));
                                break;
                            }
                            let method = request.method().as_str().to_string();
                            let url = request.url().to_string();
                            let path = url.split('?').next().unwrap_or("").to_string();
                            let en_vol = (!(method == "GET" && path == "/sante")).then(|| activite.entrer());
                            if trace {
                                eprintln!("[trace] {} fil {i} reçoit {method} {path} de {:?}", ms(), request.remote_addr());
                            }
                            // **The public entry has its own door** (2 December 2026): no local token, its declared table
                            // and its bounds; a thread of its own per request, at most `MAX_IN_FLIGHT` at once.
                            if crate::public_entry::is_public(&path) {
                                // The place is taken once, here, and moved into the request's thread, which keeps it until
                                // the request is done: no window between reception and handling where the bound could be
                                // passed. The full door answers 503 at once, without a thread.
                                let place = match public.as_ref().map(|p| p.reserve()) {
                                    Some(None) => {
                                        crate::public_entry::refuse_busy(request);
                                        continue;
                                    }
                                    Some(Some(place)) => Some(place),
                                    None => None,
                                };
                                let (host, public) = (host.clone(), public.clone());
                                let servie = std::thread::Builder::new().name("public-requete".into()).spawn(move || {
                                    let _en_vol = en_vol;
                                    let _place = place;
                                    crate::public_entry::serve(public.as_deref(), &host, request);
                                });
                                if let Err(e) = servie {
                                    eprintln!("[démon] une requête publique sans fil : {e}");
                                }
                                continue;
                            }
                            // L'IDE a sa propre porte : le jeton par le cookie de
                            // l'entrée, ou l'en-tête (`crate::ide`).
                            // **A page's request never waits behind another** (29 November 2026): a chat turn holds its
                            // request until the turn ends, and a window opened meanwhile waited for its script on a host
                            // whose workers were all held. Served on a thread of its own, with its activity; the worker
                            // receives the next request at once.
                            if crate::ide::est_a_lui(&path) {
                                let (host, attendu) = (host.clone(), attendu.clone());
                                let servie = std::thread::Builder::new().name("ide-requete".into()).spawn(move || {
                                    let _en_vol = en_vol;
                                    let debut = std::time::Instant::now();
                                    let p = if trace { path.clone() } else { String::new() };
                                    crate::ide::servir(&host, request, attendu.as_deref());
                                    if trace {
                                        eprintln!("[trace] {} servie {p} en {} ms", ms(), debut.elapsed().as_millis());
                                    }
                                });
                                if let Err(e) = servie {
                                    eprintln!("[démon] une requête de l'IDE sans fil : {e}");
                                }
                                continue;
                            }
                            if let Some(attendu) = &attendu {
                                let porte = request
                                    .headers()
                                    .iter()
                                    .find(|h| h.field.equiv("Authorization"))
                                    .is_some_and(|h| same_token(h.value.as_str(), attendu));
                                if !porte && !(method == "GET" && path == "/sante") {
                                    let _ = request.respond(json_response(
                                        403,
                                        &json!({ "ok": false, BAD_TOKEN: true, "error": "jeton local absent ou faux : \
                                            il est dans daemon.json, à envoyer en Authorization: Bearer" }),
                                    ));
                                    continue;
                                }
                            }
                            if method == "POST" && path == STOP {
                                let _ = request.respond(json_response(200, &json!({ "stopping": true })));
                                stopper.stop();
                                break;
                            }
                            drop(en_vol);
                            if envoi.send((request, method, path)).is_err() {
                                break;
                            }
                        }
                    })
                    .expect("un fil du démon")
            })
            .collect();
        drop(envoi);
        for worker in workers {
            let _ = worker.join();
        }
        // The workers gone, the channel closes: each handler ends its request, then stops — waited for five seconds at
        // most: a handler held by a body that never comes does not hold the host's stop (it ends with its connection).
        let (fini, attente) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for traitant in traitants {
                let _ = traitant.join();
            }
            let _ = fini.send(());
        });
        let _ = attente.recv_timeout(std::time::Duration::from_secs(5));
        self.activity.attendre_le_repos(std::time::Duration::from_secs(60));
        let _ = releve.join();
        for erreur in host.shutdown() {
            eprintln!("[démon] fermeture : {erreur}");
        }
    }
}

fn json_response(status: u16, value: &Value) -> tiny_http::Response<std::io::Cursor<Vec<u8>>> {
    tiny_http::Response::from_string(value.to_string())
        .with_status_code(status)
        .with_header(tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).expect("en-tête littéral"))
}

/// **Les runs lus au plus par une page de « mes recherches »** : au-delà, la page
/// rend ce qu'elle a et `suite` sur le dernier lu (relecture d'everything
/// declarative, 8 novembre 2026).
const RUNS_READ_PER_PAGE: usize = 2000;

/// Les lignes du rendu d'une recherche journalisé : la liste elle-même, ou sous
/// `result` / `results` (l'enveloppe d'une lecture du catalogue, `{status,
/// result}`).
fn lignes_du_rendu(rendu: &Value) -> &[Value] {
    match rendu {
        Value::Array(a) => a,
        Value::Object(o) => o.get("result").or_else(|| o.get("results")).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]),
        _ => &[],
    }
}

/// **A witness's host closes its bases when its witness ends** (c7 and codeparsers, 2 Dec 2026: a teammate's loop
/// holds its host while it waits for its mailbox, so the host was never dropped, and ~20 descriptors stayed open per
/// witness until « Too many open files »). The hosts a witness's thread started are shut down when that thread ends.
#[cfg(all(test, unix, feature = "code"))]
struct WitnessHosts(Vec<std::sync::Weak<DaemonHost>>);

#[cfg(all(test, unix, feature = "code"))]
impl Drop for WitnessHosts {
    fn drop(&mut self) {
        // In a thread of its own: this thread's other locals are being destroyed, and shutting down reads some.
        let hosts: Vec<Arc<DaemonHost>> = self.0.drain(..).filter_map(|w| w.upgrade()).collect();
        if !hosts.is_empty() {
            let _ = std::thread::spawn(move || {
                for host in hosts {
                    let _ = host.shutdown();
                }
            })
            .join();
        }
    }
}

#[cfg(all(test, unix, feature = "code"))]
thread_local! {
    static WITNESS_HOSTS: std::cell::RefCell<WitnessHosts> = const { std::cell::RefCell::new(WitnessHosts(Vec::new())) };
}

impl DaemonHost {
    /// A witness's host (`chat_qui_code::hote`): shut down when the thread of its witness ends.
    #[cfg(all(test, unix, feature = "code"))]
    pub(crate) fn closes_with_its_witness(mut self) -> Self {
        self.closes_with_its_witness = true;
        self
    }

    /// Kept by the thread that starts it, to be shut down when that thread ends, if it is a witness's host.
    pub(crate) fn watched_by_its_witness(self: &Arc<Self>) {
        #[cfg(all(test, unix, feature = "code"))]
        if self.closes_with_its_witness {
            let current = std::thread::current().id();
            // A repository chat or another transient caller may start a teammate on this host.
            // Its exit must not close the witness's journal or bases while their owner still lives.
            if *self.witness_thread.get_or_init(|| current) != current {
                return;
            }
            let _ = WITNESS_HOSTS.try_with(|hosts| {
                let mut hosts = hosts.borrow_mut();
                if !hosts.0.iter().any(|w| std::ptr::eq(w.as_ptr(), Arc::as_ptr(self))) {
                    hosts.0.push(Arc::downgrade(self));
                }
            });
        }
    }
}

/// **Un hôte qu'on laisse tomber vide son journal** (13 novembre 2026) : les journaux
/// des runs finis juste avant s'écrivent, les fils d'écriture sont attendus, et rien ne
/// s'écrit après (un hôte de témoin lâché sans `shutdown()`, e2e_juge). Ses backends se
/// ferment ensuite par leur propre Drop.
impl Drop for DaemonHost {
    fn drop(&mut self) {
        self.journal.vider();
        // Les suiveurs voient l'hôte parti à leur prochain tour (250 ms au plus) et rendent leur
        // backend : on les attend. Un suiveur qui rend lui-même le dernier Arc de l'hôte (en publiant)
        // n'est pas joint par lui-même.
        let ici = std::thread::current().id();
        for f in std::mem::take(self.suivis.get_mut().unwrap_or_else(|p| p.into_inner())) {
            if f.thread().id() != ici {
                let _ = f.join();
            }
        }
    }
}

/// Le modèle de langage d'une tâche (`/model` du terminal).
mod modele_de_tache;
/// The images joined to a request (24 November 2026).
#[cfg(feature = "daemon")]
pub(crate) mod request_images;

/// Le témoin de la page rendue dans un vrai navigateur.
#[cfg(all(test, unix))]
mod navigateur;

/// L'aperçu d'un composant rechargé à chaud, dans le même navigateur.
#[cfg(all(test, unix, feature = "code"))]
mod apercu_a_chaud;
/// Every line of « À intervenir » carries its action (28 November 2026), its witnesses in their file.
#[cfg(all(test, unix, feature = "code"))]
mod attention_actions_tests;
/// The hive's home as the board of the mock-up (29 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod board_page_tests;
/// The board of the hive's home (29 November 2026), its witnesses in their file.
#[cfg(all(test, unix, feature = "code"))]
mod board_tests;
#[cfg(all(test, unix, feature = "code"))]
mod ide_sur_un_depot;
/// Witnesses: the IDE's routes that grant answer only a human (22 Nov 2026).
#[cfg(all(test, unix, feature = "code"))]
mod human_routes;
/// Witnesses: entering as a human is one gesture (22 Nov 2026).
#[cfg(all(test, unix, feature = "code"))]
mod human_entry;
/// The hive's home on the mock-up's grid, its projects, its shared components, its logo (29 November 2026).
#[cfg(all(test, unix, feature = "code"))]
mod hive_layout_tests;
/// « Lancer » opens a real task whose card appears on the board (30 November 2026, D1), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod hive_launch_tests;
/// The IDE's language flags: English by default, French by a flag, without reloading (2 December 2026).
#[cfg(all(test, unix, feature = "code"))]
mod hive_language_tests;
/// The Workflows page shows the real graphs and opens one in the editor (30 November 2026, W), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod hive_workflows_tests;
/// A card tied to a thread shows its shortcut (30 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod hive_thread_link_tests;
/// The board is live: a task opened elsewhere shows its card without reloading (30 November 2026, D2b), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod hive_board_live_tests;
/// A task's page shows its mailbox as a thread, the editor sends an instruction (30 November 2026, D3), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod hive_task_thread_tests;
/// Shared anchors follow message arrival, navigation and unmount.
#[cfg(all(test, unix, feature = "code"))]
mod hive_anchor_tests;
/// The magnet scroll of the chat and a task's thread (30 November 2026), its witnesses in their file.
#[cfg(all(test, unix, feature = "code"))]
mod hive_magnet_scroll_tests;
/// A finished task reads as its request, one conclusion and folded details (30 November 2026, D3b), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod hive_readable_thread_tests;
/// « Depuis ta dernière visite » reads the host's journal and its report (1 December 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod hive_since_tests;
/// The declared projects on the home: created, a repository plugged in, the board scoped (1 December 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod hive_projects_tests;
/// The demo's path end to end, on a fake model by a real host (1 December 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod hive_demo_path_tests;
/// A folded call says what it found (2 December 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod hive_tool_summary_tests;
/// « Lancer » joins a file to the request (2 December 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod hive_launch_pieces_tests;
/// The task page counts the wait for the model (2 December 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod hive_waiting_model_tests;
/// A task's page hears its stream again after a silence (2 December 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod hive_mute_stream_tests;
/// Les images du README : un générateur `#[ignore]`, pas un témoin.
#[cfg(all(test, unix, feature = "code", feature = "daemon"))]
mod captures_du_readme;
/// L'IDE par le flux : ce que la page demande à l'hôte hors du flux.
#[cfg(all(test, unix, feature = "code"))]
mod ide_par_le_flux;
/// Reproducing « app.js never requested » under load (30 November 2026), played on purpose.
#[cfg(all(test, unix, feature = "code"))]
mod app_js_sous_charge_tests;
/// Mes recherches, avec les clics (8 novembre 2026).
#[cfg(all(test, unix, feature = "code"))]
mod mes_recherches;
/// **The journal since an instant, and the last visit per person** (D5 of the demos' IDE, 30 November 2026).
mod journal;
/// **A trial's cap**, off by default (30 November 2026).
mod trial;

/// L'équipier sur faux modèle (page 07 du 25 octobre 2026).
#[cfg(all(test, unix, feature = "code"))]
mod teammate_tests;
/// The hive's theme, the IDE's default (29 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod theme_ruche_tests;
/// Le chat qui code dans une tâche (page 03 du 25 octobre 2026).
#[cfg(all(test, unix, feature = "code"))]
mod chat_qui_code;
/// Witnesses: a closed task's chat is put away, not called an orphan (22 Nov 2026).
#[cfg(test)]
mod chat_closed_tasks;
/// Witnesses: a request for code in a repository's chat opens the code task (22 Nov 2026).
#[cfg(all(test, unix, feature = "code"))]
mod chat_open_code_task;
/// Witnesses: a code backend's chat starts from the person's project (22 Nov 2026).
#[cfg(test)]
mod chat_project_first;

/// The page follows a request for code to its task (22 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod chat_moves_to_task_tests;
/// A message sent during a turn enters the turn (28 November 2026), its witnesses in their file.
#[cfg(all(test, unix, feature = "code"))]
mod chat_note_mid_turn_tests;
/// The task page shows what the agent does (24 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod task_activity_tests;
/// Le relais contextuel : cible effective, clic et reprise dans le navigateur.
#[cfg(all(test, unix, feature = "code"))]
mod chat_contextuel;
/// The approval card in the IDE (21 November 2026), its witnesses in their file.
#[cfg(all(test, unix, feature = "code"))]
mod ide_card_tests;

/// A request from the IDE asks for the bac (22 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod ide_gate_bac_tests;

/// The card of a root in the IDE (22 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod ide_card_root_tests;

/// The approval card says its command first (22 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod ide_card_command_tests;
/// L'accueil en arbre des agents (21 novembre 2026), ses témoins dans leur fichier.
#[cfg(all(test, unix, feature = "code"))]
mod ide_agents_tests;
/// **`~` and `~/…` unfolded towards `maison`** (22 November 2026); any other path as it is (`~user` is not read).
pub(crate) fn deplier_le_tilde(chemin: &Path, maison: &Path) -> std::path::PathBuf {
    match chemin.to_str() {
        Some("~") => maison.to_path_buf(),
        Some(t) => t.strip_prefix("~/").map(|reste| maison.join(reste)).unwrap_or_else(|| chemin.to_path_buf()),
        None => chemin.to_path_buf(),
    }
}

/// Ouvrir un dossier depuis l'IDE (21 novembre 2026), ses témoins dans leur fichier.
#[cfg(all(test, unix, feature = "code"))]
mod ide_ouvrir_tests;

/// Open a folder typed with `~` (22 November 2026), its witnesses in their file.
#[cfg(all(test, unix, feature = "code"))]
mod create_backend_tests;
#[cfg(all(test, unix, feature = "code"))]
mod call_questions_tests;
#[cfg(all(test, unix, feature = "code"))]
mod list_files_tests;
#[cfg(all(test, unix, feature = "code"))]
mod projects_tests;
#[cfg(all(test, unix, feature = "code"))]
mod open_folder_tilde_tests;

/// Opening a folder leads to its chat (22 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod open_folder_chat_tests;

/// The orphan tasks out of the chat (22 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod orphans_out_of_chat_tests;
/// The public entry through a real host (2 December 2026), its witnesses in their file.
#[cfg(all(test, unix))]
mod public_entry_tests;
/// La page « Poste » (21 novembre 2026), ses témoins dans leur fichier.
#[cfg(all(test, unix, feature = "code"))]
mod ide_poste_tests;
/// A page's files never wait behind a long request (29 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod ide_requests_never_wait_tests;
/// « Atelier » quitte l'écran (21 novembre 2026), ses témoins dans leur fichier.
#[cfg(all(test, unix, feature = "code"))]
mod ide_sans_atelier_tests;
/// The host's index of the instances, rebuilt from the files (29 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod instance_index_tests;
/// « Enregistrer les réglages » writes into the instance (29 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod instance_values_tests;
/// **The agents this host lends a backend's graphs** (30 November 2026, `AgentTurnNode`).
mod agent_adapters;

/// The witnesses of `AgentTurnNode` with our teammate on a role (30 November 2026), each in its file.
#[cfg(all(test, unix, feature = "code", feature = "openai-llm"))]
mod agent_turn_tests;

/// A tool reads its backend's own table (29 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod backend_tables_tests;
/// A graph declares a table in its backend at the end of its call (29 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod declared_tables_tests;
/// The teammate's notice as a card, in the task's page and in the chat (29 November 2026), its witness in its file.
#[cfg(all(test, unix, feature = "code"))]
mod notice_card_tests;
/// The search of a worktree's view, uncommitted work included (21 November 2026), its witnesses in their file.
#[cfg(all(test, unix, feature = "code"))]
mod view_glob_tests;
#[cfg(all(test, unix, feature = "code"))]
mod view_search_tests;

/// The workflow editor's first lot (28 November 2026): a tool's graph read in the IDE, its witnesses in their file.
#[cfg(all(test, unix, feature = "code"))]
mod workflow_editor_tests;

/// **Colorer un texte par les grammaires** (`POST /highlight {text, language}`) :
/// les spans de `codeparsers::syntax_highlighting::highlight`, chacun aux deux
/// décalages, `[debut, fin, sorte, debut_utf16, fin_utf16]` — les octets UTF-8
/// pour le terminal, les unités UTF-16 pour la page, comme les surlignages de la
/// recherche. Une langue que les grammaires ne connaissent pas rend `spans: null`
/// et `language: null` : la page garde son repli.
#[cfg(feature = "code")]
fn highlight(v: &Value) -> Value {
    use codeparsers::syntax_highlighting as sh;
    let texte = v["text"].as_str().unwrap_or_default();
    let demandee = v["language"].as_str().unwrap_or_default();
    let sortes: Vec<&str> = sh::Sorte::TOUTES.iter().map(|s| s.nom()).collect();
    let Some(spans) = sh::highlight(texte, demandee) else {
        return json!({ "ok": true, "language": null, "spans": null, "kinds": sortes, "why": format!("langue non colorée par les grammaires : « {demandee} »") });
    };
    // L'unité UTF-16 de chaque frontière d'octet (un span commence et finit sur une
    // frontière de caractère).
    let mut utf16 = vec![0usize; texte.len() + 1];
    let mut u = 0;
    for (i, c) in texte.char_indices() {
        utf16[i] = u;
        u += c.len_utf16();
    }
    utf16[texte.len()] = u;
    let rendus: Vec<Value> = spans.iter().map(|s| json!([s.debut, s.fin, s.sorte.nom(), utf16[s.debut], utf16[s.fin]])).collect();
    json!({ "ok": true, "language": sh::nom_de_langue(demandee), "spans": rendus, "kinds": sortes })
}

/// Sans la feature `code`, l'hôte n'a pas de grammaires : la page garde son repli.
#[cfg(not(feature = "code"))]
fn highlight(_v: &Value) -> Value {
    json!({ "ok": true, "language": null, "spans": null, "why": "hôte bâti sans la feature code : pas de grammaires" })
}

/// **Le nom d'une session dans la barre**, la règle que la page suivait
/// (`displayName`) : une mémoire, « la mémoire » (d'abord : son `repo` retombe
/// sur le dossier de son manifeste) ; son dépôt ; sinon le dossier de son
/// manifeste ; l'id en dernier recours.
fn session_name(b: &Value) -> Value {
    if b["kind"] == "memory" {
        return json!("la mémoire");
    }
    if !b["repo"].is_null() {
        return b["repo"].clone();
    }
    let dossier = b["manifest"].as_str().and_then(|m| Path::new(m).parent()?.file_name().map(|n| n.to_string_lossy().into_owned()));
    dossier.map(Value::String).unwrap_or_else(|| b["id"].clone())
}

/// **Le dépôt git d'un manifeste** : le nom du dossier de son `--show-toplevel`,
/// gardé une fois lu (un dépôt ne change pas de nom sous l'hôte). `None` hors
/// d'un dépôt git.
fn repo_of(lieu: &Path) -> Option<String> {
    static VUS: std::sync::OnceLock<Mutex<HashMap<PathBuf, Option<String>>>> = std::sync::OnceLock::new();
    let vus = VUS.get_or_init(Default::default);
    if let Some(r) = vus.lock().unwrap_or_else(|p| p.into_inner()).get(lieu) {
        return r.clone();
    }
    let r = git_dans(lieu, &["rev-parse", "--show-toplevel"])
        .and_then(|t| Path::new(&t).file_name().map(|n| n.to_string_lossy().into_owned()));
    vus.lock().unwrap_or_else(|p| p.into_inner()).insert(lieu.to_path_buf(), r.clone());
    r
}

/// La nature qu'un manifeste déclare (`kind`), lue dans le fichier pour un
/// backend pas encore ouvert.
fn kind_du_manifeste(manifest: &Path) -> Option<crate::backend::BackendKind> {
    let m: Value = serde_json::from_slice(&std::fs::read(manifest).ok()?).ok()?;
    serde_json::from_value(m.get("kind")?.clone()).ok()
}

/// La racine de l'espace de travail qu'un manifeste déclare (`workspace.root`),
/// résolue depuis son dossier — lue dans le fichier, pour un backend pas encore
/// ouvert.
fn espace_du_manifeste(manifest: &Path) -> Option<PathBuf> {
    let m: Value = serde_json::from_slice(&std::fs::read(manifest).ok()?).ok()?;
    let racine = PathBuf::from(m["workspace"]["root"].as_str()?);
    Some(if racine.is_absolute() { racine } else { manifest.parent()?.join(racine) })
}

/// **A settled index part** (23 November 2026): no busy catalog nor error, and each entity's text indexed (or not
/// tracked), with no progress under way; only such a part is kept between reads of the host's state.
fn index_pose(index: &Value) -> bool {
    let Some(o) = index.as_object() else { return false };
    if o.contains_key("busy") || o.contains_key("error") {
        return false;
    }
    o.values().filter_map(Value::as_object).filter(|e| e.contains_key("text") || e.contains_key("vectors")).all(|e| {
        let est = |k: &str, permis: &[&str]| e.get(k).is_none_or(|v| v.is_null() || v.as_str().is_some_and(|s| permis.contains(&s)));
        let pas_en_cours = |k: &str| e.get(k).is_none_or(|v| v.is_null() || v.as_f64().is_some_and(|p| p == 0.0 || p >= 100.0));
        est("text", &["ready"])
            && est("vectors", &["ready", "never", "not_declared"])
            && est("relations", &["ready", "never"])
            && pas_en_cours("text_percent")
            && pas_en_cours("vectors_percent")
    })
}

/// La branche que tient le dépôt d'un manifeste, relue à chaque état (elle
/// change) **sans processus** (relecture d'everything declarative : `/ide/etat`
/// ne fait jamais la queue) : le fichier `HEAD` du dépôt, en suivant le `.git`
/// fichier d'un worktree vers son `gitdir`. `None` hors d'un dépôt git ou en tête
/// détachée.
fn branch_of(lieu: &Path) -> Option<String> {
    let mut dossier = lieu;
    let git = loop {
        let g = dossier.join(".git");
        if g.exists() {
            break g;
        }
        dossier = dossier.parent()?;
    };
    let git_dir = if git.is_file() {
        let lien = std::fs::read_to_string(&git).ok()?;
        let cible = PathBuf::from(lien.trim().strip_prefix("gitdir:")?.trim());
        if cible.is_absolute() { cible } else { dossier.join(cible) }
    } else {
        git
    };
    let tete = std::fs::read_to_string(git_dir.join("HEAD")).ok()?;
    tete.trim().strip_prefix("ref: refs/heads/").map(str::to_string)
}

fn git_dans(dossier: &Path, args: &[&str]) -> Option<String> {
    let out = std::process::Command::new("git").arg("-C").arg(dossier).args(args).stderr(std::process::Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|t| !t.is_empty())
}

/// The parameters of a request's query (`?a=b&c=d`), percent-decoded (`%2F`, `+` as a space).
fn query_params(chemin: &str) -> std::collections::HashMap<String, String> {
    fn decoder(t: &str) -> String {
        let octets = t.as_bytes();
        let mut out = Vec::with_capacity(octets.len());
        let mut i = 0;
        while i < octets.len() {
            match octets[i] {
                b'+' => out.push(b' '),
                b'%' if i + 2 < octets.len() => match std::str::from_utf8(&octets[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    Some(o) => {
                        out.push(o);
                        i += 2;
                    }
                    None => out.push(b'%'),
                },
                o => out.push(o),
            }
            i += 1;
        }
        String::from_utf8_lossy(&out).into_owned()
    }
    chemin
        .split_once('?')
        .map(|(_, q)| q)
        .unwrap_or_default()
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (decoder(k), decoder(v))
        })
        .collect()
}

/// **The mark of a folder the host created when it was opened** (23 Nov 2026), a file in its git folder: its first
/// landing of code indexes it ([`DaemonHost::ouvrir_un_dossier`], `land_the_turn`).
pub(crate) const NEW_PROJECT_MARK: &str = "rag3weaver-new-project";

/// Witnesses: every data root follows the host's data folder (22 Nov 2026).
#[cfg(test)]
mod isolated_data_dirs_tests;

#[cfg(test)]
mod tests {
    // A lot's new witness goes in a file of its own, `daemon_host/tests/<lot>.rs` (c7, 21 November 2026).
    #[cfg(all(unix, feature = "code", feature = "rag3db-native", feature = "daemon"))]
    mod open_command;
    mod host_epoch;
    #[cfg(all(unix, feature = "code", feature = "rag3db-native", feature = "daemon"))]
    mod index_on_demand;
    #[cfg(all(unix, feature = "code", feature = "rag3db-native", feature = "daemon"))]
    mod large_attention;
    #[cfg(all(unix, feature = "code", feature = "rag3db-native", feature = "daemon"))]
    mod worktree_reuses_repo_index;
    #[cfg(all(unix, feature = "code", feature = "rag3db-native", feature = "daemon"))]
    mod new_project_index;
    #[cfg(all(unix, feature = "code", feature = "rag3db-native", feature = "daemon"))]
    mod index_offer;
    #[cfg(all(unix, feature = "code", feature = "rag3db-native", feature = "daemon"))]
    mod no_index;

    use super::*;

    /// **La branche d'un dépôt se lit sans processus** : dans un dépôt, la
    /// branche de son `HEAD` ; dans un worktree, celle du `HEAD` de son `gitdir`
    /// (le `.git` y est un fichier) ; le dépôt garde son nom de dossier.
    #[test]
    fn la_branche_d_un_depot_et_d_un_worktree_se_lit_dans_head() {
        let d = tempfile::tempdir().unwrap();
        let depot = d.path().join("atelier");
        std::fs::create_dir_all(depot.join("sous")).unwrap();
        let git = |dir: &Path, args: &[&str]| assert!(std::process::Command::new("git").arg("-C").arg(dir).args(args).status().unwrap().success(), "git {args:?}");
        git(&depot, &["init", "-q", "-b", "principale"]);
        git(&depot, &["config", "user.name", "Personne Test"]);
        git(&depot, &["config", "user.email", "personne@example.org"]);
        std::fs::write(depot.join("sous/backend.json"), "{}").unwrap();
        git(&depot, &["add", "."]);
        git(&depot, &["commit", "-q", "-m", "un"]);
        assert_eq!(branch_of(&depot.join("sous")).as_deref(), Some("principale"));
        assert_eq!(repo_of(&depot.join("sous")).as_deref(), Some("atelier"));
        let arbre = d.path().join("arbre-de-tache");
        git(&depot, &["worktree", "add", "-q", "-b", "agent/salut", arbre.to_str().unwrap()]);
        assert!(arbre.join(".git").is_file(), "un worktree a un .git fichier");
        assert_eq!(branch_of(&arbre.join("sous")).as_deref(), Some("agent/salut"));
        assert_eq!(branch_of(&d.path().join("ailleurs")), None);
    }

    /// **Une session se nomme comme la page la nommait** (G, pose du 8 novembre
    /// 0 h 04 : la mémoire de Lucie paraissait sous son id brut) : son dépôt ;
    /// une mémoire, « la mémoire » ; sinon le dossier de son manifeste.
    #[test]
    fn une_session_se_nomme_par_son_depot_sa_nature_ou_son_dossier() {
        let b = |repo: Value, kind: &str| json!({ "id": "c6dd17bae70f", "repo": repo, "kind": kind, "manifest": "/home/x/.config/rag3weaver/memoire-longue/backend.json" });
        assert_eq!(session_name(&b(json!("rag3db"), "code")), json!("rag3db"));
        assert_eq!(session_name(&b(Value::Null, "memory")), json!("la mémoire"));
        // G, pose de 8 h 31 : le `repo` d'une mémoire retombe sur le dossier de son
        // manifeste (« memory ») ; la nature passe avant.
        assert_eq!(session_name(&b(json!("memory"), "memory")), json!("la mémoire"));
        assert_eq!(session_name(&b(Value::Null, "project")), json!("memoire-longue"));
    }

    /// **Un hôte de test a son propre registre de runs en fond**, jamais
    /// celui du processus : les tests de la lib tournent en parallèle, et un
    /// hôte sur le registre global voyait les runs vivants des autres (l'hôte
    /// inactif s'y croyait retenu, faf94cdfc) — et son arrêt les aurait
    /// annulés (`cancel_all`).
    /// **L'hôte colore par les grammaires** (coloration B, page 12 de codeparsers) :
    /// `POST /highlight {text, language}` rend les spans de
    /// `syntax_highlighting::highlight`, chacun aux deux décalages,
    /// `[debut, fin, sorte, debut_utf16, fin_utf16]` (octets pour le terminal, unités
    /// UTF-16 pour la page), et la liste fermée des sortes. Un texte qui porte un
    /// caractère hors ASCII avant le code sépare les deux décalages. Un alias de fence
    /// (`rs`) se ramène à sa langue ; une langue inconnue rend `spans: null` (le
    /// repli de la page), sans erreur. Aucun backend n'est ouvert.
    #[cfg(feature = "code")]
    #[test]
    fn l_hote_colore_par_les_grammaires_aux_deux_decalages() {
        let host = hote_isole();
        let texte = "// é\nfn main() { let s = \"x\"; }\n";
        let (statut, v) = host.handle("POST", "/highlight", None, json!({ "text": texte, "language": "rs" }).to_string().as_bytes());
        assert_eq!(statut, 200, "{v}");
        assert_eq!(v["language"], "rust", "{v}");
        let spans = v["spans"].as_array().unwrap_or_else(|| panic!("des spans : {v}"));
        let fn_ = texte.find("fn").unwrap();
        let kw = spans.iter().find(|s| s[0] == json!(fn_)).unwrap_or_else(|| panic!("le mot-clé fn à l'octet {fn_} : {v}"));
        assert_eq!(kw[2], "keyword", "{kw}");
        // « é » fait deux octets et une unité UTF-16 : le décalage UTF-16 a un de moins.
        assert_eq!((kw[1].as_u64(), kw[3].as_u64(), kw[4].as_u64()), (Some(fn_ as u64 + 2), Some(fn_ as u64 - 1), Some(fn_ as u64 + 1)), "{kw}");
        assert!(spans.iter().any(|s| s[2] == "comment"), "le commentaire : {v}");
        assert!(spans.iter().any(|s| s[2] == "string"), "la chaîne : {v}");
        assert!(v["kinds"].as_array().is_some_and(|k| k.len() == 15 && k.contains(&json!("other"))), "{v}");
        let (statut, inconnue) = host.handle("POST", "/highlight", None, json!({ "text": "x", "language": "brainfuck" }).to_string().as_bytes());
        assert_eq!((statut, &inconnue["spans"], &inconnue["language"]), (200, &Value::Null, &Value::Null), "{inconnue}");
        assert!(host.state()["backends"].as_array().is_none_or(|b| b.is_empty()), "aucun backend n'a été ouvert");
    }

    /// **L'arrêt de l'hôte écrit les journaux en attente, et plus rien ne s'écrit
    /// après lui** (13 novembre 2026, ticket « le journal des runs écrit après
    /// l'arrêt de son hôte ») : un run finit juste avant `shutdown()`. Son journal
    /// attendait sa grâce de 250 ms dans un fil détaché, que l'arrêt n'attendait
    /// pas : il s'écrivait après, dans un dossier peut-être déjà parti (le résidu
    /// d'e2e_juge). Au retour de `shutdown()`, le journal est écrit ; le dossier
    /// effacé ensuite reste absent.
    #[test]
    fn l_arret_de_l_hote_ecrit_les_journaux_en_attente_et_rien_apres() {
        use crate::events::{Event, EventBus};
        let d = tempfile::tempdir().unwrap();
        let runs = d.path().join("runs");
        let hote = hote_isole().with_runs_root(runs.clone());
        let bus = EventBus::new(64);
        hote.journal_des_runs().suivre("b", &bus);
        std::thread::sleep(std::time::Duration::from_millis(50));
        bus.emit(Event::RunStarted {
            run: "r".into(),
            parent: None,
            kind: "agent".into(),
            name: "le témoin".into(),
            domain: String::new(),
            scope: None,
            target: None,
            role: None,
            step: None,
        });
        bus.emit(Event::RunFinished { run: "r".into(), kind: "agent".into(), ms: 3, ok: true, cause: None, cancelled_by: None });
        // Le temps que le fil du sujet range l'événement, bien moins que la grâce.
        std::thread::sleep(std::time::Duration::from_millis(30));
        let erreurs = hote.shutdown();
        assert!(erreurs.is_empty(), "{erreurs:?}");
        assert!(
            hote.journal_des_runs().fichier("b", "r").is_some(),
            "au retour de shutdown(), le journal du run fini juste avant est écrit"
        );
        std::fs::remove_dir_all(&runs).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(600));
        assert!(!runs.exists(), "un fil du journal a écrit après l'arrêt de l'hôte : {}", runs.display());
    }

    /// **Un hôte qu'on laisse tomber vide aussi son journal** (13 novembre 2026) :
    /// le même run fini juste avant, puis l'hôte lâché sans `shutdown()`, comme
    /// le font les témoins (e2e_juge). Au retour du Drop, le journal est écrit, et
    /// le dossier effacé ensuite reste absent.
    #[test]
    fn un_hote_qu_on_laisse_tomber_ecrit_les_journaux_en_attente_et_rien_apres() {
        use crate::events::{Event, EventBus};
        let d = tempfile::tempdir().unwrap();
        let runs = d.path().join("runs");
        let hote = hote_isole().with_runs_root(runs.clone());
        let journal = hote.journal_des_runs().clone();
        let bus = EventBus::new(64);
        journal.suivre("b", &bus);
        std::thread::sleep(std::time::Duration::from_millis(50));
        bus.emit(Event::RunStarted {
            run: "r".into(),
            parent: None,
            kind: "agent".into(),
            name: "le témoin".into(),
            domain: String::new(),
            scope: None,
            target: None,
            role: None,
            step: None,
        });
        bus.emit(Event::RunFinished { run: "r".into(), kind: "agent".into(), ms: 3, ok: true, cause: None, cancelled_by: None });
        std::thread::sleep(std::time::Duration::from_millis(30));
        drop(hote);
        assert!(journal.fichier("b", "r").is_some(), "au retour du Drop de l'hôte, le journal du run fini juste avant est écrit");
        std::fs::remove_dir_all(&runs).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(600));
        assert!(!runs.exists(), "un fil du journal a écrit après le Drop de l'hôte : {}", runs.display());
    }

    pub(super) fn hote_isole() -> DaemonHost {
        DaemonHost::new().with_background(Arc::new(crate::dataflow::background::Registry::new()))
    }

    /// Un hôte gardé par un jeton, sur un port libre ; rend l'adresse.
    /// Le délai d'une requête de [`demander`] : `/sante`, `/session`, `/arret`, qui répondent
    /// en millisecondes ; dix secondes laissent la marge de la lib entière sous charge.
    pub(super) const DELAI_D_UNE_SONDE: std::time::Duration = std::time::Duration::from_secs(10);

    /// **A window that stops reading does not starve the page of another** (ticket
    /// `docs/recherche/tickets/2026-11-14-le-temoin-du-chat-d-une-tache-rougit-sous-charge.md`). The witnesses' host
    /// serves on two threads. A browser window subscribes to the IDE flux, then stops reading (a page gone, or slow
    /// under load); the host publishes until the window's socket is full. A page then loads as the chat page does:
    /// two `GET /ide/etat` (which count the windows of the flux), then `GET /ide/app.js`. The bundle must come within a
    /// second: a page whose `app.js` never comes stays empty, with nothing in flight and no error.
    #[test]
    fn a_window_that_stops_reading_does_not_starve_the_page_of_another() {
        use std::io::{Read, Write};
        use std::net::TcpStream;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let seconde = std::time::Duration::from_secs(1);
        let tenu = Arc::new(std::sync::Mutex::new(None));
        let pour_regler = tenu.clone();
        let (adresse, _fil) = hote_garde_avec("j", move |h| {
            *pour_regler.lock().unwrap() = Some(h.ide_flux().clone());
            h
        });
        let flux = tenu.lock().unwrap().clone().expect("the host's flux");
        let ecrire = |chemin: &str| {
            let mut s = TcpStream::connect(&adresse).unwrap();
            s.write_all(format!("GET {chemin} HTTP/1.1\r\nHost: x\r\nCookie: rag3weaver_ide=j\r\n\r\n").as_bytes()).unwrap();
            s
        };
        // The window that subscribes, then never reads again.
        let muette = ecrire("/ide/flux");
        let debut = std::time::Instant::now();
        while flux.fenetres() < 1 {
            assert!(debut.elapsed() < std::time::Duration::from_secs(5), "the window never subscribed");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        // The host publishes until the window's socket is full (or 2 000 large events went through).
        let publiees = Arc::new(AtomicUsize::new(0));
        let (f, p) = (flux.clone(), publiees.clone());
        std::thread::spawn(move || {
            let gros = "x".repeat(64 * 1024);
            for _ in 0..2000 {
                f.publier("etat", "x", json!({ "gros": gros }));
                p.fetch_add(1, Ordering::SeqCst);
            }
        });
        let mut avant = usize::MAX;
        while publiees.load(Ordering::SeqCst) != avant && publiees.load(Ordering::SeqCst) < 2000 {
            avant = publiees.load(Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        eprintln!("published before the window's socket filled: {}", publiees.load(Ordering::SeqCst));
        // A page loads, as the chat page does: twice the host's state, then its bundle.
        let _etats = (ecrire("/ide/etat"), ecrire("/ide/etat"));
        std::thread::sleep(std::time::Duration::from_millis(200));
        let t = std::time::Instant::now();
        let mut bundle = ecrire("/ide/app.js");
        bundle.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        let mut premiere = [0u8; 64];
        let lu = bundle.read(&mut premiere).unwrap_or(0);
        let rendu = t.elapsed();
        let tete = String::from_utf8_lossy(&premiere[..lu]).to_string();
        drop(muette);
        assert!(tete.starts_with("HTTP/1.1 200"), "the page's bundle never came ({rendu:?}): {tete:?}");
        assert!(rendu < seconde, "the page's bundle waited {rendu:?} behind a window that stopped reading");
    }

    /// **A page's script never waits behind requests that hold the workers** (30 November 2026, ticket
    /// `docs/tickets/2026-11-30-app-js-jamais-demande-au-premier-rendu.md`): five lots rendered red that day on a page
    /// whose script never came. A host of two workers, both held by requests outside the IDE that never finish (a body
    /// announced and never sent: the worker reads it — over 1024 bytes, since tiny_http reads a smaller body ahead, on
    /// the connection's own thread); the page's script must still be answered within a second.
    #[test]
    fn a_pages_script_is_answered_while_the_workers_are_held() {
        use std::io::{Read, Write};
        let (adresse, fil) = hote_garde("tenu");
        let mut tenues = Vec::new();
        for _ in 0..2 {
            let mut c = std::net::TcpStream::connect(&adresse).unwrap();
            write!(c, "POST /call HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer tenu\r\nContent-Type: application/json\r\nContent-Length: 100000\r\n\r\n{{\"tool\":").unwrap();
            c.flush().unwrap();
            tenues.push(c);
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
        let debut = std::time::Instant::now();
        let mut c = std::net::TcpStream::connect(&adresse).unwrap();
        c.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        write!(c, "GET /ide/app.js HTTP/1.1\r\nHost: x\r\nCookie: rag3weaver_ide=tenu\r\nConnection: close\r\n\r\n").unwrap();
        let mut tete = [0u8; 12];
        let lu = c.read(&mut tete).unwrap_or(0);
        let attendu = debut.elapsed();
        assert!(lu > 0 && tete.starts_with(b"HTTP/1.1 200"), "the script, while the workers are held: {:?} after {attendu:?}", String::from_utf8_lossy(&tete[..lu]));
        assert!(attendu < std::time::Duration::from_secs(1), "the script answered within a second while the workers are held: {attendu:?}");
        drop(tenues);
        let (statut, _) = demander("POST", &format!("http://{adresse}/arret"), Some("tenu"));
        assert_eq!(statut, 200);
        fil.join().unwrap();
    }

    /// **The host stops even while requests hold its handlers** (30 November 2026): two requests outside the IDE whose
    /// body never comes; `POST /arret` answers, and the host's `serve` returns within ten seconds.
    #[test]
    fn the_host_stops_while_requests_hold_its_handlers() {
        use std::io::Write;
        let (adresse, fil) = hote_garde("arret");
        let mut tenues = Vec::new();
        for _ in 0..2 {
            let mut c = std::net::TcpStream::connect(&adresse).unwrap();
            write!(c, "POST /call HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer arret\r\nContent-Type: application/json\r\nContent-Length: 100000\r\n\r\n{{\"tool\":").unwrap();
            c.flush().unwrap();
            tenues.push(c);
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
        let (statut, _) = demander("POST", &format!("http://{adresse}/arret"), Some("arret"));
        assert_eq!(statut, 200, "the stop is received while the handlers are held");
        let (fini, attente) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = fil.join();
            let _ = fini.send(());
        });
        assert!(attente.recv_timeout(std::time::Duration::from_secs(10)).is_ok(), "the host's serve returns within ten seconds while two requests hold its handlers");
        drop(tenues);
    }

    pub(super) fn hote_garde(jeton: &str) -> (String, std::thread::JoinHandle<()>) {
        hote_garde_avec(jeton, |h| h)
    }

    /// [`hote_garde`], l'hôte réglé par `regler` (la racine des tâches d'un
    /// témoin, dans son dossier).
    pub(super) fn hote_garde_avec(jeton: &str, regler: impl FnOnce(DaemonHost) -> DaemonHost) -> (String, std::thread::JoinHandle<()>) {
        // The witnesses' person enters with the host's token, which is also her title here: the routes that grant
        // answer her (human-yes-only, 22 Nov 2026). A witness of a non-human caller gives its host another title.
        let hote = regler(hote_isole().with_user_token(jeton.to_string()));
        let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = ecoute.local_addr().unwrap().to_string();
        let server = tiny_http::Server::from_listener(ecoute, None).unwrap();
        let jeton = jeton.to_string();
        let fil = std::thread::spawn(move || DaemonServer::new(server, 2).serve(Arc::new(hote), Some(jeton)));
        (adresse, fil)
    }

    /// Une requête de témoin vers un hôte : **bornée** à [`DELAI_D_UNE_SONDE`] en tout (ticket
    /// du 8 novembre 2026, un test de l'hôte attendait son hôte par un client sans délai) ; un
    /// hôte qui ne répond pas fait paniquer le témoin en nommant la route et le délai.
    pub(super) fn demander(methode: &str, url: &str, jeton: Option<&str>) -> (u16, Value) {
        let agent = crate::daemon::agent_with_timeout(DELAI_D_UNE_SONDE);
        let muet = |e: ureq::Error| -> ! { panic!("{methode} {url} : sans réponse après {} s ({e})", DELAI_D_UNE_SONDE.as_secs()) };
        let mut r = if methode == "GET" {
            let mut q = agent.get(url);
            if let Some(t) = jeton {
                q = q.header("Authorization", &format!("Bearer {t}"));
            }
            q.call().unwrap_or_else(|e| muet(e))
        } else {
            let mut q = agent.post(url).header("content-type", "application/json");
            if let Some(t) = jeton {
                q = q.header("Authorization", &format!("Bearer {t}"));
            }
            q.send(json!({ "client": "le témoin" }).to_string()).unwrap_or_else(|e| muet(e))
        };
        let statut = r.status().as_u16();
        let texte = r.body_mut().read_to_string().unwrap_or_else(|e| muet(e));
        (statut, serde_json::from_str(&texte).unwrap())
    }

    /// Compare real HTTP bodies with the current worktree, not with another
    /// embedded manifest. The qualification pilot additionally checks Git blobs.
    #[test]
    fn served_ide_assets_match_the_current_worktree() {
        use sha2::Digest;
        let (address, thread) = hote_garde("asset-witness");
        let observed = (|| -> Result<Vec<(&str, Vec<u8>)>, String> {
            let agent = crate::daemon::agent_with_timeout(DELAI_D_UNE_SONDE);
            let mut values = Vec::new();
            for name in ["app.js", "app.css"] {
                let mut response = agent.get(format!("http://{address}/ide/{name}"))
                    .header("Cookie", "rag3weaver_ide=asset-witness")
                    .call().map_err(|e| e.to_string())?;
                if response.status().as_u16() != 200 {
                    return Err(format!("{name}: HTTP {}", response.status()));
                }
                let body = response.body_mut().read_to_string().map_err(|e| e.to_string())?;
                values.push((name, body.into_bytes()));
            }
            Ok(values)
        })();
        let (status, _) = demander("POST", &format!("http://{address}/arret"), Some("asset-witness"));
        assert_eq!(status, 200);
        thread.join().unwrap();
        for (name, body) in observed.expect("HTTP asset bodies") {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("templates/ide/app").join(name);
            let current = std::fs::read(&path).expect("current worktree asset");
            assert!(body == current, "served {name} differs from {}", path.display());
            println!("UI_ASSET_WITNESS {}", serde_json::json!({
                "asset": name, "route": format!("/ide/{name}"), "status": 200,
                "bytes": body.len(), "sha256": format!("{:x}", sha2::Sha256::digest(&body)),
                "source": path,
            }));
        }
    }

    /// **Le jeton local** (marche 4) : `GET /sante` répond sans lui — un client
    /// sonde avant de le connaître — ; tout le reste le demande, refusé en 403
    /// et nommé (401 voudrait dire « session inconnue », que le client rejoue).
    #[test]
    fn un_run_venu_de_dehors_passe_par_la_route_du_journal_sous_session() {
        let d = std::env::temp_dir().join(format!("hote-journal-run-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let host = DaemonHost::new().with_runs_root(d.join("runs"));
        let corps = json!({ "backend": "claude-code", "run": "s1-p2", "genre": "claude_code_turn", "tours": [] }).to_string();
        let (statut, r) = host.handle("POST", "/journal/run", None, corps.as_bytes());
        assert_eq!(statut, 401, "{r}");
        assert_eq!(r["unknownSession"], true);
        let (_, s) = host.handle("POST", "/session", None, br#"{"client":"claude-code-hook"}"#);
        let session = s["session"].as_str().unwrap().to_string();
        let (statut, r) = host.handle("POST", "/journal/run", Some(&session), corps.as_bytes());
        assert_eq!(statut, 200, "{r}");
        assert_eq!((r["backend"].as_str(), r["run"].as_str(), r["genre"].as_str()), (Some("claude-code"), Some("s1-p2"), Some("claude_code_turn")));
        let lu = host.journal_des_runs().lire("claude-code", "s1-p2").unwrap();
        assert_eq!(lu["genre"], "claude_code_turn");
        let (statut, r) = host.handle("POST", "/journal/run", Some(&session), br#"{"manifest":"/nulle/part/backend.json","run":"r","genre":"g"}"#);
        assert_eq!(statut, 422, "{r}");
        assert!(r["error"].as_str().unwrap().contains("n'est pas ouvert"), "{r}");
        for mauvais in [r#"{"backend":"../x","run":"r","genre":"g"}"#, r#"{"backend":"b","run":"","genre":"g"}"#, r#"{"backend":"b","run":"r"}"#] {
            let (statut, r) = host.handle("POST", "/journal/run", Some(&session), mauvais.as_bytes());
            assert_eq!(statut, 422, "{mauvais} : {r}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **`/sante` gives the version of the templates served and their drift** (c7, 20 November 2026: Lucie's hosts
    /// served the fusion of 11 October from copies nothing refreshed, and nothing said so). The embedded templates'
    /// fingerprint, and per registered backend the local copies that differ from the shipped template, by name.
    #[test]
    fn health_gives_the_templates_version_and_their_drift() {
        let host = DaemonHost::new();
        let (statut, sante) = host.handle("GET", "/sante", None, &[]);
        assert_eq!(statut, 200);
        assert!(
            sante["gabarits"]["livres"].as_str().is_some_and(|v| !v.is_empty()),
            "the version of the shipped templates is not given: {sante}"
        );
        assert_eq!(sante["gabarits"]["derive"], json!([]), "no backend, no drift: {sante}");
    }

    #[test]
    fn sans_le_jeton_seule_la_sante_repond() {
        let (adresse, fil) = hote_garde("le-bon");
        let base = format!("http://{adresse}");
        let (statut, sante) = demander("GET", &format!("{base}/sante"), None);
        assert_eq!(statut, 200);
        assert_eq!(sante["service"], SERVICE);
        assert!(sante["build"].as_str().is_some_and(|b| !b.is_empty()), "{sante}");
        for (methode, route, jeton) in [("GET", "/etat", None), ("POST", "/session", None), ("POST", "/session", Some("le-faux"))] {
            let (statut, r) = demander(methode, &format!("{base}{route}"), jeton);
            assert_eq!(statut, 403, "{methode} {route} {jeton:?} : {r}");
            assert_eq!(r[BAD_TOKEN], true, "{r}");
        }
        let (statut, r) = demander("POST", &format!("{base}/session"), Some("le-bon"));
        assert_eq!(statut, 200, "{r}");
        assert!(r["session"].as_str().is_some());
        let (statut, etat) = demander("GET", &format!("{base}/etat"), Some("le-bon"));
        assert_eq!(statut, 200);
        assert_eq!(etat["sessions"].as_array().map(Vec::len), Some(1), "{etat}");
        let (statut, _) = demander("POST", &format!("{base}/arret"), None);
        assert_eq!(statut, 403, "l'arrêt aussi demande le jeton");
        let (statut, _) = demander("POST", &format!("{base}/arret"), Some("le-bon"));
        assert_eq!(statut, 200);
        fil.join().unwrap();
    }

    /// Une requête HTTP brute (pour lire un 303 et ses en-têtes sans suivre
    /// la redirection) ; rend la réponse, en-têtes compris, telle quelle.
    fn brut(adresse: &str, requete: &str, jusqua: &str) -> String {
        use std::io::{Read, Write};
        let mut s = std::net::TcpStream::connect(adresse).unwrap();
        s.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        s.write_all(requete.as_bytes()).unwrap();
        let mut lu = Vec::new();
        let mut tampon = [0u8; 4096];
        while !String::from_utf8_lossy(&lu).contains(jusqua) {
            match s.read(&mut tampon) {
                Ok(0) | Err(_) => break,
                Ok(n) => lu.extend_from_slice(&tampon[..n]),
            }
        }
        String::from_utf8_lossy(&lu).into_owned()
    }

    /// **Les thèmes de l'IDE** (c7, 13 novembre 2026 : tty pose forêt, puis cyberpunk,
    /// cyborg et alien, dans `templates/themes/`, de la forme de daemon). Chaque fichier du
    /// dossier est servi octet pour octet à `/ide/theme/<nom>.json` ; `/ide/themes.json` en
    /// donne la liste, celle du dossier ; un nom inconnu rend 404.
    #[test]
    fn every_templates_theme_is_served_and_an_unknown_one_is_404() {
        let (adresse, fil) = hote_garde("theme");
        let get = |route: &str| {
            let r = brut(&adresse, &format!("GET {route} HTTP/1.1\r\nHost: x\r\nCookie: rag3weaver_ide=theme\r\nConnection: close\r\n\r\n"), "\u{0}");
            let (tete, corps) = r.split_once("\r\n\r\n").unwrap_or((r.as_str(), ""));
            (tete.to_string(), corps.to_string())
        };
        let dossier = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/themes");
        let mut noms: Vec<String> = std::fs::read_dir(&dossier)
            .unwrap()
            .filter_map(|e| {
                let p = e.unwrap().path();
                (p.extension()? == "json").then(|| p.file_stem().unwrap().to_string_lossy().into_owned())
            })
            .collect();
        noms.sort();
        assert!(noms.iter().any(|n| n == "foret") && noms.iter().any(|n| n == "daemon"), "{noms:?}");
        for nom in &noms {
            let (tete, corps) = get(&format!("/ide/theme/{nom}.json"));
            assert!(tete.starts_with("HTTP/1.1 200") && tete.contains("application/json"), "{nom} : {tete}");
            // Since 30 November 2026 a theme is served with its IDE tokens derived from « ruche » when it declares
            // only its principal colour: the file, derived — the same values for the IDE and the terminal.
            let fichier: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dossier.join(format!("{nom}.json"))).unwrap()).unwrap();
            let servi: serde_json::Value = serde_json::from_str(&corps).unwrap_or_else(|e| panic!("/ide/theme/{nom}.json : {e}"));
            assert_eq!(servi, crate::theme_derivation::derive_theme(fichier), "/ide/theme/{nom}.json sert templates/themes/{nom}.json, dérivé");
        }
        let (tete, corps) = get("/ide/themes.json");
        assert!(tete.starts_with("HTTP/1.1 200") && tete.contains("application/json"), "{tete}");
        let mut servis: Vec<String> = serde_json::from_str(&corps).unwrap_or_else(|e| panic!("/ide/themes.json : {e} — {corps}"));
        servis.sort();
        assert_eq!(servis, noms, "la liste des thèmes est celle du dossier");
        for inconnu in ["/ide/theme/inconnu.json", "/ide/theme/daemon", "/ide/theme/.json", "/ide/theme/../themes.json"] {
            let (tete, _) = get(inconnu);
            assert!(tete.starts_with("HTTP/1.1 404"), "{inconnu} : {tete}");
        }
        let (statut, _) = demander("POST", &format!("http://{adresse}/arret"), Some("theme"));
        assert_eq!(statut, 200);
        fil.join().unwrap();
    }

    /// **L'entrée de l'IDE** (page 05 §2, lot A2) : sans jeton, rien ; l'URL
    /// d'entrée avec un faux jeton est refusée ; avec le bon, un 303 vers la
    /// page et le cookie `HttpOnly; SameSite=Lax`. Avec ce cookie seul, la
    /// page, l'état, `/ide/call` (dans la session de l'IDE, sans que la page en
    /// ouvre une) et le flux répondent.
    #[test]
    fn the_ide_enters_by_the_token_and_its_cookie_opens_its_routes() {
        let (adresse, fil) = hote_garde("le-bon");
        let get = |route: &str, cookie: &str| {
            brut(&adresse, &format!("GET {route} HTTP/1.1\r\nHost: x\r\n{cookie}Connection: close\r\n\r\n"), "\r\n\r\n")
        };
        assert!(get("/ide/", "").starts_with("HTTP/1.1 403"), "sans jeton, rien");
        assert!(get("/ide/entrer?jeton=le-faux", "").starts_with("HTTP/1.1 403"));
        let entree = get("/ide/entrer?jeton=le-bon", "");
        assert!(entree.starts_with("HTTP/1.1 303"), "{entree}");
        assert!(entree.contains("Location: /ide/"), "{entree}");
        assert!(entree.contains("Set-Cookie: rag3weaver_ide=le-bon; HttpOnly; SameSite=Lax; Path=/ide"), "{entree}");
        let cookie = "Cookie: autre=1; rag3weaver_ide=le-bon\r\n";
        let page = brut(&adresse, &format!("GET /ide/code/b/fichier/src/lib.rs HTTP/1.1\r\nHost: x\r\n{cookie}Connection: close\r\n\r\n"), "</html>");
        // Toute vue sert une page : la neuve (React, page 08) pour une vue portée — le
        // fichier l'est —, l'ancienne pour les autres ; chacune charge son script.
        assert!(page.starts_with("HTTP/1.1 200") && page.contains("text/html") && (page.contains("/ide/app.js") || page.contains("/ide/page.js")), "toute vue sert la page : {}", &page[..page.len().min(400)]);
        let etat = get("/ide/etat", cookie);
        assert!(etat.starts_with("HTTP/1.1 200"), "{etat}");
        // Un faux cookie ne vaut rien.
        assert!(get("/ide/etat", "Cookie: rag3weaver_ide=le-faux\r\n").starts_with("HTTP/1.1 403"));
        // /ide/call : la réponse de l'hôte (un manifeste absent), pas « aucune session ».
        let corps = json!({ "manifest": "/nulle/part/backend.json", "name": "x", "arguments": {} }).to_string();
        let appel = brut(
            &adresse,
            &format!("POST /ide/call HTTP/1.1\r\nHost: x\r\n{cookie}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corps}", corps.len()),
            "}",
        );
        assert!(!appel.starts_with("HTTP/1.1 403") && !appel.contains("aucune session"), "{appel}");
        assert!(appel.contains("/nulle/part/backend.json"), "l'hôte a répondu sur le manifeste : {appel}");
        // Le flux : l'en-tête SSE, sur une requête qui reste ouverte.
        let flux = brut(&adresse, &format!("GET /ide/flux?sujets=files HTTP/1.1\r\nHost: x\r\n{cookie}\r\n"), ": ide");
        assert!(flux.starts_with("HTTP/1.1 200") && flux.contains("text/event-stream") && flux.contains(": ide"), "{flux}");
        let (statut, _) = demander("POST", &format!("http://{adresse}/arret"), Some("le-bon"));
        assert_eq!(statut, 200);
        fil.join().unwrap();
    }

    /// **Deux fenêtres de l'IDE** (B1, page 05 §7) : la fenêtre B suit le flux, la
    /// fenêtre A lit `main.rs` en brut et l'enregistre par `edit_file` sur son
    /// empreinte ; B reçoit le `FileChanged` de la montre avec la nouvelle
    /// empreinte dans une borne courte, et sa relecture rend le contenu neuf.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn deux_fenetres_l_une_enregistre_l_autre_voit_le_changement() {
        use std::io::{Read, Write};
        let d = tempfile::tempdir().unwrap();
        let (base, arbre) = (d.path().join("base"), d.path().join("arbre"));
        std::fs::create_dir_all(&base).unwrap();
        std::fs::create_dir_all(&arbre).unwrap();
        std::fs::write(arbre.join("main.rs"), "fn depart() {}\n").unwrap();
        let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
        let manifeste = crate::gabarits::jouable::manifeste_jouable(&gabarit, &base).unwrap();
        // La racine du code, à part de la base : la montre ne voit que l'arbre.
        let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
        m["workspace"]["root"] = json!(arbre.to_string_lossy());
        std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let manifeste = manifeste.to_string_lossy().to_string();

        let (adresse, fil) = hote_garde("j");
        let appeler = |nom: &str, args: Value| -> Value {
            let mut r = crate::daemon::agent_de_temoin()
                .post(format!("http://{adresse}/ide/call"))
                .header("Cookie", "rag3weaver_ide=j")
                .header("content-type", "application/json")
                .send(json!({ "manifest": manifeste, "name": nom, "arguments": args }).to_string())
                .unwrap();
            serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
        };
        // Le premier appel ouvre le backend, et monte sa montre.
        let lu = appeler("read_file", json!({ "path": "main.rs", "format": "brut" }));
        assert_eq!(lu["ok"], true, "{lu}");
        let empreinte = lu["result"]["result"]["content_hash"].as_str().unwrap_or_else(|| panic!("la réponse de /ide/call : {lu}")).to_string();
        // Le temps d'un premier balayage de la montre (tous les 250 ms).
        std::thread::sleep(std::time::Duration::from_millis(800));

        // La fenêtre B : le flux des fichiers, lu dans un fil.
        let recu = Arc::new(Mutex::new(String::new()));
        let mut b = std::net::TcpStream::connect(&adresse).unwrap();
        b.write_all(b"GET /ide/flux?sujets=files HTTP/1.1\r\nHost: x\r\nCookie: rag3weaver_ide=j\r\n\r\n").unwrap();
        b.set_read_timeout(Some(std::time::Duration::from_millis(200))).unwrap();
        let (recu_b, fini) = (recu.clone(), Arc::new(std::sync::atomic::AtomicBool::new(false)));
        let fini_b = fini.clone();
        let lecteur = std::thread::spawn(move || {
            let mut tampon = [0u8; 4096];
            while !fini_b.load(std::sync::atomic::Ordering::SeqCst) {
                if let Ok(n) = b.read(&mut tampon) {
                    if n == 0 {
                        break;
                    }
                    recu_b.lock().unwrap().push_str(&String::from_utf8_lossy(&tampon[..n]));
                }
            }
        });
        let debut = std::time::Instant::now();
        while !recu.lock().unwrap().contains(": ide") {
            assert!(debut.elapsed() < std::time::Duration::from_secs(5), "le flux ne s'ouvre pas");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }

        // La fenêtre A enregistre.
        let neuf = "fn depart() {}\nfn arrivee() {}\n";
        let ecrit = appeler("edit_file", json!({ "path": "main.rs", "content": neuf, "expected_hash": empreinte }));
        assert_eq!(ecrit["ok"], true, "{ecrit}");
        let nouvelle = crate::hash::content_hash(neuf);

        // B reçoit le FileChanged de main.rs, avec la nouvelle empreinte, vite.
        let debut = std::time::Instant::now();
        loop {
            let t = recu.lock().unwrap().clone();
            if t.lines().any(|l| l.starts_with("data:") && l.contains("FileChanged") && l.contains("main.rs") && l.contains(&nouvelle)) {
                break;
            }
            assert!(debut.elapsed() < std::time::Duration::from_secs(5), "pas de FileChanged avec {nouvelle} en 5 s : {t}");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        // Et sa relecture rend le contenu neuf.
        let relu = appeler("read_file", json!({ "path": "main.rs", "format": "brut" }));
        // La sortie de l'outil est un cran plus bas que `result` : c'est ce que
        // `appeler()` de la page rend.
        assert_eq!(relu["result"]["result"]["content"], neuf, "{relu}");
        assert_eq!(relu["result"]["result"]["content_hash"], nouvelle);

        fini.store(true, std::sync::atomic::Ordering::SeqCst);
        let _ = lecteur.join();
        let (statut, _) = demander("POST", &format!("http://{adresse}/arret"), Some("j"));
        assert_eq!(statut, 200);
        fil.join().unwrap();
    }

    #[test]
    fn le_jeton_se_compare_entier() {
        assert!(same_token("Bearer abc", "Bearer abc"));
        assert!(!same_token("Bearer abd", "Bearer abc"));
        assert!(!same_token("Bearer ab", "Bearer abc"));
        assert!(!same_token("", "Bearer abc"));
    }

    /// **La poignée d'arrêt** arrête l'hôte sans requête : ce que le fil
    /// SIGTERM du binaire fait.
    #[test]
    fn la_poignee_arrete_sans_requete() {
        let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let server = DaemonServer::new(tiny_http::Server::from_listener(ecoute, None).unwrap(), 3);
        let arret = server.stopper();
        let fil = std::thread::spawn(move || server.serve(Arc::new(hote_isole()), Some("j".into())));
        std::thread::sleep(std::time::Duration::from_millis(100));
        arret.stop();
        fil.join().unwrap();
    }

    /// **La sonde d'un témoin rend la main devant un hôte muet** (9 novembre
    /// 2026) : `demander` par un agent sans délai a figé la lib entière 25 min,
    /// une sonde `/sante` tombée dans l'arrêt d'un hôte (connexion acceptée,
    /// réponse jamais venue). Le faux hôte accepte et ne répond pas : la sonde
    /// rend la main dans son délai, en le disant.
    #[test]
    fn la_sonde_d_un_temoin_rend_la_main_devant_un_hote_muet() {
        let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = ecoute.local_addr().unwrap().to_string();
        std::thread::spawn(move || {
            let (connexion, _) = ecoute.accept().unwrap();
            std::thread::sleep(std::time::Duration::from_secs(60));
            drop(connexion);
        });
        let t0 = std::time::Instant::now();
        let sonde = std::thread::spawn(move || demander("GET", &format!("http://{adresse}/sante"), None));
        while !sonde.is_finished() {
            assert!(t0.elapsed() < std::time::Duration::from_secs(20), "la sonde attend sans fin un hôte muet ({:?})", t0.elapsed());
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let panique = sonde.join().expect_err("un hôte muet ne rend aucune réponse");
        let dit = panique.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(dit.contains("sans réponse après 10 s"), "la sonde dit son délai : {dit}");
    }

    /// **L'arrêt après inactivité** (18 octobre 2026) : sans requête ni travail,
    /// l'hôte s'arrête seul dans son délai ; une sonde `/sante` ne le retient pas,
    /// une requête en vol si (une connexion qui envoie sans finir).
    #[test]
    fn l_hote_inactif_s_arrete_seul_et_une_sonde_ne_le_retient_pas() {
        let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = ecoute.local_addr().unwrap().to_string();
        let server = DaemonServer::new(tiny_http::Server::from_listener(ecoute, None).unwrap(), 3)
            .with_idle(Some(std::time::Duration::from_millis(600)));
        let t0 = std::time::Instant::now();
        let fil = std::thread::spawn(move || server.serve(Arc::new(hote_isole()), Some("j".into())));
        // Des sondes pendant tout le délai : elles ne comptent pas. Sous la charge de la lib
        // entière, une sonde retardée peut tomber dans l'arrêt même (connexion acceptée,
        // réponse jamais venue : 25 min de figement le 9 novembre 2026) ; bornée, elle rend
        // alors une erreur, qui dit que l'hôte s'arrête, et les sondes cessent.
        let sonde = crate::daemon::agent_with_timeout(DELAI_D_UNE_SONDE);
        while t0.elapsed() < std::time::Duration::from_millis(500) {
            if sonde.get(format!("http://{adresse}/sante")).call().is_err() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        // Le délai se juge depuis la dernière sonde, pas depuis le départ : une sonde tombée
        // dans l'arrêt a pu tenir jusqu'à son propre délai.
        let fin_des_sondes = std::time::Instant::now();
        while !fil.is_finished() {
            assert!(fin_des_sondes.elapsed() < std::time::Duration::from_secs(5), "l'hôte inactif ne s'est pas arrêté");
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        fil.join().unwrap();
    }

    /// **Une requête en vol retient l'hôte** : tant qu'un garde est tenu (un appel,
    /// un flux de l'IDE ouvert), l'hôte n'est pas inactif ; sa fin horodate.
    #[test]
    fn une_requete_en_vol_retient_l_hote_inactif() {
        let activite = Arc::new(Activite::new());
        let garde = activite.entrer();
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert!(activite.inactif_depuis().is_none(), "une requête en vol n'est pas de l'inactivité");
        // L'ordre se prouve sans horloge serrée (une borne de 40 ms rougissait
        // sous la charge de la lib entière, 43 ms) : l'horodatage est
        // postérieur à un instant pris juste avant la fin de la requête, donc
        // à son entrée, 50 ms plus tôt. L'horloge d'`Activite` est murale et
        // tronquée à la milliseconde : une milliseconde de jeu (vu 11 ms pour
        // un peu plus de 10, le fil préempté entre la fin et la lecture).
        let juste_avant = std::time::Instant::now();
        drop(garde);
        let depuis = activite.inactif_depuis().expect("plus rien en vol");
        let borne = juste_avant.elapsed() + std::time::Duration::from_millis(1);
        assert!(depuis <= borne, "la fin de la requête horodate : {depuis:?} (au plus {borne:?})");
    }

    /// **Une session dont le client est mort se ferme** au relevé, et l'état
    /// le compte ; un pid **repris** par un autre processus (même pid, autre
    /// démarrage) aussi ; une session sans pid n'est jamais fermée ainsi.
    #[test]
    fn le_releve_ferme_la_session_d_un_client_mort() {
        let hote = hote_isole();
        let moi = std::process::id();
        let debut = crate::daemon_lifecycle::process_start(moi).unwrap();
        let reprise = hote.open_session("pid repris", None, vec![], Some((moi, debut + 1)));
        let vivante = hote.open_session("le vivant", None, vec![], Some((moi, debut)));
        let sans_pid = hote.open_session("sans pid", None, vec![], None);
        let etat = hote.state();
        let ids: Vec<&str> = etat["sessions"].as_array().unwrap().iter().filter_map(|s| s["id"].as_str()).collect();
        assert!(!ids.contains(&reprise.as_str()), "{etat}");
        assert!(ids.contains(&vivante.as_str()) && ids.contains(&sans_pid.as_str()), "{etat}");
        assert_eq!(etat["closed_dead_sessions"], 1, "{etat}");
    }

    /// **Les runs en fond se voient dans l'état et tombent avec l'hôte**
    /// (18 octobre 2026) : un run inscrit au registre paraît dans `/etat`
    /// (poignée, outil, appelant), et l'arrêt de l'hôte l'annule avec sa
    /// cause avant de fermer les backends ; sans lui, un graphe lancé
    /// survivait à l'arrêt en tenant son catalogue.
    #[test]
    fn les_runs_en_fond_se_voient_dans_l_etat_et_tombent_avec_l_hote() {
        use crate::dataflow::background::{Entry, Kind, Registry};
        use std::sync::atomic::{AtomicBool, Ordering};
        let registre = Arc::new(Registry::new());
        let vivant = Arc::new(AtomicBool::new(true));
        let (v1, v2) = (vivant.clone(), vivant.clone());
        registre.insert(
            "#veille",
            Entry::new(
                Kind::Graph,
                "run-veille".into(),
                None,
                Some("agent-a".into()),
                "veille".into(),
                "surveiller le dépôt".into(),
                Box::new(move || v1.load(Ordering::SeqCst)),
                Box::new(move || v2.store(false, Ordering::SeqCst)),
                None,
            ),
        );
        let hote = hote_isole().with_background(registre.clone());
        let etat = hote.state();
        let runs = etat["background"].as_array().unwrap_or_else(|| panic!("background : {etat}"));
        assert_eq!(runs.len(), 1, "{etat}");
        assert_eq!(runs[0]["handle"], "#veille");
        assert_eq!(runs[0]["tool"], "veille");
        assert_eq!(runs[0]["caller"], "agent-a");
        assert_eq!(runs[0]["kind"], "graphe");

        let erreurs = hote.shutdown();
        assert!(erreurs.is_empty(), "{erreurs:?}");
        assert!(!vivant.load(Ordering::SeqCst), "l'arrêt de l'hôte annule le run");
        assert!(hote.state()["background"].as_array().is_some_and(|a| a.is_empty()), "plus rien en fond");
    }

    /// **Mes recherches se lisent sans ouvrir la base, par pages bornées** (relecture
    /// d'everything declarative, 8 novembre 2026) : un backend fermé reste fermé
    /// quand on lit ses recherches ou qu'on range un clic (ses outils de recherche
    /// se lisent sur son manifeste) ; une page lit au plus 2 000
    /// runs, et rend `suite` sur le dernier lu même sans recherche trouvée ; une
    /// ligne dit si la vue recherche sait la relancer (`relancable`), sans que la
    /// vue nomme l'outil.
    #[test]
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn mes_recherches_se_lisent_sans_ouvrir_la_base_par_pages_bornees() {
        let d = tempfile::tempdir().unwrap();
        let (base, sources) = (d.path().join("base"), d.path().join("sources"));
        std::fs::create_dir_all(&base).unwrap();
        std::fs::create_dir_all(&sources).unwrap();
        std::fs::write(sources.join("lib.rs"), "pub fn coucou() {}\n").unwrap();
        let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
        let manifest_path = crate::gabarits::jouable::manifeste_jouable(&gabarit, &base).unwrap();
        let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
        m["workspace"]["root"] = json!(sources.to_string_lossy());
        std::fs::write(&manifest_path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();

        let hote = hote_isole().with_runs_root(d.path().join("runs"));
        let s = hote.open_session("temoin-pages", None, vec![], None);
        assert_eq!(hote.open(Some(&s), &manifest_path)["ok"], json!(true));
        assert_eq!(hote.close(Some(&s), &manifest_path)["ok"], json!(true));
        let etat_du = |hote: &DaemonHost| hote.state()["backends"].as_array().unwrap().iter().find(|b| b["manifest"] == manifest_path.canonicalize().unwrap().to_string_lossy().as_ref()).cloned().unwrap();
        let avant = etat_du(&hote);
        let id = avant["id"].as_str().unwrap().to_string();
        assert_eq!(avant["open"], json!(false), "{avant}");

        // Une recherche, la plus ancienne ; puis 2 005 runs qui n'en sont pas.
        let journal = hote.journal_des_runs().clone();
        let t0 = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
        let deposer = |run: &str, outil: &str, age: std::time::SystemTime| {
            let p = journal
                .deposer(&id, run, json!({ "genre": "temoin", "appel": { "client": "ide", "humain": true, "outil": outil, "arguments": { "query": "coucou", "options": {} }, "rendu": [{ "uuid": "u1", "data": { "file_path": "lib.rs", "start_line": 1 } }] } }))
                .unwrap();
            std::fs::File::options().write(true).open(&p).unwrap().set_modified(age).unwrap();
        };
        deposer("la-recherche", "search_code", t0);
        for i in 0..2005u64 {
            deposer(&format!("autre-{i:04}"), "list_files", t0 + std::time::Duration::from_millis(1000 + i));
        }

        let page = hote.recent_searches(&id, "", 50, None).unwrap();
        assert_eq!(page["recherches"], json!([]), "aucune recherche dans les runs lus : {}", page["recherches"]);
        let suite = page["suite"].as_str().unwrap_or_else(|| panic!("la page bornée rend sa suite : {page}")).to_string();
        assert_eq!(page["lus"], json!(2000), "une page lit 2 000 runs au plus : {page}");
        let suivante = hote.recent_searches(&id, "", 50, Some(&suite)).unwrap();
        let l = suivante["recherches"].as_array().unwrap();
        assert_eq!(l.len(), 1, "{suivante}");
        assert_eq!((&l[0]["run"], &l[0]["relancable"]), (&json!("la-recherche"), &json!(true)), "{suivante}");
        assert!(suivante["suite"].is_null(), "plus rien après : {suivante}");

        assert_eq!(hote.record_click(&id, "la-recherche", "u1", Some(1)).unwrap()["clics"], json!(1));
        let apres = etat_du(&hote);
        assert_eq!((&apres["open"], &apres["opened"]), (&json!(false), &avant["opened"]), "lire ses recherches n'ouvre pas la base : {apres}");
    }

    /// **Un backend qu'on laisse tomber ne laisse rien derrière lui** (8 novembre
    /// 2026, ticket « un backend écrit encore dans son dossier après son Drop ») :
    /// un backend de code indexé, puis cherché, lâché sans `shutdown()` comme le
    /// font les tests. Juste après son Drop, plus personne ne tient son catalogue
    /// (ni une indexation finie, ni une réaction, ni un rebâti du plein texte) ; son
    /// dossier s'efface sans erreur et reste absent : aucun fil n'y écrit plus.
    #[test]
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn un_backend_qu_on_laisse_tomber_ne_laisse_ni_catalogue_tenu_ni_dossier() {
        let d = tempfile::tempdir().unwrap();
        let (base, sources) = (d.path().join("base"), d.path().join("sources"));
        std::fs::create_dir_all(&base).unwrap();
        std::fs::create_dir_all(&sources).unwrap();
        std::fs::write(sources.join("lib.rs"), "pub fn coucou() -> u32 {\n    1\n}\n").unwrap();
        let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
        let manifest_path = crate::gabarits::jouable::manifeste_jouable(&gabarit, &base).unwrap();
        let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
        m["workspace"]["root"] = json!(sources.to_string_lossy());
        std::fs::write(&manifest_path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();

        let prepared = PreparedBackend::load(&manifest_path).unwrap();
        let db = prepared.path(&prepared.manifest.database);
        let b = prepared.open(Box::new(crate::rag3db_connection::Rag3dbConnection::new(&db).unwrap()), None).unwrap();
        let r = b.call("index", json!({ "confirm": true }));
        assert!(r.is_ok(), "l'index part : {r:?}");
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while crate::dataflow::index_nodes::indexings_running(&b.catalog) > 0 {
            assert!(std::time::Instant::now() < fin, "l'indexation ne finit pas en 120 s");
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let r = b.call("search_code", json!({ "query": "coucou", "options": { "limit": 5 } }));
        assert!(r.is_ok(), "la recherche répond : {r:?}");

        let faible = Arc::downgrade(&b.catalog);
        drop(b);
        assert!(
            faible.upgrade().is_none(),
            "après le Drop d'un backend, quelqu'un tient encore son catalogue ({} détenteur(s)) : un fil de fond, une indexation finie, une réaction",
            faible.strong_count()
        );
        let chemin = d.path().to_path_buf();
        d.close().expect("le dossier du backend s'efface sans erreur");
        std::thread::sleep(std::time::Duration::from_secs(1));
        assert!(!chemin.exists(), "un fil a recréé le dossier du backend après son Drop : {}", chemin.display());
    }

    /// **Une mémoire qu'on laisse tomber, réactions comprises, ne laisse rien
    /// derrière elle** (8 novembre 2026, le cas d'e2e_cited_by : son processus
    /// mourait en SIGSEGV à la sortie, après la fermeture tardive du plein texte
    /// d'Apport) : le backend memory, peuplé de fiches et d'apports qui réveillent
    /// ses réactions, lâché sans `shutdown()`. Juste après le Drop, plus personne
    /// ne tient son catalogue ; son dossier s'efface sans erreur et reste absent.
    #[test]
    fn une_memoire_qu_on_laisse_tomber_avec_ses_reactions_ne_laisse_rien() {
        fn copier(src: &std::path::Path, dst: &std::path::Path) {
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
        let d = tempfile::tempdir().unwrap();
        copier(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates"), &d.path().join("templates"));
        let manifeste = d.path().join("templates/backends/memory/backend.json");
        let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
        m["vector_extension"] = json!(crate::backend::vector_extension_of_this_process().unwrap().display().to_string());
        std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let prepared = PreparedBackend::load(&manifeste).expect("le gabarit memory charge");
        let b = prepared
            .open(
                Box::new(crate::rag3db_connection::Rag3dbConnection::new(&d.path().join("memoire.rag3db")).expect("la base")),
                // Sans service : l'embarqueur absent (un factice est refusé à l'ouverture) ; les
                // réactions tournent, la dette des vecteurs attend.
                None,
            )
            .expect("l'ouverture");
        let appel = |outil: &str, args: Value| b.call(outil, args.clone()).unwrap_or_else(|e| panic!("{outil} {args} : {e}"));
        appel("put_fiche", json!({"record": {"name": "la reprise", "about": "La fiche la reprise.", "state": "current"}}));
        for section in ["Reprise", "Autre"] {
            let cle = json!({"fiche": "la reprise", "source": "sources/essai.md", "section": section});
            let mut record = cle.clone();
            record["texte"] = json!(format!("Ce que la section {section} dit de la reprise."));
            record["niveau"] = json!("L1");
            record["state"] = json!("current");
            appel("put_apport", json!({"record": record}));
            appel("relier_apport", json!({"links": [{"from": {"name": "la reprise"}, "to": cle}]}));
        }
        let _ = appel("recall_apports", json!({"query": "reprise", "options": {"limit": 5}}));

        let faible = Arc::downgrade(&b.catalog);
        drop(b);
        assert!(
            faible.upgrade().is_none(),
            "après le Drop d'une mémoire, quelqu'un tient encore son catalogue ({} détenteur(s)) : une réaction, un fil de fond",
            faible.strong_count()
        );
        let chemin = d.path().to_path_buf();
        d.close().expect("le dossier de la mémoire s'efface sans erreur");
        std::thread::sleep(std::time::Duration::from_secs(1));
        assert!(!chemin.exists(), "un fil a recréé le dossier de la mémoire après son Drop : {}", chemin.display());
    }

    /// **Un backend de code dont la racine a disparu** (ticket du 11 octobre 2026) :
    /// `daemon_status` le dit « racine absente : <chemin> », et chaque outil qui touche
    /// la racine rend l'erreur nommée « la racine du dépôt a disparu (<chemin>) : rouvrez le
    /// backend sur une racine qui existe ».
    #[test]
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn un_backend_de_code_dont_la_racine_a_disparu_est_signale_dans_daemon_status_et_ses_outils() {
        let d = tempfile::tempdir().unwrap();
        let (base, sources) = (d.path().join("base"), d.path().join("sources"));
        std::fs::create_dir_all(&base).unwrap();
        std::fs::create_dir_all(&sources).unwrap();
        std::fs::write(sources.join("lib.rs"), "pub fn coucou() {}\n").unwrap();

        let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
        let manifest_path = crate::gabarits::jouable::manifeste_jouable(&gabarit, &base).unwrap();
        let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
        m["workspace"]["root"] = json!(sources.to_string_lossy());
        std::fs::write(&manifest_path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();

        let hote = hote_isole();
        let s = hote.open_session("temoin-racine", None, vec![], None);
        let r = hote.open(Some(&s), &manifest_path);
        assert_eq!(r["ok"], json!(true), "le backend s'ouvre : {r}");

        // Quand la racine est là, list_files fonctionne.
        let r = hote.call(Some(&s), &manifest_path, "list_files", json!({}));
        assert_eq!(r["ok"], json!(true), "list_files fonctionne avec racine : {r}");

        // La racine disparaît du disque.
        std::fs::remove_dir_all(&sources).unwrap();

        // 1. daemon_status porte « racine absente : <chemin> »
        let etat = hote.state();
        let etat_str = serde_json::to_string(&etat).unwrap();
        assert!(
            etat_str.contains(&format!("racine absente : {}", sources.display())),
            "daemon_status doit porter « racine absente : {} » : {etat}",
            sources.display()
        );

        // 2. chaque outil qui touche la racine rend « la racine du dépôt a disparu (<chemin>) : … »
        let r = hote.call(Some(&s), &manifest_path, "list_files", json!({}));
        assert_eq!(r["ok"], json!(false), "l'outil doit échouer quand la racine a disparu : {r}");
        let err = r["error"].as_str().unwrap_or_default();
        assert_eq!(
            err,
            format!("la racine du dépôt a disparu ({}) : rouvrez le backend sur une racine qui existe", sources.display())
        );

        // 3. `index` lit la racine aussi (sa politique le déclare) : le même message que les
        // autres outils (IndexNode avait déjà le sien, depuis 94354595c).
        let r = hote.call(Some(&s), &manifest_path, "index", json!({}));
        assert_eq!(r["ok"], json!(false), "index doit échouer quand la racine a disparu : {r}");
        assert_eq!(
            r["error"].as_str().unwrap_or_default(),
            format!("la racine du dépôt a disparu ({}) : rouvrez le backend sur une racine qui existe", sources.display())
        );

        hote.shutdown();
    }
}

#[cfg(test)]
#[path = "daemon_host/busy_slot_tests.rs"]
mod busy_slot_tests;

#[cfg(test)]
#[path = "daemon_host/rendez_vous_tests.rs"]
mod rendez_vous_tests;

#[cfg(all(test, unix, feature = "code"))]
mod witness_owner_tests;

#[cfg(all(test, unix, feature = "code", feature = "rag3db-native"))]
#[path = "daemon_host/delegated_tools_tests.rs"]
mod delegated_tools_tests;
