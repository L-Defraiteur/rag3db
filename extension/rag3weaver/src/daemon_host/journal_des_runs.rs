//! **Le journal des runs de l'hôte** (page 04 du 25 octobre 2026, c7) : à la fin
//! de tout run racine (un appel d'outil, une réaction, un tour de chat), l'hôte
//! écrit `runs_root/<backend>/<run>.json.zst` — les événements du bus pour ce run
//! et ses runs enfants, et ce que celui qui l'a lancé y ajoute (les tours d'un
//! chat tels que le modèle les a reçus, la tâche, les propositions). Le juge de
//! session le lit ; le DAG vivant pourra rejouer un run passé.
//!
//! Borné (page 06, Lucie : « par poids plutôt que par nombre ») :
//! - un run garde au plus `max_octets` d'événements (2 Mio ; le milieu tombe, et
//!   le fichier le dit). C'est un plafond, pas une taille : un appel d'outil
//!   ordinaire pèse quelques Kio ;
//! - le journal entier, tous backends confondus, garde au plus `max_total` octets
//!   compressés (5 Gio) et `max_jours` jours (90) : au-delà, les runs les plus
//!   vieux tombent, à la première borne atteinte, et l'hôte le dit ;
//! - un run **épinglé** (`epingle` dans son fichier) ne tombe jamais : la
//!   déclaration d'un outil, un défaut bloquant rangé par le juge, un appel
//!   explicite. Ce sont les runs qu'on veut retrouver longtemps après.
//!
//! Les fichiers sont compressés (zstd) ; le lecteur lit aussi un `.json` d'avant.

use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, SystemTime};

use crate::events::EventBus;

/// Les sujets dont les événements portent un run.
const SUJETS: [&str; 4] = ["agent", "dataflow", "reactions", "catalog"];
/// Le temps laissé aux événements d'un run encore en route sur un autre sujet
/// (chaque sujet a son fil) avant d'écrire son journal.
const GRACE: Duration = Duration::from_millis(250);
/// L'extension d'un journal écrit ; `.json` est celle d'avant la compression.
const EXTENSION: &str = "json.zst";
/// Le niveau de zstd : le défaut de la bibliothèque, rapide à l'écriture.
const NIVEAU_ZSTD: i32 = 3;

#[derive(Default)]
struct RunEnCours {
    backend: String,
    debut: Option<Value>,
    evenements: Vec<Value>,
    ajouts: Map<String, Value>,
}

#[derive(Default)]
struct Etat {
    /// Les runs racines en cours, par id.
    en_cours: HashMap<String, RunEnCours>,
    /// Un run enfant → sa racine.
    racine_de: HashMap<String, String>,
    /// Les runs écrits, par id → leur fichier (pour un ajout tardif).
    ecrits: HashMap<String, PathBuf>,
}

/// Un journal écrit, tel que la borne le compte.
struct Entree {
    octets: u64,
    /// Lu dans le fichier quand il devient candidat à tomber, puis gardé.
    epingle: Option<bool>,
}

/// **L'inventaire des journaux écrits**, par âge : relevé sur le disque à la
/// première écriture, tenu ensuite à chaque écriture et effacement (un relevé à
/// chaque run coûterait un parcours de centaines de milliers de fichiers).
#[derive(Default)]
struct Inventaire {
    par_age: BTreeMap<(SystemTime, PathBuf), Entree>,
    age_de: HashMap<PathBuf, SystemTime>,
    total: u64,
}

impl Inventaire {
    fn relever(racine: &Path) -> Self {
        let mut inv = Inventaire::default();
        let Ok(backends) = std::fs::read_dir(racine) else { return inv };
        for b in backends.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.is_dir()) {
            let Ok(lus) = std::fs::read_dir(&b) else { continue };
            for p in lus.filter_map(Result::ok).map(|e| e.path()).filter(|p| est_un_journal(p)) {
                if let Ok(m) = std::fs::metadata(&p) {
                    inv.noter(p, m.modified().unwrap_or(SystemTime::UNIX_EPOCH), m.len(), None);
                }
            }
        }
        inv
    }

    /// Un journal écrit ou réécrit : son âge reste celui de sa première écriture.
    fn noter(&mut self, p: PathBuf, age: SystemTime, octets: u64, epingle: Option<bool>) {
        let age = *self.age_de.entry(p.clone()).or_insert(age);
        let cle = (age, p);
        // Réécrit sans rien dire de l'épingle : ce qu'on en savait reste.
        let su = self.par_age.get(&cle).and_then(|e| e.epingle);
        let ancien = self.par_age.insert(cle, Entree { octets, epingle: epingle.or(su) });
        self.total = self.total + octets - ancien.map_or(0, |e| e.octets);
    }

    fn oublier(&mut self, p: &Path) {
        if let Some(age) = self.age_de.remove(p) {
            if let Some(e) = self.par_age.remove(&(age, p.to_path_buf())) {
                self.total -= e.octets;
            }
        }
    }
}

fn est_un_journal(p: &Path) -> bool {
    let nom = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    nom.ends_with(".json.zst") || nom.ends_with(".json")
}

/// **Lit un journal**, compressé ou d'avant la compression.
pub fn lire_le_fichier(p: &Path) -> Result<Value, String> {
    let octets = std::fs::read(p).map_err(|e| format!("{} : {e}", p.display()))?;
    let json = if p.extension().is_some_and(|x| x == "zst") {
        zstd::decode_all(octets.as_slice()).map_err(|e| format!("{} : {e}", p.display()))?
    } else {
        octets
    };
    serde_json::from_slice(&json).map_err(|e| format!("{} : {e}", p.display()))
}

/// **The model calls of a conversation, as the provider returned them** (23 Nov 2026: « son texte est quelque part ;
/// on doit en garder trace à la source »): every `LlmCall` of every run of `backend` under `racine`, in the runs'
/// order, one JSON value each — the run, the iteration, the model, the duration, the finish, the tokens, and `raw`
/// (the text, the thinking, the tool calls with their arguments, the first and last chunk's times). What
/// `rag3weaver-backend trace <conversation>` prints, one line each, to set beside what the view showed.
pub fn model_calls(racine: &Path, backend: &str) -> Vec<Value> {
    let dossier = racine.join(backend);
    let mut fichiers: Vec<PathBuf> = std::fs::read_dir(&dossier).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| est_un_journal(p)).collect();
    fichiers.sort();
    let mut out = Vec::new();
    for f in fichiers {
        let Ok(j) = lire_le_fichier(&f) else { continue };
        for e in j["evenements"].as_array().into_iter().flatten().filter(|e| e["kind"] == "LlmCall") {
            let mut v = serde_json::Map::new();
            for k in ["run", "iteration", "model", "ms", "finish", "provider_finish", "prompt_tokens", "completion_tokens", "reasoning_tokens", "tool_calls", "retry_log", "empty", "raw"] {
                v.insert(k.to_string(), e[k].clone());
            }
            out.push(Value::Object(v));
        }
    }
    out
}

