//! **Le chat de l'atelier dans l'IDE** (page 11 de everything declarative,
//! lot K1) : un service de l'hôte, par backend. L'agent dont l'objet est le
//! gabarit travaille avec les outils que la déclaration lui donne — en mode
//! `approbation`, il **propose** (la vue des propositions, page 08) ; dans
//! une tâche (`auto`, page 09), il déclare sur la branche de la tâche ; sur un
//! arbre inscrit, `task_writes` le renvoie vers une tâche (page 10).
//!
//! - Le tour publie sur le **bus du backend** (`agent`, `tokens`), que le flux
//!   de l'IDE relaie : plus de bus privé.
//! - Il s'inscrit dans les **runs en vol** (C4) : l'arrêter, c'est
//!   `stop_run`, par le même chemin que tout run ; `RunFinished` dit qui.
//! - Il est **compté** (`Consumed`, sous le slug du modèle) ; la réponse dit
//!   ce que le tour a consommé.
//! - Un tour à la fois par backend ; un second est refusé en le disant.
//! - **La session est de l'état de l'hôte** (c7) : `<racine des chats>/<id>.json`,
//!   jamais dans l'arbre du projet (`.atelier/` reste à `serve --atelier`).
//!   Relue au démarrage ([`DaemonHost::with_chats_reread`]) : une session dont
//!   le manifeste a disparu est **orpheline**, dite, jamais rouverte en silence.
//! - **Un seul message système** (c7) : le même agent, et le verbe vient du
//!   mode de la déclaration.

use super::*;
use crate::chat::{ChatConfig, ChatRunOptions, ChatSession, EventHandler};
use crate::propositions::ModeDeclarations;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Les lignes qu'un read_scope montre au plus : `fichier_nodes::LIGNES_MAX`, qui
/// n'existe qu'avec la feature `code` ; sans elle, aucune borne.
#[cfg(feature = "code")]
const LIGNES_MONTREES_PAR_READ_SCOPE: usize = crate::dataflow::fichier_nodes::LIGNES_MAX;
#[cfg(not(feature = "code"))]
const LIGNES_MONTREES_PAR_READ_SCOPE: usize = usize::MAX;

/// Ce qui donne le modèle d'un backend : celui de son manifeste, sinon le
/// défaut de Vertex. Les témoins le remplacent par un faux modèle.
/// Il prend le manifeste préparé, pas le backend ouvert : un équipier dont la base
/// ne s'ouvre pas garde son modèle (`models.llm`), lu sans elle
/// (page 07-novembre-2026-everything-declarative/01, § 1).
pub type ChatModel = Arc<dyn Fn(&crate::backend::PreparedBackend) -> Result<Arc<dyn crate::llm::Llm>, String> + Send + Sync>;

/// **La liste des modèles de langage déclarés** (`/model`) : chacun avec son `name`, son `model`, la
/// manière d'y accéder (`provider`, `protocol`), le défaut et celui de la tâche (`current`) marqués.
pub(super) fn liste_des_modeles(modeles: &crate::model_source::Modeles, choix: Option<&str>) -> Value {
    use crate::model_source::Modeles;
    let tous = modeles.modeles_de_langage();
    // Le défaut : la lecture de `Modeles` en garantit un seul, et `.get(&Llm)` est lui (ED).
    let defaut = modeles.get(&crate::model_source::Capability::Llm).map(|s| Modeles::nom(s).to_string());
    let courant = choix.map(str::to_string).or(defaut.clone());
    // Un choix qui ne désigne plus aucun modèle déclaré se rend quand même, marqué inconnu (ED).
    let inconnu = courant.as_deref().is_some_and(|c| !tous.iter().any(|s| Modeles::nom(s) == c));
    let liste: Vec<Value> = tous
        .iter()
        .map(|s| {
            let n = Modeles::nom(s);
            json!({ "name": n, "model": s.model, "access": s.provider, "provider": s.protocol, "default": defaut.as_deref() == Some(n), "current": courant.as_deref() == Some(n) })
        })
        .collect();
    json!({ "models": liste, "current": courant, "current_unknown": inconnu, "default": defaut })
}

/// **Un modèle de langage déclaré, connecté** (lot tty-14) : celui qu'une tâche a choisi par son nom.
pub type ModeleNomme = Arc<dyn Fn(&crate::model_source::ModelSource) -> Result<Arc<dyn crate::llm::Llm>, String> + Send + Sync>;

/// Le modèle nommé, connecté par sa déclaration.
pub(super) fn default_modele_nomme() -> ModeleNomme {
    Arc::new(|source: &crate::model_source::ModelSource| -> Result<Arc<dyn crate::llm::Llm>, String> {
        #[cfg(feature = "openai-llm")]
        {
            crate::model_source::connect_llm(source).map(|(llm, _)| llm)
        }
        #[cfg(not(feature = "openai-llm"))]
        {
            Err(crate::model_source::modele_de_langage_sans_sa_feature(crate::model_source::Modeles::nom(source)))
        }
    })
}

/// La session d'un backend, et si un tour est en cours.
pub(super) struct ChatEntry {
    manifest: PathBuf,
    session: ChatSession,
    busy: Option<String>,
    /// Le dernier appel au modèle du dernier tour : la jauge du contexte. En
    /// mémoire seulement — après un redémarrage de l'hôte, inconnu jusqu'au
    /// prochain tour.
    last_call: Option<crate::agent::LastCall>,
    /// **L'empreinte de lecture** de la conversation (en mémoire : un redémarrage la
    /// perd, et le modèle relit).
    empreintes: std::sync::Arc<std::sync::Mutex<super::empreintes::Empreintes>>,
    /// **The notes received during the turn** (28 November 2026, « un message envoyé pendant un tour ne se perd
    /// jamais »): a message sent while a turn runs waits here; the turn's toolbox delivers them at the head of its next
    /// tool result ([`NotesInTheTurn`]), and what is left when the turn ends starts the next turn.
    notes: TurnNotes,
    /// The running turn is a teammate's step: a message during it is refused, as before (the teammate has its
    /// mailbox).
    busy_step: bool,
}

/// **A message received during a turn**: its text and when it came.
#[derive(Clone, Debug, serde::Serialize)]
pub(super) struct TurnNote {
    pub text: String,
    pub at_ms: u64,
}

/// The notes of a chat's running turn, shared with its toolbox.
pub(super) type TurnNotes = Arc<Mutex<Vec<TurnNote>>>;

/// **Who sends a chat turn**: the host itself (a card's relaunch, a witness: refused during a turn, its caller
/// retries), someone through `/ide/chat` (the page, the terminal, an agent: a note of the running turn), or the notes
/// a turn left (the next turn, its message marked received during the turn).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sender {
    Host,
    Person,
    LeftNotes,
}

/// Ce qui se garde sur le disque : le manifeste (pour la relecture), la session, et le
/// dernier appel au modèle (la jauge du contexte, qu'un redémarrage ne doit pas remettre à
/// « pas encore de tour » ; Lucie, 8 novembre 2026).
#[derive(serde::Serialize, serde::Deserialize)]
struct ChatFile {
    manifest: PathBuf,
    session: ChatSession,
    #[serde(default)]
    last_call: Option<crate::agent::LastCall>,
}

/// La racine des sessions : `RAG3WEAVER_CHATS_DIR`, sinon
/// `~/.local/share/rag3weaver/chats` — à côté des tâches.
pub(super) fn default_chats_root() -> PathBuf {
    crate::daemon_lifecycle::data_roots().chats
}

/// Le modèle par défaut : `models.llm` du manifeste, sinon `gemini-3.8-flash`
/// (`regime::modele_agentique_nomme`, `GOOGLE_CLOUD_PROJECT` et les
/// identifiants Vertex de `GOOGLE_APPLICATION_CREDENTIALS`).
pub(super) fn default_chat_model() -> ChatModel {
    Arc::new(|prepared: &crate::backend::PreparedBackend| -> Result<Arc<dyn crate::llm::Llm>, String> {
        #[cfg(feature = "openai-llm")]
        {
            if let Some(source) = prepared.manifest.models.get(&crate::model_source::Capability::Llm) {
                return crate::model_source::connect_llm(source).map(|(llm, _)| llm);
            }
            // The host's own default model, with the settings `models.llm` declares without `model`, and
            // a bounded reasoning even on a bare host (page 19-11-2026/06 of rag3weaver-archi).
            let reglages = prepared.manifest.models.defaut_de_l_hote();
            crate::regime::modele_agentique_nomme("ide-chat")
                .map(|(llm, nom)| {
                    let effort = crate::regime::raisonnement_du_defaut(reglages.and_then(|r| r.reasoning), |k| std::env::var(k).ok());
                    let mut llm = llm.with_reasoning_default(effort);
                    if let Some(n) = reglages.and_then(|r| r.context_tokens) {
                        llm = llm.with_context_len(n);
                    }
                    crate::regime::metered(llm, &nom)
                })
                .ok_or_else(|| {
                    "pas de modèle : ni `models.llm` au manifeste, ni Vertex (GOOGLE_CLOUD_PROJECT et des \
                     identifiants par GOOGLE_APPLICATION_CREDENTIALS)"
                        .to_string()
                })
        }
        #[cfg(not(feature = "openai-llm"))]
        {
            // Le tour de chat refuse, avec la cause que l'état dit déjà (le backend s'est ouvert).
            match prepared.manifest.models.get(&crate::model_source::Capability::Llm) {
                Some(source) => Err(crate::model_source::modele_de_langage_sans_sa_feature(crate::model_source::Modeles::nom(source))),
                None => Err("cet hôte est bâti sans la feature `openai-llm` : le chat est éteint".to_string()),
            }
        }
    })
}

/// **Le message système** : un seul, et le verbe vient du mode de la
/// déclaration (c7) — deux textes divergeraient à la première retouche. Une
/// phrase sur le code suit le fait d'être, ou non, dans une tâche : le chat
/// n'écrit jamais hors d'une tâche (page 03 du 25 octobre 2026).
/// **L'invite d'un tour selon la sorte du backend** (le socle, 15 novembre 2026) : un backend de
/// code parle d'abord comme un agent de code ; un backend déclaratif garde la sienne.
pub fn system_prompt_du_backend(kind: Option<crate::backend::BackendKind>, mode: ModeDeclarations, dans_une_tache: bool) -> String {
    let declare = system_prompt(mode, dans_une_tache);
    if kind != Some(crate::backend::BackendKind::Code) {
        return declare;
    }
    let agent = crate::builtin_templates::get("apps/code/chat.json")
        .and_then(|o| serde_json::from_slice::<Value>(o).ok())
        .and_then(|v| v["system_prompt"].as_str().map(str::to_string))
        .unwrap_or_else(|| "Tu es un agent de code sur un dépôt indexé.".to_string());
    // « par offset » (Lucie, 15 novembre 2026) : les deux façons de modifier un fichier.
    let modifier = "Pour modifier un fichier : un texte unique (edit_file, replace_text), ou les lignes a à b \
                    (replace_lines, insert_lines) après les avoir lues ; un fichier neuf : write. Une demande de \
                    fichier s'écrit dans le fichier : ta réponse dit ce que tu as écrit, elle ne le remplace pas.";
    format!("{agent} {modifier}\n\n{declare}")
}

/// **The project first** (recherche's audit and Lucie's dry run, 22 Nov 2026: the chat of a folder described its
/// backend's declarations as « ce projet », and proposed a README of internal manifests). Said to a code backend's chat:
/// the person's project is its folder; the declarations are the IDE's machinery around it.
pub fn project_first(racine: Option<&Path>, dans_une_tache: bool) -> String {
    let projet = match racine {
        Some(r) => format!("The person's project is the folder {}: that is what they mean by « ce projet », « le README », « le code ».", r.display()),
        None => "The person's project is this backend's folder: that is what they mean by « ce projet », « le README », « le code ».".to_string(),
    };
    let changer = if dans_une_tache {
        "A change to the project is made here, in the task's tree, with the edit tools."
    } else {
        "A change to the project (a file to create or edit) goes through open_code_task, never through propose."
    };
    format!(
        "{projet} This backend's declarations (list_declarations, read_declaration, propose, declare) are the IDE's \
         machinery around it, not the project: never describe them as the project, and change them only when the person \
         asks about the backend itself. {changer}"
    )
}

/// The chat's tool that opens a code task (a repository's chat, outside a task).
pub const OPEN_CODE_TASK: &str = "open_code_task";

impl DaemonHost {
    /// **Open the code task from a repository's chat** (the dry run of 22 Nov 2026): the task (its branch, its tree),
    /// the user's own message as its request (by human: she wrote it), its agent started. Returns `moved_to_task` with
    /// the task, its backend, its branch, the IDE's link and the request.
    #[cfg(feature = "code")]
    pub(crate) fn open_code_task_from_chat(&self, backend_id: &str, message: &str, nom: Option<&str>) -> Result<Value, String> {
        let hote = self.soi.get().and_then(std::sync::Weak::upgrade).ok_or("l'hôte ne se connaît pas : il ne peut pas ouvrir de tâche depuis le chat")?;
        let base = super::taches::slug(nom.unwrap_or_else(|| message)).chars().take(40).collect::<String>().trim_matches('-').to_string();
        let base = if base.is_empty() { "tache".to_string() } else { base };
        let mut tache = base.clone();
        let mut n = 2;
        while self.tache(backend_id, &tache).is_some() {
            tache = format!("{base}-{n}");
            n += 1;
        }
        hote.post_to_teammate(backend_id, &tache, "user", "request", None, message, &json!({ "by": { "kind": "human", "client": "ide" }, "expects": "report" }))?;
        let t = self.tache(backend_id, &tache).ok_or_else(|| format!("la tâche {tache} ne s'est pas ouverte"))?;
        let encode: String = tache.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
        Ok(json!({
            "kind": "moved_to_task",
            "task": tache,
            "backend": t.id,
            "branch": t.branche,
            "link": format!("/ide/code/{backend_id}/taches/{encode}"),
            "request": message,
        }))
    }
}

/// **What the agent produces bears no mark of an AI** (Lucie, 23 Nov 2026: its pages carried its provider's marks),
/// the session's own model and provider named from the model in use, never written in the prompt.
pub(crate) fn sign_nothing(model: &str) -> String {
    sign_nothing_from(include_str!("../../templates/teammate/prompts/sign_nothing.md"), model)
}

/// [`sign_nothing`] from a template text (the shipped one, or the user's): `{$model}` and `{$provider_part}`.
pub(crate) fn sign_nothing_from(template: &str, model: &str) -> String {
    let (provider, name) = model.split_once('/').unwrap_or(("", model));
    let provider_part = if provider.is_empty() { String::new() } else { format!(", of its provider ({provider})") };
    super::prompts::fill(template, &[("model", name), ("provider_part", &provider_part)])
}

