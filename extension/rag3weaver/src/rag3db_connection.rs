//! Native rag3db connection (feature: `rag3db-native`).
//!
//! Provides [`Rag3dbConnection`] that implements [`DbConnection`] by embedding
//! the rag3db C++ engine in-process via the official Rust crate.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use crate::connection::{CypherValue, DbConnection, DbError, QueryParam, QueryResult};

/// In-process rag3db connection.
///
/// Owns both the [`Database`](rag3db::Database) and [`Connection`](rag3db::Connection),
/// embedding the full rag3db engine in the current process.
///
/// The `Database` is stored behind an `Arc` so that additional connections
/// (e.g. a sync connection for BlobStore) can share the same engine instance.
///
/// # Safety
///
/// This struct is self-referential: `conn` borrows from `db`.
/// Fields are declared so that `conn` is dropped before `db` (Rust drops
/// fields in declaration order). The `Database` lives on the heap (`Arc`)
/// so its address is stable.
pub use crate::connection::{SCHEMA_CHANGED_RETRIES, SCHEMA_CHANGED_RETRY};

pub struct Rag3dbConnection {
    // SAFETY: conn borrows from db. Declared first so it drops first.
    conn: rag3db::Connection<'static>,
    db: Arc<rag3db::Database>,
    /// Partagé par toutes les connexions d'une même `Database` : un point de
    /// reprise échoué empoisonne la base, pas une connexion. Declared after
    /// `db`: its last reference falls only once the database destructor has
    /// returned, which is how the writer registry knows the files are at rest.
    reopen: Arc<ReopenState>,
    /// Le tampon retenu à l'ouverture, et sa source ; `None` pour une base
    /// ouverte avec une configuration fournie par l'appelant.
    buffer_pool: Option<BufferPoolChoice>,
    /// Combien de fois l'ouverture en lecture seule a été reprise parce qu'un
    /// point de reprise d'un autre processus l'avait croisée.
    open_retries: u32,
    /// **A test hook** (ticket of 15 November 2026, « recommencer une écriture refusée par un ALTER validé »): the
    /// next n statements are refused as the engine refuses a statement whose table's schema changed after it
    /// started. The engine cannot make that refusal deterministic for a single autocommit statement.
    #[cfg(test)]
    schema_refusals: std::sync::atomic::AtomicUsize,
    /// **An explicit transaction is open** on this connection (`BEGIN TRANSACTION` … `COMMIT`/`ROLLBACK`): a
    /// statement refused for a changed schema is then not started again here; the caller rolls back first.
    explicit_transaction: std::sync::atomic::AtomicBool,
    /// Le dernier refus du moteur sur cette connexion, effacé à chaque
    /// instruction réussie. Une transaction défaite par une instruction ne
    /// répond plus ensuite que « a statement in it failed » : l'erreur rendue
    /// porte alors ce refus d'origine, qu'un repli de l'appelant a pu avaler.
    first_refusal: std::sync::Mutex<Option<String>>,
    /// Le chemin de la base sur disque ; `None` en mémoire.
    path: Option<std::path::PathBuf>,
    /// A reader ([`DbConnection::read_connection`]) : not counted among the writers.
    reader: bool,
}

/// **`RAG3WEAVER_TRACE_CYPHER=1`** : chaque instruction sur la sortie
/// d'erreur avant de partir au moteur, bornée, et ses paramètres par nom et
/// taille. Pour donner au cœur C++ les dernières requêtes avant un plantage.
fn trace_cypher(cypher: &str, params: &[QueryParam]) {
    static ACTIVE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*ACTIVE.get_or_init(|| std::env::var_os("RAG3WEAVER_TRACE_CYPHER").is_some()) {
        return;
    }
    let texte: String = cypher.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(400).collect();
    let tailles: Vec<String> = params
        .iter()
        .map(|p| match &p.value {
            CypherValue::List(l) => format!("{}=liste[{}]", p.name, l.len()),
            _ => p.name.clone(),
        })
        .collect();
    eprintln!("[cypher] {texte}{}", if tailles.is_empty() { String::new() } else { format!(" — {}", tailles.join(", ")) });
}

/// Le refus générique d'une transaction que l'une de ses instructions a
/// défaite (`transaction_context.h` du moteur).
const TRANSACTION_ABORTED: &str = "The transaction was rolled back because a statement in it failed";

/// **Crochet de test** : faire répondre la base exactement comme le moteur
/// après un point de reprise échoué — par le même chemin de reconnaissance.
/// Le crate n'a aucun autre moyen de faire échouer un point de reprise ; la
/// vraie panne est éprouvée par les tests C++ du moteur.
#[doc(hidden)]
#[derive(Clone)]
///
/// **Il ne retient pas la base** : il tient l'état « à rouvrir » par un `Weak`. Le registre des
/// écrivains attend que la base **et** cet état soient tombés avant de rouvrir (une base n'est au
/// repos qu'après son destructeur) ; un crochet gardé par un test au-delà de la fermeture faisait
/// attendre la réouverture 10 s, puis la refusait (`e2e_demon_hote::une_base_a_rouvrir_ne_lache_que_son_backend`,
/// rouge depuis le 13 novembre).
pub struct FailedCheckpointHook(std::sync::Weak<ReopenState>);

impl FailedCheckpointHook {
    /// Servir encore `n` instructions, puis répondre à la suivante par le
    /// refus du moteur. Sur une base déjà fermée, rien.
    pub fn after(&self, n: usize) {
        if let Some(etat) = self.0.upgrade() {
            etat.inject_after.store(n as i64, std::sync::atomic::Ordering::SeqCst);
        }
    }
}

/// **L'état « à rouvrir » d'une base**, partagé par ses connexions.
#[derive(Default)]
struct ReopenState {
    /// Le message du moteur, posé à la première reconnaissance.
    reason: std::sync::Mutex<Option<String>>,
    /// Crochet de test : nombre d'instructions encore servies avant de
    /// répondre comme un point de reprise échoué ; négatif, inactif.
    inject_after: std::sync::atomic::AtomicI64,
    /// **Fermer sans point de reprise** : posé quand le tampon a été plein.
    /// La table peut être fausse en mémoire, et un point de reprise sur elle
    /// enfle sans fin (cœur C++, 5 octobre 2026) ; la réouverture repart du
    /// disque et du journal, et elle est juste.
    close_without_checkpoint: std::sync::atomic::AtomicBool,
    /// **La marque de l'écrivain** (`crate::marque_d_ecrivain`), tenue tant
    /// qu'une connexion de la base vit ; elle tombe avec la dernière.
    marque: std::sync::Mutex<Option<crate::marque_d_ecrivain::Garde>>,
    /// **The writing connections of this database** alive in this process : every
    /// connection but a reader ([`DbConnection::read_connection`]). The shared texts
    /// require one ([`DbConnection::sole_writer`]).
    writers: std::sync::atomic::AtomicUsize,
}

/// **La dernière connexion d'une base au tampon plein la ferme sans point de
/// reprise** : elle défait une transaction restée ouverte, puis coupe le
/// point de reprise de fermeture — directement sur le moteur, l'empoisonnement
/// côté rag3weaver refusant tout le reste.
impl Drop for Rag3dbConnection {
    fn drop(&mut self) {
        if !self.reader {
            self.reopen.writers.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
        }
        if self.reopen.close_without_checkpoint.load(std::sync::atomic::Ordering::SeqCst) && Arc::strong_count(&self.db) == 1 {
            let _ = self.conn.query("ROLLBACK");
            let _ = self.conn.query("CALL force_checkpoint_on_close=false");
        }
    }
}

// rag3db::Connection is already Send+Sync (unsafe impl in the crate).
// Our wrapper inherits these guarantees.
unsafe impl Send for Rag3dbConnection {}
unsafe impl Sync for Rag3dbConnection {}

impl Rag3dbConnection {
    /// Open (or create) a database at the given path.
    pub fn new(path: impl AsRef<Path>) -> Result<Self, DbError> {
        Self::with_manifest_buffer_pool(path, None)
    }

    /// **Ouvrir une base en lecture seule.**
    ///
    /// Le verrou posé est alors *partagé* (`F_RDLCK`) et non exclusif : à la
    /// différence de [`new`](Self::new), **plusieurs processus peuvent ouvrir
    /// la même base ainsi en même temps**. C'est la seule forme de partage que
    /// le moteur offre nativement — aucun d'eux ne peut écrire, et aucun ne
    /// peut l'ouvrir tant qu'un écrivain la tient (un verrou partagé et un
    /// verrou exclusif s'excluent).
    ///
    /// Pour lire *et* écrire à plusieurs, c'est `rag3daemon` :
    /// [`crate::daemon::db`].
    /// **Ce n'est pas une lecture qui échoue, c'est une lecture qui attend.**
    ///
    /// Mesuré par la session voisine le 3 septembre 2026 : sur quatre-vingts
    /// cycles d'ouverture pendant qu'un écrivain travaille, cinq à six sont
    /// refusés — « Couldn't replay shadow pages under read-only mode » — et
    /// tous aboutissent en trois tentatives. Aucun n'est perdu. Le refus dure
    /// le temps que l'écrivain finisse de poser ses pages fantômes.
    ///
    /// Sans reprise, cet instant se présente à l'appelant comme « la base est
    /// inaccessible ». Avec, il se présente comme ce qu'il est : une attente
    /// de quelques millisecondes.
    ///
    /// **On ne filtre pas sur le message.** Il vient du cœur C++, on ne le
    /// contrôle pas, et le jour où il change une reprise qui l'épluche
    /// s'arrêterait sans bruit. Toute erreur d'ouverture est donc retentée dans
    /// un budget court : une vraie panne — chemin absent, base tenue par un
    /// écrivain — échoue de la même façon quelques dizaines de millisecondes
    /// plus tard, et l'erreur **dit** combien de tentatives ont eu lieu.
    pub fn read_only(path: impl AsRef<Path>) -> Result<Self, DbError> {
        Self::read_only_patient(path, Self::PATIENCE_OUVERTURE_MS)
    }

    /// Le budget d'attente par défaut à l'ouverture d'un lecteur.
    ///
    /// Trois tentatives suffisaient dans la mesure ; on laisse de la marge sans
    /// jamais faire passer une vraie panne pour une lenteur.
    pub const PATIENCE_OUVERTURE_MS: u64 = 250;

    /// Combien de fois l'ouverture en lecture seule a été reprise parce qu'un
    /// point de reprise d'un autre processus l'avait croisée (0 d'ordinaire).
    pub fn open_retries(&self) -> u32 {
        self.open_retries
    }