/// Écrit un journal compressé ; rend son poids sur le disque.
/// **D'un coup** (16 nov. 2026, la CI `rag3weaver` rouge sur « le run se relit ») : le journal s'écrit dans un
/// temporaire du même dossier, puis prend son nom par un `rename`. Un lecteur qui le liste (`runs_de`) le
/// trouve entier, jamais vide ni tronqué. Le temporaire ne finit ni en `.json` ni en `.json.zst` : ni
/// `runs_de` ni l'inventaire ne le comptent.
fn ecrire_le_fichier(p: &Path, v: &Value) -> std::io::Result<u64> {
    static SUITE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let json = serde_json::to_vec(v).unwrap_or_default();
    let octets = zstd::encode_all(json.as_slice(), NIVEAU_ZSTD)?;
    let nom = p.file_name().and_then(|n| n.to_str()).unwrap_or("run");
    let n = SUITE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let temporaire = p.with_file_name(format!(".{nom}.{}-{n}.tmp", std::process::id()));
    if let Err(e) = std::fs::write(&temporaire, &octets).and_then(|_| std::fs::rename(&temporaire, p)) {
        let _ = std::fs::remove_file(&temporaire);
        return Err(e);
    }
    Ok(octets.len() as u64)
}

/// **Un appel qui déclare un outil** : `declare`, `declare_set` ou `propose`
/// dont un fichier est le graphe d'un outil (`%% tool:`) ou un manifeste qui en
/// nomme (`tools`). Son run est épinglé (la graine §7 veut le retrouver : qui a
/// déclaré l'outil, quand, dans quel contexte).
pub fn declare_un_outil(outil: &str, arguments: &Value) -> bool {
    if !matches!(outil, "declare" | "declare_set" | "propose") {
        return false;
    }
    let un = arguments.get("path").map(|p| json!({ "path": p, "content": arguments["content"] }));
    let fichiers: Vec<Value> = arguments["files"].as_array().cloned().unwrap_or_default().into_iter().chain(un).collect();
    fichiers.iter().any(|f| {
        let (chemin, contenu) = (f["path"].as_str().unwrap_or_default(), f["content"].as_str().unwrap_or_default());
        (chemin.ends_with(".mmd") && contenu.lines().any(|l| l.trim_start().starts_with("%% tool:")))
            || (chemin.ends_with(".json") && serde_json::from_str::<Value>(contenu).is_ok_and(|v| v["tools"].is_object()))
    })
}

pub struct JournalDesRuns {
    /// **The host's data folder was seen** (at the start, or by a write): once seen, its disappearance stops the
    /// writes, a folder not yet made never does.
    donnees_vues: std::sync::atomic::AtomicBool,
    /// Faux : le journal ne suit rien (un hôte de témoin sans racine donnée).
    actif: bool,
    racine: PathBuf,
    /// Le poids de tout le journal, compressé.
    max_total: u64,
    /// L'âge d'un run, en jours.
    max_jours: u64,
    /// Les événements d'un run, non compressés.
    max_octets: usize,
    etat: Mutex<Etat>,
    /// Relevé à la première écriture.
    inventaire: Mutex<Option<Inventaire>>,
    /// **Les écritures d'un fichier de run, une à la fois** (8 novembre 2026) :
    /// l'écriture d'un run et chaque relecture-réécriture (un ajout tardif, un
    /// clic). Sans elle, un ajout entre le moment où `ecrire` note le fichier et
    /// celui où il l'écrit lisait un fichier absent, écrivait ses seuls ajouts,
    /// puis se faisait écraser ; et deux ajouts rapides s'effaçaient l'un l'autre.
    /// Prise avant `etat` et `inventaire`, jamais sous eux.
    ecritures: Mutex<()>,
    /// **Les journaux qui attendent leur grâce** (13 novembre 2026, ticket « le
    /// journal des runs écrit après l'arrêt de son hôte ») : les runs racines finis
    /// dont le fil `journal-ecrire` dort encore, et les poignées de ces fils.
    /// [`Self::vider`] les écrit tout de suite et attend les fils : rien ne
    /// s'écrit plus après l'arrêt de l'hôte.
    en_grace: Mutex<EnGrace>,
    /// Vrai après [`Self::vider`] : un événement qui arrive encore n'écrit plus rien.
    ferme: std::sync::atomic::AtomicBool,
}

#[derive(Default)]
struct EnGrace {
    runs: std::collections::HashSet<String>,
    fils: Vec<std::thread::JoinHandle<()>>,
}

/// `RAG3WEAVER_RUNS_DIR`, sinon `~/.local/share/rag3weaver/runs`.
pub fn racine_par_defaut() -> PathBuf {
    crate::daemon_lifecycle::data_roots().runs
}

fn reglage(nom: &str, defaut: u64) -> u64 {
    std::env::var(nom).ok().and_then(|v| v.parse().ok()).unwrap_or(defaut)
}

impl JournalDesRuns {
    /// The folder that holds the runs' root still exists (the host's data folder): else nothing is written.
    fn donnees_presentes(&self) -> bool {
        let la = self.racine.exists() || self.racine.parent().is_none_or(|p| p.exists());
        if la {
            self.donnees_vues.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        la || !self.donnees_vues.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Le journal sous `racine` ; ses bornes par `RAG3WEAVER_RUNS_MAX_OCTETS`
    /// (tout le journal, compressé, 5 Gio), `RAG3WEAVER_RUNS_MAX_JOURS` (90) et
    /// `RAG3WEAVER_RUN_MAX_OCTETS` (par run, 2 Mio).
    pub fn new(racine: PathBuf) -> Arc<Self> {
        Self::avec_bornes(
            racine,
            reglage("RAG3WEAVER_RUNS_MAX_OCTETS", 5 << 30),
            reglage("RAG3WEAVER_RUNS_MAX_JOURS", 90),
            reglage("RAG3WEAVER_RUN_MAX_OCTETS", 2 << 20).max(4096) as usize,
        )
    }

    /// Les mêmes, bornes données (les témoins).
    pub fn avec_bornes(racine: PathBuf, max_total: u64, max_jours: u64, max_octets: usize) -> Arc<Self> {
        Arc::new(Self {
            donnees_vues: std::sync::atomic::AtomicBool::new(racine.parent().is_some_and(|p| p.exists())),
            actif: true,
            racine,
            max_total,
            max_jours: max_jours.max(1),
            max_octets,
            etat: Mutex::new(Etat::default()),
            inventaire: Mutex::new(None),
            ecritures: Mutex::new(()),
            en_grace: Mutex::new(EnGrace::default()),
            ferme: std::sync::atomic::AtomicBool::new(false),
        })
    }

    /// **Le journal par défaut d'un hôte** : sous `RAG3WEAVER_RUNS_DIR`, sinon
    /// `~/.local/share/rag3weaver/runs`. Sous les témoins de la lib, il ne suit
    /// rien tant qu'on ne lui donne pas de racine (`with_runs_root`, ou la
    /// variable) : un hôte de témoin n'écrit pas dans le dossier de la personne.
    pub fn par_defaut() -> Arc<Self> {
        let mut j = Self::new(racine_par_defaut());
        if cfg!(test) && std::env::var_os("RAG3WEAVER_RUNS_DIR").is_none() {
            Arc::get_mut(&mut j).expect("neuf").actif = false;
        }
        j
    }

    pub fn racine(&self) -> &Path {
        &self.racine
    }

    /// Le fichier d'un run, s'il est écrit (compressé, ou d'avant).
    pub fn fichier(&self, backend: &str, run: &str) -> Option<PathBuf> {
        let dossier = self.racine.join(backend);
        [format!("{run}.{EXTENSION}"), format!("{run}.json")].into_iter().map(|n| dossier.join(n)).find(|p| p.is_file())
    }

    /// Les runs écrits d'un backend, du plus vieux au plus récent.
    pub fn runs_de(&self, backend: &str) -> Vec<String> {
        let mut v: Vec<(SystemTime, String)> = std::fs::read_dir(self.racine.join(backend))
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| est_un_journal(p))
            .filter_map(|p| {
                let nom = p.file_name()?.to_str()?.trim_end_matches(".zst").trim_end_matches(".json").to_string();
                Some((std::fs::metadata(&p).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH), nom))
            })
            .collect();
        v.sort();
        v.into_iter().map(|(_, n)| n).collect()
    }