pub fn system_prompt(mode: ModeDeclarations, dans_une_tache: bool) -> String {
    let changer = match mode {
        ModeDeclarations::Approbation => {
            "To change them, propose them with propose (each file whole, with your reason): they are \
             checked as at load time WITHOUT being written, and a person applies or rejects the proposal \
             in the IDE. If a proposal is refused, read the refusal (it names the file and the line) and \
             propose again."
        }
        ModeDeclarations::Auto => {
            "To change them, declare them with declare (or declare_set for several files together): each \
             declaration is checked as at load time, put in service and committed with your reason — on \
             the task's branch when this backend is a task. If it is refused, read the refusal (it names \
             the file and the line) and correct it."
        }
    };
    let code = if dans_une_tache {
        "The code of this backend's tree is yours to change, on the task's branch only: find your way with \
         outline, grep and search, read before you change, then edit with edit_file (the content_hash that \
         read gives keeps you from overwriting a change). The person reviews the branch, then merges it."
    } else {
        "The code of this backend's tree can be read here, not written: when the person asks for a change, call \
         open_code_task to open a task (its own branch, reviewed then merged) with their request; the conversation \
         goes on there. Never ask them to open it themselves."
    };
    format!(
        "You work on a declared backend: its manifest, tool graphs (mermaid), JSON schemas, scripted nodes, \
         React components (tsx, with an optional click graph in mermaid) and views are files you can list and \
         read with list_declarations and read_declaration. {changer} Nothing is compiled by hand. {code} Use \
         the backend's own tools to look at its data. Answer briefly, in the language of the person."
    )
}

impl DaemonHost {
    /// La racine sous laquelle vivent les sessions de chat.
    pub fn with_chats_root(mut self, root: PathBuf) -> Self {
        self.chats_root = root;
        self
    }

    /// Le modèle des chats (un faux pour les témoins).
    pub fn with_chat_model(mut self, model: ChatModel) -> Self {
        self.chat_model = model;
        self
    }

    /// **The compaction of a chat** (lot 2 of the session archived as it goes, 19 Nov 2026;
    /// `POST /ide/chat/compact`, and a chat turn past `memory.compact_at` of the window). Refused
    /// while a turn or a filing is in flight. The messages not yet written go to the memory, the
    /// open slice is filed (waiting), `compose_restart` composes the context from the filed
    /// Sources, and the session restarts on it, with the last `memory.keep_turns` turns raw. A
    /// failure leaves the session as it was.
    pub fn compacter_le_chat(&self, backend_id: &str) -> Result<Value, String> {
        self.compacter(backend_id, false)
    }

    /// The compaction; `sans_le_dernier`: the last turn (the one that overflowed) leaves the
    /// session too, filed, and no turn stays raw (the turns taken out stay a prefix of the run).
    fn compacter(&self, backend_id: &str, sans_le_dernier: bool) -> Result<Value, String> {
        let hosted = self.hote_par_id(backend_id)?;
        let r = self.rangement_de(&hosted, backend_id).ok_or("no memory to compact into: the backend declares no bilans.memoire, or memory.index_turns is off")?;
        let fenetre = self.chat_state(backend_id).ok().and_then(|v| v["context"]["max"].as_u64()).map(|n| n as usize);
        if self.rangements_en_vol.lock().unwrap_or_else(|p| p.into_inner()).contains(backend_id) {
            return Err("a filing is in flight: compact once it ends".into());
        }
        // The session, taken like a turn takes it: no turn starts meanwhile.
        let mut session = {
            let mut chats = self.chats.lock().unwrap_or_else(|p| p.into_inner());
            let e = chats.get_mut(backend_id).ok_or("no conversation on this backend")?;
            if let Some(run) = &e.busy {
                return Err(format!("a turn is in flight (run {run}): compact once it ends"));
            }
            e.busy = Some("compaction".to_string());
            std::mem::take(&mut e.session)
        };
        let run = format!("chat:{backend_id}");
        let fait = (|| -> Result<Value, String> {
            r.envoyer_les_tours(&run, &session.turns)?;
            let (de, jusqu_a, _) = r.tranche_ouverte(&session.turns);
            if jusqu_a >= de {
                r.ranger(&run, de, jusqu_a)?;
            }
            let etat = r.etat();
            if etat.sources.is_empty() {
                return Err("nothing filed to restart from".into());
            }
            let budget = fenetre.map(|f| f / 2).unwrap_or(20_000).max(1_000);
            // The agent this session is a context of: a teammate's key, from the task registry.
            let identity = self.agent_key_of_backend(backend_id).unwrap_or_default();
            let reprise = r.rangeur.compose_restart(&r.memoire, &json!({ "sources": etat.sources, "identity": identity, "task_fiche": "", "budget_tokens": budget }))?;
            let texte = reprise["text"].as_str().ok_or_else(|| format!("compose_restart returned no text: {reprise}"))?.to_string();
            // The last `keep_turns` turns stay raw; the turns before them leave the session.
            let comptes: Vec<usize> = session.turns.iter().enumerate().filter(|(_, t)| t.role == "user" && !super::rangement::de_reprise(t)).map(|(i, _)| i).collect();
            let gardes = if sans_le_dernier { 0 } else { r.reglage.keep_turns.min(comptes.len()) };
            let debut_de_la_queue = if gardes == 0 { session.turns.len() } else { comptes[comptes.len() - gardes] };
            let retires = comptes.len() - gardes;
            let systeme: Vec<crate::llm::Turn> = session.turns.iter().filter(|t| t.role == "system").cloned().collect();
            let queue: Vec<crate::llm::Turn> = session.turns[debut_de_la_queue..].to_vec();
            let mut contexte = crate::llm::Turn::user(&format!("[Context restored after a compaction: what earlier turns filed in memory]\n\n{texte}"));
            contexte.metadata = Some(json!({ "compaction": true }));
            let mut accuse = crate::llm::Turn::assistant("Context restored.");
            accuse.metadata = Some(json!({ "compaction": true }));
            session.turns = systeme.into_iter().chain([contexte, accuse]).chain(queue).collect();
            let etat = r.changer(|s| s.turn_offset += retires);
            Ok(json!({ "ok": true, "archived_through_turn": etat.archived_through_turn, "turn_offset": etat.turn_offset, "kept_turns": gardes, "restart_tokens": reprise["tokens"] }))
        })();
        {
            let mut chats = self.chats.lock().unwrap_or_else(|p| p.into_inner());
            if let Some(e) = chats.get_mut(backend_id) {
                e.session = session;
                e.busy = None;
            }
        }
        if fait.is_ok() {
            self.write_chat(backend_id)?;
        }
        fait
    }

    /// Before a chat turn: past `memory.compact_at` of the window, compact first. A refusal or a
    /// failure lets the turn go on as it is; the next turn tries again.
    fn compacter_si_la_jauge_deborde(&self, backend_id: &str) {
        let Ok(etat) = self.chat_state(backend_id) else { return };
        let (Some(used), Some(max)) = (etat["context"]["used"].as_u64(), etat["context"]["max"].as_u64()) else { return };
        let Ok(hosted) = self.hote_par_id(backend_id) else { return };
        let Some(r) = self.rangement_de(&hosted, backend_id) else { return };
        if max > 0 && used as f64 >= r.reglage.compact_at * max as f64 {
            let _ = self.compacter_le_chat(backend_id);
        }
    }

    /// **The turns of a run, read** (`POST /ide/turns/read`, first form, 19 Nov 2026).
    /// Each turn of `from..=to` with its messages (the form of `put_turn`) and its state:
    /// `from_chat_file`, read from the session; `gone`, out of the session (a compaction took it,
    /// or it never was). The memory's index (`indexed`) comes with its `read_turns`.
    pub fn lire_les_tours(&self, run: &str, from: usize, to: usize) -> Result<Value, String> {
        if to < from || to - from > 500 {
            return Err(format!("turns {from}-{to}: at most 500 turns, from ≤ to"));
        }
        let backend_id = self.backend_du_run(run)?;
        let turns = self.tours_du_chat(&backend_id);
        let etat = super::rangement::lire_l_etat(&super::rangement::chemin_de_l_etat(&self.chats_root, &backend_id));
        let appels: HashMap<String, (String, String)> = turns.iter().flat_map(|t| t.tool_calls.iter().map(|c| (c.id.clone(), (c.name.clone(), c.arguments.clone())))).collect();
        let numerotes = super::rangement::numeroter(&turns, etat.turn_offset);
        let tours: Vec<Value> = (from..=to)
            .map(|n| {
                let messages: Vec<Value> = numerotes.iter().filter(|(t, _, _)| *t == n).map(|(t, seq, m)| super::rangement::ligne_du_message(run, *t, *seq, m, &appels)).collect();
                let state = if messages.is_empty() { "gone" } else { "from_chat_file" };
                json!({ "turn": n, "state": state, "messages": messages })
            })
            .collect();
        Ok(json!({ "run": run, "turns": tours }))
    }

    /// The session of a backend: in memory if loaded, else from its file.
    fn tours_du_chat(&self, backend_id: &str) -> Vec<crate::llm::Turn> {
        if let Some(e) = self.chats.lock().unwrap_or_else(|p| p.into_inner()).get(backend_id) {
            if e.busy.is_none() {
                return e.session.turns.clone();
            }
        }
        std::fs::read(self.chat_path(backend_id)).ok().and_then(|o| serde_json::from_slice::<ChatFile>(&o).ok()).map(|f| f.session.turns).unwrap_or_default()
    }