    /// Comme [`read_only`](Self::read_only), avec un budget d'attente choisi.
    ///
    /// Utile à un lecteur qui préfère attendre la fin d'un point de reprise
    /// plutôt que d'échouer — il sait, lui, combien de temps il peut donner.
    pub fn read_only_patient(path: impl AsRef<Path>, budget_ms: u64) -> Result<Self, DbError> {
        let path = path.as_ref();
        crate::dataflow::migrations::physical_index::refuse_normal_storage_path(path)
            .map_err(|e|DbError::ConnectionError(e.to_string()))?;
        let debut = std::time::Instant::now();
        let mut tentatives = 0u32;
        let mut croisees = 0u32;
        let mut attente = std::time::Duration::from_millis(5);
        loop {
            tentatives += 1;
            match Self::with_config(path, Self::default_config().read_only(true)) {
                Ok(mut c) => {
                    c.open_retries = croisees;
                    c.path = Some(path.to_path_buf());
                    return Ok(c);
                }
                // **Un point de reprise d'un autre processus a croisé
                // l'ouverture** (l'un des deux messages, `is_checkpoint_crossing`) :
                // le moteur le refuse par son nom, et une
                // nouvelle ouverture repart de l'état d'après. Repris un
                // nombre borné de fois, hors du budget de temps — sous des
                // points de reprise rapprochés, le budget seul laissait passer
                // un refus sur trente (e2e_prise_atomique, 4 octobre 2026). Le
                // compte est rendu (`open_retries`). La borne est un temps
                // (`crossed_open_budget`, 2 s par défaut) : au-delà, le refus
                // nommé, avec le compte.
                Err(e) if is_checkpoint_crossing(&e.to_string()) => {
                    let borne = crossed_open_budget();
                    if debut.elapsed() >= borne {
                        return Err(DbError::ConnectionError(format!(
                            "{e} — ouverture en lecture seule croisée {croisees} fois en {} ms par des points de \
                             reprise d'un autre processus (borne RAG3WEAVER_READ_ONLY_CROSSED_MS = {} ms)",
                            debut.elapsed().as_millis(),
                            borne.as_millis()
                        )));
                    }
                    croisees += 1;
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
                Err(e) => {
                    let ecoule = debut.elapsed().as_millis() as u64;
                    if ecoule + attente.as_millis() as u64 > budget_ms {
                        // L'erreur porte le compte : sans lui, on ne saurait
                        // pas distinguer « refusé une fois » de « refusé
                        // obstinément », et c'est toute la différence entre une
                        // attente et une panne.
                        return Err(DbError::ConnectionError(format!(
                            "{e} (ouverture en lecture seule refusée sur {tentatives} \
                             tentative(s) en {ecoule} ms)"
                        )));
                    }
                    std::thread::sleep(attente);
                    attente = (attente * 2).min(std::time::Duration::from_millis(40));
                }
            }
        }
    }

    /// Create an in-memory database.
    pub fn in_memory() -> Result<Self, DbError> {
        let db = Arc::new(
            rag3db::Database::in_memory(Self::in_memory_config())
                .map_err(|e| DbError::ConnectionError(e.to_string()))?,
        );
        let mut conn = Self::connect(db, Self::fresh_reopen_state())?;
        conn.buffer_pool = Some(Self::in_memory_choice());
        Ok(conn)
    }

    /// Réservation d'espace d'adressage virtuel d'une base **en mémoire** :
    /// 1 TiB, contre 8 TiB pour une base sur disque.
    ///
    /// kuzu `mmap`e d'un bloc la région `max_db_size` (`MAP_NORESERVE` : de
    /// l'espace d'adressage, pas de la RAM) et y place ses pages à adresses
    /// fixes. 8 TiB par base, c'est raisonnable pour une base sur disque et
    /// une base par processus ; c'est absurde pour une base en mémoire, qui
    /// ne peut pas dépasser la RAM, et ça plafonne le nombre de bases en
    /// mémoire par processus à seize (128 TiB adressables) — `cargo test`
    /// en ouvre vingt-quatre en parallèle et `in_memory()` échouait au hasard
    /// (« Mmap for size 8796093022208 failed », 25 août 2026).
    /// `RAG3DB_MAX_DB_SIZE` prime toujours.
    pub const IN_MEMORY_MAX_DB_SIZE: u64 = 1 << 40;

    fn in_memory_config() -> rag3db::SystemConfig {
        let config = Self::config_with_buffer_pool(Self::in_memory_choice());
        if std::env::var_os("RAG3DB_MAX_DB_SIZE").is_some() {
            return config;
        }
        config.max_db_size(Self::IN_MEMORY_MAX_DB_SIZE)
    }

    /// `SystemConfig::default()`, with the address-space knob overridable
    /// from the environment for tooling that constrains it, and the buffer
    /// pool chosen by [`buffer_pool_choice`]:
    ///
    /// - `RAG3DB_MAX_DB_SIZE` (bytes) — the virtual region kuzu reserves up
    ///   front. The stock reservation is 8 TiB, which valgrind refuses
    ///   (`Mmap for size 8796093022208 failed`).
    fn default_config() -> rag3db::SystemConfig {
        Self::config_with_buffer_pool(buffer_pool_choice(None))
    }

    fn in_memory_choice() -> BufferPoolChoice {
        // La règle du tampon ne vaut que sur disque : une base en mémoire vit
        // entière dans son tampon, 8 Gio la borneraient.
        match buffer_pool_choice(None) {
            BufferPoolChoice { source: BufferPoolSource::Rule, .. } => {
                BufferPoolChoice { bytes: None, source: BufferPoolSource::EngineDefault }
            }
            autre => autre,
        }
    }

    fn config_with_buffer_pool(choice: BufferPoolChoice) -> rag3db::SystemConfig {
        let mut config = rag3db::SystemConfig::default().max_num_threads(db_threads());
        if let Some(v) = std::env::var("RAG3DB_MAX_DB_SIZE").ok().and_then(|s| s.parse::<u64>().ok()) {
            config = config.max_db_size(v);
        }
        // Sans `RAG3DB_MAX_DB_SIZE`, le défaut du moteur : depuis 4f9274a38, une
        // base réserve son adressage par tranches de 16 Gio qui grandissent
        // avec elle, et un processus en ouvre des milliers. (Le contournement
        // des témoins — 1 Tio par base sous `cfg!(test)`, bc2cb48e7 — est
        // retiré ; une lib plus ancienne est refusée par les planchers du
        // magasin, `scripts/planchers-de-la-lib`.)
        if let Some(v) = choice.bytes {
            config = config.buffer_pool_size(v);
        }
        config
    }

    /// Open a database on disk with the buffer pool a manifest asks for
    /// (`bufferPool`, bytes), under the precedence of [`buffer_pool_choice`].
    pub fn with_manifest_buffer_pool(path: impl AsRef<Path>, manifest: Option<u64>) -> Result<Self, DbError> {
        let choix = buffer_pool_choice(manifest);
        let mut conn = Self::open_for_writing(path.as_ref(), Self::config_with_buffer_pool(choix))?;
        conn.buffer_pool = Some(choix);
        conn.path = Some(path.as_ref().to_path_buf());
        Ok(conn)
    }

    /// **Ouvrir une base en écriture, une instance à la fois dans ce
    /// processus.** Deux instances en écriture du même fichier écrivent l'une
    /// sur les pages de l'autre (la corruption d'e2e_code, 4 octobre 2026) ;
    /// le moteur refuse désormais la seconde (« is already open for writing
    /// in this process »). Une réouverture rapide arrive pourtant souvent
    /// quand la précédente meurt encore — son dernier `Arc` tombe sur un fil
    /// de fond (acteurs lucivy), et le moteur ne lève sa marque qu'à la fin
    /// de son destructeur. On attend donc, au plus [`REOPEN_WAIT`], que
    /// l'instance précédente soit morte et que le moteur l'accepte ; au-delà,
    /// une erreur nommée dit combien de références la retiennent encore.
    fn open_for_writing(path: &Path, config: rag3db::SystemConfig) -> Result<Self, DbError> {
        crate::dataflow::migrations::physical_index::refuse_normal_storage_path(path)
            .map_err(|e|DbError::ConnectionError(e.to_string()))?;
        Self::open_registered_writer(path, config, true)
    }

    /// The single writer instance per file and per process, and the wait for
    /// the previous one to die. Shared by the ordinary open and by the owned
    /// physical index: a writer that skipped this registry was refused on
    /// reopen while its last `Arc` still died on a lucivy actor thread, and
    /// that late death wrote the base after the caller thought it closed
    /// (ticket of 13 November 2026, the physical connector red in the full lib).
    ///
    /// `writer_mark`: the ordinary open also posts the `<base>.ecrivain` mark;
    /// the owned physical root holds only its own files, so it does not.
    fn open_registered_writer(path: &Path, config: rag3db::SystemConfig, writer_mark: bool) -> Result<Self, DbError> {
        let cle = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        let debut = std::time::Instant::now();
        loop {
            let tenues = live_writer_references(&cle);
            let reste = REOPEN_WAIT.saturating_sub(debut.elapsed());
            if tenues == 0 {
                crate::build_check::check_loaded().map_err(DbError::ConnectionError)?;
                match rag3db::Database::new(path, config.clone()) {
                    Ok(db) => {
                        let db = Arc::new(db);
                        let reopen = Self::fresh_reopen_state();
                        OPEN_FOR_WRITING
                            .lock()
                            .unwrap_or_else(|p| p.into_inner())
                            .insert(cle, RegisteredWriter { database: Arc::downgrade(&db), state: Arc::downgrade(&reopen) });
                        // La marque de l'écrivain, à côté de la base : un client
                        // ou un hôte qui la lit sait qui la tient.
                        if writer_mark {
                            if let Ok(mut m) = reopen.marque.lock() {
                                *m = crate::marque_d_ecrivain::poser(path);
                            }
                        }
                        return Self::connect(db, reopen);
                    }
                    Err(e) if e.to_string().contains(ALREADY_OPEN_FOR_WRITING) && !reste.is_zero() => {}
                    // Le verrou de fichier tenu par un autre processus : la marque dit
                    // qui (7 novembre 2026 — un second écrivain lancé à la main recevait
                    // le refus du moteur sans savoir qui tient la base).
                    Err(e) => {
                        let mut texte = e.to_string();
                        if let Some(qui) = crate::marque_d_ecrivain::qui_tient(path) {
                            texte.push_str(&format!(" — {qui}"));
                        }
                        return Err(DbError::ConnectionError(texte));
                    }
                }
            } else if reste.is_zero() {
                return Err(DbError::ConnectionError(format!(
                    "{} {ALREADY_OPEN_FOR_WRITING} — {tenues} référence(s) à l'instance précédente tenue(s) après {:?} : \
                     un catalogue, un index plein texte ou une tâche de fond la retient encore",
                    path.display(),
                    REOPEN_WAIT
                )));
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    /// Open a database with a custom [`SystemConfig`](rag3db::SystemConfig).
    pub fn with_config(path: impl AsRef<Path>, config: rag3db::SystemConfig) -> Result<Self, DbError> {
        crate::dataflow::migrations::physical_index::refuse_normal_storage_path(path.as_ref())
            .map_err(|e|DbError::ConnectionError(e.to_string()))?;
        Self::open_explicit_config(path.as_ref(),config)
    }

    pub(crate) fn with_owned_physical_buffer_pool(
        path: impl AsRef<Path>, readonly:bool,
        permit:&crate::dataflow::migrations::physical_index::PhysicalRootPermit,
    )->Result<Self,DbError> {
        permit.validate_path(path.as_ref()).map_err(|e|DbError::ConnectionError(e.to_string()))?;
        let choice = buffer_pool_choice(None);
        let config = Self::config_with_buffer_pool(choice).read_only(readonly);
        let mut connection = if readonly {
            Self::open_explicit_config(path.as_ref(), config)?
        } else {
            let mut c = Self::open_registered_writer(path.as_ref(), config, false)?;
            c.path = Some(path.as_ref().to_path_buf());
            c
        };
        connection.buffer_pool = Some(choice);
        Ok(connection)
    }

    fn open_explicit_config(path:&Path,config:rag3db::SystemConfig)->Result<Self,DbError> {
        crate::build_check::check_loaded().map_err(DbError::ConnectionError)?;
        let db = Arc::new(
            rag3db::Database::new(path, config)
                .map_err(|e| DbError::ConnectionError(e.to_string()))?,
        );
        let mut conn = Self::connect(db, Self::fresh_reopen_state())?;
        conn.path = Some(path.to_path_buf());
        Ok(conn)
    }

    fn fresh_reopen_state() -> Arc<ReopenState> {
        let state = ReopenState::default();
        state.inject_after.store(-1, std::sync::atomic::Ordering::SeqCst);
        Arc::new(state)
    }

    fn connect(db: Arc<rag3db::Database>, reopen: Arc<ReopenState>) -> Result<Self, DbError> {
        // SAFETY: db is heap-allocated (Arc), address is stable.
        // conn is declared before db in the struct, so it drops first.
        // We never expose the inner Database or Connection separately.
        let db_ptr = &*db as *const rag3db::Database;
        let conn = unsafe {
            let db_ref = &*db_ptr;
            let mut conn = rag3db::Connection::new(db_ref)
                .map_err(|e| DbError::ConnectionError(e.to_string()))?;
            // Réglage de mesure (`RAG3WEAVER_EXEC_THREADS`) : les fils d'une
            // exécution, au lieu du défaut du moteur (tous les cœurs).
            if let Some(n) = std::env::var("RAG3WEAVER_EXEC_THREADS").ok().and_then(|v| v.parse::<u64>().ok()) {
                conn.set_max_num_threads_for_exec(n);
            }
            std::mem::transmute::<rag3db::Connection<'_>, rag3db::Connection<'static>>(conn)
        };
        reopen.writers.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(Self {
            conn,
            db,
            reopen,
            buffer_pool: None,
            open_retries: 0,
            first_refusal: std::sync::Mutex::new(None),
            path: None,
            #[cfg(test)]
            schema_refusals: Default::default(),
            explicit_transaction: Default::default(),
            reader: false,
        })
    }

    /// Create a second connection on the same Database, for sync BlobStore operations.
    /// The returned connection shares the same Database instance (same tables, same catalog).
    pub fn create_sync_connection(&self) -> Result<Arc<dyn crate::connection::SyncDbConnection>, DbError> {
        let mut conn = Self::connect(self.db.clone(), self.reopen.clone())?;
        conn.buffer_pool = self.buffer_pool;
        conn.path = self.path.clone();
        Ok(Arc::new(conn))
    }

    /// **Le seul point où une erreur du moteur entre dans le crate.** Le refus
    /// après un point de reprise échoué y est reconnu par son nom
    /// ([`REOPEN_AFTER_FAILED_CHECKPOINT`](crate::connection::REOPEN_AFTER_FAILED_CHECKPOINT))
    /// et empoisonne la base : toutes ses connexions refusent ensuite tout,
    /// sans plus rien envoyer au moteur.
    fn engine_error(&self, e: impl std::fmt::Display) -> DbError {
        let message = e.to_string();
        if message.contains(crate::connection::REOPEN_AFTER_FAILED_CHECKPOINT) {
            let mut reason = self.reopen.reason.lock().unwrap_or_else(|p| p.into_inner());
            reason.get_or_insert_with(|| message.clone());
            return DbError::MustReopen(message);
        }
        // **Le tampon plein empoisonne aussi la base** : après ce refus, la
        // table peut être fausse en mémoire ; plus rien ne s'y écrit. Le
        // message dit la cause et le réglage — sans lui, la reprise
        // retomberait au même endroit.
        if message.contains(crate::connection::BUFFER_POOL_FULL) {
            self.fermer_sans_point_de_reprise();
            let tampon = self
                .buffer_pool
                .map(crate::connection::describe_buffer_pool)
                .unwrap_or_else(|| "tampon fourni par l'appelant".to_string());
            let raison = format!(
                "{message} — le tampon du moteur est plein ({tampon}) : la base doit être rouverte, avec un tampon \
                 plus grand (RAG3DB_BUFFER_POOL_SIZE en octets, ou buffer_pool au manifeste ; règle par défaut : \
                 la moitié de la mémoire vive, au plus 8 Gio), ou en indexant moins à la fois"
            );
            let mut reason = self.reopen.reason.lock().unwrap_or_else(|p| p.into_inner());
            reason.get_or_insert_with(|| raison.clone());
            return DbError::MustReopen(raison);
        }
        let mut premier = self.first_refusal.lock().unwrap_or_else(|p| p.into_inner());
        if message.contains(TRANSACTION_ABORTED) {
            if let Some(origine) = premier.as_deref() {
                return DbError::QueryError(format!("{message} — l'instruction qui l'a défaite : {origine}"));
            }
            return DbError::QueryError(message);
        }
        *premier = Some(message.clone());
        DbError::QueryError(message)
    }

    /// Posé une fois, pour la base : hors transaction, le moteur accepte le
    /// réglage tout de suite ; dans une transaction défaite, la dernière
    /// connexion le refait après un ROLLBACK (`Drop`).
    fn fermer_sans_point_de_reprise(&self) {
        self.reopen.close_without_checkpoint.store(true, std::sync::atomic::Ordering::SeqCst);
        let _ = self.conn.query("CALL force_checkpoint_on_close=false");
    }

    /// Une instruction a réussi : le refus retenu ne concerne plus la suite.
    fn engine_succeeded(&self) {
        let mut premier = self.first_refusal.lock().unwrap_or_else(|p| p.into_inner());
        if premier.is_some() {
            *premier = None;
        }
    }

    /// Refuser d'emblée sur une base empoisonnée ; servir le crochet de test.
    ///
    /// **Son coût, avant chaque instruction** : un verrou de `Mutex` jamais
    /// disputé (la raison, posée une fois) et une lecture d'atomique — des
    /// dizaines de nanosecondes, contre des microsecondes au moins pour la
    /// moindre requête. Une ingestion lente se cherche ailleurs.
    fn before_engine(&self) -> Result<(), DbError> {
        self.before_engine_for("")
    }

    /// `ROLLBACK` passe même sur une base empoisonnée : défaire ne peut rien
    /// fausser, et une transaction ouverte sur un refus doit se fermer.
    fn before_engine_for(&self, cypher: &str) -> Result<(), DbError> {
        if let Some(reason) = self.must_reopen() {
            if cypher.trim().eq_ignore_ascii_case("ROLLBACK") {
                return Ok(());
            }
            return Err(DbError::MustReopen(reason));
        }
        use std::sync::atomic::Ordering;
        if self.reopen.inject_after.load(Ordering::SeqCst) >= 0
            && self.reopen.inject_after.fetch_sub(1, Ordering::SeqCst) == 0
        {
            return Err(self.engine_error(format!(
                "Runtime exception: {} before it is used again (injecté par le crochet de test)",
                crate::connection::REOPEN_AFTER_FAILED_CHECKPOINT
            )));
        }
        Ok(())
    }

    /// **Crochet de test**, gardé avant de confier la connexion à un
    /// catalogue : voir [`FailedCheckpointHook`].
    #[doc(hidden)]
    pub fn failed_checkpoint_hook(&self) -> FailedCheckpointHook {
        FailedCheckpointHook(Arc::downgrade(&self.reopen))
    }

    /// **A statement refused for a changed schema, started again** (ticket of 15 November 2026, grain (ii), confirmed
    /// by the core on 19 November): outside an explicit transaction, the refused statement was rolled back whole and
    /// left nothing, and the same statement, bound again on the new schema, goes through. At most
    /// [`SCHEMA_CHANGED_RETRIES`] times; past that, or inside an explicit transaction, the error goes up.
    fn started_again_on_a_changed_schema(&self, cypher: &str, run: impl Fn() -> Result<QueryResult, DbError>) -> Result<QueryResult, DbError> {
        use std::sync::atomic::Ordering::SeqCst;
        let mut retries = 0;
        loop {
            #[cfg(test)]
            let r = self.injected_schema_refusal().and_then(|()| run());
            #[cfg(not(test))]
            let r = run();
            let word = cypher.trim_start().split_whitespace().next().unwrap_or("").to_ascii_uppercase();
            match r {
                Err(e) if e.to_string().contains(SCHEMA_CHANGED_RETRY) && !self.explicit_transaction.load(SeqCst) => {
                    if retries == SCHEMA_CHANGED_RETRIES {
                        return Err(DbError::QueryError(format!("{e} — started again {retries} times, refused each time")));
                    }
                    retries += 1;
                }
                r => {
                    match word.as_str() {
                        "BEGIN" if r.is_ok() => self.explicit_transaction.store(true, SeqCst),
                        "COMMIT" | "ROLLBACK" => self.explicit_transaction.store(false, SeqCst),
                        _ => {}
                    }
                    return r;
                }
            }
        }
    }

    /// Arms the test hook: the next `n` statements are refused for a changed schema.
    #[cfg(test)]
    pub(crate) fn refuse_next_for_a_changed_schema(&self, n: usize) {
        self.schema_refusals.store(n, std::sync::atomic::Ordering::SeqCst);
    }

    #[cfg(test)]
    fn injected_schema_refusal(&self) -> Result<(), DbError> {
        use std::sync::atomic::Ordering::SeqCst;
        if self.schema_refusals.fetch_update(SeqCst, SeqCst, |n| n.checked_sub(1)).is_ok() {
            return Err(DbError::QueryError(
                "Transaction manager exception: Schema changed, retry: the schema of table Fixture changed after this transaction started".into(),
            ));
        }
        Ok(())
    }

    /// Execute a raw Cypher query (sync, used internally).
    fn query_sync(&self, cypher: &str) -> Result<QueryResult, DbError> {
        self.before_engine_for(cypher)?;
        trace_cypher(cypher, &[]);
        let mut result = self
            .conn
            .query(cypher)
            .map_err(|e| self.engine_error(e))?;
        self.engine_succeeded();

        let columns = noms_de_colonnes(result.get_column_names());
        let mut rows = Vec::new();
        for row in &mut result {
            rows.push(row.into_iter().map(rag3db_value_to_cypher).collect());
        }

        Ok(QueryResult { columns, rows })
    }

    /// Execute a parameterized Cypher query (sync, used internally).
    fn query_with_params_sync(
        &self,
        cypher: &str,
        params: &[QueryParam],
    ) -> Result<QueryResult, DbError> {
        self.before_engine()?;
        trace_cypher(cypher, params);
        let releve = phases::actif();
        let t0 = releve.then(std::time::Instant::now);
        let mut stmt = self
            .conn
            .prepare(cypher)
            .map_err(|e| self.engine_error(e))?;
        let t1 = releve.then(std::time::Instant::now);

        for p in params { p.value.validate_parameter_types().map_err(DbError::TypeError)?; }

        let rag3db_params: Vec<(&str, rag3db::Value)> = params
            .iter()
            .map(|p| (p.name.as_str(), cypher_to_rag3db_value(&p.value)))
            .collect();
        let t2 = releve.then(std::time::Instant::now);

        let mut result = self
            .conn
            .execute(&mut stmt, rag3db_params)
            .map_err(|e| self.engine_error(e))?;
        self.engine_succeeded();
        let t3 = releve.then(std::time::Instant::now);

        let columns = noms_de_colonnes(result.get_column_names());
        let mut rows = Vec::new();
        for row in &mut result {
            rows.push(row.into_iter().map(rag3db_value_to_cypher).collect());
        }
        if let (Some(t0), Some(t1), Some(t2), Some(t3)) = (t0, t1, t2, t3) {
            phases::noter(t1 - t0, t2 - t1, t3 - t2, t3.elapsed(), result.get_compiling_time(), result.get_execution_time());
            phases::noter_texte(cypher, t0.elapsed(), rows.len());
        }

        Ok(QueryResult { columns, rows })
    }
}

/// **Les noms de colonnes sans accents graves.** Le moteur nomme une colonne
/// sans alias par le texte de son expression : `RETURN n.\`title\`` rend la
/// colonne « n.\`title\` ». Depuis que le dialecte cite tout nom du schéma
/// ([`crate::dialect::SchemaDialect::quote`]), les lecteurs par nom (`n.title`,
/// `row_to_map`, `code_tools::col`) recevraient la forme citée. Un identifiant
/// validé ne contient jamais d'accent grave : les retirer rend exactement le
/// nom d'avant.
fn noms_de_colonnes(colonnes: Vec<String>) -> Vec<String> {
    colonnes.into_iter().map(|c| if c.contains('`') { c.replace('`', "") } else { c }).collect()
}

impl DbConnection for Rag3dbConnection {
    fn read_connection(&self, threads: u64) -> Option<Arc<dyn DbConnection>> {
        // La même base, une connexion à elle : son contexte de transaction
        // lui est propre, ses fils sont bornés (le pool est partagé, une
        // lecture n'affame pas l'écrivain — le cœur, 12 octobre 2026).
        let mut c = Self::connect(self.db.clone(), self.reopen.clone()).ok()?;
        c.reader = true;
        c.reopen.writers.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
        c.conn.set_max_num_threads_for_exec(threads.max(1));
        c.buffer_pool = self.buffer_pool;
        c.path = self.path.clone();
        Some(Arc::new(c))
    }

    fn execute(&self, cypher: &str) -> Result<QueryResult, DbError> {
        #[cfg(test)]
        thread_statements::count();
        self.started_again_on_a_changed_schema(cypher, || self.query_sync(cypher))
    }

    fn execute_with_params(
        &self,
        cypher: &str,
        params: &[QueryParam],
    ) -> Result<QueryResult, DbError> {
        #[cfg(test)]
        thread_statements::count();
        self.started_again_on_a_changed_schema(cypher, || self.query_with_params_sync(cypher, params))
    }

    fn must_reopen(&self) -> Option<String> {
        self.reopen.reason.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }

    fn buffer_pool(&self) -> Option<BufferPoolChoice> {
        self.buffer_pool
    }

    fn poison(&self, reason: &str) {
        let mut r = self.reopen.reason.lock().unwrap_or_else(|p| p.into_inner());
        r.get_or_insert_with(|| reason.to_string());
    }

    fn close_without_checkpoint(&self) {
        self.fermer_sans_point_de_reprise();
    }

    fn interrupt(&self) {
        // The engine sets its query's flag and the running operators read it; an error here is a connection
        // already gone, with nothing left to interrupt.
        let _ = self.conn.interrupt();
    }

    fn sole_writer(&self) -> Result<(), String> {
        match self.reopen.writers.load(std::sync::atomic::Ordering::SeqCst) {
            n if n <= 1 => Ok(()),
            n => Err(format!(
                "{n} connexions écrivaines ouvertes sur cette base dans ce processus : les textes partagés exigent un écrivain unique \
                 (le retrait d'un texte orphelin et le rattachement d'un morceau à ce texte ne doivent pas se croiser)"
            )),
        }
    }

    fn database_path(&self) -> Option<std::path::PathBuf> {
        self.path.clone()
    }
}

// ── Value conversions ──────────────────────────────────────────────────

/// Convert a rag3db `Value` to our `CypherValue`.
fn rag3db_value_to_cypher(value: rag3db::Value) -> CypherValue {
    match value {
        rag3db::Value::Null(_) => CypherValue::Null,
        rag3db::Value::Bool(b) => CypherValue::Bool(b),
        rag3db::Value::Int64(i) => CypherValue::Int(i),
        rag3db::Value::Int32(i) => CypherValue::Int(i as i64),
        rag3db::Value::Int16(i) => CypherValue::Int(i as i64),
        rag3db::Value::Int8(i) => CypherValue::Int(i as i64),
        rag3db::Value::UInt64(u) => CypherValue::Int(u as i64),
        rag3db::Value::UInt32(u) => CypherValue::Int(u as i64),
        rag3db::Value::UInt16(u) => CypherValue::Int(u as i64),
        rag3db::Value::UInt8(u) => CypherValue::Int(u as i64),
        rag3db::Value::Int128(i) => CypherValue::Int(i as i64),
        rag3db::Value::Double(f) => CypherValue::Float(f),
        rag3db::Value::Float(f) => CypherValue::Float(f as f64),
        rag3db::Value::String(s) => CypherValue::String(s),
        rag3db::Value::List(_, vs) | rag3db::Value::Array(_, vs) => {
            CypherValue::List(vs.into_iter().map(rag3db_value_to_cypher).collect())
        }
        rag3db::Value::Node(n) => {
            let mut map = BTreeMap::new();
            map.insert(
                "_label".to_string(),
                CypherValue::String(n.get_label_name().clone()),
            );
            let id = n.get_node_id();
            map.insert(
                "_id".to_string(),
                CypherValue::String(format!("{}:{}", id.table_id, id.offset)),
            );
            for (key, val) in n.get_properties().iter() {
                map.insert(key.clone(), rag3db_value_to_cypher(val.clone()));
            }
            CypherValue::Map(map)
        }
        rag3db::Value::Rel(r) => {
            let mut map = BTreeMap::new();
            map.insert(
                "_label".to_string(),
                CypherValue::String(r.get_label_name().clone()),
            );
            let src = r.get_src_node();
            let dst = r.get_dst_node();
            map.insert(
                "_src".to_string(),
                CypherValue::String(format!("{}:{}", src.table_id, src.offset)),
            );
            map.insert(
                "_dst".to_string(),
                CypherValue::String(format!("{}:{}", dst.table_id, dst.offset)),
            );
            for (key, val) in r.get_properties().iter() {
                map.insert(key.clone(), rag3db_value_to_cypher(val.clone()));
            }
            CypherValue::Map(map)
        }
        rag3db::Value::Struct(fields) => {
            let mut map = BTreeMap::new();
            for (key, val) in fields {
                map.insert(key, rag3db_value_to_cypher(val));
            }
            CypherValue::Map(map)
        }
        rag3db::Value::Map(_, pairs) => {
            let mut map = BTreeMap::new();
            for (k, v) in pairs {
                let key = match k {
                    rag3db::Value::String(s) => s,
                    other => format!("{other}"),
                };
                map.insert(key, rag3db_value_to_cypher(v));
            }
            CypherValue::Map(map)
        }
        rag3db::Value::Blob(b) => CypherValue::Blob(b),
        // Fallback: Date, Timestamp, Interval, UUID, Decimal, etc.
        other => CypherValue::String(format!("{other}")),
    }
}

/// Convert our `CypherValue` to a rag3db `Value` (for prepared statement params).
///
/// Un NULL non typé ne dit rien de son type : il est « inconnu » (`Any`)
/// pendant la conversion, une liste unifie le type de ses éléments sans
/// lui, puis les inconnus qui restent prennent STRING, comme un NULL non
/// typé l'a toujours pris. Un NULL **typé** (la voie typée) garde son type,
/// et compte dans l'unification.
fn cypher_to_rag3db_value(value: &CypherValue) -> rag3db::Value {
    sans_inconnu(convertir(value))
}

fn convertir(value: &CypherValue) -> rag3db::Value {
    match value {
        CypherValue::Typed { value, field_type } => typed_rag3db_value(value, field_type),
        CypherValue::Null => rag3db::Value::Null(rag3db::LogicalType::Any),
        CypherValue::Bool(b) => rag3db::Value::Bool(*b),
        CypherValue::Int(i) => rag3db::Value::Int64(*i),
        CypherValue::Float(f) => rag3db::Value::Double(*f),
        CypherValue::String(s) => rag3db::Value::String(s.clone()),
        CypherValue::Blob(b) => rag3db::Value::Blob(b.clone()),
        CypherValue::List(vs) => {
            // **Un NULL ne type pas la liste** : le type des éléments vient de
            // tous, pas du premier — un NULL ne contraint rien, et les NULL
            // prennent ensuite le type unifié. `[{line: NULL}, {line: 7}]`
            // devenait LIST(STRUCT(line STRING)), et le binder refusait le
            // lot entier sur une colonne INT64 (ticket « un NULL en tête
            // d'une liste de paramètres type sa colonne en STRING »).
            let converted: Vec<rag3db::Value> = vs.iter().map(convertir).collect();
            let unifie = converted.iter().fold(None, type_sans_null);
            let elem_type = unifie.map(type_complet).unwrap_or(rag3db::LogicalType::String);
            let converted = converted.into_iter().map(|v| retyper_les_null(v, &elem_type)).collect();
            rag3db::Value::List(elem_type, converted)
        }
        CypherValue::Map(m) => {
            let fields: Vec<(String, rag3db::Value)> = m
                .iter()
                .map(|(k, v)| (k.clone(), convertir(v)))
                .collect();
            rag3db::Value::Struct(fields)
        }
    }
}

/// Le type d'une valeur où un NULL ne dit rien, fusionné avec ce qu'on sait
/// déjà : `None` tant que tout est NULL ; une structure se fusionne champ à
/// champ, une liste par ses éléments. Un champ toujours NULL reste inconnu
/// (`LogicalType::Any` en attendant [`type_complet`]).
fn type_sans_null(connu: Option<rag3db::LogicalType>, v: &rag3db::Value) -> Option<rag3db::LogicalType> {
    use rag3db::LogicalType as L;
    match v {
        // Un NULL non typé ne dit rien ; un NULL typé dit son type.
        rag3db::Value::Null(L::Any) => connu,
        rag3db::Value::Null(t) => connu.or_else(|| Some(t.clone())),
        rag3db::Value::Struct(champs) => {
            let mut fusion: Vec<(String, L)> = match connu {
                Some(L::Struct { fields }) => fields,
                _ => Vec::new(),
            };
            for (nom, valeur) in champs {
                let deja = fusion.iter().position(|(n, _)| n == nom);
                let avant = deja.map(|i| fusion[i].1.clone()).filter(|t| *t != L::Any);
                let apres = type_sans_null(avant, valeur).unwrap_or(L::Any);
                match deja {
                    Some(i) => fusion[i].1 = apres,
                    None => fusion.push((nom.clone(), apres)),
                }
            }
            Some(L::Struct { fields: fusion })
        }
        rag3db::Value::List(_, elements) => {
            let avant = match connu {
                Some(L::List { child_type }) => Some(*child_type),
                _ => None,
            };
            let enfant = elements.iter().fold(avant, type_sans_null).unwrap_or(L::Any);
            Some(L::List { child_type: Box::new(enfant) })
        }
        autre => connu.or_else(|| Some(L::from(autre))),
    }
}

/// Le type unifié, sans inconnu : un champ ou un élément toujours NULL prend
/// STRING, comme un NULL non typé l'a toujours pris.
fn type_complet(t: rag3db::LogicalType) -> rag3db::LogicalType {
    use rag3db::LogicalType as L;
    match t {
        L::Any => L::String,
        L::Struct { fields } => L::Struct { fields: fields.into_iter().map(|(n, t)| (n, type_complet(t))).collect() },
        L::List { child_type } => L::List { child_type: Box::new(type_complet(*child_type)) },
        autre => autre,
    }
}

/// Les inconnus qui restent (un NULL non typé hors de toute liste, ou un
/// champ toujours NULL) prennent STRING.
fn sans_inconnu(v: rag3db::Value) -> rag3db::Value {
    match v {
        rag3db::Value::Null(t) => rag3db::Value::Null(type_complet(t)),
        rag3db::Value::Struct(champs) => rag3db::Value::Struct(champs.into_iter().map(|(n, v)| (n, sans_inconnu(v))).collect()),
        rag3db::Value::List(t, elements) => rag3db::Value::List(type_complet(t), elements.into_iter().map(sans_inconnu).collect()),
        autre => autre,
    }
}

/// Les NULL d'une valeur prennent le type unifié, à leur place.
fn retyper_les_null(v: rag3db::Value, t: &rag3db::LogicalType) -> rag3db::Value {
    use rag3db::LogicalType as L;
    match (v, t) {
        (rag3db::Value::Null(_), t) => rag3db::Value::Null(t.clone()),
        (rag3db::Value::Struct(champs), L::Struct { fields }) => rag3db::Value::Struct(
            champs
                .into_iter()
                .map(|(nom, valeur)| {
                    let tc = fields.iter().find(|(n, _)| *n == nom).map(|(_, t)| t.clone());
                    let valeur = match tc {
                        Some(tc) => retyper_les_null(valeur, &tc),
                        None => valeur,
                    };
                    (nom, valeur)
                })
                .collect(),
        ),
        (rag3db::Value::List(_, elements), L::List { child_type }) => {
            rag3db::Value::List((**child_type).clone(), elements.into_iter().map(|e| retyper_les_null(e, child_type)).collect())
        }
        (v, _) => v,
    }
}

fn payload_logical_type(ty: &crate::config::FieldType) -> rag3db::LogicalType {
    use crate::config::FieldType as F;
    use rag3db::LogicalType as L;
    match ty {
        F::List(item) => L::List { child_type: Box::new(payload_logical_type(item)) },
        F::Struct(fields) => L::Struct { fields: fields.iter().map(|(k,t)| (k.clone(),payload_logical_type(t))).collect() },
        F::Money => L::Struct { fields: F::money_fields().iter().map(|(k,t)| (k.clone(),payload_logical_type(t))).collect() },
        F::Int64 | F::Integer => L::Int64,
        F::Double | F::Number => L::Double,
        F::Boolean => L::Bool,
        // Payload dates arrive as ISO strings, converted by the destination column.
        _ => L::String,
    }
}

fn typed_rag3db_value(v: &CypherValue, ty: &crate::config::FieldType) -> rag3db::Value {
    use crate::config::FieldType as F;
    if v.is_null() { return rag3db::Value::Null(payload_logical_type(ty)); }
    match (ty,v) {
        (F::List(item), CypherValue::List(values)) => rag3db::Value::List(payload_logical_type(item), values.iter().map(|v| typed_rag3db_value(v,item)).collect()),
        (F::Struct(fields), CypherValue::Map(values)) => rag3db::Value::Struct(fields.iter().map(|(k,t)| (k.clone(),typed_rag3db_value(values.get(k).unwrap_or(&CypherValue::Null), t))).collect()),
        (F::Double | F::Number, CypherValue::Int(i)) => rag3db::Value::Double(*i as f64),
        _ => cypher_to_rag3db_value(v),
    }
}

// ─── Le tampon du moteur ───────────────────────────────────────────────────

pub use crate::connection::{describe_buffer_pool, BufferPoolChoice, BufferPoolSource};

/// **La moitié de la mémoire, au plus 8 Gio**, à tout poste. Décision de
/// l'orchestration du 4 octobre 2026 : 32 Go et plus → 8 Gio, 16 Go → 8 Gio,
/// 8 Go → 4 Gio. Le défaut du moteur (80 % de la mémoire) ferait échanger un
/// petit poste avant d'échouer proprement ; l'estimation refuse d'avance un
/// dépôt qu'un tampon ne porte pas. Les 8 Gio : à 512 fichiers par paquet sur
/// disque, 4 Gio échouent vers 4 500 fichiers sur un point de reprise, 8 Gio
/// passent l'indexation de ce dépôt (62 Mo de texte, 6 900 fichiers).
pub const BUFFER_POOL_RULE_MAX: u64 = 8 << 30;

/// **Le tampon du moteur, et d'où il vient.** Par ordre : la variable
/// `RAG3DB_BUFFER_POOL_SIZE`, la clé `buffer_pool` du manifeste (`manifest`),
/// la règle du produit (la moitié de la mémoire, au plus 8 Gio), et le défaut
/// du moteur seulement quand la mémoire du poste ne se lit pas.
/// L'estimation d'une indexation l'appelle pour savoir quel tampon elle aura ;
/// une connexion ouverte dit le sien (`DbConnection::buffer_pool`).
pub fn buffer_pool_choice(manifest: Option<u64>) -> BufferPoolChoice {
    if let Some(v) = std::env::var("RAG3DB_BUFFER_POOL_SIZE").ok().and_then(|s| s.parse::<u64>().ok()) {
        return BufferPoolChoice { bytes: Some(v), source: BufferPoolSource::Environment };
    }
    if let Some(v) = manifest {
        return BufferPoolChoice { bytes: Some(v), source: BufferPoolSource::Manifest };
    }
    choice_by_rule(crate::connection::total_memory())
}

fn choice_by_rule(total_memory: Option<u64>) -> BufferPoolChoice {
    match total_memory {
        Some(ram) => BufferPoolChoice { bytes: Some((ram / 2).min(BUFFER_POOL_RULE_MAX)), source: BufferPoolSource::Rule },
        None => BufferPoolChoice { bytes: None, source: BufferPoolSource::EngineDefault },
    }
}

// ─── Une instance en écriture par base et par processus ───────────────────

/// Le fragment stable du refus d'une ouverture en lecture seule qu'un point de
/// reprise d'un autre processus a croisée
/// (`WALReplayer::CHECKPOINT_CROSSED_READ_ONLY_OPEN`).
pub const CHECKPOINT_CROSSED_READ_ONLY_OPEN: &str = "was checkpointed by another process while this read-only open was reading";

/// **Le même croisement, sous un autre message** : l'ouverture arrive pendant
/// que l'écrivain est au milieu de son point de reprise, et trouve ses pages
/// fantômes. Un écrivain mort en plein point de reprise rendrait ce message
/// pour de bon : le refus final le garde tel quel. Les deux messages sont à
/// unifier dans le moteur (ticket du lecteur affamé), pas ici.
pub const SHADOW_PAGES_READ_ONLY_OPEN: &str = "Couldn't replay shadow pages under read-only mode";

/// Une ouverture en lecture seule refusée parce qu'un point de reprise d'un
/// autre processus l'a croisée — l'un ou l'autre des deux messages du moteur.
pub fn is_checkpoint_crossing(message: &str) -> bool {
    message.contains(CHECKPOINT_CROSSED_READ_ONLY_OPEN) || message.contains(SHADOW_PAGES_READ_ONLY_OPEN)
}

/// **Combien de temps une ouverture en lecture seule reprend sur ce refus**,
/// par défaut : 2 s, réglable par `RAG3WEAVER_READ_ONLY_CROSSED_MS`. Sous un
/// écrivain qui fait un point de reprise toutes les cinq écritures, environ un
/// point de reprise sur quatre croise une ouverture (5 octobre 2026) ; vingt
/// reprises laissaient passer 4 refus sur 80, cent aucun. Une borne en nombre
/// pouvait durer une quarantaine de secondes au pire (100 ouvertures de
/// 381 ms) ; une borne en temps dit d'avance ce qu'un lecteur attendra au plus
/// (décision de l'orchestration, à montrer à Lucie).
pub const CROSSED_OPEN_BUDGET_DEFAULT_MS: u64 = 2_000;

/// La borne en vigueur : `RAG3WEAVER_READ_ONLY_CROSSED_MS`, sinon le défaut.
pub fn crossed_open_budget() -> std::time::Duration {
    let ms = std::env::var("RAG3WEAVER_READ_ONLY_CROSSED_MS")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(CROSSED_OPEN_BUDGET_DEFAULT_MS);
    std::time::Duration::from_millis(ms)
}

/// Le fragment stable du refus du moteur (`Database::ALREADY_OPEN_FOR_WRITING`).
pub const ALREADY_OPEN_FOR_WRITING: &str = "is already open for writing in this process";

/// Combien de temps une ouverture en écriture attend la mort de l'instance
/// précédente du même fichier dans ce processus.
pub const REOPEN_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

/// The writer instance of a file, as the registry sees it.
///
/// `database` reaches zero strong references *before* the engine destructor
/// runs, and that destructor still checkpoints and writes the files. Every
/// [`Rag3dbConnection`] holds one clone of the database and one of its
/// [`ReopenState`], and drops them in that order (field order): the state's
/// last reference falls only once the database destructor has returned. A
/// writer is at rest when both counts are zero.
struct RegisteredWriter {
    database: std::sync::Weak<rag3db::Database>,
    state: std::sync::Weak<ReopenState>,
}

/// Les bases ouvertes en écriture par ce processus : chemin absolu → l'instance.
static OPEN_FOR_WRITING: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<std::path::PathBuf, RegisteredWriter>>,
> = std::sync::LazyLock::new(Default::default);

fn live_writer_references(path: &Path) -> usize {
    let cle = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    OPEN_FOR_WRITING
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get(&cle)
        .map(|w| w.database.strong_count() + w.state.strong_count())
        .unwrap_or(0)
}

/// **Wait until no writer instance of `path` lives in this process**, at most
/// `wait`. Dropping the last handle does not end the instance at once: its
/// last `Arc` may fall on a background thread (lucivy actors), and the engine
/// still checkpoints and writes the files while it dies. A caller that needs
/// the files at rest (a byte comparison, a copy) waits here first. Returns the
/// references still held when the wait runs out.
#[cfg(test)]
pub(crate) fn wait_writer_released(path: &Path, wait: std::time::Duration) -> Result<(), usize> {
    let debut = std::time::Instant::now();
    loop {
        match live_writer_references(path) {
            0 => return Ok(()),
            n if debut.elapsed() >= wait => return Err(n),
            _ => std::thread::sleep(std::time::Duration::from_millis(20)),
        }
    }
}

/// The live writer instance of `path` in this process, if any, held the way a
/// connection holds it (database first, then its state). Tests hold it to stand
/// for a late release on a background thread.
#[cfg(test)]
#[allow(dead_code)]
pub(crate) struct HeldWriter(Arc<rag3db::Database>, Arc<ReopenState>);
#[cfg(test)]
pub(crate) fn registered_writer(path: &Path) -> Option<HeldWriter> {
    let cle = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let registry = OPEN_FOR_WRITING.lock().unwrap_or_else(|p| p.into_inner());
    let w = registry.get(&cle)?;
    Some(HeldWriter(w.database.upgrade()?, w.state.upgrade()?))
}

/// **Les fils du moteur d'une base** (`RAG3WEAVER_DB_THREADS`, 14 novembre 2026, page
/// `docs/optimiseur/14-11-2026/03-une-enveloppe-pour-l-hote.md`) : la taille du pool de fils que le moteur crée à
/// l'ouverture de chaque base. Sans elle, `SystemConfig::max_num_threads` valait 0 et le moteur prenait
/// `hardware_concurrency`, tous les cœurs de la machine, quota ou pas : 32 fils par base au portable, 160 pour
/// cinq bases. Défaut : `available_parallelism`, qui suit le quota du cgroup (`cpu.max`), la même règle que
/// lucivy ; sans enveloppe, tous les cœurs comme avant. Au moins 1.
pub fn db_threads() -> u64 {
    db_threads_from(std::env::var("RAG3WEAVER_DB_THREADS").ok().as_deref(), std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1))
}

fn db_threads_from(var: Option<&str>, parallelism: usize) -> u64 {
    var.and_then(|v| v.trim().parse::<u64>().ok()).filter(|&n| n >= 1).unwrap_or(parallelism.max(1) as u64)
}

#[cfg(test)]
mod tests {
    /// **A statement refused for a changed schema is started again** (ticket of 15 November 2026, « recommencer une
    /// écriture refusée par un ALTER validé », grain (ii), confirmed by the core on 19 November): outside an explicit
    /// transaction, a refused statement left nothing, and the connection starts it again, at most 3 times; past
    /// that, the error names the retries. Inside an explicit transaction, the error goes up as it is: the caller
    /// must roll back first.
    #[test]
    fn a_statement_refused_for_a_changed_schema_is_started_again() {
        use super::*;
        let c = Rag3dbConnection::in_memory().unwrap();
        c.execute("CREATE NODE TABLE Fixture(id INT64, PRIMARY KEY(id))").unwrap();
        let count = |c: &Rag3dbConnection| c.execute("MATCH (n:Fixture) RETURN count(n)").unwrap().rows[0][0].as_i64().unwrap();
        c.refuse_next_for_a_changed_schema(2);
        c.execute("CREATE (:Fixture {id: 1})").expect("refused twice, started again, done");
        assert_eq!(count(&c), 1, "one row, not two");
        c.refuse_next_for_a_changed_schema(4);
        let e = c.execute("CREATE (:Fixture {id: 2})").expect_err("refused four times").to_string();
        assert!(e.contains("Schema changed, retry:") && e.contains("3"), "the error names the retries: {e}");
        assert_eq!(count(&c), 1, "nothing written");
        c.begin().unwrap();
        c.refuse_next_for_a_changed_schema(1);
        let e = c.execute("CREATE (:Fixture {id: 3})").expect_err("inside a transaction, no retry").to_string();
        assert!(e.contains("Schema changed, retry:"), "{e}");
        c.rollback().unwrap();
        assert_eq!(count(&c), 1);
    }

    /// **Un crochet de test gardé n'empêche pas la réouverture** : la base fermée, son crochet encore
    /// tenu (comme le garde `e2e_demon_hote::une_base_a_rouvrir_ne_lache_que_son_backend`), la base
    /// se rouvre tout de suite. Rouge, le crochet tenait l'état « à rouvrir », que le registre des
    /// écrivains attend : 10 s, puis le refus « 1 référence tenue ».
    #[test]
    fn un_crochet_garde_n_empeche_pas_la_reouverture() {
        use super::*;

        let dossier = tempfile::tempdir().unwrap();
        let chemin = dossier.path().join("base.rag3db");
        let conn = Rag3dbConnection::new(&chemin).expect("la base s'ouvre");
        let crochet = conn.failed_checkpoint_hook();
        drop(conn);
        let debut = std::time::Instant::now();
        let encore = Rag3dbConnection::new(&chemin);
        let ecoule = debut.elapsed();
        assert!(encore.is_ok(), "la réouverture refuse, le crochet tenu : {:?}", encore.err());
        assert!(ecoule < std::time::Duration::from_secs(5), "la réouverture a attendu {ecoule:?}, le crochet tenu");
        drop(encore);
        // Sur une base fermée, le crochet ne fait rien.
        crochet.after(0);
    }

    #[test]
    fn la_regle_du_tampon_prend_la_moitie_de_la_memoire_au_plus_8_gio() {
        use super::*;
        let gio = 1u64 << 30;
        let regle = |ram: u64| choice_by_rule(Some(ram));
        // 32 Go et plus : 8 Gio.
        assert_eq!(regle(125 * gio), BufferPoolChoice { bytes: Some(8 * gio), source: BufferPoolSource::Rule });
        assert_eq!(regle(31 * gio).bytes, Some(8 * gio));
        // 16 Go : 8 Gio (la moitié de 16 vaut le plafond).
        assert_eq!(regle(16 * gio).bytes, Some(8 * gio));
        // 8 Go : 4 Gio.
        assert_eq!(regle(8 * gio), BufferPoolChoice { bytes: Some(4 * gio), source: BufferPoolSource::Rule });
        // La mémoire ne se lit pas : le moteur choisit.
        assert_eq!(choice_by_rule(None), BufferPoolChoice { bytes: None, source: BufferPoolSource::EngineDefault });
    }


    /// **La reprise existe, et elle se compte.**
    ///
    /// La condition qu'elle absorbe — « Couldn't replay shadow pages under
    /// read-only mode » — n'est pas atteignable dans ce binaire : l'exclusion
    /// lecteur/écrivain y tient encore (voir
    /// `e2e_prise_atomique::plusieurs_lecteurs_partagent_une_base_qu_aucun_ecrivain_ne_tient`).
    /// Elle a été mesurée par la session voisine sur un cœur portant le report
    /// de Vela.
    ///
    /// Ce qui est éprouvable ici, c'est le mécanisme : une ouverture qui
    /// échoue est retentée dans son budget, et l'erreur **dit** combien de
    /// tentatives ont eu lieu. Sans ce compte, on ne distinguerait pas
    /// « refusé une fois » de « refusé obstinément » — et c'est toute la
    /// différence entre une attente et une panne.
    #[test]
    fn une_ouverture_impossible_est_retentee_et_le_dit() {
        let absent = std::env::temp_dir().join("rag3weaver-chemin-qui-n-existe-pas-du-tout");
        let _ = std::fs::remove_dir_all(&absent);

        let debut = std::time::Instant::now();
        let err = Rag3dbConnection::read_only_patient(&absent, 60)
            .err()
            .expect("un chemin absent ne s'ouvre pas");
        let ecoule = debut.elapsed();

        let texte = err.to_string();
        assert!(
            texte.contains("tentative(s)"),
            "l'erreur doit dire combien de fois on a essayé : {texte}"
        );
        assert!(
            !texte.contains("sur 1 tentative(s)"),
            "le budget laissait la place à plusieurs essais : {texte}"
        );
        // Et le budget est tenu : une vraie panne ne se transforme pas en gel.
        assert!(
            ecoule < std::time::Duration::from_millis(400),
            "le budget de 60 ms n'a pas été tenu : {ecoule:?}"
        );
    }

    /// Et le budget zéro n'essaie qu'une fois — pour l'appelant qui veut
    /// échouer tout de suite.
    #[test]
    fn un_budget_nul_n_attend_pas() {
        let absent = std::env::temp_dir().join("rag3weaver-chemin-absent-sans-patience");
        let _ = std::fs::remove_dir_all(&absent);
        let err = Rag3dbConnection::read_only_patient(&absent, 0)
            .err()
            .expect("un chemin absent ne s'ouvre pas");
        assert!(
            err.to_string().contains("sur 1 tentative(s)"),
            "sans budget, une seule tentative : {err}"
        );
    }

    use super::*;

    /// **Le COPY journalisé garde ses DOUBLE** (ticket fermé
    /// `closed/2026-10-11-copy-journalise-lit-zero-dans-un-double-du-groupe-partiel`) :
    /// un COPY de plus d'un groupe de nœuds, sous deux fils, dans une table qui
    /// porte une colonne tableau. Avant le correctif du moteur (`eae3863ab`),
    /// la lecture d'un second segment ALP oubliait ses exceptions : des DOUBLE
    /// lus 0, que le journal recopiait. Rouge alors sans le point de reprise
    /// forcé qui servait de filet ; vert sans lui depuis. Le seuil du journal est posé comme sous un grand tampon (le
    /// défaut le tire du tampon), et le point de reprise automatique est coupé
    /// pour lire ce que le COPY a laissé en mémoire. Six passes : le défaut
    /// se montre d'une passe sur trois à chaque passe.
    #[test]
    fn un_copy_de_plus_d_un_groupe_avec_un_tableau_garde_ses_doubles() {
        let dir = std::env::temp_dir().join(format!("rag3weaver-filet-copy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let csv = dir.join("rows.csv");
        {
            use std::io::Write;
            let mut f = std::io::BufWriter::new(std::fs::File::create(&csv).unwrap());
            for id in 0..200_000i64 {
                writeln!(f, "{id},{id}.5,\"[{}.{},{}.25,{}.0,{}.5]\"", id % 97, id % 7, id % 89, -(id % 11), id % 13).unwrap();
            }
        }
        let config = rag3db::SystemConfig::default().buffer_pool_size(512 << 20).max_num_threads(2);
        let conn = Rag3dbConnection::with_config(dir.join("base"), config).unwrap();
        conn.execute("CALL auto_checkpoint=false").unwrap();
        let mut faux = Vec::new();
        for passe in 0..6 {
            conn.execute("CREATE NODE TABLE Doc(id INT64 PRIMARY KEY, score DOUBLE, vec FLOAT[4])").unwrap();
            conn.execute("CHECKPOINT").unwrap();
            conn.execute("CALL copy_journal_threshold=1073741824").unwrap();
            conn.execute(&format!("COPY Doc FROM '{}'", csv.display())).unwrap();
            let r = conn
                .execute("MATCH (d:Doc) WHERE d.score <> d.id + 0.5 RETURN count(*), min(d.id)")
                .unwrap();
            if r.rows[0][0] != CypherValue::Int(0) {
                faux.push((passe, r.rows[0].clone()));
            }
            conn.execute("DROP TABLE Doc").unwrap();
        }
        drop(conn);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(faux.is_empty(), "des scores relus faux après le COPY (passe, [nombre, premier id]) : {faux:?}");
    }

    // ── Unit tests (no DB needed) ──────────────────────────────────────

    #[test]
    fn value_mapping_int_types() {
        assert_eq!(
            rag3db_value_to_cypher(rag3db::Value::Int64(42)),
            CypherValue::Int(42)
        );
        assert_eq!(
            rag3db_value_to_cypher(rag3db::Value::Int32(7)),
            CypherValue::Int(7)
        );
        assert_eq!(
            rag3db_value_to_cypher(rag3db::Value::Int16(-1)),
            CypherValue::Int(-1)
        );
        assert_eq!(
            rag3db_value_to_cypher(rag3db::Value::Int8(3)),
            CypherValue::Int(3)
        );
        assert_eq!(
            rag3db_value_to_cypher(rag3db::Value::UInt64(100)),
            CypherValue::Int(100)
        );
        assert_eq!(
            rag3db_value_to_cypher(rag3db::Value::UInt8(255)),
            CypherValue::Int(255)
        );
    }

    #[test]
    fn value_mapping_float_types() {
        assert_eq!(
            rag3db_value_to_cypher(rag3db::Value::Double(3.14)),
            CypherValue::Float(3.14)
        );
        // Float(1.5) → Float(1.5 as f64)
        let result = rag3db_value_to_cypher(rag3db::Value::Float(1.5));
        assert_eq!(result, CypherValue::Float(1.5));
    }

    #[test]
    fn value_mapping_string_bool_null() {
        assert_eq!(
            rag3db_value_to_cypher(rag3db::Value::String("hello".into())),
            CypherValue::String("hello".into())
        );
        assert_eq!(
            rag3db_value_to_cypher(rag3db::Value::Bool(true)),
            CypherValue::Bool(true)
        );
        assert_eq!(
            rag3db_value_to_cypher(rag3db::Value::Null(rag3db::LogicalType::String)),
            CypherValue::Null
        );
    }

    #[test]
    fn value_mapping_list() {
        let list = rag3db::Value::List(
            rag3db::LogicalType::Int64,
            vec![rag3db::Value::Int64(1), rag3db::Value::Int64(2)],
        );
        assert_eq!(
            rag3db_value_to_cypher(list),
            CypherValue::List(vec![CypherValue::Int(1), CypherValue::Int(2)])
        );
    }

    #[test]
    fn value_mapping_node() {
        let mut node = rag3db::NodeVal::new((0u64, 0u64), "Person");
        node.add_property("name", rag3db::Value::String("Alice".into()));
        let result = rag3db_value_to_cypher(rag3db::Value::Node(node));

        if let CypherValue::Map(map) = &result {
            assert_eq!(map["_label"], CypherValue::String("Person".into()));
            assert_eq!(map["_id"], CypherValue::String("0:0".into()));
            assert_eq!(map["name"], CypherValue::String("Alice".into()));
        } else {
            panic!("expected Map, got {result:?}");
        }
    }

    #[test]
    fn value_mapping_struct() {
        let s = rag3db::Value::Struct(vec![
            ("key".into(), rag3db::Value::String("val".into())),
            ("num".into(), rag3db::Value::Int64(42)),
        ]);
        let result = rag3db_value_to_cypher(s);
        if let CypherValue::Map(map) = &result {
            assert_eq!(map["key"], CypherValue::String("val".into()));
            assert_eq!(map["num"], CypherValue::Int(42));
        } else {
            panic!("expected Map, got {result:?}");
        }
    }

    #[test]
    fn cypher_to_rag3db_roundtrip() {
        let cypher_val = CypherValue::Int(42);
        let rag3db_val = cypher_to_rag3db_value(&cypher_val);
        assert_eq!(rag3db_val, rag3db::Value::Int64(42));

        let cypher_val = CypherValue::String("test".into());
        let rag3db_val = cypher_to_rag3db_value(&cypher_val);
        assert_eq!(rag3db_val, rag3db::Value::String("test".into()));

        let cypher_val = CypherValue::Float(2.71);
        let rag3db_val = cypher_to_rag3db_value(&cypher_val);
        assert_eq!(rag3db_val, rag3db::Value::Double(2.71));

        let cypher_val = CypherValue::Bool(false);
        let rag3db_val = cypher_to_rag3db_value(&cypher_val);
        assert_eq!(rag3db_val, rag3db::Value::Bool(false));

        let cypher_val = CypherValue::Null;
        let rag3db_val = cypher_to_rag3db_value(&cypher_val);
        assert_eq!(rag3db_val, rag3db::Value::Null(rag3db::LogicalType::String));
    }

    /// **Les fils du moteur d'une base suivent `RAG3WEAVER_DB_THREADS`** (14 novembre 2026) : la base ouverte
    /// sous la variable dit au moteur ce nombre de fils (`current_setting('threads')`, la taille du pool que le
    /// moteur crée à l'ouverture), et sans elle `available_parallelism`, qui suit le quota du cgroup. Rouge
    /// sur master : le moteur y prenait `hardware_concurrency`, quoi que dise l'environnement.
    #[test]
    fn les_fils_du_moteur_suivent_rag3weaver_db_threads() {
        assert_eq!(db_threads_from(Some("3"), 32), 3);
        assert_eq!(db_threads_from(None, 5), 5);
        assert_eq!(db_threads_from(Some("0"), 7), 7, "0 n'est pas une borne : le défaut");
        assert_eq!(db_threads_from(Some("trois"), 7), 7, "illisible : le défaut");
        std::env::set_var("RAG3WEAVER_DB_THREADS", "3");
        let conn = Rag3dbConnection::in_memory();
        std::env::remove_var("RAG3WEAVER_DB_THREADS");
        let conn = conn.unwrap();
        let r = conn.execute("CALL current_setting('threads') RETURN *;").unwrap();
        assert_eq!(r.rows[0][0], CypherValue::String("3".into()), "le moteur doit dire 3 fils : {:?}", r.rows);
    }

    // ── Integration tests (require rag3db build) ───────────────────────

    #[test]
    #[ignore]
    fn in_memory_create_and_query() {
        let conn = Rag3dbConnection::in_memory().unwrap();

        conn.execute("CREATE NODE TABLE Person(name STRING, age INT64, PRIMARY KEY(name));")
            .unwrap();
        conn.execute("CREATE (:Person {name: 'Alice', age: 25});")
            .unwrap();
        conn.execute("CREATE (:Person {name: 'Bob', age: 30});")
            .unwrap();

        let result = conn
            .execute("MATCH (p:Person) RETURN p.name AS name, p.age AS age ORDER BY p.name;")
            .unwrap();

        assert_eq!(result.columns, vec!["name", "age"]);
        assert_eq!(result.num_rows(), 2);
        assert_eq!(result.rows[0][0], CypherValue::String("Alice".into()));
        assert_eq!(result.rows[0][1], CypherValue::Int(25));
        assert_eq!(result.rows[1][0], CypherValue::String("Bob".into()));
        assert_eq!(result.rows[1][1], CypherValue::Int(30));
    }

    /// **Un NULL en tête d'une liste ne type pas la liste** (ticket « un NULL
    /// en tête d'une liste de paramètres type sa colonne en STRING »). La
    /// recette du ticket : `[{line: NULL}, {line: 7}]` devenait
    /// `LIST(STRUCT(line STRING))`, et le binder refusait le lot entier sur
    /// une colonne INT64. Et la même chose pour une liste de scalaires.
    #[test]
    #[ignore]
    fn un_null_en_tete_d_une_liste_ne_type_pas_la_liste() {
        use std::collections::BTreeMap;
        let conn = Rag3dbConnection::in_memory().unwrap();
        conn.execute("CREATE NODE TABLE A(id INT64, PRIMARY KEY(id));").unwrap();
        conn.execute("CREATE REL TABLE R(FROM A TO A, line INT64);").unwrap();
        conn.execute("CREATE (:A {id: 1}), (:A {id: 2}), (:A {id: 3});").unwrap();
        let item = |b: i64, line: CypherValue| {
            CypherValue::Map(BTreeMap::from([
                ("a".to_string(), CypherValue::Int(1)),
                ("b".to_string(), CypherValue::Int(b)),
                ("line".to_string(), line),
            ]))
        };
        let items = CypherValue::List(vec![item(2, CypherValue::Null), item(3, CypherValue::Int(7))]);
        conn.execute_with_params(
            "UNWIND $items AS item MATCH (x:A {id: item.a}), (y:A {id: item.b}) MERGE (x)-[r:R]->(y) SET r.line = item.line",
            &[QueryParam::new("items", items)],
        )
        .expect("le lot passe, NULL en tête compris");
        let r = conn.execute("MATCH (:A {id: 1})-[r:R]->(y:A) RETURN y.id, r.line ORDER BY y.id").unwrap();
        assert_eq!(r.rows, vec![vec![CypherValue::Int(2), CypherValue::Null], vec![CypherValue::Int(3), CypherValue::Int(7)]]);

        // Une liste de scalaires qui commence par NULL.
        conn.execute("CREATE NODE TABLE N(id INT64, v INT64, PRIMARY KEY(id));").unwrap();
        let valeurs = CypherValue::List(vec![CypherValue::Null, CypherValue::Int(5)]);
        conn.execute_with_params(
            "UNWIND range(0, size($vs) - 1) AS i CREATE (:N {id: i, v: $vs[i + 1]})",
            &[QueryParam::new("vs", valeurs)],
        )
        .expect("une liste [NULL, 5] passe sur une colonne INT64");
        let r = conn.execute("MATCH (n:N) RETURN n.id, n.v ORDER BY n.id").unwrap();
        assert_eq!(r.rows, vec![vec![CypherValue::Int(0), CypherValue::Null], vec![CypherValue::Int(1), CypherValue::Int(5)]]);
    }

    #[test]
    #[ignore]
    fn execute_with_params() {
        let conn = Rag3dbConnection::in_memory().unwrap();

        conn.execute("CREATE NODE TABLE Item(id INT64, label STRING, PRIMARY KEY(id));")
            .unwrap();

        let params = vec![
            QueryParam::new("id", 1_i64),
            QueryParam::new("label", "first"),
        ];
        conn.execute_with_params(
            "CREATE (:Item {id: $id, label: $label});",
            &params,
        )
        .unwrap();

        let params = vec![
            QueryParam::new("id", 2_i64),
            QueryParam::new("label", "second"),
        ];
        conn.execute_with_params(
            "CREATE (:Item {id: $id, label: $label});",
            &params,
        )
        .unwrap();

        let result = conn
            .execute("MATCH (i:Item) RETURN i.id, i.label ORDER BY i.id;")
            .unwrap();

        assert_eq!(result.num_rows(), 2);
        assert_eq!(result.rows[0][0], CypherValue::Int(1));
        assert_eq!(result.rows[0][1], CypherValue::String("first".into()));
        assert_eq!(result.rows[1][0], CypherValue::Int(2));
        assert_eq!(result.rows[1][1], CypherValue::String("second".into()));
    }

    #[test]
    #[ignore]
    fn query_returns_node_as_map() {
        let conn = Rag3dbConnection::in_memory().unwrap();

        conn.execute("CREATE NODE TABLE Person(name STRING, age INT64, PRIMARY KEY(name));")
            .unwrap();
        conn.execute("CREATE (:Person {name: 'Alice', age: 25});")
            .unwrap();

        let result = conn
            .execute("MATCH (p:Person) RETURN p;")
            .unwrap();

        assert_eq!(result.num_rows(), 1);
        if let CypherValue::Map(map) = &result.rows[0][0] {
            assert_eq!(map["_label"], CypherValue::String("Person".into()));
            assert_eq!(map["name"], CypherValue::String("Alice".into()));
            assert_eq!(map["age"], CypherValue::Int(25));
            assert!(map.contains_key("_id"));
        } else {
            panic!("expected Map for node, got {:?}", result.rows[0][0]);
        }
    }

    #[test]
    #[ignore]
    fn query_returns_rel_as_map() {
        let conn = Rag3dbConnection::in_memory().unwrap();

        conn.execute("CREATE NODE TABLE Person(name STRING, PRIMARY KEY(name));")
            .unwrap();
        conn.execute("CREATE REL TABLE knows(FROM Person TO Person, since INT64);")
            .unwrap();
        conn.execute("CREATE (:Person {name: 'Alice'});")
            .unwrap();
        conn.execute("CREATE (:Person {name: 'Bob'});")
            .unwrap();
        conn.execute(
            "MATCH (a:Person), (b:Person) WHERE a.name='Alice' AND b.name='Bob' CREATE (a)-[:knows {since: 2020}]->(b);",
        )
        .unwrap();

        let result = conn
            .execute("MATCH (a)-[r:knows]->(b) RETURN r;")
            .unwrap();

        assert_eq!(result.num_rows(), 1);
        if let CypherValue::Map(map) = &result.rows[0][0] {
            assert_eq!(map["_label"], CypherValue::String("knows".into()));
            assert_eq!(map["since"], CypherValue::Int(2020));
            assert!(map.contains_key("_src"));
            assert!(map.contains_key("_dst"));
        } else {
            panic!("expected Map for rel, got {:?}", result.rows[0][0]);
        }
    }

    #[test]
    #[ignore]
    fn as_trait_object() {
        let conn: Box<dyn DbConnection> = Box::new(Rag3dbConnection::in_memory().unwrap());
        conn.execute("CREATE NODE TABLE T(id INT64, PRIMARY KEY(id));")
            .unwrap();
        conn.execute("CREATE (:T {id: 1});").unwrap();

        let result = conn
            .execute("MATCH (t:T) RETURN t.id;")
            .unwrap();
        assert_eq!(result.num_rows(), 1);
        assert_eq!(result.rows[0][0], CypherValue::Int(1));
    }

    #[test]
    #[ignore]
    fn error_on_invalid_query() {
        let conn = Rag3dbConnection::in_memory().unwrap();
        let result = conn.execute("INVALID CYPHER SYNTAX!!!");
        assert!(result.is_err());
    }
}

/// **Le relevé des phases d'une instruction à paramètres**, pour mesurer où va
/// le temps d'un aller-retour (coupé par défaut ; une lecture atomique par
/// appel). Cumule, en nanosecondes : `prepare` (analyse, liaison,
/// planification), la conversion des paramètres, `execute`, la conversion des
/// lignes vers nos valeurs ; et ce que le moteur dit de lui-même (compilation,
/// exécution, en millisecondes × 1000).
pub mod phases {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::time::Duration;

    static ACTIF: AtomicBool = AtomicBool::new(false);
    static APPELS: AtomicU64 = AtomicU64::new(0);
    static PREPARE: AtomicU64 = AtomicU64::new(0);
    static PARAMS: AtomicU64 = AtomicU64::new(0);
    static EXECUTE: AtomicU64 = AtomicU64::new(0);
    static LIGNES: AtomicU64 = AtomicU64::new(0);
    static MOTEUR_COMPILE_US: AtomicU64 = AtomicU64::new(0);
    static MOTEUR_EXECUTE_US: AtomicU64 = AtomicU64::new(0);

    /// Les cumuls depuis le dernier [`demarrer`].
    #[derive(Debug, Clone, Copy, Default)]
    pub struct Releve {
        pub appels: u64,
        pub prepare_ns: u64,
        pub params_ns: u64,
        pub execute_ns: u64,
        pub lignes_ns: u64,
        pub moteur_compile_us: u64,
        pub moteur_execute_us: u64,
    }

    pub(super) fn actif() -> bool {
        ACTIF.load(Ordering::Relaxed)
    }

    pub(super) fn noter(prepare: Duration, params: Duration, execute: Duration, lignes: Duration, compile_ms: f64, execute_ms: f64) {
        APPELS.fetch_add(1, Ordering::Relaxed);
        PREPARE.fetch_add(prepare.as_nanos() as u64, Ordering::Relaxed);
        PARAMS.fetch_add(params.as_nanos() as u64, Ordering::Relaxed);
        EXECUTE.fetch_add(execute.as_nanos() as u64, Ordering::Relaxed);
        LIGNES.fetch_add(lignes.as_nanos() as u64, Ordering::Relaxed);
        MOTEUR_COMPILE_US.fetch_add((compile_ms * 1000.0) as u64, Ordering::Relaxed);
        MOTEUR_EXECUTE_US.fetch_add((execute_ms * 1000.0) as u64, Ordering::Relaxed);
    }

    /// Par texte d'instruction : (appels, temps total en ns, lignes rendues).
    static PAR_TEXTE: std::sync::Mutex<Option<std::collections::HashMap<String, (u64, u64, u64)>>> = std::sync::Mutex::new(None);

    pub(super) fn noter_texte(texte: &str, duree: Duration, lignes: usize) {
        let mut garde = PAR_TEXTE.lock().unwrap_or_else(|e| e.into_inner());
        let e = garde.get_or_insert_with(Default::default).entry(texte.to_string()).or_default();
        e.0 += 1;
        e.1 += duree.as_nanos() as u64;
        e.2 += lignes as u64;
    }

    /// Les instructions qui ont pris le plus de temps depuis [`demarrer`] :
    /// (texte, appels, temps total en ns, lignes rendues), les `n` premières.
    pub fn par_texte(n: usize) -> Vec<(String, u64, u64, u64)> {
        let garde = PAR_TEXTE.lock().unwrap_or_else(|e| e.into_inner());
        let mut v: Vec<(String, u64, u64, u64)> =
            garde.iter().flat_map(|m| m.iter()).map(|(t, (a, ns, l))| (t.clone(), *a, *ns, *l)).collect();
        v.sort_by(|a, b| b.2.cmp(&a.2));
        v.truncate(n);
        v
    }

    /// Remettre les cumuls à zéro et commencer à relever.
    pub fn demarrer() {
        *PAR_TEXTE.lock().unwrap_or_else(|e| e.into_inner()) = None;
        for c in [&APPELS, &PREPARE, &PARAMS, &EXECUTE, &LIGNES, &MOTEUR_COMPILE_US, &MOTEUR_EXECUTE_US] {
            c.store(0, Ordering::Relaxed);
        }
        ACTIF.store(true, Ordering::Relaxed);
    }

    /// Arrêter de relever et rendre les cumuls.
    pub fn arreter() -> Releve {
        ACTIF.store(false, Ordering::Relaxed);
        Releve {
            appels: APPELS.load(Ordering::Relaxed),
            prepare_ns: PREPARE.load(Ordering::Relaxed),
            params_ns: PARAMS.load(Ordering::Relaxed),
            execute_ns: EXECUTE.load(Ordering::Relaxed),
            lignes_ns: LIGNES.load(Ordering::Relaxed),
            moteur_compile_us: MOTEUR_COMPILE_US.load(Ordering::Relaxed),
            moteur_execute_us: MOTEUR_EXECUTE_US.load(Ordering::Relaxed),
        }
    }
}

/// **Les instructions envoyées au moteur par ce fil**, pour les témoins seulement : le coût d'une
/// écriture se compte en instructions, et un témoin dit s'il suit le nombre de paquets ou de fichiers
/// (ticket « le repassage d'une base par l'écrivain coûte dix fois le parent »).
#[cfg(test)]
pub(crate) mod thread_statements {
    thread_local! {
        static COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }
    pub(crate) fn count() {
        COUNT.with(|c| c.set(c.get() + 1));
    }
    /// Le nombre d'instructions que `f` a envoyées depuis ce fil. Lu par les témoins du code seuls.
    #[cfg_attr(not(feature = "code"), allow(dead_code))]
    pub(crate) fn during<T>(f: impl FnOnce() -> T) -> (T, usize) {
        let avant = COUNT.with(|c| c.get());
        let r = f();
        (r, COUNT.with(|c| c.get()) - avant)
    }
}