    /// Le journal d'un run, s'il est écrit et se lit.
    pub fn lire(&self, backend: &str, run: &str) -> Option<Value> {
        lire_le_fichier(&self.fichier(backend, run)?).ok()
    }

    /// A bounded read of the backend's native run events, across the pending/file transfer.
    /// The task projection still checks StepRef and execution parents; sharing a backend is not authority.
    pub(crate) fn thread_events(&self, backend: &str) -> (Vec<Value>, bool) {
        let _writing = self.ecritures.lock().unwrap_or_else(|p| p.into_inner());
        let mut runs: std::collections::BTreeMap<String, Vec<Value>> = self.etat.lock().unwrap_or_else(|p| p.into_inner())
            .en_cours.iter().filter(|(_, r)| r.backend == backend)
            .map(|(id, r)| (id.clone(), r.evenements.clone())).collect();
        let files = self.runs_de(backend);
        let limited = files.len() > 64;
        for id in files.iter().rev().take(64) {
            if !runs.contains_key(id) {
                if let Some(v) = self.lire(backend, id) {
                    runs.insert(id.clone(), v["evenements"].as_array().cloned().unwrap_or_default());
                }
            }
        }
        (runs.into_values().flatten().collect(), limited)
    }

    /// Les ajouts et les bornes d'un run connus avant leur écriture.
    /// Les traces intermédiaires ne sont pas copiées : le résumé reste petit. Le verrou d'écriture ferme la
    /// fenêtre où `ecrire` a retiré un run de `en_cours` sans avoir posé son
    /// fichier. Le lecteur prend cet instantané AVANT de lister les fichiers,
    /// puis déduplique par run : un transfert ne peut ni perdre ni doubler un run.
    pub(super) fn resumes_en_attente(&self, backend: &str) -> Vec<(String, Value)> {
        let _ecriture = self.ecritures.lock().unwrap_or_else(|p| p.into_inner());
        let etat = self.etat.lock().unwrap_or_else(|p| p.into_inner());
        etat.en_cours.iter().filter(|(_, r)| r.backend == backend).map(|(run, r)| {
            let fin = r.evenements.iter().rev().find(|e| e["kind"] == "RunFinished" && e["run"] == run.as_str());
            let mut resume = json!({ "debut": r.debut, "fin": fin, "evenements": r.debut.iter().collect::<Vec<_>>() });
            resume.as_object_mut().expect("objet").extend(r.ajouts.clone());
            (run.clone(), resume)
        }).collect()
    }

    /// **Ce que pèse le journal d'un run** : son JSON, son fichier compressé, et
    /// le taux (les mesures de la page 06).
    pub fn mesurer(&self, backend: &str, run: &str) -> Option<String> {
        let p = self.fichier(backend, run)?;
        let json = serde_json::to_vec(&lire_le_fichier(&p).ok()?).ok()?.len() as f64;
        let disque = std::fs::metadata(&p).ok()?.len() as f64;
        Some(format!("{:.1} Kio en JSON, {:.1} Kio compressé (×{:.1})", json / 1024.0, disque / 1024.0, json / disque.max(1.0)))
    }

    /// Le poids du journal entier, tel que la borne le compte (relevé s'il ne
    /// l'est pas encore).
    pub fn octets(&self) -> u64 {
        let mut inv = self.inventaire.lock().unwrap_or_else(|p| p.into_inner());
        inv.get_or_insert_with(|| Inventaire::relever(&self.racine)).total
    }

    /// **Suit le bus d'un backend** qui vient de s'ouvrir : un fil par sujet, à
    /// lui (pas le runtime des graphes : voir `Flux::relayer`), qui finit avec
    /// le bus ou le journal.
    pub fn suivre(self: &Arc<Self>, backend: &str, bus: &EventBus) {
        if !self.actif {
            return;
        }
        for sujet in SUJETS {
            let mut rx = bus.subscribe(sujet);
            let (journal, backend) = (Arc::downgrade(self), backend.to_string());
            let lance = std::thread::Builder::new().name(format!("journal-{sujet}")).spawn(move || loop {
                let evenement = match rx.recv_blocking() {
                    Ok(e) => e,
                    Err(async_broadcast::RecvError::Overflowed(_)) => continue,
                    Err(async_broadcast::RecvError::Closed) => break,
                };
                let Some(journal) = journal.upgrade() else { break };
                journal.noter(&backend, &evenement);
            });
            if let Err(e) = lance {
                eprintln!("[journal des runs] le fil de « {sujet} » ne part pas : {e}");
            }
        }
    }

    /// Un événement du bus : rangé sous la racine de son run ; la fin d'un run
    /// racine écrit son journal, après la grâce. Un appel d'agent qui déclare un
    /// outil épingle sa racine.
    fn noter(self: &Arc<Self>, backend: &str, e: &crate::events::Event) {
        if self.ferme.load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let Some(run) = e.run().map(str::to_string) else { return };
        let mut json = e.to_json();
        // Receipt time, not an invented model/tool emission time. Kept in the archived event too.
        json["observed_at_ms"] = json!(crate::events::maintenant_ms());
        let mut etat = self.etat.lock().unwrap_or_else(|p| p.into_inner());
        if let crate::events::Event::RunStarted { parent, .. } = e {
            if let Some(p) = parent {
                let racine = etat.racine_de.get(p).cloned().unwrap_or_else(|| p.clone());
                let provisional = etat.racine_de.get(&run).cloned().unwrap_or_else(|| run.clone());
                etat.racine_de.insert(run.clone(), racine.clone());
                // Agent and graph topics have separate readers. A child may have filled the
                // provisional parent before that parent's own RunStarted was received.
                if provisional != racine {
                    for root in etat.racine_de.values_mut() {
                        if *root == provisional { *root = racine.clone(); }
                    }
                    if let Some(mut pending) = etat.en_cours.remove(&provisional) {
                        let parent = etat.en_cours.entry(racine).or_default();
                        if parent.backend.is_empty() { parent.backend = pending.backend; }
                        parent.evenements.append(&mut pending.evenements);
                        for (key, value) in pending.ajouts { parent.ajouts.entry(key).or_insert(value); }
                    }
                }
            } else {
                let r = etat.en_cours.entry(run.clone()).or_default();
                r.backend = backend.to_string();
                r.debut = Some(json.clone());
            }
        }
        let racine = etat.racine_de.get(&run).cloned().unwrap_or_else(|| run.clone());
        // Un événement d'un run déjà écrit, ou d'un run dont le début n'a pas
        // été vu (le journal monté en cours de route) : rangé quand même, sous
        // un run racine neuf s'il le faut.
        let r = etat.en_cours.entry(racine.clone()).or_insert_with(|| RunEnCours { backend: backend.to_string(), ..Default::default() });
        r.evenements.push(json);
        if let crate::events::Event::ToolCallStarted { tool, arguments, .. } = e {
            let arguments = serde_json::from_str::<Value>(arguments).unwrap_or(Value::Null);
            if declare_un_outil(tool, &arguments) {
                r.ajouts.insert("epingle".into(), epingle(&format!("déclaration d'un outil ({tool})")));
            }
        }
        let fini = matches!(e, crate::events::Event::RunFinished { .. }) && run == racine;
        drop(etat);
        if fini {
            let mut grace = self.en_grace.lock().unwrap_or_else(|p| p.into_inner());
            grace.fils.retain(|f| !f.is_finished());
            grace.runs.insert(racine.clone());
            let (journal, du_fil): (Weak<Self>, String) = (Arc::downgrade(self), racine.clone());
            let lance = std::thread::Builder::new().name("journal-ecrire".into()).spawn(move || {
                std::thread::sleep(GRACE);
                if let Some(j) = journal.upgrade() {
                    // Un run déjà écrit par `vider` ne s'écrit pas une seconde fois.
                    let a_ecrire = j.en_grace.lock().unwrap_or_else(|p| p.into_inner()).runs.remove(&du_fil);
                    if a_ecrire {
                        j.ecrire(&du_fil);
                    }
                }
            });
            match lance {
                Ok(fil) => grace.fils.push(fil),
                Err(err) => {
                    // Sans fil, le journal s'écrit tout de suite plutôt que jamais.
                    eprintln!("[journal des runs] le fil d'écriture ne part pas ({err}) : écrit sans grâce");
                    grace.runs.remove(&racine);
                    drop(grace);
                    self.ecrire(&racine);
                }
            }
        }
    }