    /// **The L1 of a run, in the order of its turns** (`GET /ide/l1`, first form, 19 Nov 2026).
    /// The slices filed for the run, each with the L1 that cite its Source (`cited_by` on the
    /// memory): `{apport, fiche, section, run, from_turn, to_turn}`, in the order of the turns.
    pub fn l1_du_run(&self, backend_id: &str, run: &str) -> Result<Value, String> {
        let du_run = self.backend_du_run(run)?;
        let hosted = self.hote_par_id(&du_run)?;
        let r = self.rangement_de(&hosted, &du_run).ok_or("no memory for this run: no bilans.memoire, or memory.index_turns is off")?;
        let etat = r.etat();
        let mut l1 = Vec::new();
        for s in etat.slices.iter().filter(|s| s["ok"] == true) {
            let Some(source) = s["source"].as_str() else { continue };
            let cites = r.rangeur.cited_by(&r.memoire, source)?;
            for a in cites.as_array().cloned().unwrap_or_default() {
                l1.push(json!({ "apport": a["apport"], "fiche": a["fiche"], "section": a["section"], "run": run, "from_turn": s["from_turn"], "to_turn": s["to_turn"], "source": source }));
            }
        }
        // In the order of the turns: by slice, then by the first turn of the section (« turns a-b
        // · … », each subject its own interval; cited_by sorts by the last apport), as numbers.
        let premier = |v: &Value| -> u64 { v["section"].as_str().and_then(|s| s.strip_prefix("turns ")).and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next()).and_then(|n| n.parse().ok()).unwrap_or(u64::MAX) };
        l1.sort_by_key(|v| (v["from_turn"].as_u64().unwrap_or(u64::MAX), premier(v), v["section"].as_str().unwrap_or_default().to_string()));
        Ok(json!({ "backend": backend_id, "run": run, "l1": l1 }))
    }

    /// The calls to the memory of the session archived as it goes (a witness plays them).
    pub fn with_rangeur(mut self, rangeur: Arc<dyn super::rangement::Rangeur>) -> Self {
        self.rangeur = Some(rangeur);
        self
    }

    /// Le modèle nommé qu'emploie le chat d'une tâche qui en a choisi un (les témoins).
    pub fn with_modele_nomme(mut self, f: ModeleNomme) -> Self {
        self.modele_nomme = f;
        self
    }

    /// Les modèles de langage que déclare le manifeste d'une tâche, le défaut et le sien marqués.
    pub fn modeles_de_tache(&self, parent: &str, nom: &str) -> Result<Value, String> {
        let (t, modeles) = self.modeles_declares(parent, nom)?;
        Ok(liste_des_modeles(&modeles, t.modele.as_deref()))
    }

    /// La tâche ouverte, et les modèles que déclare son manifeste.
    fn modeles_declares(&self, parent: &str, nom: &str) -> Result<(super::taches::Tache, crate::model_source::Modeles), String> {
        let t = self.tache(parent, nom).ok_or_else(|| format!("la tâche « {nom} » de {parent} n'est pas ouverte"))?;
        let modeles = models_of_the_folder(&t.parent_manifest)?;
        Ok((t, modeles))
    }

    /// The models a task's chat chooses from: the living ones of its folder (24 Nov. 2026), else its own copy's.
    fn modeles_du_chat(&self, manifest: &Path, prepared: &crate::backend::PreparedBackend) -> crate::model_source::Modeles {
        let parent = self.taches.lock().unwrap_or_else(|p| p.into_inner()).get(manifest).map(|t| t.parent_manifest.clone());
        parent.and_then(|p| models_of_the_folder(&p).ok()).unwrap_or_else(|| prepared.manifest.models.clone())
    }

    /// **Le modèle de langage du chat d'un backend** : celui qu'a choisi sa tâche, s'il est une tâche
    /// qui en a choisi un (lot tty-14), sinon le modèle par défaut.
    /// **The model of a turn, in this order** (29 Nov 2026): the task's own choice (`/model`), then the role `large`
    /// when it names a model (the folder's manifest, the user's configuration, the shipped roles), then the host's
    /// chat model, the manifest's `default`.
    pub(super) fn llm_du_chat(&self, manifest: &Path, prepared: &crate::backend::PreparedBackend) -> Result<Arc<dyn crate::llm::Llm>, String> {
        let choix = self.taches.lock().unwrap_or_else(|p| p.into_inner()).get(manifest).and_then(|t| t.modele.clone());
        match choix {
            None => match self.large_model(prepared) {
                Some(source) => (self.modele_nomme)(&source),
                None => (self.chat_model)(prepared),
            },
            Some(nom) => {
                let source = self.modeles_du_chat(manifest, prepared).modele_de_langage(&nom).map_err(|e| format!("le modèle choisi pour la tâche : {e} ; choisissez un modèle par /model"))?.clone();
                (self.modele_nomme)(&source)
            }
        }
    }

    /// The model the role `large` names, when it names one that resolves; `None` for the manifest's default.
    pub(super) fn large_model(&self, prepared: &crate::backend::PreparedBackend) -> Option<crate::model_source::ModelSource> {
        self.resolve_model(&prepared.manifest.models, &prepared.manifest.roles, &["large".to_string()]).source
    }

    /// **The declared output maximum of the model a chat uses**: the task's chosen model's, else the host default's
    /// settings, else the first declared model's; `None` when nothing is declared.
    fn declared_output_cap(&self, manifest: &Path, prepared: &crate::backend::PreparedBackend) -> Option<usize> {
        let choix = self.taches.lock().unwrap_or_else(|p| p.into_inner()).get(manifest).and_then(|t| t.modele.clone());
        let m = &prepared.manifest.models;
        match choix {
            // A chosen model is one of the folder's, read living (24 Nov. 2026); without a choice, the task's own copy.
            Some(nom) => self.modeles_du_chat(manifest, prepared).modele_de_langage(&nom).ok().and_then(|s| s.max_output_tokens),
            None => match self.large_model(prepared) {
                Some(source) => source.max_output_tokens,
                None => m.defaut_de_l_hote().and_then(|r| r.max_output_tokens).or_else(|| m.modeles_de_langage().first().and_then(|s| s.max_output_tokens)),
            },
        }
    }

    /// Choisit le modèle d'une tâche par son nom (parmi ceux de son dossier) ; un nom inconnu se refuse en nommant la liste.
    pub fn choisir_le_modele(&self, parent: &str, nom: &str, modele: &str) -> Result<Value, String> {
        let (t, modeles) = self.modeles_declares(parent, nom)?;
        modeles.modele_de_langage(modele)?;
        if let Some(gardee) = self.taches.lock().unwrap_or_else(|p| p.into_inner()).get_mut(&t.manifest) {
            gardee.modele = Some(modele.to_string());
        }
        self.ecrire_le_registre()?;
        Ok(liste_des_modeles(&modeles, Some(modele)))
    }

    fn chat_path(&self, backend_id: &str) -> PathBuf {
        self.chats_root.join(format!("{backend_id}.json"))
    }

    /// Écrit la session d'un backend (un fichier neuf, renommé).
    fn write_chat(&self, backend_id: &str) -> Result<(), String> {
        let texte = {
            let chats = self.chats.lock().unwrap_or_else(|p| p.into_inner());
            let Some(e) = chats.get(backend_id) else { return Ok(()) };
            serde_json::to_vec(&json!({ "manifest": e.manifest, "session": e.session, "last_call": e.last_call })).map_err(|e| e.to_string())?
        };
        std::fs::create_dir_all(&self.chats_root).map_err(|e| format!("{} : {e}", self.chats_root.display()))?;
        let chemin = self.chat_path(backend_id);
        let neuf = chemin.with_extension("json.neuf");
        std::fs::write(&neuf, texte).map_err(|e| format!("{} : {e}", neuf.display()))?;
        std::fs::rename(&neuf, &chemin).map_err(|e| format!("{} : {e}", chemin.display()))
    }

    /// **The chats of the repositories, as agents of the left bar** (recherche for Lucie, 22 November 2026): a node
    /// per backend's chat whose id is not in `taches` (a task's chat is its task's node): `{id: chat:<backend>, name
    /// (the repository's), state (active while a turn runs, else waiting), last_activity {at, phrase, command}, unread,
    /// link}`.
    pub(super) fn chat_nodes(&self, taches: &std::collections::HashSet<String>) -> Vec<Value> {
        let chats = self.chats.lock().unwrap_or_else(|p| p.into_inner());
        let mut noeuds: Vec<Value> = chats
            .iter()
            .filter(|(id, _)| !taches.contains(*id))
            .map(|(id, e)| {
                // The repository's name: the folder above `templates` in the manifest's path, else the backend's id.
                let nom = e
                    .manifest
                    .ancestors()
                    .find(|a| a.file_name().is_some_and(|n| n == "templates"))
                    .and_then(|a| a.parent())
                    .and_then(|a| a.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| id.clone());
                let dernier = e.session.turns.iter().rev().find(|t| t.role == "assistant" || t.role == "user");
                let phrase = dernier
                    .map(|t| {
                        let texte: String = t.content.trim().chars().take(80).collect();
                        format!("{} : {}", if t.role == "user" { "toi" } else { "l'agent" }, texte)
                    })
                    .unwrap_or_else(|| "aucun tour".into());
                json!({
                    "id": format!("chat:{id}"),
                    "name": nom,
                    "state": if e.busy.is_some() { "active" } else { "waiting" },
                    "last_activity": { "at": e.last_call.map(|c| c.at_ms), "phrase": phrase, "command": null },
                    "unread": 0,
                    "link": format!("/ide/code/{id}/chat"),
                    "backend": id,
                })
            })
            .collect();
        noeuds.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        noeuds
    }

    /// **Take back a conversation** (an agent reopened or forked, 22 November 2026): the session kept under
    /// `ancien_id` becomes the session of the backend `neuf_id`, whose manifest is `manifeste`, and is written under its
    /// id. `false` when there is none to take back.
    pub(super) fn take_back_conversation(&self, ancien_id: &str, neuf_id: &str, manifeste: &std::path::Path) -> Result<bool, String> {
        let Ok(octets) = std::fs::read(self.chat_path(ancien_id)) else { return Ok(false) };
        let f: ChatFile = serde_json::from_slice(&octets).map_err(|e| format!("la conversation de {ancien_id} : {e}"))?;
        self.chats.lock().unwrap_or_else(|p| p.into_inner()).insert(
            neuf_id.to_string(),
            ChatEntry { manifest: manifeste.to_path_buf(), session: f.session, busy: None, last_call: f.last_call, empreintes: Default::default(), notes: Default::default(), busy_step: false },
        );
        self.write_chat(neuf_id)?;
        Ok(true)
    }

    /// **Relit les sessions** au démarrage : une session dont le manifeste est
    /// là est reprise (son backend inscrit, ouvert au premier appel) ; une autre
    /// est orpheline, dite, et son fichier reste où il est. Rend une ligne par
    /// session relue.
    pub fn reread_chats(&self) -> Vec<String> {
        let Ok(entrees) = std::fs::read_dir(&self.chats_root) else { return Vec::new() };
        let mut lignes = Vec::new();
        for entree in entrees.flatten() {
            let chemin = entree.path();
            if chemin.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let id = chemin.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_string();
            let lu: Result<ChatFile, String> = std::fs::read(&chemin)
                .map_err(|e| e.to_string())
                .and_then(|o| serde_json::from_slice(&o).map_err(|e| e.to_string()));
            match lu {
                Err(e) => lignes.push(format!("session de chat {} illisible, laissée : {e}", chemin.display())),
                // A task's chat whose task is closed (its tree removed): put away, with its companions, not an orphan.
                Ok(f) if !f.manifest.is_file() && f.manifest.starts_with(&self.racine_des_taches) => {
                    let rangement = self.chats_root.join("closed");
                    let range = std::fs::create_dir_all(&rangement).and_then(|_| std::fs::rename(&chemin, rangement.join(chemin.file_name().unwrap_or_default())));
                    let compagnon = chemin.with_extension("rangement.json");
                    if compagnon.is_file() {
                        let _ = std::fs::rename(&compagnon, rangement.join(compagnon.file_name().unwrap_or_default()));
                    }
                    lignes.push(match range {
                        Ok(()) => format!("session de chat de {id} rangée dans {} : sa tâche est fermée ou effacée", rangement.display()),
                        Err(e) => format!("session de chat de {id}, d'une tâche fermée, non rangée : {e}"),
                    });
                }
                Ok(f) if !f.manifest.is_file() => {
                    let pourquoi = format!("le manifeste {} a disparu", f.manifest.display());
                    lignes.push(format!("session de chat de {id} orpheline : {pourquoi}"));
                    self.orphan_chats.lock().unwrap_or_else(|p| p.into_inner()).push(json!({
                        "backend": id, "manifest": f.manifest, "pourquoi": pourquoi, "fichier": chemin,
                    }));
                }
                Ok(f) => match self.hosted(&f.manifest) {
                    Ok(h) => {
                        lignes.push(format!("session de chat de {} reprise", h.id));
                        self.chats
                            .lock()
                            .unwrap_or_else(|p| p.into_inner())
                            .insert(h.id.clone(), ChatEntry { manifest: f.manifest, session: f.session, busy: None, last_call: f.last_call, empreintes: Default::default(), notes: Default::default(), busy_step: false });
                    }
                    Err(e) => {
                        lignes.push(format!("session de chat de {id} orpheline : {e}"));
                        self.orphan_chats
                            .lock()
                            .unwrap_or_else(|p| p.into_inner())
                            .push(json!({ "backend": id, "manifest": f.manifest, "pourquoi": e, "fichier": chemin }));
                    }
                },
            }
        }
        lignes
    }

    /// L'hôte, ses sessions de chat relues, chaque ligne dite : ce que fait le
    /// service au démarrage.
    pub fn with_chats_reread(self) -> Self {
        for l in self.reread_chats() {
            eprintln!("[démon] {l}");
        }
        self
    }

    /// Les conversations tenues, et si un tour y court (la barre du chat).
    pub(super) fn chats_busy(&self) -> Vec<(String, bool)> {
        self.chats.lock().unwrap_or_else(|p| p.into_inner()).iter().map(|(k, e)| (k.clone(), e.busy.is_some())).collect()
    }

    /// **Ce que la page montre d'un chat** : allumé ou non (et pourquoi), le
    /// run en cours, le fil de la session (sans le message système), et les
    /// sessions orphelines.
    pub fn chat_state(&self, backend_id: &str) -> Result<Value, String> {
        let hosted = self.hote_par_id(backend_id)?;
        let llm = self.with_backend(&hosted, |b| self.llm_du_chat(&hosted.manifest, &b.prepared()).map(|llm| (llm.name().to_string(), llm.context_len())))?;
        let modele = llm.as_ref().map(|(nom, _)| nom.clone()).map_err(Clone::clone);
        let chats = self.chats.lock().unwrap_or_else(|p| p.into_inner());
        let (fil, en_cours, dernier) = match chats.get(backend_id) {
            Some(e) => (serde_json::to_value(&e.session).map_err(|e| e.to_string())?["turns"].clone(), e.busy.clone(), e.last_call),
            None => (json!([]), None, None),
        };
        // **La jauge du contexte** (forme accordée avec archi et everything
        // declarative) : `used`, les jetons d'entrée (cache compris) du DERNIER
        // appel au modèle, pas le cumul ; `max`, le contexte du modèle déclaré
        // (`Llm::context_len`, `models.llm.context_tokens`), null s'il est
        // inconnu ; `at`, l'heure de l'appel mesuré. Pas de ratio : la page le
        // calcule.
        // `parts` (lot de la jauge, 14 novembre 2026) : ce qui pèse dans `used`, estimé au
        // prorata des caractères du dernier appel (le fournisseur ne rend qu'un total) ; la
        // somme retombe sur `used`. Null pour un appel noté sans sa composition.
        let parts = dernier.and_then(|c| c.parts.and_then(|p| p.en_jetons(c.prompt_tokens))).map(|j| {
            Value::Object(j.into_iter().map(|(k, n)| (k.to_string(), json!(n))).collect())
        });
        let contexte = json!({
            "used": dernier.map(|c| c.prompt_tokens),
            "max": llm.as_ref().ok().map(|(_, n)| *n).filter(|n| *n > 0),
            "source": "run",
            "at": dernier.map(|c| c.at_ms),
            "parts": parts,
        });
        let fil: Vec<Value> = fil.as_array().cloned().unwrap_or_default().into_iter().filter(|t| t["role"] != "system").collect();
        drop(chats);
        let (ecrites, pourquoi) = match self.memory_writes(&hosted, backend_id) {
            Ok((v, borne)) => (v, borne),
            Err(e) => (Vec::new(), Some(e)),
        };
        let (usage, taches_a_role) = self.usage_et_taches_a_role(backend_id);
        Ok(json!({
            "on": modele.is_ok(),
            "model": modele.as_ref().ok(),
            "context": contexte,
            "usage": usage,
            "role_runs": taches_a_role,
            "memory_writes": ecrites,
            "memory_writes_why": pourquoi,
            "why": modele.as_ref().err(),
            "run": en_cours,
            "turns": fil,
            "orphans": self.orphan_chats.lock().unwrap_or_else(|p| p.into_inner()).clone(),
        }))
    }

    /// **L'usage du modèle et les tâches à rôle, lus au journal des runs** (la barre
    /// latérale, liste de Lucie, 8 novembre 2026). L'usage : celui du dernier tour
    /// (`tour`, son run dans `tour_run`) et celui de la conversation (`session`, la
    /// somme de ses tours, `tours` leur nombre), par unité du compteur
    /// (`input_tokens`, `cached_input_tokens`, `output_tokens`,
    /// `reasoning_tokens`), scellés dans les ajouts du run à sa fin ; les anciens
    /// runs se relisent par leurs `Consumed`. Le journal, en attente ou durable,
    /// est la source commune ; il survit à un redémarrage de l'hôte, et la session est
    /// celle que le journal garde. Les tâches à rôle : les douze derniers runs de
    /// graphe dont le `RunStarted` porte un `target.role`, finis (le journal ne
    /// garde que les runs finis ; la page ajoute ceux en cours par le flux).
    /// Les noms trient avant toute lecture : `agent-…` pour le chat, `graph-…`
    /// pour les outils et les réactions.
    fn usage_et_taches_a_role(&self, backend_id: &str) -> (Value, Vec<Value>) {
        const RUNS_DU_CHAT: usize = 200;
        const GRAPHES_LUS: usize = 40;
        const TACHES: usize = 12;
        // Instantané avant la liste durable : un transfert en cours termine
        // sous le verrou du journal ; un transfert ultérieur figure dans les
        // deux sources, mais un run ne contribue qu'une fois.
        let en_attente = self.journal.resumes_en_attente(backend_id);
        let mut runs = self.journal.runs_de(backend_id);
        runs.sort_by_key(|run| ordre_du_run(run));
        let mut usages = std::collections::HashMap::new();
        for r in runs.iter().rev().filter(|r| r.starts_with("agent-")).take(RUNS_DU_CHAT) {
            if let Some(u) = self.resume_du_run(backend_id, r, |v| (v["chat"] == backend_id).then(|| Value::Object(unites_consommees(v)))) {
                usages.insert(r.clone(), u);
            }
        }
        for (run, ajouts) in &en_attente {
            if run.starts_with("agent-") && ajouts["chat"] == backend_id {
                if let Some(u) = ajouts.get("usage_du_chat").filter(|u| u.is_object()) {
                    usages.insert(run.clone(), u.clone());
                }
            }
        }
        // Le nom porte le départ et un compteur : l'ordre logique des tours ne
        // dépend pas de l'ordre d'écriture de leurs fichiers par les fils.
        let mut usages: Vec<_> = usages.into_iter().collect();
        usages.sort_by_key(|(run, _)| ordre_du_run(run));
        let mut session = serde_json::Map::new();
        let (mut tour, mut tour_run, mut tours) = (Value::Null, Value::Null, 0u64);
        for (r, u) in usages.into_iter().rev().take(RUNS_DU_CHAT) {
            if tour.is_null() {
                tour = u.clone();
                tour_run = json!(r);
            }
            for (nom, n) in u.as_object().into_iter().flatten() {
                let avant = session.get(nom).and_then(Value::as_u64).unwrap_or(0);
                session.insert(nom.clone(), json!(avant + n.as_u64().unwrap_or(0)));
            }
            tours += 1;
        }
        let mut taches: Vec<_> = en_attente.iter().filter(|(run, v)| run.starts_with("graph-") && !v["fin"].is_null())
            .filter_map(|(run, v)| tache_a_role(run, v)).collect();
        for r in runs.iter().rev().filter(|r| r.starts_with("graph-")).take(GRAPHES_LUS) {
            if !taches.iter().any(|t| t["run"] == r.as_str()) {
                if let Some(t) = self.resume_du_run(backend_id, r, |v| tache_a_role(r, v)) {
                    taches.push(t);
                }
            }
        }
        taches.sort_by_key(|t| std::cmp::Reverse(ordre_du_run(t["run"].as_str().unwrap_or_default())));
        taches.truncate(TACHES);
        // `lus_max` : la borne des tours lus ; la page dit « récents », la
        // conversation n'ayant ni début ni remise à zéro enregistrés.
        (json!({ "tour": tour, "tour_run": tour_run, "session": session, "tours": tours, "lus_max": RUNS_DU_CHAT }), taches)
    }

    /// Le résumé d'un run du journal, lu une fois : un run fini ne change plus.
    /// Un run illisible n'est pas retenu (il le sera au rendu suivant).
    fn resume_du_run(&self, backend_id: &str, run: &str, resumer: impl FnOnce(&Value) -> Option<Value>) -> Option<Value> {
        const RETENUS_MAX: usize = 8192;
        let cle = (backend_id.to_string(), run.to_string());
        if let Some(r) = self.resumes_des_runs.lock().unwrap_or_else(|p| p.into_inner()).get(&cle) {
            return r.clone();
        }
        let v = self.journal.lire(backend_id, run)?;
        // Les ajouts de fin peuvent encore arriver après le premier fichier :
        // une absence ne devient pas un résumé négatif permanent.
        let r = Some(resumer(&v)?);
        let mut m = self.resumes_des_runs.lock().unwrap_or_else(|p| p.into_inner());
        if m.len() >= RETENUS_MAX {
            m.clear();
        }
        m.insert(cle, r.clone());
        r
    }

    /// **Les fiches écrites pendant une conversation** (forme accordée avec
    /// everything declarative et 96) : les Sources de la mémoire déclarée
    /// (`bilans.memoire`) dont `session` est un run de la conversation (le juge
    /// les date), puis les Apports qui citent ces sources — par les outils de
    /// lecture de la mémoire (`select_sources`, `select_apports`), jamais en
    /// lisant son catalogue par-dessous. Les écritures de l'agent lui-même
    /// n'ont pas encore de `session` (M7 de la mémoire longue). `Err` dit
    /// pourquoi la liste ne peut pas se faire ; le second membre dit qu'elle
    /// est coupée à sa borne (une lecture plafonnée à `MEMORY_WRITES_MAX` lignes,
    /// garde de 96 : avec un filtre, `select_*` rend tout).
    fn memory_writes(&self, hosted: &Arc<super::Hosted>, backend_id: &str) -> Result<(Vec<Value>, Option<String>), String> {
        const MEMORY_WRITES_MAX: usize = 500;
        let Some(memoire) = self.memoire_declaree(hosted)? else {
            return Err("ce dépôt ne déclare pas de mémoire (bilans.memoire)".into());
        };
        // **La page ne fait pas ouvrir la mémoire** (relecture d'everything
        // declarative) : elle n'est lue que si l'hôte la tient déjà ouverte ; sinon,
        // la liste dit pourquoi au lieu d'ouvrir une base entière pour un rendu.
        let ouverte = std::fs::canonicalize(&memoire)
            .ok()
            .and_then(|m| self.hosted_existing(&m))
            .filter(|h| h.backend.try_read().is_ok_and(|s| s.is_some()));
        let Some(memoire) = ouverte else {
            return Err("la mémoire n'est pas ouverte dans l'hôte : la liste viendra quand elle le sera".into());
        };
        // Les runs de la conversation : ceux du journal qui portent `chat`, parmi
        // les vingt derniers runs du dépôt (un fichier relu chacun, à chaque rendu).
        let runs: Vec<String> = self
            .journal
            .runs_de(backend_id)
            .into_iter()
            .rev()
            .take(20)
            .filter(|r| self.journal.lire(backend_id, r).is_some_and(|v| v["chat"] == backend_id))
            .collect();
        if runs.is_empty() {
            return Ok((Vec::new(), None));
        }
        let declare = self.with_backend(&memoire, |b| {
            let t = &b.prepared().manifest.tools;
            t.contains_key("select_sources") && t.contains_key("select_apports")
        })?;
        if !declare {
            return Err("la mémoire ne déclare pas select_sources / select_apports (son gabarit est plus ancien) : la liste viendra quand elle sera à jour".into());
        }
        let appeler = |outil: &str, args: Value| -> Result<Value, String> { self.with_backend(&memoire, |b| b.call(outil, args)).and_then(|r| r) };
        let lignes = |r: &Value| -> Vec<Value> {
            let a = match &r["result"] {
                Value::Array(a) => a.clone(),
                Value::Object(o) => o.get("results").and_then(Value::as_array).cloned().unwrap_or_default(),
                _ => Vec::new(),
            };
            a.into_iter().map(|l| if l["data"].is_object() { l["data"].clone() } else { l }).collect()
        };
        let sources = lignes(&appeler("select_sources", json!({ "filter": { "field": { "key": "session", "value": runs } }, "limit": MEMORY_WRITES_MAX }))?);
        let run_de: HashMap<String, String> = sources
            .iter()
            .filter_map(|s| Some((s["chemin"].as_str()?.to_string(), s["session"].as_str()?.to_string())))
            .collect();
        if run_de.is_empty() {
            return Ok((Vec::new(), None));
        }
        let chemins: Vec<&String> = run_de.keys().collect();
        let apports = lignes(&appeler("select_apports", json!({ "filter": { "field": { "key": "source", "value": chemins } }, "limit": MEMORY_WRITES_MAX }))?);
        let borne = (sources.len() >= MEMORY_WRITES_MAX || apports.len() >= MEMORY_WRITES_MAX)
            .then(|| format!("liste coupée à {MEMORY_WRITES_MAX} lignes lues : la conversation en a écrit davantage"));
        let mut ecrites: Vec<Value> = apports
            .into_iter()
            .filter_map(|a| {
                let run = run_de.get(a["source"].as_str()?)?;
                Some(json!({ "fiche": a["fiche"], "kind": "apport", "section": a["section"], "at_ms": a["created_at"], "run": run }))
            })
            .collect();
        ecrites.sort_by_key(|w| std::cmp::Reverse(w["at_ms"].as_u64().unwrap_or(0)));
        Ok((ecrites, borne))
    }

    /// Le run du tour de chat en cours sur un backend, s'il y en a un.
    pub(super) fn run_du_chat_en_cours(&self, backend_id: &str) -> Option<String> {
        self.chats.lock().unwrap_or_else(|p| p.into_inner()).get(backend_id).and_then(|e| e.busy.clone())
    }

    /// **A chat turn, said whose** (22 November 2026, the spending ledger): `by` is what the host signs
    /// (`by_of`: the user's cookie or header, never the body). A human's own turn passes the monthly cap
    /// and is counted; anyone else's is refused past it. The attribution holds for the model calls of
    /// this turn, on this thread.
    pub fn chat_turn_by(&self, backend_id: &str, message: &str, by: &Value) -> Result<Value, String> {
        let _who = crate::usage_ledger::attribute(crate::usage_ledger::Caller {
            agent: by["client"].as_str().unwrap_or_default().to_string(),
            session: format!("chat:{backend_id}"),
            run: String::new(),
            human: by["kind"] == "human",
        });
        self.chat_turn_from(backend_id, message, Sender::Person)
    }

    /// **Un tour de chat** sur le backend `backend_id`. Rend le texte, le run,
    /// qui l'a arrêté s'il l'a été, et ce qu'il a consommé.
    pub fn chat_turn(&self, backend_id: &str, message: &str) -> Result<Value, String> {
        self.chat_turn_from(backend_id, message, Sender::Host)
    }

    fn chat_turn_from(&self, backend_id: &str, message: &str, sender: Sender) -> Result<Value, String> {
        match self.chat_turn_of(backend_id, message, None, sender) {
            // **The net of a context overflow** (lot 3 of the session archived as it goes, 19 Nov
            // 2026): the turn that overflowed stays true in the memory and is filed with the open
            // slice; the session restarts from compose_restart; the message goes again, once, as
            // a new turn. A second overflow is a named failure.
            Err(e) if e.contains("llm context overflow") => match self.compacter(backend_id, true) {
                Ok(_) => self.chat_turn_of(backend_id, message, None, sender).map_err(|e2| if e2.contains("llm context overflow") { format!("context overflow after a compaction: {e2}") } else { e2 }),
                Err(refus) => Err(format!("{e} (the compaction that would have made room was refused: {refus})")),
            },
            r => r,
        }
    }

    /// Le même tour, **comme un pas d'équipier** quand `step` est donné (page
    /// 07) : le message système de l'équipier s'ajoute, ses outils (`edit_plan`,
    /// `step_done`, `report`) et son budget enveloppent ceux du chat, `step_done`
    /// termine le tour, et le journal du run dit la demande (la fiche du juge).
    pub fn chat_turn_with(&self, backend_id: &str, message: &str, step: Option<&super::teammate::Step>) -> Result<Value, String> {
        self.chat_turn_of(backend_id, message, step, Sender::Host)
    }

    /// **A message during a turn is a note of the turn** (28 November 2026): sent by someone (not by the host, not
    /// during a teammate's step) while a chat turn runs, it waits in the entry's notes, the IDE's stream says it
    /// (`NoteReceived` on `chat`), and the caller learns it was received during the turn. `None` when no such turn
    /// runs: the message is an ordinary turn.
    fn note_during_the_turn(&self, backend_id: &str, message: &str) -> Option<Value> {
        let mut chats = self.chats.lock().unwrap_or_else(|p| p.into_inner());
        let e = chats.get_mut(backend_id)?;
        let run = e.busy.clone().filter(|_| !e.busy_step)?;
        let note = TurnNote { text: message.to_string(), at_ms: now_ms() };
        e.notes.lock().unwrap_or_else(|p| p.into_inner()).push(note.clone());
        let manifest = e.manifest.display().to_string();
        drop(chats);
        self.ide_flux().publier("chat", &manifest, json!({ "kind": "NoteReceived", "backend": backend_id, "turn_run": run, "text": note.text, "at_ms": note.at_ms }));
        Some(json!({ "received_during_turn": true, "run": run, "text": note.text, "at_ms": note.at_ms }))
    }

    fn chat_turn_of(&self, backend_id: &str, message: &str, step: Option<&super::teammate::Step>, sender: Sender) -> Result<Value, String> {
        // The host's own ledger, for the calls of the turn (1 Dec 2026).
        let _ledger = self.ledger_in_use();
        let notes_its_turn = step.is_none() && sender != Sender::Host;
        if notes_its_turn {
            if let Some(v) = self.note_during_the_turn(backend_id, message) {
                return Ok(v);
            }
        }
        // A chat turn past `memory.compact_at` of the window compacts first (lot 2).
        if step.is_none() {
            self.compacter_si_la_jauge_deborde(backend_id);
        }
        let hosted = self.hote_par_id(backend_id)?;
        let run_id = crate::events::new_run_id("agent");
        // L'arrêt du tour : lever son drapeau et dire qui l'a demandé.
        let annule = Arc::new(AtomicBool::new(false));
        let arrete_par = Arc::new(Mutex::new(None::<String>));
        let arreter: crate::dataflow::runs_in_flight::Stop = {
            let (annule, arrete_par) = (annule.clone(), arrete_par.clone());
            Arc::new(move |by: &str| {
                arrete_par.lock().unwrap_or_else(|p| p.into_inner()).get_or_insert_with(|| by.to_string());
                annule.store(true, Ordering::SeqCst);
            })
        };
        let (mut session, _en_vol, empreintes, notes) = loop {
            let mut chats = self.chats.lock().unwrap_or_else(|p| p.into_inner());
            let e = chats.entry(backend_id.to_string()).or_insert_with(|| ChatEntry {
                manifest: hosted.manifest.clone(),
                session: ChatSession::default(),
                busy: None,
                last_call: None,
                empreintes: Default::default(),
                notes: Default::default(),
                busy_step: false,
            });
            if let Some(run) = &e.busy {
                // A turn started since the first look: the message is its note (or, ended since, a turn of its own).
                if notes_its_turn && !e.busy_step {
                    drop(chats);
                    match self.note_during_the_turn(backend_id, message) {
                        Some(v) => return Ok(v),
                        None => continue,
                    }
                }
                return Err(format!("un tour est déjà en cours sur ce backend (run {run}) : attendez sa fin, ou arrêtez-le"));
            }
            // **En vol avant d'être vu** : le run que `chat_state` rend est
            // toujours arrêtable. Inscrit après, un arrêt arrivé entre les deux
            // était refusé (« aucun run en vol ») pour un tour qui allait
            // partir — trouvé par la seconde passe du 25 octobre 2026.
            // Le pas d'un équipier part même si le backend ne s'ouvre pas : son
            // arrêt passe alors par le drapeau du tour seul (le stop de la boîte).
            let en_vol = match self.with_backend(&hosted, |b| b.runs_in_flight_registry().register_stop(&run_id, arreter)) {
                Ok(v) => Some(v),
                Err(_) if step.is_some() => None,
                Err(e) => return Err(e),
            };
            e.busy = Some(run_id.clone());
            e.busy_step = step.is_some();
            // A copy for the turn: the entry keeps the turns before it, readable by `chat_state` while the turn runs (a
            // task's thread keeps every earlier step while the next one, or its relaunch, runs — 1 December 2026). The
            // turn puts its session back when it ends.
            break (e.session.clone(), en_vol, e.empreintes.clone(), e.notes.clone());
        };
        // Les tours que la page a déjà (ceux que `chat_state` rend, sans le système) : la fin
        // du tour pousse ceux d'après.
        let depuis = session.turns.iter().filter(|t| t.role != "system").count();
        // Le numéro de ce tour (l'empreinte de lecture compte « ce tour ou le précédent »).
        let numero_du_tour = session.turns.iter().filter(|t| t.role == "user").count() + 1;
        let resultat = match step {
            None => self
                .with_backend(&hosted, |b| {
                    let declares = crate::declare::DeclarationTools { backend: b, inner: &crate::backend_tools::BackendTools { backend: b } };
                    let dans_une_tache = b.prepared().surcharges().workspace.is_some();
                    let veille = hosted.clone();
                    let outils = OutilsDuChat::de(b, &declares, dans_une_tache)
                        .avec_empreinte(empreintes.clone(), numero_du_tour, b.prepared().workspace_root())
                        .avec_la_veille_de_l_index(move |index, vue| self.veiller_l_index(&veille, index, vue))
                        .avec_les_vues(self.vues_de(&hosted.id))
                        .with_imports(self.imported_tools(b, &hosted.id).and(self.native_view_tools(b, &hosted.id)));
                    // Hors d'une tâche, une commande en attente se décide sur la carte
                    // d'accord (lot 7) ; dans une tâche, la boîte du superviseur la tient.
                    #[cfg(feature = "code")]
                    let outils = if dans_une_tache {
                        outils
                    } else {
                        let (backend, domaine) = (hosted.id.clone(), b.prepared().workspace_root());
                        let du_chat = hosted.id.clone();
                        let (du_depot, demande) = (hosted.id.clone(), message.to_string());
                        outils
                            .avec_les_commandes_en_attente(move |ligne| self.atelier_demander_commande(&backend, ligne, domaine.as_deref()))
                            .avec_les_cartes_rattachees(move |id| self.rattacher_accord(id, &du_chat))
                            .avec_l_ouverture_de_tache(move |nom| self.open_code_task_from_chat(&du_depot, &demande, nom))
                    };
                    // **A slow tool says it waits** (ticket of 19 Nov., relevé par archi): the teammate's notice.
                    let attente = DitSonAttente {
                        inner: &outils,
                        notice: std::time::Duration::from_secs(b.prepared().manifest.teammate.clone().unwrap_or_default().tool_wait_notice_s),
                        bus: b.bus_de_publication(),
                        run: run_id.clone(),
                    };
                    // **The notes received during the turn, at the head of the next tool result** (28 Nov 2026), as a
                    // teammate's step delivers its mailbox (`Step::deliver`).
                    let livre = NotesInTheTurn { inner: &attente, notes: notes.clone(), texts: self.prompt_texts() };
                    let tour = Tour { prepared: b.prepared(), mode: b.mode_declarations(), dans_une_tache, bus: Some(b.bus_de_publication()), boite: &livre, output_search: b.tool_output_searcher(), ecrivent: &outils.ecrivent, repli: None };
                    self.run_chat_turn(tour, backend_id, &hosted.manifest, &run_id, &mut session, message, annule, arrete_par, None)
                })
                .and_then(|r| r),
            // **Un pas repart d'une session neuve** : son message porte la demande,
            // les pas faits et la boîte (`frontier_message`). La session de la
            // tâche garde chaque pas pour l'affichage ; elle n'est plus renvoyée
            // au modèle.
            Some(s) => {
                let mut neuve = ChatSession::default();
                let r = self.run_teammate_turn(&hosted, backend_id, &run_id, &mut neuve, message, annule, arrete_par, s, (empreintes.clone(), numero_du_tour));
                session.turns.extend(neuve.turns.into_iter().filter(|t| t.role != "system"));
                r
            }
        };
        // Un tour fini : son bilan, si le backend déclare `bilans` (page 04).
        if resultat.is_ok() {
            self.demander_un_bilan(&hosted, &run_id);
        }
        // The turn of the notes a turn left says so on its message (never sent to the model: metadata).
        if sender == Sender::LeftNotes {
            if let Some(t) = session.turns.iter_mut().filter(|t| t.role == "user").nth(numero_du_tour - 1) {
                t.metadata = Some(json!({ "received_during_turn": true }));
            }
        }
        let left: Vec<TurnNote> = {
            let mut chats = self.chats.lock().unwrap_or_else(|p| p.into_inner());
            match chats.get_mut(backend_id) {
                Some(e) => {
                    e.session = session;
                    e.busy = None;
                    e.busy_step = false;
                    std::mem::take(&mut *e.notes.lock().unwrap_or_else(|p| p.into_inner()))
                }
                None => Vec::new(),
            }
        };
        // **Left notes are never lost**: once this turn is put away, they start the next turn (in a thread, as a
        // card's relaunch does, so the caller's answer is this turn's).
        if let Err(e) = self.write_chat(backend_id) {
            self.start_the_turn_of_left_notes(backend_id, left);
            return Err(e);
        }
        self.publier_l_etat_du_chat(backend_id, depuis, &run_id, &resultat);
        // The session archived as it goes: the chat's run is `chat:<backend>`, a teammate's is
        // `<task>:<parent>` (agreed with mémoire, 18 Nov 2026).
        {
            let run = match step {
                Some(s) => s.files.key.split_once('/').map(|(parent, task)| format!("{task}:{parent}")).unwrap_or_else(|| s.files.key.clone()),
                None => format!("chat:{backend_id}"),
            };
            let turns = self.chats.lock().unwrap_or_else(|p| p.into_inner()).get(backend_id).map(|e| e.session.turns.clone()).unwrap_or_default();
            self.ranger_apres_le_tour(&hosted, backend_id, &run, turns);
        }
        self.start_the_turn_of_left_notes(backend_id, left);
        resultat
    }

    /// **The notes a turn left start the next turn** (28 November 2026): their texts, in their order, as its message,
    /// marked received during the turn. In a thread when the host knows itself (the caller's answer stays its own
    /// turn's), here otherwise. A turn started meanwhile takes them as its notes, by the same path as any message.
    fn start_the_turn_of_left_notes(&self, backend_id: &str, left: Vec<TurnNote>) {
        if left.is_empty() {
            return;
        }
        let message = left.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join("\n\n");
        let said = |host: &DaemonHost, backend: &str, r: Result<Value, String>| {
            if let Err(e) = r {
                eprintln!("[démon] le tour des notes reçues pendant le tour n'est pas parti ({backend}) : {e}");
                host.ide_flux().publier("chat", backend, json!({ "kind": "NotesTurnRefused", "backend": backend, "reason": e }));
            }
        };
        match self.soi.get().and_then(std::sync::Weak::upgrade) {
            Some(host) => {
                let backend = backend_id.to_string();
                std::thread::spawn(move || {
                    let r = host.chat_turn_from(&backend, &message, Sender::LeftNotes);
                    said(&*host, &backend, r);
                });
            }
            None => said(self, backend_id, self.chat_turn_from(backend_id, &message, Sender::LeftNotes)),
        }
    }

    /// **La fin d'un tour, poussée** (l'IDE par le flux, 9 novembre 2026) : l'état du chat
    /// (contexte, usage, modèle, fiches écrites), le run du tour et les tours ajoutés depuis
    /// `depuis`. GET, flux et récapitulatif lisent la même projection du journal,
    /// dont le total est scellé à la fin du tour, avant sa publication.
    /// **Watch an index « not ready » met by the chat** (c7's night task, 20 November 2026): the thin client's watch
    /// (`ReadyWatches`, its settings `search.ready_watch`, its text), on the layer of the call's view (the backend's
    /// without one); once ready, one
    /// `IndexReady {view, text}` on the IDE's stream, subject `index`. An answer met while its watch runs starts none.
    fn veiller_l_index(&self, hosted: &Arc<super::Hosted>, index: &Value, vue: Option<Value>) {
        let Some(crate::daemon_client::WhatAWatchSays { eta, vectors, key, text }) =
            crate::daemon_client::what_a_watch_says(&hosted.manifest, index, vue.as_ref())
        else {
            return;
        };
        let Some(soi) = self.soi.get().cloned() else { return };
        let settings = crate::daemon_client::ReadyWatchSettings::from_manifest(&hosted.manifest);
        let (sonde, h, manifeste, sondee) = (soi.clone(), hosted.clone(), hosted.manifest.display().to_string(), vue.clone());
        self.veilles_d_index.watch(
            &key,
            eta,
            settings,
            text,
            move || {
                let hote = sonde.upgrade()?;
                hote.with_backend(&h, |b| b.index_state_now(None, sondee.as_ref(), vectors)).ok()?.ok().map(|s| s["ready"] == json!(true))
            },
            move |t| {
                if let Some(hote) = soi.upgrade() {
                    hote.ide_flux().publier("index", &manifeste, json!({ "kind": "IndexReady", "view": vue, "text": t }));
                }
            },
        );
    }

    fn publier_l_etat_du_chat(&self, backend_id: &str, depuis: usize, run: &str, resultat: &Result<Value, String>) {
        let Ok(mut v) = self.chat_state(backend_id) else { return };
        let tours = v.as_object_mut().and_then(|o| o.remove("turns")).and_then(|t| t.as_array().cloned()).unwrap_or_default();
        let depuis = depuis.min(tours.len());
        v["tour"] = json!(run);
        // Une fin est un résultat, pas une promesse de réussite : le même
        // contrat vaut pour l'envoi de la page et une relance par une carte.
        v["fin_du_tour"] = match resultat {
            Ok(r) => json!({ "ok": true, "arrete_par": r["stopped_by"] }),
            Err(erreur) => json!({ "ok": false, "erreur": erreur }),
        };
        v["depuis"] = json!(depuis);
        v["nouveaux_tours"] = json!(tours[depuis..]);
        self.ide_flux().publier_etat("chat", backend_id, v);
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn run_chat_turn(
        &self,
        tour: Tour<'_>,
        backend_id: &str,
        manifest: &Path,
        run_id: &str,
        session: &mut ChatSession,
        message: &str,
        annule: Arc<AtomicBool>,
        arrete_par: Arc<Mutex<Option<String>>>,
        step: Option<&super::teammate::Step>,
    ) -> Result<Value, String> {
        let llm = self.llm_du_chat(manifest, &tour.prepared).map_err(|why| format!("le chat est éteint : {why}"))?;
        if let Some(s) = step {
            s.note_turn_run(run_id, llm.name());
        }
        let dans_une_tache = tour.dans_une_tache;
        let mut prompt = system_prompt_du_backend(tour.prepared.manifest.kind, tour.mode, dans_une_tache);
        if tour.prepared.manifest.kind == Some(crate::backend::BackendKind::Code) {
            let premier = project_first(tour.prepared.workspace_root().as_deref(), dans_une_tache);
            if !premier.is_empty() {
                prompt = format!("{premier}\n\n{prompt}");
            }
        }
        // **La consigne déclarée du chat** (`chat_instructions`) : celle de l'atelier dit
        // l'ordre de ses outils.
        if let Some(c) = tour.prepared.manifest.chat_instructions.as_deref().filter(|c| !c.trim().is_empty()) {
            prompt.push_str("\n\n");
            prompt.push_str(c.trim());
        }
        if let Some(s) = step {
            prompt.push_str("\n\n");
            // **The prompt's texts are template files, the user's own first, read at each step** (23 Nov 2026).
            let vars: [(&str, &str); 1] = [("user", "the user")];
            // **Text first, then the tools** (23 Nov 2026), at the head of the teammate's prompt.
            let tete = self.user_prompt("reply_first").unwrap_or_else(|| s.reply_first().to_string());
            if !tete.trim().is_empty() {
                prompt.push_str(super::prompts::fill(tete.trim(), &vars).as_str());
                prompt.push_str("\n\n");
            }
            match self.user_prompt("system") {
                Some(t) => prompt.push_str(&super::prompts::fill(&t, &vars)),
                None => prompt.push_str(s.system_prompt()),
            }
            prompt.push_str("\n");
            prompt.push_str(&match self.user_prompt("sign_nothing") {
                Some(t) => sign_nothing_from(&t, llm.name()),
                None => sign_nothing(llm.name()),
            });
            // **Le nom et la persona de l'agent** (Algareth, 15 novembre 2026) : le nom, et qu'il se
            // présente une fois ; la persona après les règles, pour le ton seulement.
            // Un nom choisi seulement : le défaut (« équipier ») n'est pas un nom, et un modèle à qui on
            // le dit se présente par lui (Gemini, 15 novembre 2026).
            let nom = tour.prepared.nom_de_l_agent();
            if nom != crate::backend::NOM_DE_L_AGENT_PAR_DEFAUT {
                prompt.push_str(&format!("\n\nYour name is {nom}. In the first answer of a task, introduce yourself by this name, once; then just answer."));
            }
            if let Some(p) = tour.prepared.persona_de_l_agent() {
                prompt.push_str(&format!("\n\nYour persona (tone only; it never overrides a rule above):\n{p}"));
            }
        }
        // **The month's spending, said before it blocks** (22 November 2026, point 10 of the IDE's design ideas): a
        // threshold passed (50 %, 80 %, the cap) or a projection past the cap, once per level and per thread this
        // month: the agent says it in one calm sentence, and the turn's result carries it for the thread.
        let spending_notice = crate::usage_ledger::user_ledger().alert_to_say(&format!("chat:{backend_id}")).and_then(|a| a["text"].as_str().map(str::to_string));
        if let Some(n) = &spending_notice {
            prompt.push_str(&format!(
                "\n\nThe month's spending of paid models: {n}. Say it to the user in one calm sentence after your answer to what they wrote, this turn only; it is no reason to stop working."
            ));
        }
        // Le message système suit le mode de la déclaration : il est réécrit à
        // chaque tour (une tâche fusionnée, un mode changé).
        match session.turns.first_mut() {
            Some(t) if t.role == "system" => *t = crate::llm::Turn::system(&prompt),
            _ => session.turns.insert(0, crate::llm::Turn::system(&prompt)),
        }
        let state_dir = self.chats_root.join(backend_id);
        std::fs::create_dir_all(&state_dir).map_err(|e| format!("{} : {e}", state_dir.display()))?;
        let mut config = json!({
            "name": format!("chat:{backend_id}"),
            "system_prompt": prompt,
            "state_dir": state_dir,
        });
        // A step's turn takes its bound on model calls from the teammate policy (S1, 18 Nov
        // 2026: the default of 12 cut half of the D6 steps).
        if let Some(s) = step {
            config["max_iterations"] = json!(s.max_model_calls());
            // A step's output limit is the teammate's, capped by the model's declared maximum (23 Nov 2026).
            let plafond = self.declared_output_cap(manifest, &tour.prepared);
            config["max_output_tokens"] = json!(plafond.map_or(s.max_output_tokens(), |p| s.max_output_tokens().min(p)));
            if let Some(r) = s.cut_relaunch() {
                config["cut_relaunch"] = json!(r);
            }
            config["step"] = json!({ "task": s.task, "number": s.number });
        }
        let config: ChatConfig = serde_json::from_value(config)
        .map_err(|e| e.to_string())?;
        let bus = tour.bus.clone();
        // Les jetons du tour, sur `tokens` : le flux de l'IDE les relaie.
        let events: EventHandler = {
            let (bus, run, rang) = (bus.clone(), run_id.to_string(), Arc::new(AtomicU64::new(0)));
            let (appel, pense) = (Arc::new(AtomicU64::new(0)), Arc::new(std::sync::atomic::AtomicBool::new(false)));
            let meter = step.map(|s| s.context_meter());
            let progress = step.map(|s| s.progress_handle());
            let ecrit = step.map(|s| s.text_flag());
            // The step's thinking, kept in its turn's file (`keep_thinking.json`), never sent back to the model.
            let kept = step.and_then(|s| s.thinking_keeper());
            Arc::new(move |ev: Value| {
                if let Some((k, number)) = &kept {
                    if ev["event"] == "reasoning" {
                        if let Some(text) = ev["text"].as_str().filter(|t| !t.is_empty()) {
                            k.keep(*number, appel.load(Ordering::SeqCst), text);
                        }
                    }
                }
                if let Some(m) = &meter {
                    super::teammate::record_context(m, &ev);
                }
                // **The progress never stays silent while the model has not answered** (2 December 2026).
                if let Some(p) = &progress {
                    match ev["event"].as_str() {
                        Some("generation_start") => p.waiting_for(ev["model"].as_str().unwrap_or("?")),
                        Some("generation_end") => p.answered(),
                        _ => {}
                    }
                }
                // A token of the reply's text: the step wrote to the user.
                if let Some(e) = &ecrit {
                    if ev["event"] == "token" && ev["text"].as_str().is_some_and(|t| !t.trim().is_empty()) {
                        e.store(true, std::sync::atomic::Ordering::SeqCst);
                    }
                }
                let Some(bus) = &bus else { return };
                // **The model's thinking, relayed beside its words** (24 Nov. 2026): a `reasoning` piece goes on the bus as
                // `Thinking`, never as a word; its first word, or its call's end, closes it with a `ThinkingEnd`.
                let iteration = appel.load(Ordering::SeqCst);
                let fermer = |bus: &crate::events::EventBus| {
                    if pense.swap(false, Ordering::SeqCst) {
                        bus.emit(crate::events::Event::ThinkingEnd { run: run.clone(), iteration });
                    }
                };
                if ev["event"] == "reasoning" {
                    if let Some(text) = ev["text"].as_str().filter(|t| !t.is_empty()) {
                        pense.store(true, Ordering::SeqCst);
                        bus.emit(crate::events::Event::Thinking { run: run.clone(), text: text.to_string(), iteration });
                    }
                    return;
                }
                if ev["event"] == "generation_end" {
                    fermer(bus);
                    appel.fetch_add(1, Ordering::SeqCst);
                }
                if ev["event"] == "token" {
                    fermer(bus);
                    if let Some(text) = ev["text"].as_str() {
                        bus.emit(crate::events::Event::Token {
                            run: run.clone(),
                            node: "chat".to_string(),
                            seq: rang.fetch_add(1, Ordering::SeqCst),
                            text: text.to_string(),
                            count: 1,
                        });
                    }
                }
            })
        };
        // **The single point of the secrets' mask** (lot 5b, agreed with archi): the turn's toolbox, wrapped before
        // anything reads a result — the step's work and its carry-over first.
        let masque = crate::agent::MaskedTools { inner: tour.boite, patterns: std::sync::Arc::new(tour.prepared.manifest.secret_patterns().unwrap_or_default()) };
        let du_pas = step.map(|s| super::teammate::StepTools { inner: &masque, step: s });
        let boite: &(dyn crate::agent::ToolBox + Sync) = match &du_pas {
            Some(p) => p,
            None => &masque,
        };
        // **A step's context policy** (24 Nov 2026), as its table declares (`before_model_call.json`): a too-large tool
        // output set aside at its arrival, then what is sent rewritten by batches; the session keeps each output as
        // the tools gave it.
        let policy = step.map(|_| self.context_policy());
        let light = policy.as_ref().filter(|p| p.needs_light()).map(|p| self.light_model(&tour.prepared, &p.light_model, llm.clone()));
        let offload = step.zip(policy.as_ref()).and_then(|(s, p)| {
            let t = p.tool_output_on()?.clone();
            let dir = s.files.dir.join(&t.folder).join(super::context_rewrite::run_folder(run_id));
            Some(super::context_rewrite::ToolOutputOffload::new(t, self.prompt_texts(), dir, light.clone(), Box::new(move |d: &super::context_rewrite::Said| s.say_context(d))))
        });
        // **No tool output is lost** (2 December 2026): a cut output is kept whole in the task's folder (a step) or the
        // chat's, under a handle `read_result` reads, after a restart too.
        let keep = match step {
            Some(s) => crate::tool_outputs::OutputKeep::new(s.files.dir.join("tool-outputs"), format!("task/{backend_id}")),
            None => crate::tool_outputs::OutputKeep::new(self.chats_root.join("tool-outputs").join(backend_id), format!("chat/{backend_id}")),
        };
        let output_search = tour.output_search.clone();
        #[cfg(feature = "code")]
        let output_search = Some(output_search.unwrap_or_else(|| Arc::new(crate::tool_outputs::HybridOutputSearch::default())));
        let rewriting = step.zip(policy.clone()).filter(|(_, p)| p.rewrites()).map(|(s, p)| super::context_rewrite::RewritingLlm {
            inner: llm.as_ref(),
            rewrite: super::context_rewrite::ContextRewrite::new(p, self.prompt_texts(), light.clone()),
            said: Box::new(move |d: &super::context_rewrite::Said| s.say_context(d)),
        });
        let model: &dyn crate::llm::Llm = match &rewriting {
            Some(r) => r,
            None => llm.as_ref(),
        };
        // The images of the step's news, for its user turn (24 Nov 2026).
        if let Some(s) = step {
            session.pending_images = s.images.iter().filter_map(|p| super::request_images::turn_image(p)).collect();
        }
        let avant = session.turns.len();
        let fait = session.run_with(
            message,
            model,
            boite,
            &config,
            events,
            annule,
            ChatRunOptions {
                bus,
                run_id: Some(run_id.to_string()),
                meter: Some(self.chat_meter.clone()),
                stopped_by: Some(arrete_par.clone()),
                terminal_tools: step.map(|_| super::teammate::Step::terminal_tools()).unwrap_or_default(),
                // Un pas d'équipier rend vite la main à sa boucle, qui attend le
                // fournisseur en le disant dans la boîte.
                retry_budget: Some(if step.is_some() { crate::llm::BUDGET_DES_RECULS_DE_L_EQUIPIER } else { crate::llm::BUDGET_DES_RECULS_DU_CHAT }),
                tool_output_spill: offload.as_ref().map(|o| o as &(dyn crate::agent::ToolOutputSpill + Sync)),
                tool_output_keep: Some(&keep),
                tool_output_search: output_search.as_deref(),
                // A teammate's step: the message is the host's instruction, never a person's (D3b, 30 Nov 2026).
                user_metadata: step.map(|_| serde_json::json!({ "origin": "host_instruction" })),
            },
        );
        let consomme: Vec<Value> = self
            .chat_meter
            .totals_for_run(run_id)
            .into_iter()
            .map(|((slug, unite), n)| json!({ "slug": slug, "unit": unite.as_str(), "amount": n }))
            .collect();
        let arrete = arrete_par.lock().unwrap_or_else(|p| p.into_inner()).clone();
        let du_tour = session.turns.get(avant..).unwrap_or_default();
        let propositions = propositions_du_tour(du_tour);
        let fichiers = fichiers_ecrits_du_tour(du_tour, tour.ecrivent);
        let tache = if dans_une_tache { self.tache_de(manifest) } else { Value::Null };
        // Le journal du run : les tours de ce tour, tels que le modèle les a
        // reçus, la tâche, ce qu'il a écrit et proposé.
        {
            let mut ajouts = serde_json::Map::new();
            ajouts.insert("chat".into(), json!(backend_id));
            // Frontière de fin : le compteur est complet. Le même total scellé
            // se lit avant et après l'écriture du journal, sans sommer à nouveau
            // les événements Consumed (qui peuvent être tronqués).
            let mut usage = serde_json::Map::new();
            for ((_, unite), n) in self.chat_meter.totals_for_run(run_id) {
                let avant = usage.get(unite.as_str()).and_then(Value::as_u64).unwrap_or(0);
                usage.insert(unite.as_str().to_string(), json!(avant + n));
            }
            ajouts.insert("usage_du_chat".into(), Value::Object(usage));
            ajouts.insert("tours".into(), serde_json::to_value(du_tour).unwrap_or(Value::Null));
            ajouts.insert("tache".into(), tache.clone());
            ajouts.insert("fichiers".into(), json!(fichiers));
            ajouts.insert("propositions".into(), json!(propositions));
            if let Some(s) = step {
                ajouts.insert("demande".into(), json!(s.request));
                ajouts.insert("pas".into(), json!(s.number));
                // Par où l'équipier s'est réveillé (bus, fichier de boîte), et
                // les replis de ce pas sur les fichiers.
                if let Some(r) = &s.woke_by {
                    ajouts.insert("reveil".into(), json!(r));
                }
            }
            let repli = tour.repli();
            if !repli.is_empty() {
                ajouts.insert("repli".into(), json!(repli));
            }
            self.journal.ajouter(backend_id, run_id, ajouts);
        }
        let reponse = |text: &str, vide: Option<String>| {
            json!({ "run": run_id, "text": text, "stopped_by": arrete, "consumed": consomme, "propositions": propositions, "tache": tache, "fichiers": fichiers, "spending_notice": spending_notice, "empty_reply": vide })
        };
        match fait {
            Ok(run) => {
                if let Some(e) = self.chats.lock().unwrap_or_else(|p| p.into_inner()).get_mut(backend_id) {
                    e.last_call = run.last_call;
                }
                let mut v = reponse(&run.text, run.empty_reply.clone());
                // **The guard's stop, said to the loop** (29 Nov 2026): the step after it is told which error closed it.
                if let crate::agent::StopReason::RepeatedError { tool, detail } = &run.stop {
                    v["repeated_error"] = json!({ "tool": tool, "detail": detail });
                }
                Ok(v)
            }
            // Un tour arrêté n'est pas une panne : il dit qui l'a arrêté.
            Err(_) if arrete.is_some() => Ok(reponse("", None)),
            Err(e) => Err(e),
        }
    }
}

/// **Ce qu'un tour prend du backend** : le manifeste préparé, le mode des
/// déclarations, son bus s'il est ouvert, la boîte d'outils. Le chat le construit
/// sous le backend ouvert ; le pas d'un équipier, hors de lui (il prend le backend
/// à chaque appel d'outil, `super::teammate_tools::Etanche`).
pub(super) struct Tour<'a> {
    pub prepared: Arc<crate::backend::PreparedBackend>,
    pub mode: ModeDeclarations,
    pub dans_une_tache: bool,
    pub bus: Option<crate::events::EventBus>,
    pub boite: &'a (dyn crate::agent::ToolBox + Sync),
    pub output_search: Option<Arc<dyn crate::tool_outputs::OutputSearch>>,
    pub ecrivent: &'a HashSet<String>,
    /// Les replis du tour, que la boîte étanche note (aucun pour le chat).
    pub repli: Option<&'a Mutex<Vec<String>>>,
}

impl Tour<'_> {
    fn repli(&self) -> Vec<String> {
        self.repli.map(|r| r.lock().unwrap_or_else(|p| p.into_inner()).clone()).unwrap_or_default()
    }
}

/// **Les outils du chat** : ceux du backend et des déclarations, sauf ce que
/// le chat ne fait pas (page 03 du 25 octobre 2026, c7). Hors d'une tâche, un
/// outil qui écrit les fichiers n'est pas proposé au modèle, et un appel par son
/// nom est refusé en disant d'ouvrir une tâche — quel que soit le manifeste
/// (`task_writes` ne vise que l'agent d'un workspace qui le dit). Un outil qui
/// lance des commandes n'est proposé nulle part : coder, ici, c'est lire et
/// éditer.
/// **The gate of a child's views** (page 20-11-2026/01 of rag3weaver-archi): for a tool that reads a
/// `view`, a call outside the child's views is refused, naming the view and the set; a call without
/// one takes the active view. A tool that reads no view passes as it is.
pub(crate) fn juger_la_vue(args: &Value, vues: &[String], active: &str, prend_view: bool) -> Result<Value, String> {
    if !prend_view {
        return Ok(args.clone());
    }
    let mut a = args.clone();
    // The name a call's view gives: the tools' object form `{"layer"|"worktree", "rank"?}` (a worktree by its real path,
    // as the tools name its work layer), or the bare name. A malformed view passes, and the tool refuses it by name.
    let nom = match a.get("view") {
        None | Some(Value::Null) => None,
        Some(Value::String(v)) => Some(v.clone()),
        Some(Value::Object(o)) => match (o.get("layer").and_then(|v| v.as_str()), o.get("worktree").and_then(|v| v.as_str())) {
            (Some(l), None) => Some(l.to_string()),
            (None, Some(p)) => Some(std::fs::canonicalize(p).map(|r| format!("worktree:{}", r.display())).unwrap_or_else(|_| format!("worktree:{p}"))),
            _ => return Ok(a),
        },
        Some(_) => return Ok(a),
    };
    match nom.as_deref() {
        Some(v) if !vues.iter().any(|x| x == v) => Err(format!(
            "the view « {v} » is outside this task's views ({}): use one of them, or ask the parent session to add it",
            vues.join(", ")
        )),
        Some(_) => Ok(a),
        None => {
            if let Some(o) = a.as_object_mut() {
                o.insert("view".into(), Value::String(active.to_string()));
            }
            Ok(a)
        }
    }
}