    /// **Vider le journal à l'arrêt de l'hôte** (13 novembre 2026) : les journaux
    /// qui attendaient leur grâce s'écrivent tout de suite, les fils d'écriture
    /// sont attendus, et un événement qui arrive ensuite n'écrit plus rien. Sans
    /// cela, un run fini juste avant l'arrêt s'écrivait 250 ms après, dans un
    /// dossier peut-être déjà parti (le résidu d'e2e_juge). Idempotent.
    pub fn vider(&self) {
        self.ferme.store(true, std::sync::atomic::Ordering::SeqCst);
        if !self.actif {
            return;
        }
        let (runs, fils) = {
            let mut grace = self.en_grace.lock().unwrap_or_else(|p| p.into_inner());
            (std::mem::take(&mut grace.runs), std::mem::take(&mut grace.fils))
        };
        for run in &runs {
            self.ecrire(run);
        }
        for fil in fils {
            let _ = fil.join();
        }
    }

    /// **Ajoute au journal d'un run** ce que celui qui l'a lancé en sait (les
    /// tours d'un chat, la tâche, les propositions) : gardé jusqu'à l'écriture,
    /// ou fondu dans le fichier s'il est déjà écrit.
    pub fn ajouter(&self, backend: &str, run: &str, ajouts: Map<String, Value>) {
        if !self.actif {
            return;
        }
        let mut etat = self.etat.lock().unwrap_or_else(|p| p.into_inner());
        let ecrit = etat.ecrits.get(run).cloned().or_else(|| self.fichier(backend, run));
        if let Some(fichier) = ecrit {
            drop(etat);
            self.fondre(&fichier, ajouts);
            return;
        }
        let r = etat.en_cours.entry(run.to_string()).or_insert_with(|| RunEnCours { backend: backend.to_string(), ..Default::default() });
        r.ajouts.extend(ajouts);
    }

    /// **Ajoute un élément à une liste du journal d'un run** (les clics d'une
    /// recherche, 8 novembre 2026), sous `ecritures` : deux ajouts rapides ne
    /// s'effacent pas, et un ajout pendant l'écriture du run ne se perd pas.
    /// `garde` lit le run tel qu'on le connaît (ses ajouts s'il est en cours, son
    /// fichier s'il est écrit) et peut refuser. Rend la longueur de la liste. Un
    /// run inconnu, ou un journal éteint, est un refus nommé.
    pub fn append_to_list(
        &self,
        backend: &str,
        run: &str,
        key: &str,
        element: Value,
        garde: impl FnOnce(&Map<String, Value>) -> Result<(), String>,
    ) -> Result<usize, String> {
        if !self.actif {
            return Err("le journal des runs est éteint : rien ne s'y garde".into());
        }
        let pousser = |o: &mut Map<String, Value>, element: Value| -> Result<usize, String> {
            match o.entry(key.to_string()).or_insert_with(|| json!([])) {
                Value::Array(l) => {
                    l.push(element);
                    Ok(l.len())
                }
                _ => Err(format!("« {key} » du run {run} n'est pas une liste")),
            }
        };
        let _une_a_la_fois = self.ecritures.lock().unwrap_or_else(|p| p.into_inner());
        let mut etat = self.etat.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(r) = etat.en_cours.get_mut(run) {
            if r.backend != backend {
                return Err(format!("le run {run} n'est pas un run de {backend}"));
            }
            garde(&r.ajouts)?;
            return pousser(&mut r.ajouts, element);
        }
        let ecrit = etat.ecrits.get(run).cloned().filter(|f| f.starts_with(self.racine.join(backend)));
        drop(etat);
        let fichier = ecrit
            .or_else(|| self.fichier(backend, run))
            .ok_or_else(|| format!("le run {run} de {backend} n'a pas de journal (inconnu, effacé, ou le journal ne le suit pas)"))?;
        let Value::Object(mut o) = lire_le_fichier(&fichier).map_err(|e| format!("le journal du run {run} ne se lit pas : {e}"))? else {
            return Err(format!("le journal du run {run} n'est pas un objet"));
        };
        garde(&o)?;
        let n = pousser(&mut o, element)?;
        self.reecrire(&fichier, &Value::Object(o));
        Ok(n)
    }

    /// **Dépose un run écrit par un autre** (un tour de Claude Code, lot 3 des
    /// hooks, 7 novembre 2026) : le JSON tel qu'il vient, `run`, `backend`,
    /// `debut`, `fin` et `evenements` posés s'ils manquent, écrit compressé sous
    /// `runs_root/<backend>/<run>.json.zst`, compté et élagué comme les autres.
    /// Un run du même nom est réécrit : le dernier mot est le bon. Inactif : un
    /// refus dit.
    pub fn deposer(&self, backend: &str, run: &str, mut v: Value) -> Result<PathBuf, String> {
        if !self.actif {
            return Err("le journal des runs ne suit rien ici (aucune racine)".into());
        }
        let o = v.as_object_mut().ok_or("un objet attendu")?;
        o.insert("run".into(), json!(run));
        o.insert("backend".into(), json!(backend));
        let maintenant = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
        o.entry("debut").or_insert(json!(maintenant));
        o.entry("fin").or_insert(json!({ "kind": "RunFinished", "at": maintenant, "externe": true }));
        o.entry("evenements").or_insert(json!([]));
        let dossier = self.racine.join(backend);
        let fichier = dossier.join(format!("{run}.{EXTENSION}"));
        if !self.donnees_presentes() {
            return Err(format!("{} : les données de l'hôte ont disparu, le run n'est pas écrit", self.racine.display()));
        }
        std::fs::create_dir_all(&dossier).map_err(|e| format!("{} : {e}", dossier.display()))?;
        let octets = ecrire_le_fichier(&fichier, &v).map_err(|e| format!("{} : {e}", fichier.display()))?;
        let mut garde = self.inventaire.lock().unwrap_or_else(|p| p.into_inner());
        let inv = garde.get_or_insert_with(|| Inventaire::relever(&self.racine));
        inv.noter(fichier.clone(), SystemTime::now(), octets, Some(v.get("epingle").is_some()));
        self.elaguer(inv);
        drop(garde);
        self.etat.lock().unwrap_or_else(|p| p.into_inner()).ecrits.insert(run.to_string(), fichier.clone());
        Ok(fichier)
    }