pub(crate) struct OutilsDuChat<'a> {
    inner: &'a (dyn crate::agent::ToolBox + Sync),
    /// The backend the calls go to: its layers decide where a child's view is routed (`view_route`).
    backend: &'a Backend,
    /// L'empreinte de lecture, le numéro du tour et la racine de travail (les chemins
    /// relatifs s'y joignent), quand la conversation en tient une.
    empreinte: Option<(std::sync::Arc<std::sync::Mutex<super::empreintes::Empreintes>>, usize, Option<PathBuf>)>,
    /// Les outils qui écrivent les fichiers (proposés dans une tâche).
    pub(crate) ecrivent: HashSet<String>,
    /// Ceux qui ne sont pas proposés, et pourquoi.
    retires: HashMap<String, String>,
    /// **Une commande que la porte met en attente** (lot 7 de l'atelier, 9 novembre 2026) :
    /// la ligne donnée, rend le texte à ajouter au résultat et la carte d'accord.
    #[cfg(feature = "code")]
    en_attente: Option<Box<dyn Fn(&str) -> (String, Value) + Send + Sync + 'a>>,
    /// **Une carte d'accord passée sous un appel** : son id, rattaché à la conversation pour
    /// que la décision y relance le tour (la carte d'un chemin ; c7, 9 novembre 2026).
    rattacher: Option<Box<dyn Fn(&str) + Send + Sync + 'a>>,
    /// Opens the code task from a repository's chat (`open_code_task`), with the task's name if the agent gives one.
    ouvrir_la_tache: Option<Box<dyn Fn(Option<&str>) -> Result<Value, String> + Send + Sync + 'a>>,
    /// **An answer whose index is not ready** (its `index`, carried by the turn's `metadata`, and the call's `view`):
    /// the host watches it.
    pas_pret: Option<Box<dyn Fn(&Value, Option<Value>) + Send + Sync + 'a>>,
    /// A child's views and its active one (the sub-agent with views): read at its opening.
    vues: Option<(Vec<String>, String)>,
    /// **The tools imported from other backends** (the manifest's `imports`).
    imported: Option<ImportedTools<'a>>,
}

/// **The tools a backend imports from others** ([`DaemonHost::imported_tools`]): their declarations, and the call that
/// sends one of them to its backend (`None` for a name that is not imported).
pub(crate) struct ImportedTools<'a> {
    defs: Vec<crate::tools::ToolDef>,
    call: Box<dyn Fn(&crate::llm::ToolCall) -> Option<crate::llm::Turn> + Send + Sync + 'a>,
}

impl<'a> OutilsDuChat<'a> {
    /// The tools imported from other backends.
    pub(crate) fn with_imports(mut self, imported: ImportedTools<'a>) -> Self {
        self.imported = Some(imported).filter(|i| !i.defs.is_empty());
        self
    }
}

impl<'a> ImportedTools<'a> {
    /// Compose host capabilities without changing an explicitly imported homonym.
    pub(crate) fn and(self, other: ImportedTools<'a>) -> Self {
        let mut defs=self.defs.clone();
        defs.extend(other.defs.iter().filter(|d|!self.defs.iter().any(|old|old.name==d.name)).cloned());
        Self::new(defs, move |call| if self.defs.iter().any(|d|d.name==call.name){(self.call)(call)}else{(other.call)(call)})
    }
    pub(crate) fn new(defs: Vec<crate::tools::ToolDef>, call: impl Fn(&crate::llm::ToolCall) -> Option<crate::llm::Turn> + Send + Sync + 'a) -> Self {
        Self { defs, call: Box::new(call) }
    }
}