    /// **Épingle un run** : il ne tombera jamais, ni par le poids ni par l'âge.
    /// Écrit ou pas encore : l'épingle suit le run jusqu'à son fichier.
    pub fn epingler(&self, backend: &str, run: &str, raison: &str) {
        let mut a = Map::new();
        a.insert("epingle".into(), epingle(raison));
        self.ajouter(backend, run, a);
    }

    /// Fond des ajouts dans un journal écrit : relu, réécrit compressé (un
    /// `.json` d'avant devient `.json.zst`), son poids et son épingle tenus.
    fn fondre(&self, fichier: &Path, ajouts: Map<String, Value>) {
        let _une_a_la_fois = self.ecritures.lock().unwrap_or_else(|p| p.into_inner());
        let mut v = lire_le_fichier(fichier).unwrap_or_else(|_| json!({}));
        if let Value::Object(o) = &mut v {
            o.extend(ajouts);
        }
        self.reecrire(fichier, &v);
    }

    /// **Réécrit le fichier d'un run** (sous `ecritures`) : compressé, son âge
    /// gardé. L'âge d'un journal est celui de sa première écriture (l'inventaire
    /// le tient ainsi) : un ajout tardif, un clic, ne rajeunit pas un run, ni
    /// dans la borne de l'âge ni dans l'ordre de `runs_de`.
    fn reecrire(&self, fichier: &Path, v: &Value) {
        let age = std::fs::metadata(fichier).and_then(|m| m.modified()).ok();
        let cible = if fichier.extension().is_some_and(|x| x == "zst") { fichier.to_path_buf() } else { fichier.with_extension(EXTENSION) };
        match ecrire_le_fichier(&cible, v) {
            Err(e) => eprintln!("[journal des runs] {} : {e}", cible.display()),
            Ok(octets) => {
                if let Some(age) = age {
                    if let Err(e) = std::fs::File::options().write(true).open(&cible).and_then(|f| f.set_modified(age)) {
                        eprintln!("[journal des runs] {} : son âge ne se garde pas ({e})", cible.display());
                    }
                }
                let mut inv = self.inventaire.lock().unwrap_or_else(|p| p.into_inner());
                let inv = inv.get_or_insert_with(|| Inventaire::relever(&self.racine));
                if cible != fichier {
                    let _ = std::fs::remove_file(fichier);
                    inv.oublier(fichier);
                }
                inv.noter(cible.clone(), age.unwrap_or_else(SystemTime::now), octets, v.get("epingle").map(|_| true));
                if let Some(run) = v["run"].as_str() {
                    self.etat.lock().unwrap_or_else(|p| p.into_inner()).ecrits.insert(run.to_string(), cible);
                }
            }
        }
    }

    /// Écrit le journal d'un run racine, borné et compressé, puis fait tomber
    /// les plus vieux au-delà des bornes, en le disant.
    pub(super) fn ecrire(&self, run: &str) {
        let _une_a_la_fois = self.ecritures.lock().unwrap_or_else(|p| p.into_inner());
        let mut etat = self.etat.lock().unwrap_or_else(|p| p.into_inner());
        let Some(r) = etat.en_cours.remove(run) else { return };
        etat.racine_de.retain(|_, racine| racine != run);
        let dossier = self.racine.join(&r.backend);
        let fichier = dossier.join(format!("{run}.{EXTENSION}"));
        etat.ecrits.insert(run.to_string(), fichier.clone());
        drop(etat);

        let (evenements, tronques) = borner(r.evenements, self.max_octets);
        let fin = evenements.iter().rev().find(|e| e["kind"] == "RunFinished").cloned().unwrap_or(Value::Null);
        let mut v = json!({
            "run": run,
            "backend": r.backend,
            "debut": r.debut,
            "fin": fin,
            "evenements": evenements,
        });
        if tronques > 0 {
            v["evenements_tronques"] = json!(tronques);
        }
        if let Value::Object(o) = &mut v {
            o.extend(r.ajouts);
        }
        // **A host whose data went away never recreates them** (23 Nov 2026): a late run (a reindex after a witness
        // ended) is dropped, not written into a recreated folder.
        if !self.donnees_presentes() {
            return;
        }
        let ecrit = std::fs::create_dir_all(&dossier).and_then(|_| ecrire_le_fichier(&fichier, &v));
        match ecrit {
            Err(e) => eprintln!("[journal des runs] {} : {e}", fichier.display()),
            Ok(octets) => {
                let mut inv = self.inventaire.lock().unwrap_or_else(|p| p.into_inner());
                let inv = inv.get_or_insert_with(|| Inventaire::relever(&self.racine));
                inv.noter(fichier, SystemTime::now(), octets, Some(v.get("epingle").is_some()));
                self.elaguer(inv);
            }
        }
    }

    /// **Les plus vieux runs tombent**, tous backends confondus, tant que le
    /// journal dépasse son poids ou qu'ils dépassent leur âge ; un run épinglé
    /// reste (lu dans son fichier la première fois qu'il serait tombé).
    fn elaguer(&self, inv: &mut Inventaire) {
        let limite_d_age = SystemTime::now().checked_sub(Duration::from_secs(self.max_jours * 86_400)).unwrap_or(SystemTime::UNIX_EPOCH);
        let (mut par_poids, mut par_age, mut octets_tombes) = (0usize, 0usize, 0u64);
        let cles: Vec<(SystemTime, PathBuf)> = inv.par_age.keys().cloned().collect();
        for cle in cles {
            let trop_vieux = cle.0 < limite_d_age;
            if !trop_vieux && inv.total <= self.max_total {
                break;
            }
            let Some(entree) = inv.par_age.get_mut(&cle) else { continue };
            let epingle = *entree.epingle.get_or_insert_with(|| lire_le_fichier(&cle.1).is_ok_and(|v| v.get("epingle").is_some()));
            if epingle {
                continue;
            }
            let octets = entree.octets;
            let _ = std::fs::remove_file(&cle.1);
            inv.oublier(&cle.1);
            self.etat.lock().unwrap_or_else(|e| e.into_inner()).ecrits.retain(|_, f| f != &cle.1);
            octets_tombes += octets;
            if trop_vieux {
                par_age += 1;
            } else {
                par_poids += 1;
            }
        }
        if par_poids + par_age > 0 {
            eprintln!(
                "[journal des runs] {} : {} run(s) tombé(s) ({octets_tombes} octets) — {par_age} au-delà de {} jours (RAG3WEAVER_RUNS_MAX_JOURS), {par_poids} au-delà de {} octets (RAG3WEAVER_RUNS_MAX_OCTETS) ; reste {} octets",
                self.racine.display(),
                par_poids + par_age,
                self.max_jours,
                self.max_total,
                inv.total
            );
        }
        if inv.total > self.max_total {
            eprintln!(
                "[journal des runs] {} : {} octets, au-delà de la borne de {} : il ne reste que des runs épinglés",
                self.racine.display(),
                inv.total,
                self.max_total
            );
        }
    }
}

/// La marque d'un run épinglé : pourquoi, et quand.
fn epingle(raison: &str) -> Value {
    let instant = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    json!({ "raison": raison, "instant": instant })
}