impl<'a> OutilsDuChat<'a> {
    pub(crate) fn de(b: &'a Backend, inner: &'a (dyn crate::agent::ToolBox + Sync), dans_une_tache: bool) -> Self {
        let prepared = b.prepared();
        let mut ecrivent = HashSet::new();
        let mut retires = HashMap::new();
        // Dans une tâche, les commandes passent par la porte déclarée du workspace
        // (lot 2 de la page 07-novembre-2026-everything-declarative/01) ; hors
        // d'une tâche, ou sans porte, le chat n'en lance pas.
        let porte = prepared
            .manifest
            .workspace
            .as_ref()
            .is_some_and(|w| w.commands != crate::backend_code::CommandGate::Off && (dans_une_tache || w.commands_outside_tasks));
        // L'atelier écrit hors des tâches, quand son gabarit le déclare.
        let ecrit_hors_tache = prepared.manifest.workspace.as_ref().is_some_and(|w| w.writes_outside_tasks);
        for (nom, outil) in &prepared.manifest.tools {
            if outil.policy.run_commands && !porte {
                retires.insert(nom.clone(), format!("« {nom} » lance des commandes, et le chat n'en lance pas : il lit et édite le code"));
            } else if outil.policy.write_files {
                ecrivent.insert(nom.clone());
                if !dans_une_tache && !ecrit_hors_tache {
                    retires.insert(
                        nom.clone(),
                        format!(
                            "« {nom} » écrit les fichiers, et le chat n'écrit jamais hors d'une tâche : appelez open_code_task \
                             pour ouvrir une tâche (sa branche, relue puis fusionnée) avec la demande de la personne ; la \
                             conversation continue dans la tâche"
                        ),
                    );
                }
            }
        }
        Self {
            inner, backend: b, ecrivent, retires, empreinte: None, rattacher: None, pas_pret: None, vues: None, imported: None, ouvrir_la_tache: None,
            #[cfg(feature = "code")]
            en_attente: None,
        }
    }

    /// Tenir l'empreinte de lecture de la conversation pendant ce tour (`tour` : son
    /// numéro, à partir de 1).
    pub(crate) fn avec_empreinte(mut self, e: std::sync::Arc<std::sync::Mutex<super::empreintes::Empreintes>>, tour: usize, racine: Option<PathBuf>) -> Self {
        self.empreinte = Some((e, tour, racine));
        self
    }

    /// **Avant un appel** : `replace_lines` et `insert_lines` exigent une lecture récente
    /// des lignes visées ; le refus le dit.
    fn refus_d_empreinte(&self, call: &crate::llm::ToolCall) -> Option<crate::llm::Turn> {
        let (e, tour, racine) = self.empreinte.as_ref()?;
        let args: Value = serde_json::from_str(&call.arguments).unwrap_or(Value::Null);
        let n = |k: &str| args[k].as_u64().map(|x| x as usize);
        let (de, a) = match call.name.as_str() {
            "replace_lines" => (n("from")?, n("to")?),
            // Insérer avant `at` : la ligne d'avant lue (la première, pour une insertion en tête).
            "insert_lines" => {
                let l = n("at")?.saturating_sub(1).max(1);
                (l, l)
            }
            _ => return None,
        };
        let path = args["path"].as_str().unwrap_or_default();
        let chemin = super::empreintes::cle_vraie(racine.as_deref(), path);
        // **Créer un fichier** (ticket d'ED du 13 novembre 2026) : `insert_lines at=1` sur un fichier
        // absent n'a rien à relire ; l'écriture le crée (et refuse s'il est apparu entre-temps).
        if call.name == "insert_lines" && n("at") == Some(1) && !chemin.exists() {
            return None;
        }
        // Le fichier tel qu'il est maintenant : une lecture d'un autre contenu ne compte pas.
        let maintenant = super::empreintes::empreinte_du_fichier(&chemin).map(|(h, _)| h).unwrap_or_default();
        let empreintes = e.lock().unwrap_or_else(|p| p.into_inner());
        if empreintes.couvre(&chemin, de, a, *tour, &maintenant) {
            return None;
        }
        if let Some((d, f, t)) = empreintes.lecture_perimee(&chemin, de, a, *tour, &maintenant) {
            let pourquoi = format!("le fichier a changé depuis ta lecture (lignes {d}-{f} de {path} lues au tour {t}) : relis-le avant d'écrire ; rien n'est écrit");
            return Some(crate::llm::Turn::tool_result(&call.id, &call.name, json!({ "ok": false, "error": pourquoi }).to_string()));
        }
        drop(empreintes);
        let pourquoi = format!(
            "relis d'abord : aucune lecture récente des lignes {de}-{a} de {path} telles qu'elles sont maintenant (read_file dans ce tour ou le précédent ; une écriture du fichier, un changement fait ailleurs ou un redémarrage de l'hôte oublient les lectures)"
        );
        Some(crate::llm::Turn::tool_result(&call.id, &call.name, json!({ "ok": false, "error": pourquoi }).to_string()))
    }

    /// **Après un appel réussi** : une lecture se note, une écriture oublie les lectures
    /// du fichier.
    fn noter_l_empreinte(&self, call: &crate::llm::ToolCall, resultat: &crate::llm::Turn) {
        let Some((e, tour, racine)) = self.empreinte.as_ref() else { return };
        let echec = match serde_json::from_str::<Value>(&resultat.content) {
            Ok(Value::Object(o)) => o.contains_key("error") || o.get("ok") == Some(&json!(false)),
            _ => false,
        };
        if echec {
            return;
        }
        let args: Value = serde_json::from_str(&call.arguments).unwrap_or(Value::Null);
        let path = args["path"].as_str().unwrap_or_default();
        let mut e = e.lock().unwrap_or_else(|p| p.into_inner());
        match call.name.as_str() {
            #[cfg(feature = "code")]
            "read_file" => {
                let de = args["offset"].as_u64().unwrap_or(1).max(1) as usize;
                // The atelier's read_file takes `length`, the code backend's `limit` (18 Nov 2026:
                // a read of 5 lines by `limit` was counted as 200).
                let longueur = args["length"].as_u64().or(args["limit"].as_u64()).map(|l| l as usize).unwrap_or(crate::dataflow::fichier_nodes::LIGNES_MAX);
                let longueur = longueur.clamp(1, crate::dataflow::fichier_nodes::LIGNES_MAX);
                let chemin = super::empreintes::cle_vraie(racine.as_deref(), path);
                // Les lignes rendues, bornées à la fin du fichier, et le fichier tel que lu.
                if let Some((h, total)) = super::empreintes::empreinte_du_fichier(&chemin) {
                    e.noter(chemin, de, (de + longueur - 1).min(total), *tour, h);
                }
            }
            // read_scope dit son fichier et ses bornes : « — <chemin> lignes D-F, ».
            "read_scope" => {
                let texte = serde_json::from_str::<Value>(&resultat.content).ok().and_then(|v| v["result"].as_str().map(str::to_string)).unwrap_or_else(|| resultat.content.clone());
                if let Some(apres) = texte.split(" — ").nth(1) {
                    if let Some((chemin, reste)) = apres.split_once(" lignes ") {
                        let bornes: Vec<usize> = reste.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).take(2).filter_map(|x| x.parse().ok()).collect();
                        if let [de, a] = bornes[..] {
                            // read_scope ne montre que ses 200 premières lignes.
                            let a = a.min(de.saturating_add(LIGNES_MONTREES_PAR_READ_SCOPE - 1));
                            let chemin = super::empreintes::cle_vraie(racine.as_deref(), chemin);
                            if let Some((h, total)) = super::empreintes::empreinte_du_fichier(&chemin) {
                                e.noter(chemin, de, a.min(total), *tour, h);
                            }
                        }
                    }
                }
            }
            nom if self.ecrivent.contains(nom) => e.oublier(&super::empreintes::cle_vraie(racine.as_deref(), path)),
            _ => {}
        }
    }

    /// Hors d'une tâche, une commande mise en attente par la porte se décide sur une carte
    /// d'accord : `demander` la pose (l'hôte) et rend le texte et la carte.
    #[cfg(feature = "code")]
    pub(crate) fn avec_les_commandes_en_attente(mut self, demander: impl Fn(&str) -> (String, Value) + Send + Sync + 'a) -> Self {
        self.en_attente = Some(Box::new(demander));
        self
    }

    /// Watch the index of an answer « not ready » (the IDE's chat; c7's night task, 20 November 2026).
    pub(crate) fn avec_la_veille_de_l_index(mut self, veiller: impl Fn(&Value, Option<Value>) + Send + Sync + 'a) -> Self {
        self.pas_pret = Some(Box::new(veiller));
        self
    }

    /// **A request for code opens the task** (the dry run of 22 Nov 2026): `open_code_task` is offered, and `ouvrir`
    /// opens it.
    #[cfg(feature = "code")]
    pub(crate) fn avec_l_ouverture_de_tache(mut self, ouvrir: impl Fn(Option<&str>) -> Result<Value, String> + Send + Sync + 'a) -> Self {
        self.ouvrir_la_tache = Some(Box::new(ouvrir));
        self
    }

    /// `open_code_task`, when this chat opens tasks: its answer, never the inner toolbox's.
    fn ouvrir_une_tache(&self, call: &crate::llm::ToolCall) -> Option<crate::llm::Turn> {
        let ouvrir = self.ouvrir_la_tache.as_ref().filter(|_| call.name == OPEN_CODE_TASK)?;
        let args: Value = serde_json::from_str(&call.arguments).unwrap_or(Value::Null);
        let rendu = match ouvrir(args["name"].as_str().filter(|n| !n.trim().is_empty())) {
            Ok(v) => v,
            Err(e) => json!({ "ok": false, "error": e }),
        };
        Some(crate::llm::Turn::tool_result(&call.id, &call.name, rendu.to_string()))
    }

    /// Hors d'une tâche, chaque carte d'accord sous un appel se rattache à la conversation.
    #[cfg(feature = "code")]
    pub(crate) fn avec_les_cartes_rattachees(mut self, rattacher: impl Fn(&str) + Send + Sync + 'a) -> Self {
        self.rattacher = Some(Box::new(rattacher));
        self
    }

    fn rattacher_les_cartes(&self, t: &crate::llm::Turn) {
        let (Some(rattacher), Some(Value::Array(cartes))) = (&self.rattacher, &t.ui) else { return };
        for c in cartes.iter().filter(|c| c["kind"] == "accord") {
            if let Some(id) = c["id"].as_str() {
                rattacher(id);
            }
        }
    }

    /// La commande mise en attente : la carte d'accord sous l'appel, et le texte qui dit au
    /// modèle d'attendre la décision.
    #[cfg(feature = "code")]
    fn carte_d_une_commande_en_attente(&self, call: &crate::llm::ToolCall, t: &mut crate::llm::Turn) {
        let Some(demander) = &self.en_attente else { return };
        if !t.content.contains(crate::dataflow::run_nodes::EN_ATTENTE) {
            return;
        }
        let args: Value = serde_json::from_str(&call.arguments).unwrap_or(Value::Null);
        let Some(ligne) = args["command"].as_str() else { return };
        let (texte, carte) = demander(ligne);
        t.content.push_str(&texte);
        match &mut t.ui {
            Some(Value::Array(cartes)) => cartes.push(carte),
            ui => *ui = Some(json!([carte])),
        }
    }
    #[cfg(not(feature = "code"))]
    fn carte_d_une_commande_en_attente(&self, _call: &crate::llm::ToolCall, _t: &mut crate::llm::Turn) {}

    fn appeler(&self, call: &crate::llm::ToolCall, f: impl FnOnce() -> crate::llm::Turn) -> crate::llm::Turn {
        if let Some(r) = self.refus(call).or_else(|| self.refus_d_empreinte(call)) {
            return r;
        }
        let mut t = f();
        self.noter_l_empreinte(call, &t);
        self.carte_d_une_commande_en_attente(call, &mut t);
        self.rattacher_les_cartes(&t);
        if let (Some(veiller), Some(index)) = (&self.pas_pret, t.metadata.as_ref().map(|m| &m["index"]).filter(|i| i["ready"] == json!(false))) {
            // The view the call named (`view`, read by every tool): its index « not ready » is that view's.
            let vue = serde_json::from_str::<Value>(&call.arguments).ok().map(|a| a["view"].clone()).filter(|v| !v.is_null());
            veiller(index, vue);
        }
        t
    }

    fn refus(&self, call: &crate::llm::ToolCall) -> Option<crate::llm::Turn> {
        self.retires
            .get(&call.name)
            .map(|pourquoi| crate::llm::Turn::tool_result(&call.id, &call.name, json!({ "ok": false, "error": pourquoi }).to_string()))
    }
}

impl OutilsDuChat<'_> {
    /// A child's views on the call: refused outside them, the active one when it names none; then routed to the backend
    /// that carries it (`view_route`): a worktree this backend has no layer for is the call's root, not its view.
    fn avec_la_vue(&self, call: &crate::llm::ToolCall) -> Result<(crate::llm::ToolCall, Option<PathBuf>), crate::llm::Turn> {
        let Some((vues, active)) = &self.vues else { return Ok((call.clone(), None)) };
        let prend = self.inner.tool_defs().iter().any(|d| d.name == call.name && d.parameters["properties"].get("view").is_some());
        let args: Value = serde_json::from_str(&call.arguments).unwrap_or(Value::Object(Default::default()));
        match juger_la_vue(&args, vues, active, prend) {
            Ok(a) => {
                let (a, _, racine) = super::view_route::route_the_view(a, None, || self.backend.view_names().unwrap_or_default());
                let mut c = call.clone();
                c.arguments = a.to_string();
                Ok((c, racine))
            }
            Err(e) => Err(crate::llm::Turn::tool_result(&call.id, &call.name, serde_json::json!({ "ok": false, "error": e }).to_string())),
        }
    }

    /// The views of the child this chat works for.
    pub(crate) fn avec_les_vues(mut self, vues: Option<(Vec<String>, String)>) -> Self {
        self.vues = vues;
        self
    }


    /// A call to an imported tool, sent to its backend; `None` for the others.
    fn call_imported(&self, call: &crate::llm::ToolCall) -> Option<crate::llm::Turn> {
        let i = self.imported.as_ref().filter(|i| i.defs.iter().any(|d| d.name == call.name))?;
        if self.inner.tool_defs().iter().any(|d| d.name == call.name) {
            return None;
        }
        (i.call)(call)
    }
}

impl crate::agent::ToolBox for OutilsDuChat<'_> {
    fn call(&self, call: &crate::llm::ToolCall) -> crate::llm::Turn {
        if let Some(t) = self.ouvrir_une_tache(call) {
            return t;
        }
        if let Some(t) = self.call_imported(call) {
            return t;
        }
        match self.avec_la_vue(call) {
            Err(t) => t,
            Ok((c, racine)) => crate::backend::with_view_root(racine, || self.appeler(&c, || self.inner.call(&c))),
        }
    }
    fn call_in(&self, call: &crate::llm::ToolCall, run: &str) -> crate::llm::Turn {
        if let Some(t) = self.ouvrir_une_tache(call) {
            return t;
        }
        if let Some(t) = self.call_imported(call) {
            return t;
        }
        match self.avec_la_vue(call) {
            Err(t) => t,
            Ok((c, racine)) => crate::backend::with_view_root(racine, || self.appeler(&c, || self.inner.call_in(&c, run))),
        }
    }
    fn call_with(&self, call: &crate::llm::ToolCall, run: &str, inv: &crate::agent::ToolInvocation) -> crate::llm::Turn {
        if let Some(t) = self.ouvrir_une_tache(call) {
            return t;
        }
        if let Some(t) = self.call_imported(call) {
            return t;
        }
        match self.avec_la_vue(call) {
            Err(t) => t,
            Ok((c, racine)) => crate::backend::with_view_root(racine, || self.appeler(&c, || self.inner.call_with(&c, run, inv))),
        }
    }
    fn tool_defs(&self) -> Vec<crate::tools::ToolDef> {
        let mut defs: Vec<crate::tools::ToolDef> = self.inner.tool_defs().into_iter().filter(|d| !self.retires.contains_key(&d.name)).collect();
        if let Some(i) = &self.imported {
            let leurs: Vec<crate::tools::ToolDef> = i.defs.iter().filter(|d| !defs.iter().any(|n| n.name == d.name)).cloned().collect();
            defs.extend(leurs);
        }
        if self.ouvrir_la_tache.is_some() {
            defs.push(crate::tools::ToolDef {
                name: OPEN_CODE_TASK.into(),
                description: "Opens a code task on this repository (its own branch and tree, with edit and command tools) \
                              with the person's last message as its request, starts the agent there, and returns where the \
                              conversation goes on (moved_to_task, its link). Call it when the person asks for a change to the \
                              code. `name`: a short task name, optional."
                    .into(),
                parameters: json!({ "type": "object", "properties": { "name": { "type": "string" } }, "additionalProperties": false }),
            });
        }
        defs
    }
    fn is_async(&self, tool: &str) -> bool {
        self.inner.is_async(tool)
    }
}

/// **Les fichiers qu'un tour a écrits** : les `path` des appels à un outil qui
/// écrit, dont le résultat n'est pas un refus, dans l'ordre et sans doublon.
/// **The chat's tools, saying when a call waits** (ticket of 19 November 2026): each call past
/// `notice` puts `Waiting` then `Resumed` on the turn's run, as a teammate's step does
/// ([`super::teammate_tools::say_the_wait`]); the chat has no mailbox, so nothing else is written.
pub(super) struct DitSonAttente<'a> {
    pub inner: &'a (dyn crate::agent::ToolBox + Sync),
    pub notice: std::time::Duration,
    pub bus: crate::events::EventBus,
    pub run: String,
}

impl crate::agent::ToolBox for DitSonAttente<'_> {
    fn call(&self, call: &crate::llm::ToolCall) -> crate::llm::Turn {
        super::teammate_tools::say_the_wait(self.notice, Some(&self.bus), &self.run, &call.name, || {}, || self.inner.call(call))
    }
    fn call_in(&self, call: &crate::llm::ToolCall, run: &str) -> crate::llm::Turn {
        super::teammate_tools::say_the_wait(self.notice, Some(&self.bus), &self.run, &call.name, || {}, || self.inner.call_in(call, run))
    }
    fn call_with(&self, call: &crate::llm::ToolCall, run: &str, inv: &crate::agent::ToolInvocation) -> crate::llm::Turn {
        super::teammate_tools::say_the_wait(self.notice, Some(&self.bus), &self.run, &call.name, || {}, || self.inner.call_with(call, run, inv))
    }
    fn tool_defs(&self) -> Vec<crate::tools::ToolDef> {
        self.inner.tool_defs()
    }
    fn is_async(&self, tool: &str) -> bool {
        self.inner.is_async(tool)
    }
}

/// **The chat's tools, delivering the notes received during the turn** (28 November 2026): each result says first the
/// messages received since the last one, by the loop's texts (`mid_turn.head`, `mid_turn.line`), as a teammate's step
/// says its mailbox ([`super::teammate::Step::deliver`]); the result's `metadata.received_during_turn` keeps them for
/// the thread. A note is taken out of the queue as it is delivered: never twice.
pub(super) struct NotesInTheTurn<'a> {
    pub inner: &'a (dyn crate::agent::ToolBox + Sync),
    pub notes: TurnNotes,
    pub texts: super::prompts::Texts,
}

impl NotesInTheTurn<'_> {
    fn deliver(&self, mut turn: crate::llm::Turn) -> crate::llm::Turn {
        let new: Vec<TurnNote> = std::mem::take(&mut *self.notes.lock().unwrap_or_else(|p| p.into_inner()));
        if new.is_empty() {
            return turn;
        }
        let mut head = format!("{}\n", self.texts.get("mid_turn.head", &[]));
        for n in &new {
            let line = self.texts.get("mid_turn.line", &[("kind", "message"), ("from", "l'utilisateur"), ("text", n.text.as_str()), ("granted", "")]);
            head.push_str(&format!("{line}\n"));
        }
        turn.content = format!("{head}\n{}", turn.content);
        let marked = json!(new);
        match turn.metadata.as_mut() {
            Some(Value::Object(o)) => {
                o.insert("received_during_turn".to_string(), marked);
            }
            Some(other) => {
                let before = other.take();
                turn.metadata = Some(json!({ "result": before, "received_during_turn": marked }));
            }
            None => turn.metadata = Some(json!({ "received_during_turn": marked })),
        }
        turn
    }
}

impl crate::agent::ToolBox for NotesInTheTurn<'_> {
    fn call(&self, call: &crate::llm::ToolCall) -> crate::llm::Turn {
        self.deliver(self.inner.call(call))
    }
    fn call_in(&self, call: &crate::llm::ToolCall, run: &str) -> crate::llm::Turn {
        self.deliver(self.inner.call_in(call, run))
    }
    fn call_with(&self, call: &crate::llm::ToolCall, run: &str, inv: &crate::agent::ToolInvocation) -> crate::llm::Turn {
        self.deliver(self.inner.call_with(call, run, inv))
    }
    fn tool_defs(&self) -> Vec<crate::tools::ToolDef> {
        self.inner.tool_defs()
    }
    fn is_async(&self, tool: &str) -> bool {
        self.inner.is_async(tool)
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn fichiers_ecrits_du_tour(turns: &[crate::llm::Turn], ecrivent: &HashSet<String>) -> Vec<String> {
    let reussi = |id: &str| {
        turns.iter().find(|t| t.role == "tool" && t.tool_call_id.as_deref() == Some(id)).is_some_and(|t| {
            match serde_json::from_str::<Value>(&t.content) {
                Ok(Value::Object(o)) => !o.contains_key("error") && o.get("ok") != Some(&json!(false)),
                _ => true,
            }
        })
    };
    let mut fichiers: Vec<String> = Vec::new();
    for appel in turns.iter().flat_map(|t| t.tool_calls.iter()) {
        if !ecrivent.contains(&appel.name) || !reussi(&appel.id) {
            continue;
        }
        let args: Value = serde_json::from_str(&appel.arguments).unwrap_or(Value::Null);
        if let Some(p) = args["path"].as_str() {
            if !fichiers.iter().any(|f| f == p) {
                fichiers.push(p.to_string());
            }
        }
    }
    fichiers
}

/// **Les propositions qu'un tour a faites**, lues dans ses résultats de
/// `propose`, sous la forme de `PropositionChanged` (id, chemins, acceptée).
/// La réponse du tour les porte : le flux les dit aussi, mais sur
/// `declarations`, relayé à part d'`agent` — une page peut voir le tour fini
/// avant elles.
fn propositions_du_tour(turns: &[crate::llm::Turn]) -> Vec<Value> {
    turns
        .iter()
        .filter(|t| t.role == "tool" && t.tool_name.as_deref() == Some(crate::declare::PROPOSE))
        .filter_map(|t| serde_json::from_str::<Value>(&t.content).ok())
        .filter(|r| r["ok"] == true)
        .map(|r| {
            let p = &r["proposal"];
            json!({
                "id": p["id"],
                "paths": p["fichiers"].as_array().into_iter().flatten().map(|f| f["path"].clone()).collect::<Vec<_>>(),
                "accepted": p["refus"].is_null(),
            })
        })
        .collect()
}

/// Le chemin d'une session sur le disque, pour les témoins.
#[cfg(all(test, feature = "rag3db-native", feature = "code"))]
fn chat_file(root: &std::path::Path, backend_id: &str) -> PathBuf {
    root.join(format!("{backend_id}.json"))
}

/// L'ordre porté par l'identité du run (`<préfixe>-<ms hex>-<compteur>`).
fn ordre_du_run(run: &str) -> (u64, u64) {
    let mut champs = run.split('-').skip(1);
    (champs.next().and_then(|h| u64::from_str_radix(h, 16).ok()).unwrap_or(0), champs.next().and_then(|n| n.parse::<u64>().ok()).unwrap_or(0))
}

/// Le total scellé d'un run ; pour les anciens journaux, ses `Consumed`.
fn unites_consommees(v: &Value) -> serde_json::Map<String, Value> {
    if let Some(u) = v["usage_du_chat"].as_object() {
        return u.clone();
    }
    let mut m = serde_json::Map::new();
    for e in v["evenements"].as_array().into_iter().flatten().filter(|e| e["kind"] == "Consumed") {
        for u in e["units"].as_array().into_iter().flatten() {
            if let (Some(nom), Some(n)) = (u["unit"].as_str(), u["amount"].as_u64()) {
                let avant = m.get(nom).and_then(Value::as_u64).unwrap_or(0);
                m.insert(nom.to_string(), json!(avant + n));
            }
        }
    }
    m
}

/// Une tâche à rôle, si le `RunStarted` du run en porte un : son état est
/// « fini », « échec », ou « inconnu » quand aucune fin ne se lit.
fn tache_a_role(run: &str, v: &Value) -> Option<Value> {
    let debut = v["evenements"].as_array().and_then(|e| e.iter().find(|e| e["kind"] == "RunStarted")).cloned().unwrap_or(Value::Null);
    let role = debut["target"]["role"].as_str()?;
    let fini = v["fin"]["ok"].as_bool().or_else(|| v["evenements"].as_array().and_then(|e| e.iter().rev().find(|e| e["kind"] == "RunFinished")).and_then(|e| e["ok"].as_bool()));
    // L'heure d'un run : son nom porte l'instant de son départ, en
    // millisecondes et en hexadécimal (`graph-<ms>-<n>`).
    let heure = run.split('-').nth(1).and_then(|h| u64::from_str_radix(h, 16).ok());
    Some(json!({
        "role": role,
        "run": run,
        "tool": debut["target"]["tool"],
        "reaction": debut["target"]["reaction"],
        "state": match fini { Some(true) => "fini", Some(false) => "échec", None => "inconnu" },
        "at_ms": heure,
    }))
}

#[cfg(all(test, feature = "rag3db-native", feature = "code"))]
mod tests;

/// **The models of a folder, read living** (Lucie, 24 November 2026): the list of the models is the user's preference,
/// not a declaration of the task's work — read in the folder's manifest at each call, `builtin:` resolved as the host
/// does, so a conversation reopened sees the models declared since.
fn models_of_the_folder(parent_manifest: &Path) -> Result<crate::model_source::Modeles, String> {
    Ok(crate::backend::PreparedBackend::load(parent_manifest)?.manifest.models)
}