/// Garde la tête et la queue des événements dans `max_octets` ; rend le nombre
/// d'événements du milieu qui sont tombés.
fn borner(evenements: Vec<Value>, max_octets: usize) -> (Vec<Value>, usize) {
    let taille = |e: &Value| e.to_string().len();
    if evenements.iter().map(taille).sum::<usize>() <= max_octets {
        return (evenements, 0);
    }
    let moitie = max_octets / 2;
    let (mut tete, mut pris) = (Vec::new(), 0);
    for e in &evenements {
        if pris + taille(e) > moitie {
            break;
        }
        pris += taille(e);
        tete.push(e.clone());
    }
    let (mut queue, mut pris) = (Vec::new(), 0);
    for e in evenements.iter().rev() {
        if pris + taille(e) > moitie || tete.len() + queue.len() >= evenements.len() {
            break;
        }
        pris += taille(e);
        queue.push(e.clone());
    }
    queue.reverse();
    let tombes = evenements.len() - tete.len() - queue.len();
    tete.push(json!({ "kind": "EvenementsTronques", "count": tombes }));
    tete.extend(queue);
    (tete, tombes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The model calls of a conversation, read back in order** (`rag3weaver-backend trace`): each LlmCall of each run,
    /// with what the provider returned.
    #[test]
    fn the_model_calls_of_a_conversation_are_read_back_with_what_the_provider_returned() {
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("conv");
        std::fs::create_dir_all(&dossier).unwrap();
        for (run, texte) in [("agent-1", "Je regarde."), ("agent-2", "C'est fait.")] {
            let v = serde_json::json!({ "evenements": [
                { "kind": "RunStarted", "run": run },
                { "kind": "LlmCall", "run": run, "iteration": 1, "model": "m", "ms": 12, "finish": "ToolCall", "raw": { "text": texte, "tool_calls": [{ "name": "look", "arguments": "{}" }] } },
            ] });
            ecrire_le_fichier(&dossier.join(format!("{run}.json.zst")), &v).unwrap();
        }
        let appels = model_calls(d.path(), "conv");
        assert_eq!(appels.len(), 2, "{appels:#?}");
        assert_eq!(appels[0]["raw"]["text"], "Je regarde.");
        assert_eq!(appels[0]["raw"]["tool_calls"][0]["name"], "look");
        assert_eq!(appels[1]["run"], "agent-2");
    }

    /// **A host whose data went away never recreates them** (23 Nov 2026: a reindex run of a witness's folder was
    /// written after the witness, and recreated its deleted temporary folder): a run is not written when the folder
    /// that holds the runs' root is gone.
    #[test]
    fn a_run_is_not_written_when_the_hosts_data_went_away() {
        let d = tempfile::tempdir().unwrap();
        let donnees = d.path().join("donnees");
        std::fs::create_dir_all(&donnees).unwrap();
        let racine = donnees.join("runs");
        let journal = JournalDesRuns::new(racine.clone());
        std::fs::remove_dir_all(&donnees).unwrap();
        let _ = journal.deposer("b1", "graph-1", serde_json::json!({ "evenements": [] }));
        assert!(!donnees.exists(), "the host's vanished data folder is not recreated");
    }

    use crate::events::Event;

    fn attendre_le_fichier(j: &JournalDesRuns, backend: &str, run: &str) -> Value {
        let fin = std::time::Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(v) = j.lire(backend, run) {
                return v;
            }
            assert!(std::time::Instant::now() < fin, "le journal de {run} n'est jamais écrit");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn debut(run: &str, parent: Option<&str>, kind: &str) -> Event {
        Event::RunStarted {
            run: run.into(),
            parent: parent.map(str::to_string),
            kind: kind.into(),
            name: "t".into(),
            domain: String::new(),
            scope: None,
            target: None,
            role: None,
            step: None,
        }
    }

    fn fin(run: &str, kind: &str) -> Event {
        Event::RunFinished { run: run.into(), kind: kind.into(), ms: 3, ok: true, cause: None, cancelled_by: None }
    }

    /// **Un run racine laisse son journal**, avec les événements de ses runs
    /// enfants (le graphe d'un outil appelé par l'agent) et ce que son lanceur y
    /// ajoute, avant ou après l'écriture.
    #[test]
    fn a_root_run_leaves_its_journal_with_its_children_and_additions() {
        let d = tempfile::tempdir().unwrap();
        let j = JournalDesRuns::new(d.path().to_path_buf());
        let bus = EventBus::new(64);
        j.suivre("b1", &bus);
        std::thread::sleep(Duration::from_millis(50));
        let mut avant = Map::new();
        avant.insert("tache".into(), json!({ "nom": "salut" }));
        j.ajouter("b1", "a1", avant);
        bus.emit(debut("a1", None, "agent"));
        bus.emit(Event::ToolCallStarted { run: "a1".into(), agent: "chat".into(), call_id: "c1".into(), tool: "read_file".into(), arguments: "{}".into() });
        bus.emit(debut("g1", Some("a1"), "graph"));
        bus.emit(fin("g1", "graph"));
        bus.emit(fin("a1", "agent"));
        let v = attendre_le_fichier(&j, "b1", "a1");
        let genres: Vec<&str> = v["evenements"].as_array().unwrap().iter().filter_map(|e| e["kind"].as_str()).collect();
        assert!(genres.contains(&"ToolCallStarted"), "{genres:?}");
        assert_eq!(genres.iter().filter(|g| **g == "RunStarted").count(), 2, "l'enfant est rangé sous sa racine : {genres:?}");
        assert!(j.fichier("b1", "g1").is_none(), "un run enfant n'a pas de fichier à lui");
        assert_eq!(v["tache"]["nom"], "salut", "l'ajout d'avant l'écriture : {v}");
        assert_eq!(v["fin"]["kind"], "RunFinished");
        let mut apres = Map::new();
        apres.insert("tours".into(), json!([{ "role": "user", "content": "dis salut" }]));
        j.ajouter("b1", "a1", apres);
        let v = attendre_le_fichier(&j, "b1", "a1");
        assert_eq!(v["tours"][0]["content"], "dis salut", "l'ajout d'après l'écriture est fondu : {v}");
    }

    /// Attend qu'une condition tienne : l'élagage suit l'écriture du fichier
    /// neuf, qui est lisible avant lui.
    fn attendre(quoi: &str, condition: impl Fn() -> bool) {
        let fin = std::time::Instant::now() + Duration::from_secs(10);
        while !condition() {
            assert!(std::time::Instant::now() < fin, "{quoi}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Un run, de son début à sa fin, sous la racine `run`.
    fn un_run(bus: &EventBus, run: &str, appels: usize) {
        bus.emit(debut(run, None, "agent"));
        for i in 0..appels {
            bus.emit(Event::ToolCallStarted { run: run.into(), agent: "a".into(), call_id: format!("c{i}"), tool: "read_file".into(), arguments: format!("{{\"path\":\"src/f{i}.rs\"}}") });
        }
        bus.emit(fin(run, "agent"));
    }

    /// **Borné par poids, tous backends confondus ; l'épinglé reste** (page 06,
    /// c7) : trois runs sous une borne minuscule, dont un épinglé ; les deux
    /// autres tombent dans l'ordre, l'épinglé reste, et le compte des octets est
    /// celui des fichiers sur le disque.
    #[test]
    fn the_journal_is_bounded_by_weight_and_a_pinned_run_stays() {
        let d = tempfile::tempdir().unwrap();
        let bus1 = EventBus::new(256);
        let bus2 = EventBus::new(256);
        // La borne : un peu plus que deux runs ; le troisième fait tomber le plus vieux.
        let sonde = JournalDesRuns::avec_bornes(d.path().join("sonde"), u64::MAX, 90, 1 << 20);
        sonde.suivre("b", &bus1);
        std::thread::sleep(Duration::from_millis(50));
        un_run(&bus1, "s", 3);
        attendre_le_fichier(&sonde, "b", "s");
        let un = std::fs::metadata(sonde.fichier("b", "s").unwrap()).unwrap().len();
        drop(sonde);

        let bus1 = EventBus::new(256);
        let j = JournalDesRuns::avec_bornes(d.path().join("runs"), un * 2 + un / 2, 90, 1 << 20);
        j.suivre("b1", &bus1);
        j.suivre("b2", &bus2);
        std::thread::sleep(Duration::from_millis(50));
        j.epingler("b1", "r0", "le témoin");
        un_run(&bus1, "r0", 3);
        attendre_le_fichier(&j, "b1", "r0");
        std::thread::sleep(Duration::from_millis(20));
        un_run(&bus2, "r1", 3);
        attendre_le_fichier(&j, "b2", "r1");
        std::thread::sleep(Duration::from_millis(20));
        un_run(&bus1, "r2", 3);
        attendre_le_fichier(&j, "b1", "r2");
        attendre("le plus vieux non épinglé tombe, sur un autre backend", || j.fichier("b2", "r1").is_none());
        assert!(j.fichier("b1", "r0").is_some(), "l'épinglé reste");
        assert!(j.fichier("b1", "r2").is_some());
        std::thread::sleep(Duration::from_millis(20));
        un_run(&bus2, "r3", 3);
        attendre_le_fichier(&j, "b2", "r3");
        attendre("puis le suivant, dans l'ordre", || j.fichier("b1", "r2").is_none());
        assert!(j.fichier("b1", "r0").is_some() && j.fichier("b2", "r3").is_some());
        assert_eq!(j.lire("b1", "r0").unwrap()["epingle"]["raison"], "le témoin");
        let disque: u64 = ["b1/r0", "b2/r3"].iter().map(|r| std::fs::metadata(d.path().join("runs").join(format!("{r}.json.zst"))).unwrap().len()).sum();
        assert_eq!(j.octets(), disque, "le compte des octets est celui du disque");
        // Relevé à neuf (un hôte relancé) : le même compte.
        let relu = JournalDesRuns::avec_bornes(d.path().join("runs"), u64::MAX, 90, 1 << 20);
        assert_eq!(relu.octets(), disque);
    }

    /// **Borné par l'âge** : un run plus vieux que la borne tombe à la prochaine
    /// écriture, l'épinglé jamais ; un `.json` d'avant la compression se lit,
    /// et un ajout le réécrit compressé.
    #[test]
    fn an_old_run_falls_by_age_and_an_uncompressed_journal_still_reads() {
        let d = tempfile::tempdir().unwrap();
        let racine = d.path().join("runs");
        std::fs::create_dir_all(racine.join("b1")).unwrap();
        let vieux = std::time::SystemTime::now() - Duration::from_secs(3 * 86_400);
        for (run, epingle) in [("vieux", false), ("vieux-epingle", true)] {
            let mut v = json!({ "run": run, "backend": "b1", "evenements": [] });
            if epingle {
                v["epingle"] = json!({ "raison": "le témoin" });
            }
            let p = racine.join("b1").join(format!("{run}.json"));
            std::fs::write(&p, v.to_string()).unwrap();
            std::fs::File::options().write(true).open(&p).unwrap().set_modified(vieux).unwrap();
        }
        let j = JournalDesRuns::avec_bornes(racine.clone(), u64::MAX, 2, 1 << 20);
        assert_eq!(j.lire("b1", "vieux").unwrap()["run"], "vieux", "un .json d'avant se lit");
        let bus = EventBus::new(64);
        j.suivre("b1", &bus);
        std::thread::sleep(Duration::from_millis(50));
        un_run(&bus, "neuf", 1);
        attendre_le_fichier(&j, "b1", "neuf");
        attendre("au-delà de deux jours, il tombe", || j.fichier("b1", "vieux").is_none());
        assert!(j.fichier("b1", "vieux-epingle").is_some(), "l'épinglé jamais");
        let mut a = Map::new();
        a.insert("note".into(), json!(1));
        j.ajouter("b1", "vieux-epingle", a);
        let p = j.fichier("b1", "vieux-epingle").unwrap();
        assert!(p.to_string_lossy().ends_with(".json.zst"), "réécrit compressé : {}", p.display());
        let v = j.lire("b1", "vieux-epingle").unwrap();
        assert_eq!((v["note"].clone(), v["epingle"]["raison"].clone()), (json!(1), json!("le témoin")));
    }

    /// **Une liste d'un run grandit par ajouts, sans en perdre** (les clics d'une
    /// recherche, 8 novembre 2026) : sur un run en cours, gardée jusqu'à son
    /// écriture ; sur un run écrit, fondue sans rajeunir le fichier (son âge reste
    /// celui de sa première écriture) ; vingt ajouts concurrents, tous gardés ; un
    /// run inconnu, un autre backend et un refus de la garde se disent.
    #[test]
    fn a_list_of_a_run_grows_by_appends_without_losing_any() {
        let d = tempfile::tempdir().unwrap();
        let j = JournalDesRuns::avec_bornes(d.path().join("runs"), u64::MAX, 90, 1 << 20);
        let bus = EventBus::new(256);
        j.suivre("b", &bus);
        std::thread::sleep(Duration::from_millis(50));
        bus.emit(debut("r", None, "agent"));
        let fin_attente = std::time::Instant::now() + Duration::from_secs(10);
        while !j.etat.lock().unwrap().en_cours.contains_key("r") {
            assert!(std::time::Instant::now() < fin_attente, "le run r n'est jamais en cours");
            std::thread::sleep(Duration::from_millis(10));
        }
        let ok = |_: &Map<String, Value>| Ok(());
        assert_eq!(j.append_to_list("b", "r", "clics", json!(0), ok), Ok(1), "en cours : gardé jusqu'à l'écriture");
        assert!(j.append_to_list("autre", "r", "clics", json!(0), ok).unwrap_err().contains("pas un run de autre"));
        bus.emit(fin("r", "agent"));
        attendre_le_fichier(&j, "b", "r");

        let fichier = j.fichier("b", "r").unwrap();
        let vieux = std::time::SystemTime::now() - Duration::from_secs(3600);
        std::fs::File::options().write(true).open(&fichier).unwrap().set_modified(vieux).unwrap();
        std::thread::scope(|s| {
            for i in 1..=20 {
                let j = &j;
                s.spawn(move || j.append_to_list("b", "r", "clics", json!(i), |_| Ok(())).unwrap());
            }
        });
        let v = j.lire("b", "r").unwrap();
        let mut vus: Vec<i64> = v["clics"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
        vus.sort();
        assert_eq!(vus, (0..=20).collect::<Vec<_>>(), "aucun ajout perdu : {}", v["clics"]);
        assert_eq!(v["run"], "r", "le reste du journal est là");
        assert_eq!(std::fs::metadata(&fichier).unwrap().modified().unwrap(), vieux, "un ajout ne rajeunit pas le run");

        let refus = j.append_to_list("b", "r", "clics", json!(99), |_| Err("pas ce clic".into()));
        assert_eq!(refus, Err("pas ce clic".to_string()));
        assert_eq!(j.lire("b", "r").unwrap()["clics"].as_array().unwrap().len(), 21, "un refus n'écrit rien");
        assert!(j.append_to_list("b", "inconnu", "clics", json!(1), ok).unwrap_err().contains("inconnu"));
        assert!(j.append_to_list("b", "r", "run", json!(1), ok).unwrap_err().contains("pas une liste"));
    }

    /// Un appel qui déclare un outil : le graphe d'un outil, ou un manifeste qui en nomme.
    #[test]
    fn a_tool_declaration_is_recognised() {
        assert!(declare_un_outil("declare", &json!({ "path": "graphs/t.mmd", "content": "%% tool: t\ngraph LR\n" })));
        assert!(declare_un_outil("declare_set", &json!({ "files": [{ "path": "backend.json", "content": "{\"tools\":{}}" }] })));
        assert!(declare_un_outil("propose", &json!({ "files": [{ "path": "g.mmd", "content": "  %% tool: x" }] })));
        assert!(!declare_un_outil("declare", &json!({ "path": "views/v.html", "content": "%% tool: x" })));
        assert!(!declare_un_outil("read_file", &json!({ "path": "g.mmd", "content": "%% tool: x" })));
    }

    /// **Un run garde au plus `max_octets` d'événements** : le milieu tombe et
    /// le fichier le dit.
    #[test]
    fn a_run_is_capped_in_size() {
        let d = tempfile::tempdir().unwrap();
        let j = JournalDesRuns::avec_bornes(d.path().to_path_buf(), u64::MAX, 90, 8192);
        let bus = EventBus::new(256);
        j.suivre("b1", &bus);
        std::thread::sleep(Duration::from_millis(50));
        bus.emit(debut("gros", None, "agent"));
        for i in 0..200 {
            bus.emit(Event::ToolCallStarted { run: "gros".into(), agent: "a".into(), call_id: format!("c{i}"), tool: "read_file".into(), arguments: "x".repeat(200) });
        }
        bus.emit(fin("gros", "agent"));
        let v = attendre_le_fichier(&j, "b1", "gros");
        assert!(v["evenements_tronques"].as_u64().is_some_and(|n| n > 0), "le fichier dit ce qui est tombé : {}", v["evenements_tronques"]);
        assert!(v.to_string().len() < 8192 * 2, "borné");
        assert_eq!(v["fin"]["kind"], "RunFinished", "la fin est gardée");
    }

    /// **A listed run always reads, even while it is being written** (CI `rag3weaver` red on 15 Nov. 2026,
    /// `a_workshop_write_leaves_a_run_with_its_diff` : « le run se relit »). `runs_de` lists a run as soon as its
    /// file has a journal name ; the file must then be whole, never empty nor cut. A reader lists and rereads while
    /// a writer lays heavy, hardly compressible runs.
    #[test]
    fn a_listed_run_always_reads_while_it_is_written() {
        let d = tempfile::tempdir().unwrap();
        let j = JournalDesRuns::avec_bornes(d.path().join("runs"), 1 << 40, 90, 1 << 26);
        // ~4 MiB of pseudo-random hex per run : zstd leaves it big, and the write takes time.
        let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
        let lourd: String = (0..524_288)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                format!("{:08x}", x as u32)
            })
            .collect();
        let fini = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let lecteur = {
            let (j, fini) = (j.clone(), fini.clone());
            std::thread::spawn(move || {
                // Only the runs not yet seen whole are reread : the reader spins on the newest file.
                let (mut relus, mut manques, mut entiers) = (0usize, Vec::new(), std::collections::HashSet::new());
                while !fini.load(std::sync::atomic::Ordering::SeqCst) {
                    for run in j.runs_de("b") {
                        if entiers.contains(&run) {
                            continue;
                        }
                        match j.lire("b", &run) {
                            Some(_) => {
                                relus += 1;
                                entiers.insert(run);
                            }
                            None => manques.push(run),
                        }
                    }
                }
                (relus, manques)
            })
        };
        for i in 0..60 {
            j.deposer("b", &format!("r{i}"), json!({ "lourd": lourd, "i": i })).unwrap();
        }
        fini.store(true, std::sync::atomic::Ordering::SeqCst);
        let (relus, manques) = lecteur.join().unwrap();
        assert!(relus > 0, "the reader read nothing : the witness proves nothing");
        assert!(
            manques.is_empty(),
            "[check: run-journal-atomic] {} listed runs did not read (seen while being written) : {:?}",
            manques.len(),
            &manques[..manques.len().min(5)]
        );
    }

    #[test]
    fn un_run_venu_de_dehors_se_depose_se_relit_et_se_compte() {
        let d = std::env::temp_dir().join(format!("runs-externes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let j = JournalDesRuns::avec_bornes(d.join("runs"), 1 << 30, 90, 1 << 20);
        let f = j.deposer("claude-code", "s1-p2", json!({ "genre": "claude_code_turn", "tours": [{ "role": "user", "content": "salut" }] })).unwrap();
        assert!(f.to_string_lossy().ends_with("claude-code/s1-p2.json.zst"), "{}", f.display());
        let v = j.lire("claude-code", "s1-p2").unwrap();
        assert_eq!((v["run"].as_str(), v["backend"].as_str(), v["genre"].as_str()), (Some("s1-p2"), Some("claude-code"), Some("claude_code_turn")));
        assert_eq!(v["fin"]["kind"], "RunFinished");
        assert!(v["debut"].as_u64().is_some() && v["evenements"].as_array().is_some());
        assert_eq!(j.runs_de("claude-code"), vec!["s1-p2"]);
        assert!(j.octets() > 0);
        // Réécrit : le dernier mot.
        j.deposer("claude-code", "s1-p2", json!({ "genre": "claude_code_turn", "tours": [] })).unwrap();
        assert_eq!(j.lire("claude-code", "s1-p2").unwrap()["tours"].as_array().unwrap().len(), 0);
        assert!(j.deposer("claude-code", "x", json!("pas un objet")).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}


/// The graph topic may be received after its agent child: the completed task must still own its actions.
#[test]
fn a_late_graph_parent_does_not_leave_its_child_out_of_the_written_task() {
    use crate::events::Event;
    fn start(run: &str,parent: Option<&str>,kind: &str,step: Option<crate::events::StepRef>) -> Event {
        Event::RunStarted{run:run.into(),parent:parent.map(str::to_string),kind:kind.into(),name:run.into(),domain:String::new(),scope:None,target:None,role:None,step}
    }
    let d=tempfile::tempdir().unwrap();let host=super::DaemonHost::new().with_runs_root(d.path().join("runs"));let j=host.journal_des_runs();
    j.noter("b",&start("root",None,"agent",Some(crate::events::StepRef{task:"A".into(),number:1})));
    j.noter("b",&start("child",Some("graph"),"agent",None));
    j.noter("b",&Event::ToolCallStarted{run:"child".into(),agent:"analyste".into(),call_id:"same".into(),tool:"read_file".into(),arguments:"{}".into()});
    j.noter("b",&start("graph",Some("root"),"graph",None));
    j.noter("b",&Event::RunFinished{run:"child".into(),kind:"agent".into(),ms:1,ok:true,cause:None,cancelled_by:None});
    j.noter("b",&Event::RunFinished{run:"graph".into(),kind:"graph".into(),ms:2,ok:true,cause:None,cancelled_by:None});
    let before=j.thread_events("b").0;
    assert!(before.iter().any(|e|e["kind"]=="ToolCallStarted"));
    j.noter("b",&Event::RunFinished{run:"root".into(),kind:"agent".into(),ms:3,ok:true,cause:None,cancelled_by:None});
    j.vider();
    let written=j.lire("b","root").unwrap();
    assert!(written["evenements"].as_array().unwrap().iter().any(|e|e["run"]=="child"&&e["kind"]=="ToolCallStarted"),"the root journal must retain its child's real read despite cross-topic ordering: {written}");
    let after=j.thread_events("b").0;
    assert_eq!(after.iter().filter(|e|e["kind"]=="ToolCallStarted").count(),1);
    let tree=host.run_tree("b","root").unwrap();
    assert_eq!(tree["tree"]["children"][0]["children"][0]["run"],"child","execution tree also follows parents, not reception order: {tree}");
}
