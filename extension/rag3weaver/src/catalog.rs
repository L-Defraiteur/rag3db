//! Catalog: CRUD facade assembling all rag3weaver pipeline components.
//!
//! The `Catalog` struct is the main entry point. It owns the database connection,
//! embedder, operation queue, and event bus. After `initialize()`, it provides
//! synchronous `create()`/`link()` methods that enqueue operations, and async
//! `drain()` to process them.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;

use crate::config::{CatalogConfig, EntityDef, FieldType, RelationDef};
use crate::connection::{CypherValue, DbConnection, QueryParam, SyncDbConnection};
use crate::embedder::{DualEmbedder, Embedder, SparseEmbedder};
use crate::events::{CatalogEvent, EventBus};
use crate::filter::FilterCondition;
use crate::search;

pub(crate) mod metadata;
mod aside;
mod progress;
/// Le retard de l'index sur le disque, par cellule (la montre de fichiers).
pub mod retard;

/// The `_catalog_meta` key of the observed index rate, in milliseconds per file.
const INDEX_RATE_KEY: &str = "index_rate_ms_per_file";
mod synchronisation;
#[cfg(all(test, feature = "rag3db-native"))]
mod one_sync_per_write_tests;
#[cfg(all(test, feature = "rag3db-native"))]
mod failed_tagged_commit_tests;
#[cfg(all(test, feature = "rag3db-native"))]
mod reuse_by_text_hash_tests;
#[cfg(all(test, feature = "rag3db-native"))]
mod shared_text_tests;
#[cfg(all(test, feature = "rag3db-native"))]
mod shared_text_write_tests;
#[cfg(all(test, feature = "rag3db-native"))]
mod shared_text_read_tests;
pub use progress::{IndexProgress, IndexState, Level, SignalState, TableProgress};
pub use aside::{KnownVectors, SnapshotUndo, SERVICE_KNOWN_VECTORS};
pub use synchronisation::{SnapshotFinish, SnapshotFinishOptions, SnapshotSession};
use crate::hash::content_hash;
use crate::node_id_cache::NodeIdCache;
use crate::records::{DrainStats, EntityRecord, FlushResult, PendingWork, RefOrUuid, RelationRecord};
use crate::refs::{EntityRef, RelationRef};
use crate::schema::generate_full_schema_with_dialect;
use crate::search_backend::MoteurTexte;
use crate::chunker::{Chunker, ChunkerConfig};
use crate::uuid::hashsafe_uuid;
use crate::validator::validate_schema;
use crate::buffered_blob_store::BufferedBlobStore;
use crate::cypher_blob_store::CypherBlobStore;
use sparse_vector::blob_store::BlobStore;
use crate::dataflow::checkpoint::CheckpointStore;
use crate::dataflow::node_factories::register_builtins;
use crate::dataflow::node_registry::NodeRegistry;
use crate::dataflow::checkpoint_store::CypherCheckpointStore;
use crate::dataflow::graph::DataflowGraph;
use crate::dataflow::port::{BatchPayload, PortType, PortValue};
use crate::dataflow::record_nodes::{
    ChunkRecordNode, DeleteRecordNode, EmbedMode, EmbedNode, FlushNode,
    InsertMode, InsertRecordNode, LinkRecordNode, MarquerDecoupeNode,
    RechunkDeleteNode, UpdateRecordNode,
};
use crate::dataflow::runtime::DataflowRuntime;
use crate::dataflow::services::ServiceRegistry;

// ─── CatalogError ──────────────────────────────────────────────────────────

/// **Le fragment par lequel le moteur dit « cet index est derrière sa table ».**
///
/// Ce n'est pas un message de circonstance qu'on reconnaîtrait au petit
/// bonheur : c'est une constante nommée du moteur,
/// `HNSWIndexUtils::INDEX_BEHIND_ITS_TABLE` dans
/// `extension/vector/src/include/index/hnsw_index_utils.h`, posée là **pour**
/// qu'un appelant la reconnaisse — le commentaire qui l'accompagne dit même la
/// suite à faire : retirer l'index, le rebâtir. On s'accroche au fragment et
/// pas à la phrase entière, qui porte des noms de table.
pub const INDEX_BEHIND_ITS_TABLE: &str = "is behind its table";

/// Ce que [`Catalog::verifier_les_bouts`] a trouvé : les bouts absents
/// `(entité, uuid)`, et ceux hors des états permis `(entité, uuid, état)`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BoutsVerifies {
    pub absents: Vec<(String, String)>,
    pub hors_etat: Vec<(String, String, String)>,
}

impl BoutsVerifies {
    pub fn est_bon(&self) -> bool {
        self.absents.is_empty() && self.hors_etat.is_empty()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    /// **Une identité ne vit que dans une cellule**, jusqu'à la migration qui
    /// fera entrer la cellule dans l'identité (ticket
    /// `2026-10-11-la-meme-fiche-dans-deux-cellules-n-a-qu-une-ligne`). Sans ce
    /// refus, l'écriture dans la seconde cellule déplaçait la ligne de la
    /// première, qui perdait sa fiche sans un mot.
    #[error(
        "{entity} {uuid} vit déjà dans la cellule {lives_in} : l'écrire dans la cellule {written_in} est refusé, \
         une identité ne vit que dans une cellule jusqu'à la migration (rien n'est écrit, la fiche de {lives_in} \
         est intacte)"
    )]
    IdentityInAnotherCell { entity: String, uuid: String, lives_in: String, written_in: String },
    #[error("index persistence failed: {0}; writes may be partial, buffered blobs retained for retry")]
    IndexPersistence(String),
    /// **Une base de code d'avant la règle des chemins relatifs** (11 octobre
    /// 2026) : y ranger une identité relative à côté des absolues ferait des
    /// doublons en silence. Rien n'est écrit.
    #[error("{}", crate::workspace_path::AVANT_LA_REGLE)]
    CodeIdentityBeforeRule,
    #[error("not initialized")]
    NotInitialized,
    /// **Un catalogue qui ne peut rien rendre durable ne s'ouvre pas.** Sans
    /// magasin de blobs, les index plein texte et creux ne survivent pas à la
    /// fermeture ; sans magasin de points de reprise, une ingestion morte en
    /// route ne reprend pas. C'étaient des avertissements, et personne ne les
    /// lisait en production (audit de la session mémoire, 4 octobre 2026) :
    /// un catalogue qui perd sa durabilité sans que personne le sache.
    /// L'erreur dit quoi fournir.
    #[error("{0}")]
    DurableStoreMissing(String),
    /// Ce catalogue a été ouvert en lecture : il ne met rien en file et ne
    /// pose rien. Le verbe refusé est nommé.
    #[error("catalogue ouvert en lecture seule : {0} refusé")]
    LectureSeule(String),
    /// **Un index vectoriel au catalogue, mais que sa table ne porte plus.**
    /// Le rejeu du journal après une mort brutale écrit dans la table pendant
    /// que l'extension vectorielle n'est pas chargée : l'entrée reste,
    /// l'exemplaire disparaît. Le moteur refuse alors de chercher dedans
    /// **et** de le recréer sans l'avoir retiré — par
    /// [`INDEX_BEHIND_ITS_TABLE`].
    ///
    /// Un écrivain répare ça à l'ouverture
    /// ([`Catalog::rebuild_detached_vector_indexes`]). Cette erreur ne sort
    /// donc que là où personne ne peut réparer : une base ouverte en lecture.
    /// Elle dit quoi faire, parce qu'un refus qui ne dit pas quoi faire envoie
    /// son appelant chercher la panne ailleurs.
    #[error("l'index vectoriel « {index} » de « {table} » est détaché de sa table (une mort brutale, puis un rejeu sans l'extension vectorielle) : rouvrir la base en écriture le rebâtit à l'ouverture — en lecture seule, la recherche vectorielle n'a rien de juste à rendre")]
    IndexDetache { table: String, index: String },
    /// **Un index se cherche avec le modèle qui l'a construit.** Les vecteurs
    /// de granite-107m et ceux de BGE-M3 ne vivent pas dans le même espace ;
    /// les mélanger rend des scores plausibles et faux, sans rien dire.
    ///
    /// Depuis le 7 septembre 2026 un index porte **plusieurs** modèles, et
    /// cette erreur ne reste que pour le seul conflit qui subsiste : un modèle
    /// déjà enregistré sous ce nom, avec une **autre dimension**.
    #[error("le modèle d'embarquement `{indexed}` est déjà enregistré sur cet index ; celui-ci est `{current}` — même nom, autre dimension")]
    EmbeddingModelMismatch { indexed: String, current: String },
    /// **Un modèle absent refuse en le disant.** Index ouvert en lecture, ou
    /// modèle jamais enregistré : jamais zéro résultat en silence.
    #[error("{0}")]
    EmbeddingModelUnavailable(String),
    /// Un nom d'embarqueur dont on ne peut pas faire un nom de colonne.
    #[error("modèle d'embarquement refusé à l'enregistrement : {0}")]
    EmbeddingModelRejected(String),
    #[error("unknown entity: {0}")]
    UnknownEntity(String),
    #[error("unknown relation: {0}")]
    UnknownRelation(String),
    #[error("unknown knowledge base: {0}")]
    UnknownKB(String),
    #[error("entity not found: {entity}:{uuid}")]
    NotFound { entity: String, uuid: String },
    #[error("schema validation failed: {0}")]
    ValidationFailed(String),
    #[error("schema error: {0}")]
    SchemaError(String),
    #[error("db error: {0}")]
    DbError(String),
    #[error("embed error: {0}")]
    EmbedError(String),
    #[error("filter error: {0}")]
    FilterError(String),
    /// Une fin de synchronisation refusée par un garde-fou (instantané vide,
    /// trop de lignes absentes) : rien n'a été retiré.
    #[error("synchronisation refusée : {0}")]
    SnapshotRefused(String),
    /// **La base doit être fermée puis rouverte** : un point de reprise y a
    /// échoué, et ce catalogue refuse désormais tout. Son propriétaire le
    /// lâche et en ouvre un neuf sur la même base — le chemin d'une reprise
    /// après arrêt brutal. Rien n'est retenté ni rejoué ici.
    #[error("la base doit être rouverte : {0}")]
    MustReopen(String),
}

/// **L'état d'avant d'un lot — relu, ou pas regardé.**
///
/// Un type pour une distinction d'une ligne, parce que l'avoir confondue
/// coûtait une garde. `split_unchanged` rendait une `HashMap` nue, et une carte
/// vide voulait dire deux choses incompatibles : « la table a répondu, aucune
/// de ces lignes n'y est » — des naissances prouvées — et « je n'ai pas pu
/// regarder ». Comme [`Catalog::lifecycle_verdict`] traite une absence d'état
/// d'avant comme une naissance, le second cas **laissait passer n'importe
/// quelle transition déclarée**, en silence. Le commentaire du code le disait
/// déjà — « d'avant sort d'ici, un silence fait passer une transition
/// interdite » — et personne ne l'avait relié au comportement.
///
/// Trouvé le 4 octobre 2026 en auditant les `CatalogEvent::Warning`, et tranché
/// par la règle qui vaut pour toute garde : **une garde qui ne sait pas dit
/// non.**
///
/// La variante `Unknown` de l'entité absente de la configuration est une
/// branche **défensive** : `register_entity` insère dans `config.entities`
/// (`register_entity_adds_to_catalog_entities` l'exige), donc une entité
/// enregistrée dynamiquement n'y passe pas — et les témoins qui le prouvent
/// existent depuis le 27 août : `une_transition_non_declaree_ne_passe_pas`,
/// `une_reingestion_ne_contourne_pas_la_machine_a_etats` et
/// `une_naissance_prend_l_etat_initial_ou_un_etat_declare`, dans
/// `tests/e2e_simple_entity.rs`, tous sur une entité posée après l'ouverture.
pub(crate) enum PreviousState {
    /// La table a été interrogée et a répondu. Un uuid absent de la carte est
    /// une **naissance prouvée** : elle passe, comme avant.
    Read(HashMap<String, String>),
    /// On n'a pas pu regarder, et on dit pourquoi. Aucune naissance ne peut
    /// être prouvée, donc aucune transition ne peut être vérifiée.
    Unknown(String),
}

/// Le verdict de la machine à états pour une ligne (`Catalog::lifecycle_verdict`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LifecycleVerdict {
    /// L'état ne change pas : rien à vérifier.
    Same,
    /// Une naissance dans un état déclaré, ou une transition déclarée.
    Allowed,
    /// Refusé, avec la cause et ce qui aurait été permis.
    Refused(String),
}

// Re-export result types (defined in records.rs, used widely)
pub use crate::records::{DeleteResult, UpdateResult, UpdateStatus};

/// Stats returned by [`Catalog::reindex()`].
#[derive(Debug, Clone)]
pub struct ReindexStats {
    pub entity: String,
    pub records_processed: usize,
}

// ─── Catalog ───────────────────────────────────────────────────────────────

/// Internal cumulative drain counters (not reset on clear).
#[derive(Debug, Default)]
struct DrainCounters {
    total_queued: usize,
    total_processed: usize,
    total_failed: usize,
    flush_count: usize,
}

/// Les genres d'index dont l'ouverture ou la création peut échouer
/// ([`Catalog::index_failures`]).
pub const PLEIN_TEXTE_INDEX: &str = "plein texte";
pub const CREUX_INDEX: &str = "creux";
pub const VECTEUR_INDEX: &str = "vecteurs";

pub struct Catalog {
    // ⚠️ ORDRE DE DÉCLARATION SIGNIFICATIF — Rust droppe les champs dans cet
    // ordre. `conn` doit rester **en dernier**, après tout ce qui peut
    // l'appeler pendant sa propre destruction : `fts_handles` et
    // `sparse_handles` détiennent des index adossés au `blob_store`, lequel
    // écrit à travers cette connexion.
    //
    // `conn` était déclaré en premier ; la connexion C++ était donc détruite
    // avant les index. Ça n'a pas produit de crash une fois lucivy corrigé
    // (6e6bd24 rend le handle inerte après `close()`), mais ça reposait sur le
    // fait que personne n'appelle le store pendant le drop — une garantie
    // qu'on ne veut pas devoir supposer.
    embedder: Option<Arc<dyn Embedder>>,
    publication_failure: Arc<crate::connection::ConnectionLifecycle>,
    sparse_embedder: Option<Arc<dyn SparseEmbedder>>,
    /// The sparse service's budget for the highlighting (`highlights.sparse_timeout_ms` of the manifest).
    highlight_sparse_timeout: Option<std::time::Duration>,
    /// Cross-encoder optionnel (doc 29, chantier 3) — `SearchOptions.rerank`.
    reranker: Option<Arc<dyn crate::reranker::Reranker>>,
    /// OCR (chantier 4) : exposé aux graphes comme service `"ocr"`.
    ocr: Option<Arc<dyn crate::ocr::Ocr>>,
    /// LLM décodeur (étape 1) : exposé aux graphes comme service `"llm"`.
    llm: Option<Arc<dyn crate::llm::Llm>>,
    dual_embedder: Option<Arc<dyn DualEmbedder>>,
    /// **Le retard de l'index sur le disque**, par cellule : noté par la
    /// montre de fichiers, effacé par la réindexation, dit par les lectures.
    /// Sous son propre verrou : la montre n'attend jamais le catalogue.
    file_lag: Arc<retard::Lag>,
    config: CatalogConfig,
    /// Typed pending work queue. Populated by create()/link()/update()/delete(),
    /// consumed by build_ingestion_graph() → drain().
    pending: PendingWork,
    /// Les écritures acceptées restent attachées à leur cellule lors des
    /// bascules, y compris celles empruntées pour une lecture explicite.
    parked_pending: HashMap<crate::scope::Scope, PendingWork>,
    /// **Un indice, pas une vérité** : a-t-on drainé sans l'étage GPU depuis
    /// le dernier rattrapage ?
    ///
    /// Il sert à éviter un balayage de table dans le cas nominal — sans lui,
    /// chaque recherche exigeant le dense paierait un `SELECT … LIMIT` qui, ne
    /// trouvant rien, parcourt tout. La vérité, elle, reste dans la base : si
    /// cet indice se trompe (un autre processus a créé de la dette), la
    /// recherche le dit quand même par `expliquer_le_silence_d_un_signal`.
    /// C'est pour ça qu'il a le droit d'être approximatif.
    peut_devoir_un_embarquement: bool,
    /// **La bascule d'index public déclarée par une migration** (1b) : l'entité et l'index public
    /// qu'elle prend. Posée le temps d'un seul enregistrement par
    /// [`Catalog::basculer_l_index_public_par_migration`] ; hors d'elle, la garde de
    /// `register_entity` refuse tout changement d'index public sur une entité peuplée.
    bascule_declaree: Option<(String, Option<String>)>,
    /// Le mot « embarquement demandé, embarqueur absent » est-il déjà dit ?
    /// Une fois par catalogue : chaque paquet le redirait.
    absent_signale: std::sync::atomic::AtomicBool,
    /// **Une transaction de l'appelant est ouverte** (`set_in_transaction`) :
    /// aucun DDL ne part plus d'ici — les index vectoriels ne tombent pas et
    /// ne se rebâtissent pas, le rattrapage d'embarquement attend. Une
    /// annulation emporterait sinon le schéma avec les lignes.
    in_transaction: bool,
    /// La fusion des éventails levée ou baissée pour ce montage
    /// ([`Self::set_fanout`]) ; `None` : ce que déclare le dialecte.
    fanout: Option<bool>,
    /// Le saut en deux temps levé ou baissé pour ce montage
    /// ([`Self::set_two_step_hops`]) ; `None` : ce que déclare le dialecte.
    two_step_hops: Option<bool>,
    /// Garder les points de reprise du dataflow dans une transaction
    /// ([`set_checkpoints_in_transaction`](Self::set_checkpoints_in_transaction)) ;
    /// coupés par défaut.
    checkpoints_in_transaction: bool,
    /// **Une première indexation en cours** (`begin_fresh_ingest`) : les
    /// entités dont la table était vide à son début, les uuids que cette
    /// indexation y a déjà écrits, et la marque de session que leurs lignes
    /// portent dès leur naissance.
    fresh_ingest: Option<FreshIngest>,
    /// **La poussée des blobs du plein texte est retenue** (`defer_blob_push`) :
    /// les segments lucivy restent dans le tampon, et partent en une fois
    /// (`push_deferred_blobs`).
    defer_blob_push: bool,
    /// **The derivations are held back** (`defer_derivations`): during the batches of a first index, the derived
    /// entities of a batch (`ScopeContent` for the code) are queued here with their debt, not drained, so that the
    /// relations are posed first; `release_deferred_derivations` drains them after.
    defer_derivations: bool,
    /// The derivations held back by `defer_derivations`, in the order they came.
    deferred_derivations: Vec<crate::records::Derivation>,
    /// **Les tables de nœuds repliées sur MERGE dans la transaction en
    /// cours** : elles y restent jusqu'à sa validation. Le moteur refuse un
    /// COPY dans une table où la même transaction a déjà inséré des lignes
    /// hors COPY (NodeTable::COPY_AFTER_UNCOMMITTED_INSERTS) — leurs décalages
    /// provisoires se recouvraient, et une recherche par clé plantait.
    merge_in_transaction: HashSet<String>,
    /// **Le plein texte d'un lot en transaction** (`crate::fts_tampon`, L3) :
    /// posé par [`Self::begin_lot`], appliqué par [`Self::commit_lot`] aux
    /// décalages relus, jeté par [`Self::rollback_lot`]. `None` hors d'un lot.
    fts_tampon: Option<Arc<crate::fts_tampon::TamponPleinTexte>>,
    /// Même indice pour la **dette de découpage** : a-t-on posé une mise à
    /// jour au niveau donnée sans redécouper ? La vérité est en base
    /// (`_chunked_hash <> _content_hash`) ; l'indice évite un balayage.
    peut_devoir_un_redecoupage: bool,
    /// **L'indice d'une dette de rendu** : des dérivations ont été mises en
    /// file (et marquées en base) sans qu'un drain les ait rendues, ou ce
    /// processus vient d'ouvrir une base qui a des dérivées et ne sait pas
    /// ce qu'un autre a laissé. `rendre_le_retard` l'efface quand une passe
    /// ne trouve plus rien.
    peut_devoir_un_rendu: bool,
    /// Ce qu'un verbe unitaire rend prêt quand on ne lui dit rien. Voir
    /// [`RegimeEcriture`] : au tick par défaut, par lot quand on le déclare.
    regime_d_ecriture: crate::disponibilite::RegimeEcriture,
    /// **Ouvert en lecture** : ce catalogue lit une base qu'un autre processus
    /// tient, ou que personne ne tient. Il ne pose aucun DDL, ne migre rien,
    /// n'écrit aucune marque, et refuse les verbes d'écriture par une erreur
    /// nommée. Voir [`Catalog::ouvrir_en_lecture`].
    lecture_seule: bool,
    /// Combien de troncatures d'embarquement ont **déjà été dites**. Le modèle
    /// compte depuis son ouverture ; c'est ici qu'on sait ce qui est neuf.
    troncatures_signalees: usize,
    /// Texts cut in characters by a service client, already reported.
    char_truncations_reported: usize,
    drain_counters: DrainCounters,
    /// **The links dropped for lack of an end** since the last [`Self::take_dangling_links`] (21 November 2026): a
    /// link whose start or end is in no table is not written. The drain's link node counts them here, and says them
    /// in its warnings with an example; they were dropped without a word.
    dangling_links: Arc<std::sync::atomic::AtomicUsize>,
    event_bus: EventBus,
    /// Simple entity configs (registerEntity API). Separate from KB metadata.
    entity_configs: HashMap<String, crate::config::EntityConfig>,
    /// Les fonctions de verrou déclarées par le manifeste
    /// (`workspace.locks_via`) : un scope qui appelle l'une d'elles la
    /// verrouille (LOCKS, à l'ingestion du code). Vide : aucune.
    declared_lock_calls: Vec<String>,
    /// **Les tests par requêtes déclarés** (`workspace.queries_via`),
    /// compilés au montage : à l'ingestion du code, les fichiers de test
    /// marqués, REGISTERS et QUERIES posées. `None` : rien n'est relié.
    #[cfg(feature = "code")]
    declared_queries: Option<Arc<crate::queries_via::CompiledQueriesVia>>,
    /// **Les modèles que ce processus sait enregistrés**, en plus de ce que la
    /// méta rend. Un modèle qu'on vient d'enregistrer *est* enregistré, quoi
    /// que la base réponde ensuite — et une connexion factice ne répond rien.
    /// C'est aussi ce qui évite une lecture de méta à chaque recherche.
    embedding_models_cache: std::sync::Mutex<Vec<crate::embedding_storage::EmbeddingModelEntry>>,
    /// **Un modèle enregistré ici doit tout embarquer.** `peut_devoir_un_embarquement`
    /// note une dette créée par *ce* processus en posant des chunks ; celle-ci
    /// naît autrement — un modèle neuf a un retard de 100 % sans qu'une ligne
    /// ait bougé — et la porte du rattrapage doit la voir. Atomique parce que
    /// l'enregistrement se fait derrière `&self`.
    embedding_model_registered_here: std::sync::atomic::AtomicBool,
    /// La cellule (org, project) courante : stampe l'ingestion, sélectionne
    /// les index, filtre la recherche par défaut (doc 37).
    scope: crate::scope::Scope,
    /// Handles des autres cellules déjà ouvertes (un index par cellule, doc 37
    /// §2.2). `fts_handles`/`sparse_handles` sont ceux de la cellule courante ;
    /// `set_scope` les échange avec ceux-ci.
    parked_fts: HashMap<crate::scope::Scope, HashMap<String, Arc<lucivy_core::sharded_handle::ShardedHandle>>>,
    parked_sparse: HashMap<crate::scope::Scope, HashMap<String, Arc<sparse_vector::handle::SparseHandle>>>,
    /// Vrai dès que la base héberge (ou a hébergé) plus d'une cellule : le
    /// filtre vectoriel par colonnes de scope n'est ajouté que dans ce cas —
    /// le mono-tenant garde le chemin HNSW sans projection.
    multi_cell: bool,
    /// **Les générations** (2a′) : les tables qui en portent, et ce que lisent les lectures sans
    /// vue. `None` pour une base de la forme d'avant, qui se lit comme avant.
    pub(crate) generations: Option<crate::generations::Visibilite>,
    /// **La naissance des clés de `Scope` de l'écriture en cours** (2a′-2) : clé → rang de naissance de
    /// la ligne à écrire, décidé par l'écrivain avant l'ingestion. Les calculs d'uuid par clé de
    /// l'ingestion la lisent ; vide hors d'une écriture.
    // Lu par l'écrivain du code (`code`, `code_sync`) seul : sans la feature, personne n'y écrit ni ne le lit.
    #[cfg_attr(not(feature = "code"), allow(dead_code))]
    pub(crate) naissances: std::collections::HashMap<String, i64>,
    /// **The write in another layer** (2a′-3, lot 1, [`Catalog::write_in_layer`]): the backend's visibility set
    /// aside while `generations` is the written layer's, its pinned parent, and the files it rewrote (the
    /// tombstones of its generation). `None` outside such a write.
    pub(crate) layer_write: Option<LayerWriteState>,
    /// Les arêtes entrantes recopiées depuis la dernière publication (page 06, § 9).
    pub(crate) recopies_en_attente: usize,
    /// **La version de l'analyse** (page 06, § 13) : le parseur, les règles de rag3weaver et le gabarit
    /// du code, hachés. Posée par l'enregistrement du schéma du code ; vide sans lui.
    #[cfg_attr(not(feature = "code"), allow(dead_code))]
    pub(crate) version_de_l_analyse: String,
    initialized: bool,
    embedding_cache: HashMap<String, Vec<f32>>,
    /// Cache mapping entity UUIDs to rag3db internal node IDs.
    /// Populated by InsertRecordNode on each INSERT via RETURN ID(n).
    node_id_cache: Arc<RwLock<NodeIdCache>>,
    /// Les uuids qu'une synchronisation a vraiment posés, par table
    /// ([`Catalog::begin_proving_presence`]) ; `None` hors de ce temps.
    proven_present: Option<crate::dataflow::record_nodes::ProvenPresent>,
    /// Cached chunkers keyed by config to avoid re-instantiation.
    chunker_cache: HashMap<ChunkerConfig, Chunker>,
    /// Checkpoint store for crash-recovery of drain executions.
    checkpoint_store: Option<Arc<dyn CheckpointStore>>,
    /// BlobStore backed by rag3db for lucivy/sparse index persistence.
    /// CypherBlobStore when sync_conn is set, MemBlobStore fallback for in-memory DBs.
    blob_store: Option<Arc<dyn BlobStore>>,
    /// The same store, typed: the handles see it as `dyn BlobStore`, the
    /// `Catalog` needs the concrete type to call `flush()` at drain boundaries.
    blob_buffer: Option<Arc<BufferedBlobStore<CypherBlobStore>>>,
    /// Sparse vector index handles, keyed by table name (e.g. "Product_Chunk").
    sparse_handles: HashMap<String, Arc<sparse_vector::handle::SparseHandle>>,
    /// Les fautes armées par un témoin sur **ce** catalogue ([`crate::fautes_de_test`]).
    fautes_de_test: crate::fautes_de_test::FautesDeTest,
    /// Le seuil du COPY des liens réglé sur ce catalogue ([`Self::set_link_copy_threshold`]).
    link_copy_threshold: Option<usize>,
    /// Les fichiers par paquet réglés sur ce catalogue ([`Self::set_file_batch_size`]).
    file_batch_size: Option<usize>,
    /// Le journal du drain en cours ([`crate::ecritures`]) : ce que ses nœuds
    /// ont réellement écrit, publié au succès.
    journal_des_ecritures: crate::ecritures::Ecritures,
    /// Les événements d'écriture **retenus** tant qu'une transaction est
    /// ouverte : publiés au commit, jetés au rollback (une réaction ne doit
    /// jamais réagir à une écriture défaite).
    evenements_retenus: Vec<CatalogEvent>,
    /// Les fenêtres de retenue ouvertes hors transaction
    /// ([`Self::avec_retenue`]) : une écriture en plusieurs temps
    /// (la ré-indexation d'un fichier délie puis repose) s'annonce en état net.
    fenetres_de_retenue: usize,
    /// Ce que les fenêtres ont retenu, à part de la transaction.
    evenements_de_la_fenetre: Vec<CatalogEvent>,
    /// **Les déliaisons en file**, par (relation, de, vers) : un `link` n'y
    /// cherche que sa paire, en O(1), et ne parcourt la file que pour une
    /// annulation réelle. Sans lui, N liens en file coûtaient O(N²), et encore
    /// O(N²) tant qu'une seule déliaison attendait (73, 19 octobre). Un
    /// sur-ensemble : une entrée drainée depuis coûte un parcours, puis sort
    /// (l'index est recalculé à chaque passage dans [`Self::annuler_en_file`]).
    deliaisons_en_file: HashSet<(String, String, String)>,
    /// Index FTS lucivy v3, un par table. Ouverture **paresseuse** : ouvrir un
    /// index Blob télécharge tout l'index, donc on ne le fait qu'au premier
    /// usage réel de la table (cf doc 04 de la passation lucivy).
    fts_handles: HashMap<String, Arc<lucivy_core::sharded_handle::ShardedHandle>>,
    /// Les dossiers du mode `FtsStorage::Files`, gardés pour les rendre
    /// durables à chaque vidage.
    fts_files: Vec<Arc<crate::fts_directory::FtsShardStorage>>,
    /// Les tables dont le dossier du plein texte a été jeté à l'ouverture
    /// (génération qui n'est pas celle de la base) : à rebâtir depuis les
    /// lignes, hors transaction (`open_fts_handles_for`).
    fts_rebuild: HashSet<String>,
    /// **Les index qui n'ont pas pu s'ouvrir ou se créer**, par (genre, table),
    /// avec leur raison (19 octobre 2026) : jusque-là dits sur stderr seulement,
    /// et l'indexation annonçait « plein texte prêt » sur un index absent. Lus
    /// par l'état de l'index ([`Catalog::index_failures`]) et par `run_index`.
    index_echecs: std::sync::Mutex<BTreeMap<(String, String), String>>,
    /// Le dernier décalage de ligne indexé par le rebâti, par table.
    fts_rebuild_cursor: HashMap<String, i64>,
    /// **La génération promise** (mode fichiers) : posée en base avant toute
    /// écriture de lignes (`fts_promesse` = le jeton de ce processus),
    /// levée quand les fichiers sont synchronisés et marqués. Une promesse
    /// d'un autre processus trouvée à l'ouverture dit qu'un arrêt est tombé
    /// entre les lignes et le plein texte.
    fts_promise: std::sync::atomic::AtomicBool,
    fts_promise_token: String,
    /// Une synchronisation par paquet en transaction est en cours (lucivy 4.4, (A)) : ses lignes et la marque de
    /// génération du plein texte se valident ensemble, et une promesse faite pendant elle le dit.
    packet_sync: bool,
    /// Une promesse d'un autre processus, trouvée quand ce processus a posé
    /// la sienne par-dessus : à reprendre à l'ouverture des index.
    fts_promise_orphan: std::sync::atomic::AtomicBool,
    /// Topologie de stockage des index FTS. Voir [`crate::fts_handle::FtsStorage`] :
    /// (a) blob-backed rematérialise tout à chaque ouverture, (b) copie locale
    /// durable + deltas ne le fait jamais. Décision d'archi, pas un réglage.
    fts_storage: crate::fts_handle::FtsStorage,
    /// Le stockage du plein texte a-t-il été posé par l'appelant
    /// ([`set_fts_storage`](Self::set_fts_storage)) ? Sinon, l'initialisation
    /// le choisit ([`choisir_le_stockage_du_plein_texte`](Self::choisir_le_stockage_du_plein_texte)).
    fts_storage_pose: bool,
    fts_positions: bool,
    /// The bounds of lucivy's lookup cache for the indexes this catalog creates (`fts.lookup_cache`).
    fts_lookup_cache: crate::backend::FtsLookupCache,
    /// **L'identité de cet écrivain**, pour que sa marque de travail en attente
    /// ne se confonde pas avec celle d'un autre processus. Tirée à la
    /// construction : deux catalogues du même programme sont deux écrivains.
    writer_id: String,
    /// La marque est-elle posée en base ? Évite un aller-retour par
    /// enregistrement : on n'écrit qu'à la **transition** file vide → non vide.
    marque_posee: bool,
    /// **Ce que la marque dit qu'on doit**, table par table — la dernière
    /// dette publiée. Sert à ne réécrire la marque que quand elle change.
    dette_publiee: BTreeMap<String, crate::disponibilite::Disponibilites>,
    /// Base directory for sparse/FTS mmap caches.
    cache_base: PathBuf,
    /// Sync connection for BlobStore (avoids async→sync bridge).
    sync_conn: Option<Arc<dyn SyncDbConnection>>,
    /// **La connexion de lecture** (`DbConnection::read_connection`) : les
    /// lectures d'outil y passent en auto-commit et voient l'état validé, sans
    /// jamais tourner dans une transaction ouverte par l'écrivain sur `conn`.
    /// `None` : elles passent par `conn`.
    read_conn: Option<Arc<dyn DbConnection>>,
    /// **Le pool des instantanés** (L6) : une connexion de lecture par appel
    /// d'outil en vol, chacune en transaction READ ONLY ; `None` sans
    /// connexions de lecture (PostgreSQL).
    read_pool: Option<Arc<crate::read_pool::ReadPool>>,
    /// **La vue de lecture** (`crate::read_view`), publiée ici quand la forme
    /// change, lue sans ce mutex par les lectures d'outil.
    read_view: Arc<crate::read_view::ReadViewCell>,
    /// Une cellule empruntée le temps de `dans_la_cellule` : la vue ne se
    /// publie pas pendant ce temps (elle figerait les index d'une autre
    /// cellule).
    cellule_empruntee: bool,
    /// **Les sessions de synchronisation ouvertes**, par (cellule, entité) :
    /// valeurs du périmètre en JSON → identifiant. Lu une fois depuis
    /// `_catalog_meta`, oublié à chaque ouverture, abandon ou fin. Hypothèse
    /// nommée : une base n'a qu'un processus écrivain, donc aucun autre ne
    /// peut ouvrir une session à l'insu de ce cache.
    pub(crate) sessions_ouvertes: HashMap<String, HashMap<String, String>>,
    /// Vrai pendant l'application d'une fin : ses propres écritures (les
    /// transitions) ne sont pas des vues et ne marquent pas.
    pub(crate) dans_une_fin: bool,
    /// **Les chargements en masse refusés**, repris par le chemin lent : la
    /// cause de chacun, relevée dans les avertissements des drains. Un repli
    /// muet a coûté 200 s sur 643 au dépôt entier sans que personne le voie
    /// (3 octobre 2026) ; il se compte maintenant, et la synchronisation le
    /// dit dans son rapport ([`Catalog::take_bulk_load_refusals`]).
    replis_en_masse: Vec<String>,
    /// Fail injection for testing: if set, the named node will fail during checkpoint execution.
    fail_node: Option<String>,
    /// Schema dialect for multi-backend DDL/DML generation.
    dialect: Arc<dyn crate::dialect::SchemaDialect>,
    /// Search backend for multi-backend search operations.
    search_backend: Option<Arc<dyn crate::search_backend::SearchBackend>>,
    /// Le moteur de recherche est celui du catalogue (`Rag3dbSearchBackend`
    /// sur sa connexion), et non un moteur posé du dehors : la vue de lecture
    /// en bâtit alors un sur la connexion de lecture.
    search_backend_par_defaut: bool,
    /// Qui sert le plein texte. Voir [`MoteurTexte`].
    moteur_texte: MoteurTexte,

    // Déclaré en dernier : voir la note d'ordre de drop en tête de struct.
    conn: Arc<dyn DbConnection>,
}

/// Combien de chunks une passe de rattrapage prend par table.
///
/// Une borne, pas un réglage de performance : une base qui doit des millions de
/// chunks doit pouvoir avancer par morceaux sans tout tenir en mémoire ni
/// monopoliser la carte. Ce qui dépasse est repris à la passe suivante.
pub const RATTRAPAGE_PAR_PASSE: usize = 512;

/// **The mark of held derivations** (`_catalog_meta`): set in the transaction of the first batch of a first index
/// that holds its derivations until after the relations (decision C), cleared when they are rendered. Left behind by
/// a pass that died, it says the base owes derived content (the full text of the code) for batches already
/// validated: the next writer renders it ([`Catalog::repair_held_derivations`]), and the state says « to rebuild »
/// meanwhile. It lives in the base, not in the journal of the `index` command: `sync_source` (the watch, a resume)
/// writes no such journal, and a catalogue that reopens reads none.
pub const DERIVATIONS_HELD_KEY: &str = "derivations_held";

/// **Au-delà, tomber l'index HNSW et le reconstruire coûte moins que d'y
/// insérer ligne à ligne.**
///
/// Mesuré par l'optimiseur le 7 septembre 2026 (c85748da4,
/// `docs/optimiseur/7-septembre-2026-21h56/01`) : insérer dans un HNSW plein
/// coûte 3 à 5 ms par chunk de plus qu'index tombé ; reconstruire coûte 4,9 s
/// en 384 et 9,4 s en 768 sur 21 778 chunks. Le point mort est vers 1 500
/// chunks (384) et 2 000 (768). Par **colonne**, puisqu'il y en a une par
/// modèle : un rattrapage qui doit plus que ça sur une table tombe l'index de
/// sa colonne avant, et le reconstruit quand le retard est soldé.
pub const fn rebuild_threshold(dim: usize) -> usize {
    if dim <= 384 { 1_500 } else { 2_000 }
}

/// Clé de `_catalog_meta` : le choix du premier index et sa raison.
/// **A write in a layer** (2a′-3, lot 1): the layer (its stable id) and its parent pinned at a rank, `None` for a
/// root (a history layer without a parent branch).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerWrite {
    pub layer: String,
    pub parent: Option<(String, i64)>,
}

/// See [`Catalog::layer_write`].
#[derive(Debug)]
pub(crate) struct LayerWriteState {
    backend: Option<crate::generations::Visibilite>,
    parent: Option<(String, i64)>,
    /// The paths of the files the writer rewrote in the layer (`File.path`, `Scope.file_path`).
    pub(crate) files: std::collections::BTreeSet<String>,
    backend_births: std::collections::HashMap<String, i64>,
    backend_copied_edges: usize,
    /// The tombstones the write sets itself ([`Catalog::set_layer_tombstones`]): a work layer names its dirty
    /// files exactly, without the union with its earlier generations.
    tombstones: Option<std::collections::BTreeSet<String>>,
}

/// La clé méta de l'arbre indexé (racine, commit, heure) : voir
/// [`Catalog::note_indexed_tree`].
pub const INDEXED_TREE_KEY: &str = "indexed_tree";

/// La clé méta de l'arbre indexé d'une cellule : deux cellules peuvent
/// indexer deux arbres (marche 1 bis).
fn indexed_tree_key(cell: &crate::scope::Scope) -> String {
    format!("{INDEXED_TREE_KEY}:{}/{}", cell.org, cell.project)
}

/// The key of a layer's indexed tree: the cell's for the backend's layer.
fn indexed_tree_key_of_layer(cell: &crate::scope::Scope, layer: &str) -> String {
    if layer == crate::generations::COUCHE_DU_BACKEND {
        indexed_tree_key(cell)
    } else {
        format!("{}@{layer}", indexed_tree_key(cell))
    }
}

/// **L'arbre et le commit de `root`** : la racine, le commit court, des
/// modifications non commitées ou non, l'heure. Lance `git` : à appeler sans
/// tenir le verrou du catalogue, puis [`Catalog::note_indexed_tree`].
pub fn indexed_tree_of(root: &str) -> serde_json::Value {
    let git = |args: &[&str]| -> Option<String> {
        let out = std::process::Command::new("git").arg("-C").arg(root).args(args).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    let commit = git(&["rev-parse", "--short", "HEAD"]).unwrap_or_default();
    // La branche : `HEAD` détaché n'en a pas (null).
    let branch = git(&["rev-parse", "--abbrev-ref", "HEAD"]).filter(|b| !b.is_empty() && b != "HEAD");
    let status = git(&["status", "--porcelain", "--untracked-files=no"]).unwrap_or_default();
    let dirty_paths = status.lines().filter(|l| !l.trim().is_empty()).count();
    // The blob of each modified path as it was indexed (`-` when deleted): a view without a watch compares the tree to
    // it, so a file indexed modified and unchanged since is not behind (ticket of 18 November 2026).
    let mut dirty_blobs = serde_json::Map::new();
    // `git` above trims its output, which eats the leading blank of a first ` M path`: the paths read untrimmed.
    let brut = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["status", "--porcelain", "--untracked-files=no"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    for chemin in crate::views::status_paths(&brut) {
        let blob = git(&["hash-object", "--", &chemin]).unwrap_or_else(|| "-".to_string());
        dirty_blobs.insert(chemin, serde_json::Value::String(blob));
    }
    // The untracked files the index takes (not ignored), with their blob: a view without a watch counts them too.
    let mut untracked_blobs = serde_json::Map::new();
    for chemin in crate::views::untracked_paths(root) {
        let blob = git(&["hash-object", "--", &chemin]).unwrap_or_else(|| "-".to_string());
        untracked_blobs.insert(chemin, serde_json::Value::String(blob));
    }
    serde_json::json!({ "root": root, "commit": commit, "branch": branch, "dirty": dirty_paths > 0, "dirty_paths": dirty_paths, "dirty_blobs": dirty_blobs, "untracked_blobs": untracked_blobs, "at_ms": retard::now_ms() })
}
pub const EMBEDDING_CHOICE_KEY: &str = "embedding_choice";

/// Clé de `_catalog_meta` : le dernier compte des morceaux enregistrés sans
/// texte ([`Catalog::chunks_sans_texte`]).
pub const CHUNKS_SANS_TEXTE_KEY: &str = "chunks_without_text";
/// La méta des comptes du plein texte relevés à la fin du dernier index.
pub const COMPTES_DU_PLEIN_TEXTE_KEY: &str = "fts_counts_at_index_end";
/// **The files set aside at the last index, by rule** (Lucie, 20 November 2026: the state names them).
pub const FICHIERS_ECARTES_KEY: &str = "files_set_aside_at_index_end";
/// La note de la dernière maintenance nocturne du plein texte (`Catalog::fts_maintenance_nocturne`).
pub const FTS_MAINTENANCE_KEY: &str = "fts_maintenance_last";

/// Ce que `embedding_choice` porte : le modèle, la phrase qui l'a décidé, et
/// quand. Pour qui se demandera dans six mois pourquoi cet index est en 107m.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EmbeddingChoiceRecord {
    pub model: String,
    pub reason: String,
    /// Millisecondes depuis l'époque.
    pub at: u64,
}

/// **Le dossier des caches d'index** (8 novembre 2026, ticket « les tests ne
/// nettoient pas leurs dossiers temporaires ») : les blobs des index creux et
/// plein texte, matérialisés depuis la base pour être mappés en mémoire, et
/// reconstruits depuis elle. `RAG3WEAVER_CACHE_DIR` s'il est donné, sinon
/// `<cache XDG>/rag3weaver/cache` ; `temp_dir()` seulement sans dossier de
/// cache (ni HOME ni XDG). Plus `/tmp` par défaut : sur ces postes, c'est de la
/// mémoire vive, et ce qu'un processus tué y laisse y reste. Les crates des
/// index y posent ensuite `<pid>/<index>_<n>`.
pub fn index_cache_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("RAG3WEAVER_CACHE_DIR").map(PathBuf::from).filter(|p| p.is_absolute()) {
        return d;
    }
    crate::commande::dossier_de_cache()
        .map(|c| c.join("rag3weaver").join("cache"))
        .unwrap_or_else(|| std::env::temp_dir().join("rag3weaver_cache"))
}

/// **Efface les caches d'index des processus morts** sous `base` : chaque
/// dossier `<pid>` dont le processus n'existe plus. Ses dossiers, un processus
/// les efface en fermant ses index ; un kill ou un crash les laisse. Le dossier
/// de ce processus, celui d'un vivant, et celui d'un pid dont l'état ne se lit
/// pas restent. Rend combien sont effacés.
pub fn sweep_dead_index_caches(base: &std::path::Path) -> usize {
    let Ok(lus) = std::fs::read_dir(base) else { return 0 };
    let moi = std::process::id();
    let mut effaces = 0;
    for e in lus.filter_map(Result::ok) {
        let Some(pid) = e.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
        if pid == moi || !e.path().is_dir() || !processus_mort(pid) {
            continue;
        }
        match std::fs::remove_dir_all(e.path()) {
            Ok(()) => effaces += 1,
            Err(err) => eprintln!("[catalog] le cache d'index du processus mort {pid} ne s'efface pas ({}) : {err}", e.path().display()),
        }
    }
    effaces
}

/// Un pid mort, quand l'état se lit (`daemon_lifecycle::pid_state`) ; sans la
/// feature qui le lit, aucun ne l'est : rien n'est effacé.
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
fn processus_mort(pid: u32) -> bool {
    crate::daemon_lifecycle::pid_state(pid) == Some(false)
}

#[cfg(not(all(feature = "daemon", feature = "rag3db-native")))]
fn processus_mort(_pid: u32) -> bool {
    false
}

/// Le balayage, une fois par dossier et par processus : un catalogue s'ouvre
/// souvent (chaque test, chaque backend), le dossier ne se relit qu'une fois.
fn sweep_dead_index_caches_once(base: &std::path::Path) {
    static VUS: std::sync::OnceLock<Mutex<HashSet<PathBuf>>> = std::sync::OnceLock::new();
    let premier = VUS.get_or_init(Default::default).lock().unwrap_or_else(|p| p.into_inner()).insert(base.to_path_buf());
    if premier {
        let n = sweep_dead_index_caches(base);
        if n > 0 {
            eprintln!("[catalog] {n} cache(s) d'index de processus morts effacé(s) sous {}", base.display());
        }
    }
}

impl Catalog {
    /// La lecture d'une clé de méta, sur une connexion donnée : celle du
/// catalogue, ou celle de la vue de lecture.
pub(crate) fn read_meta_key_on(dialect: &dyn crate::dialect::SchemaDialect, conn: &dyn DbConnection, key: &str) -> Result<Option<String>, CatalogError> {
    let stmt = dialect.load_meta_by_prefix("prefix");
    let result = conn.execute_with_params(
        &stmt,
        &[QueryParam::new("prefix", CypherValue::String(key.to_string()))],
    ).map_err(|e| CatalogError::DbError(e.to_string()))?;
    for row in &result.rows {
        if let (Some(CypherValue::String(k)), Some(CypherValue::String(v))) = (row.get(0), row.get(1)) {
            if k == key {
                return Ok(Some(v.clone()));
            }
        }
    }
    Ok(None)
}

/// Les fils d'exécution de la connexion de lecture (`RAG3WEAVER_READ_THREADS`,
/// 2 par défaut) : assez pour une lecture d'outil, sans affamer l'écrivain.
fn read_threads() -> u64 {
    std::env::var("RAG3WEAVER_READ_THREADS").ok().and_then(|v| v.parse().ok()).unwrap_or(2)
}

// ── Lifecycle ───────────────────────────────────────────────────────

    pub fn new(
        conn: Box<dyn DbConnection>,
        embedder: Box<dyn Embedder>,
        config: CatalogConfig,
    ) -> Self {
        Self::with_embedding_capability(conn, Some(Arc::from(embedder)), config)
    }

    /// Un catalogue lexical sans modèle dense configuré. Contrairement à
    /// `AbsentEmbedder`, cette absence ne déclare ni stockage ni dette dense.
    pub fn without_embedding_model(conn: Box<dyn DbConnection>, config: CatalogConfig) -> Self {
        Self::with_embedding_capability(conn, None, config)
    }

    fn with_embedding_capability(
        conn: Box<dyn DbConnection>,
        embedder: Option<Arc<dyn Embedder>>,
        config: CatalogConfig,
    ) -> Self {
        let publication_failure = Arc::new(crate::connection::ConnectionLifecycle::default());
        let inner: Arc<dyn DbConnection> = Arc::from(conn);
        let conn: Arc<dyn DbConnection> = Arc::new(crate::connection::RevocableConnection::new(inner, publication_failure.clone()));
        let read_conn = conn.read_connection(Self::read_threads());
        let read_pool = crate::read_pool::ReadPool::new(conn.clone(), Self::read_threads());
        Self {
            read_view: Default::default(),
            cellule_empruntee: false,
            read_conn,
            read_pool,
            conn,
            embedder,
            publication_failure,
            sparse_embedder: None,
            highlight_sparse_timeout: None,
            reranker: None,
            ocr: None,
            llm: None,
            dual_embedder: None,
            config,
            pending: PendingWork::new(),
            parked_pending: HashMap::new(),
            peut_devoir_un_embarquement: false,
            bascule_declaree: None,
            absent_signale: std::sync::atomic::AtomicBool::new(false),
            in_transaction: false,
            fanout: None,
            two_step_hops: None,
            checkpoints_in_transaction: false,
            fresh_ingest: None,
            defer_blob_push: false,
            defer_derivations: false,
            deferred_derivations: Vec::new(),
            merge_in_transaction: HashSet::new(),
            fts_tampon: None,
            peut_devoir_un_redecoupage: false,
            peut_devoir_un_rendu: false,
            regime_d_ecriture: crate::disponibilite::RegimeEcriture::default(),
            lecture_seule: false,
            troncatures_signalees: 0,
            char_truncations_reported: 0,
            drain_counters: DrainCounters::default(),
            dangling_links: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            // 1024 : un agent émet quelques événements par appel d'outil et
            // par nœud ; un graphe de trace qui draine entre deux tours ne
            // doit pas en perdre. Au-delà, le plus ancien est écarté sans
            // bloquer, et le drain le dit (`EventsMissed`).
            event_bus: EventBus::new(1024),
            entity_configs: HashMap::new(),
            declared_lock_calls: Vec::new(),
            #[cfg(feature = "code")]
            declared_queries: None,
            embedding_models_cache: std::sync::Mutex::new(Vec::new()),
            embedding_model_registered_here: std::sync::atomic::AtomicBool::new(false),
            scope: crate::scope::Scope::default(),
            file_lag: Arc::new(retard::Lag::new()),
            parked_fts: HashMap::new(),
            parked_sparse: HashMap::new(),
            multi_cell: false,
            generations: None,
            naissances: std::collections::HashMap::new(),
            layer_write: None,
            recopies_en_attente: 0,
            version_de_l_analyse: String::new(),
            initialized: false,
            embedding_cache: HashMap::new(),
            node_id_cache: Arc::new(RwLock::new(NodeIdCache::new())),
            proven_present: None,
            chunker_cache: HashMap::new(),
            checkpoint_store: None,
            blob_store: None,
            blob_buffer: None,
            sparse_handles: HashMap::new(),
            fautes_de_test: Default::default(),
            link_copy_threshold: None,
            file_batch_size: None,
            journal_des_ecritures: Default::default(),
            evenements_retenus: Vec::new(),
            fenetres_de_retenue: 0,
            evenements_de_la_fenetre: Vec::new(),
            deliaisons_en_file: HashSet::new(),
            fts_handles: HashMap::new(),
            fts_files: Vec::new(),
            fts_rebuild: HashSet::new(),
            index_echecs: Default::default(),
            fts_rebuild_cursor: HashMap::new(),
            fts_promise: std::sync::atomic::AtomicBool::new(false),
            fts_promise_orphan: std::sync::atomic::AtomicBool::new(false),
            fts_promise_token: format!("{}-{}", std::process::id(), crate::dataflow::checkpoint::timestamp_ms()),
            packet_sync: false,
            fts_storage: Default::default(),
            fts_storage_pose: false,
            fts_positions: false,
            fts_lookup_cache: Default::default(),
            writer_id: crate::uuid::hashsafe_uuid(
                "_writer",
                &[&format!("{:?}", std::time::SystemTime::now()), &format!("{:?}", std::thread::current().id())],
            ),
            marque_posee: false,
            dette_publiee: BTreeMap::new(),
            cache_base: {
                let base = index_cache_dir();
                sweep_dead_index_caches_once(&base);
                base
            },
            sync_conn: None,
            sessions_ouvertes: HashMap::new(),
            dans_une_fin: false,
            replis_en_masse: Vec::new(),
            fail_node: None,
            dialect: Arc::new(crate::dialect::Rag3dbDialect),
            search_backend: None,
            search_backend_par_defaut: false,
            moteur_texte: MoteurTexte::Auto,
        }
    }

    /// Set the schema dialect for multi-backend support.
    /// Must be called before `initialize()`. Defaults to `Rag3dbDialect`.
    pub fn set_dialect(&mut self, dialect: Arc<dyn crate::dialect::SchemaDialect>) {
        self.dialect = dialect;
    }

    /// Set the search backend for multi-backend search operations.
    /// If not set, a `Rag3dbSearchBackend` is created automatically in `initialize()`.
    pub fn set_search_backend(&mut self, backend: Arc<dyn crate::search_backend::SearchBackend>) {
        self.search_backend = Some(backend);
    }

    /// **Qui sert le plein texte** : le backend, ou lucivy.
    ///
    /// `Auto` (le défaut) demande au backend. Les deux autres valeurs forcent,
    /// dans un sens comme dans l'autre — c'est une **option**, pas un
    /// remplacement : lucivy reste là et redevient choisissable dès qu'on la
    /// préfère, sur n'importe quel backend qui sait faire les deux.
    ///
    /// À poser avant `initialize()` : c'est à l'ingestion que la décision
    /// coûte, puisqu'elle détermine si un index lucivy s'écrit sur disque.
    pub fn set_moteur_texte(&mut self, moteur: MoteurTexte) {
        self.moteur_texte = moteur;
    }

    /// Le plein texte passe-t-il par le backend ?
    pub fn plein_texte_natif(&self) -> bool {
        match self.moteur_texte {
            MoteurTexte::Lucivy => false,
            MoteurTexte::Natif => true,
            MoteurTexte::Auto => self
                .search_backend
                .as_ref()
                .is_some_and(|b| b.sert_le_plein_texte()),
        }
    }

    /// **Le magasin de blobs**, où vivent les index lucivy et sparse.
    ///
    /// À appeler avant `initialize()`. Sans lui, `initialize()` monte un
    /// [`CypherBlobStore`] — qui parle **Cypher**, et n'a donc rien à faire
    /// devant un backend SQL. Le troisième organe qu'un backend doit fournir,
    /// avec le dialecte et le backend de recherche.
    ///
    /// Il n'est **pas** enveloppé dans un [`BufferedBlobStore`] ici : à
    /// l'appelant de le faire s'il le veut, puisque lui seul sait si son
    /// magasin sait déjà grouper ses écritures.
    pub fn set_blob_store(&mut self, store: Arc<dyn BlobStore>) {
        self.blob_store = Some(store);
    }

    /// Replace the dense embedder with a shared Arc.
    /// Use this to share a single model instance between dense and sparse roles.
    /// Branche un reranker (cross-encoder). Activé par requête via
    /// `SearchOptions.rerank`.
    pub fn set_reranker(&mut self, reranker: Arc<dyn crate::reranker::Reranker>) {
        self.reranker = Some(reranker);
        // Les lectures prennent leurs services dans la vue publiée (lot L2) :
        // un relecteur posé après l'ouverture n'y entrait qu'à la publication
        // suivante, et une demande de reclassement disait « aucun reranker
        // configuré » (vu par le témoin de la pièce 2 de la recherche de l'IDE).
        if self.read_view.current().is_some() {
            self.publish_read_view();
        }
    }

    /// Branche un OCR ; les graphes exécutés par le catalogue le voient
    /// comme service `"ocr"` (`OcrNode`).
    pub fn set_ocr(&mut self, ocr: Arc<dyn crate::ocr::Ocr>) {
        self.ocr = Some(ocr);
    }

    pub fn ocr(&self) -> Option<Arc<dyn crate::ocr::Ocr>> {
        self.ocr.clone()
    }

    /// Branche un LLM ; les graphes exécutés par le catalogue le voient
    /// comme service `"llm"` (`LlmNode`). Le registre de nœuds part avec
    /// lui, sous `"node_registry"` : c'est ce qui alimente `with_tools`,
    /// puisque le catalogue d'outils *est* le registre (`crate::tools`).
    pub fn set_llm(&mut self, llm: Arc<dyn crate::llm::Llm>) {
        self.llm = Some(llm);
    }

    pub fn llm(&self) -> Option<Arc<dyn crate::llm::Llm>> {
        self.llm.clone()
    }

    pub fn set_embedder(&mut self, embedder: Arc<dyn Embedder>) {
        self.embedder = Some(embedder);
    }

    /// Set the sparse embedder (optional). Must be called before `initialize()`.
    /// Accepts `Arc<dyn SparseEmbedder>` to allow sharing with the dense embedder.
    pub fn set_sparse_embedder(&mut self, embedder: Arc<dyn SparseEmbedder>) {
        self.sparse_embedder = Some(embedder);
    }

    /// The time the sparse service has to return its positions before the highlighting falls back.
    pub fn set_highlight_sparse_timeout(&mut self, budget: std::time::Duration) {
        self.highlight_sparse_timeout = Some(budget);
    }

    /// Set the dual embedder (optional). When set, both dense and sparse embeddings
    /// are computed in a single forward pass via `DualEmbedProcessor`.
    /// Must be called before `initialize()`.
    /// **Le même modèle des deux côtés, ou rien.**
    ///
    /// `set_dual_embedder` change ce qui indexe les **documents** ; les
    /// **requêtes** restent embarquées par l'embedder du catalogue
    /// (`embed_query(self.embedder…)`). Un factice d'un côté et un vrai modèle
    /// de l'autre compare deux espaces vectoriels sans rapport — et le pire
    /// est que ça **marche** : pas d'erreur, pas d'avertissement, des scores
    /// plausibles, un classement qui ne veut rien dire.
    ///
    /// Trouvé le 29 août 2026 après trois briques de dichotomie
    /// (`docs/issues/29-08-2026/01`). On refuse désormais au montage : c'est
    /// le seul endroit où l'erreur est encore lisible.
    ///
    /// Un montage qui veut vraiment ça — éprouver la plomberie du dual sans
    /// charger un modèle — le déclare par `CatalogConfig.allow_mock_embedder`.
    /// **Is a dual attached ?** The dense queries go through it when it is.
    pub fn has_dual(&self) -> bool {
        self.dual_embedder.is_some()
    }

    pub fn set_dual_embedder(&mut self, embedder: Arc<dyn DualEmbedder>) {
        self.dual_embedder = Some(embedder);
        self.warn_mock_query_embedder();
    }

    /// **Le même modèle des deux côtés, quand la requête passe par le factice.**
    ///
    /// `Catalog::rechercher` n'embarque la requête avec le **dual** que si les deux
    /// signaux denses sont demandés (`vector` *et* `sparse`) — c'est le seul
    /// cas où un passage suffit pour les deux. Partout ailleurs, `bm25+vector`
    /// compris, elle passe par l'embedder du catalogue.
    ///
    /// Donc un factice en primaire n'est fautif que pour les entités qui ne
    /// demandent pas les deux : leurs documents seraient indexés par le vrai
    /// modèle et leurs requêtes par le factice — deux espaces vectoriels sans
    /// rapport, des scores plausibles et faux, aucune erreur (issue du 29 août
    /// 2026, trouvée après trois briques de dichotomie).
    ///
    /// On ne peut pas trancher au moment où le dual est posé : les entités se
    /// déclarent après. On refuse donc **à l'enregistrement de l'entité**, où
    /// ses signaux sont connus.
    /// **L'avertissement nommé du montage sans service** : sur la sortie
    /// d'erreur, que personne n'a à écouter, et sur le bus.
    fn dire_l_embarqueur_absent(&self) {
        let Some(embedder) = &self.embedder else { return };
        if !embedder.is_absent() {
            return;
        }
        let message = format!(
            "{} (modèle attendu « {} », {} dimensions) — la recherche dense dira « not available »",
            crate::embedder::AVERTISSEMENT_EMBARQUEUR_ABSENT,
            embedder.name(),
            embedder.dim()
        );
        eprintln!("[rag3weaver] {message}");
        self.emit_event(CatalogEvent::Warning { context: "initialize".to_string(), message });
    }

    fn warn_mock_query_embedder(&self) {
        let Some(embedder) = &self.embedder else { return };
        if !embedder.is_mock() || self.dual_embedder.is_none() {
            return;
        }
        eprintln!(
            "[rag3weaver] embedder du catalogue : '{}' (factice). Les requêtes passeront par \
             lui pour toute entité qui ne demande pas `vector`+`sparse` ensemble — voir \
             `register_entity`.",
            embedder.name()
        );
    }

    /// Set a custom checkpoint store. Must be called before `initialize()`.
    /// If set, `initialize()` will skip creating the default `CypherCheckpointStore`.
    /// Ce catalogue sait-il reprendre après un incident ?
    ///
    /// `false` veut dire qu'une ingestion morte en route ne se rejoue pas.
    /// `initialize()` l'annonce par un `Warning` ; ceci permet de l'affirmer
    /// dans un test, ce qui est la seule façon qu'une promesse ne s'évapore pas.
    pub fn has_checkpoint_store(&self) -> bool {
        self.checkpoint_store.is_some()
    }

    pub fn set_checkpoint_store(&mut self, store: Arc<dyn CheckpointStore>) {
        self.checkpoint_store = Some(store);
    }

    /// Set the sync database connection for BlobStore operations.
    /// Must be called before `initialize()` for BlobStore to work.
    pub fn set_sync_connection(&mut self, conn: Arc<dyn SyncDbConnection>) {
        self.sync_conn = Some(Arc::new(crate::connection::RevocableConnection::new(conn, self.publication_failure.clone())));
    }

    /// Set the base directory for sparse/FTS mmap caches.
    /// Defaults to [`index_cache_dir`].
    pub fn set_cache_base(&mut self, path: PathBuf) {
        sweep_dead_index_caches_once(&path);
        self.cache_base = path;
    }

    /// Set a node name that should fail during checkpoint execution (testing only).
    /// The named node will return an injected error instead of executing.
    pub fn set_fail_node(&mut self, node_name: Option<&str>) {
        self.fail_node = node_name.map(|s| s.to_string());
    }

    /// Get the blob store for index persistence. Available after `initialize()`.
    pub fn blob_store(&self) -> Option<Arc<dyn BlobStore>> {
        self.blob_store.clone()
    }

    /// Create or open a sparse handle for a table, storing it in sparse_handles.
    /// No-op if blob_store is not configured or handle already exists.
    fn ensure_sparse_handle(&mut self, table: &str) {
        if self.sparse_handles.contains_key(table) {
            return;
        }
        let Some(ref blob_store) = self.blob_store else { return };
        // Un index par cellule (org, project), comme pour le FTS.
        let scoped = self.scope.index_name(table);
        // Try open first (index may already exist in BlobStore), fall back to create.
        let handle = match sparse_vector::handle::SparseHandle::open_with_store(
            blob_store.clone(), &scoped, &self.cache_base,
        ) {
            Ok(h) => h,
            Err(_) => match sparse_vector::handle::SparseHandle::create_with_store(
                blob_store.clone(), &scoped, &self.cache_base,
            ) {
                Ok(h) => h,
                Err(e) => {
                    let raison = format!("création de l'index creux de {table} échouée : {e}");
                    eprintln!("[rag3weaver] {raison}");
                    self.note_index_failure(CREUX_INDEX, table, &raison);
                    return;
                }
            },
        };
        self.forget_index_failure(CREUX_INDEX, table);
        self.sparse_handles.insert(table.to_string(), Arc::new(handle));
        self.publish_read_view();
    }

    /// Creation-time positions policy for the entities that declare none (`EntityConfig::fts_positions`);
    /// existing persisted indexes keep their schema. Without a call: no positions (19 November 2026).
    pub fn set_fts_positions(&mut self, positions: bool) {
        self.fts_positions = positions;
    }

    /// The bounds of lucivy's lookup cache for the full-text indexes created from now on; existing ones keep theirs.
    pub fn set_fts_lookup_cache(&mut self, cache: crate::backend::FtsLookupCache) {
        self.fts_lookup_cache = cache;
    }

    /// Choose storage before opening any FTS handle.
    pub fn set_fts_storage(&mut self, storage: crate::fts_handle::FtsStorage) {
        self.fts_storage = storage;
        self.fts_storage_pose = true;
    }

    /// Ce que le dialecte de ce catalogue déclare savoir faire.
    pub fn dialect_capabilities(&self) -> crate::dialect::DialectCapabilities {
        self.dialect.capabilities()
    }

    /// Le nom du dialecte, pour le dire dans un refus ou un avertissement.
    pub fn dialect_name(&self) -> &str {
        self.dialect.name()
    }

    /// Le plein texte vit-il dans la base (`_index_blobs`) ?
    pub fn plein_texte_en_base(&self) -> bool {
        matches!(self.fts_storage, crate::fts_handle::FtsStorage::BlobBacked { .. })
    }

    /// **Le plein texte en fichiers, par défaut, pour une base neuve sur
    /// disque** (défaut basculé, en préparation : décision de Lucie). Dans
    /// l'ordre :
    /// 1. posé par l'appelant (`set_fts_storage`) : gardé ;
    /// 2. `RAG3WEAVER_FTS=blobs` ou `fichiers` : le moyen de revenir en
    ///    arrière, ou de forcer ;
    /// 3. une base sans chemin (en mémoire) : dans la base (blobs) ;
    /// 4. `<base>.fts` existe : en fichiers ;
    /// 5. `_index_blobs` n'est pas vide : **une base existante garde ses
    ///    blobs** — pas de migration silencieuse ;
    /// 6. sinon, une base neuve : en fichiers, dans `<base>.fts`.
    /// Le lecteur et l'écrivain d'une même base font le même choix.
    fn choisir_le_stockage_du_plein_texte(&mut self) {
        if self.fts_storage_pose {
            return;
        }
        let Some(chemin) = self.conn.database_path() else { return };
        let dossier = format!("{}.fts", chemin.display());
        let fichiers = crate::fts_handle::FtsStorage::Files { base_path: dossier.clone() };
        match std::env::var("RAG3WEAVER_FTS").as_deref() {
            Ok("blobs") => return,
            Ok("fichiers") => {
                self.fts_storage = fichiers;
                return;
            }
            _ => {}
        }
        if std::path::Path::new(&dossier).is_dir() {
            self.fts_storage = fichiers;
            return;
        }
        // Une ligne suffit : une sélection bornée à 1, par le dialecte.
        let mut une = rag3weaver_ir::Select::all(self.dialect.internal_table("_index_blobs"), vec![rag3weaver_ir::Column::Node("_key".into())]);
        une.limit = Some(rag3weaver_ir::Limit::Literal(1));
        let des_blobs = self
            .dialect
            .select(&une)
            .ok()
            .and_then(|q| self.conn.execute(&q).ok())
            .map(|r| !r.rows.is_empty())
            .unwrap_or(false);
        if !des_blobs {
            self.fts_storage = fichiers;
        }
    }

    /// Ferme les index FTS ouverts, en drainant leurs merges.
    ///
    /// Appelé par [`Self::shutdown`] **et** par `Drop`, parce qu'un `Catalog`
    /// peut sortir de portée sans que l'appelant ait pensé à `shutdown()`.
    ///
    /// Pourquoi c'est indispensable : lucivy exécute ses merges en tâche de
    /// fond, et ces merges écrivent dans le `BlobStore` — lequel, en
    /// `CypherBlobStore`, passe par la connexion C++ de rag3db. Si le `Catalog`
    /// libère la base avant que les merges soient drainés, un thread de merge
    /// écrit à travers une connexion morte : SIGSEGV, pas une erreur Rust.
    ///
    /// `close()` draine ces merges, c'est exactement sa raison d'être ici.
    fn close_fts_handles(&mut self) -> (usize, Vec<String>) {
        let mut closed = 0usize;
        let mut failed = Vec::new();
        // Appelé depuis `Drop`, donc potentiellement pendant un déroulement de
        // pile. `close()` peut paniquer (`Scheduler::wait` sur un acteur mort —
        // vu sous valgrind le 24 août) ; une panique qui s'échappe d'un
        // destructeur pendant un déroulement n'est pas rattrapable : c'est un
        // abort du processus. On la convertit en échec rapporté.
        use std::panic::{catch_unwind, AssertUnwindSafe};
        fn describe(p: Box<dyn std::any::Any + Send>) -> String {
            p.downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_else(|| "panic (non-string payload)".into())
        }

        let mut all: Vec<(String, Arc<lucivy_core::sharded_handle::ShardedHandle>)> =
            self.fts_handles.drain().collect();
        for (scope, handles) in self.parked_fts.drain() {
            all.extend(handles.into_iter().map(|(t, h)| (format!("{t}@{}/{}", scope.org, scope.project), h)));
        }
        for (table, handle) in all {
            match Arc::try_unwrap(handle) {
                Ok(h) => match catch_unwind(AssertUnwindSafe(|| h.close())) {
                    Ok(Ok(_)) => closed += 1,
                    Ok(Err(e)) => failed.push(format!("{table}: {e}")),
                    Err(p) => failed.push(format!("{table}: close() a paniqué: {}", describe(p))),
                },
                Err(shared) => {
                    // D'autres références vivent encore (un service, un nœud) :
                    // on ferme quand même. Un simple commit laissait les
                    // acteurs lucivy vivants, et avec eux le magasin de blobs,
                    // la connexion et la base — une seconde instance du même
                    // fichier s'ouvrait alors à côté (4 octobre 2026). Les
                    // clones restants tiennent un handle fermé.
                    match catch_unwind(AssertUnwindSafe(|| shared.close())) {
                        Ok(Ok(_)) => closed += 1,
                        Ok(Err(e)) => failed.push(format!("{table} (encore partagé): {e}")),
                        Err(p) => failed.push(format!("{table} (encore partagé) : close() a paniqué: {}", describe(p))),
                    }
                }
            }
        }
        (closed, failed)
    }

    /// Dit les options de champ **acceptées et jamais appliquées**.
    ///
    /// `FieldDef.boost` est désérialisé et aucun chemin de recherche ne le lit :
    /// lucivy n'a pas de pondération par champ. Le taire, c'est laisser
    /// quelqu'un régler un cadran débranché et conclure que le moteur ne fait
    /// pas la différence. Même famille que `title_boost` sur une base de
    /// connaissances, et même correction à terme — une branche de recherche par
    /// champ, pesée à la fusion.
    fn signaler_les_options_inertes(&self) {
        for (entite, def) in &self.config.entities {
            let mut avec_boost: Vec<&str> = def
                .fields
                .iter()
                .filter(|(_, f)| f.boost.is_some())
                .map(|(nom, _)| nom.as_str())
                .collect();
            if avec_boost.is_empty() {
                continue;
            }
            avec_boost.sort();
            self.emit_event(CatalogEvent::Warning {
                context: "initialize".to_string(),
                message: format!(
                    "« {entite} » : « boost » est posé sur {} — accepté et **jamais \
                     appliqué**. Aucun chemin de recherche ne le lit ; le classement \
                     sera le même sans lui.",
                    avec_boost.join(", ")
                ),
            });
        }
    }

    /// Ouvre l'index de chaque entité en mode fichiers, sans rien rebâtir :
    /// ce qui est à rebâtir est seulement reconnu (et, chez un écrivain, le
    /// dossier jeté et la marque durable posée).
    pub fn open_fts_files(&mut self) {
        if !matches!(self.fts_storage, crate::fts_handle::FtsStorage::Files { .. }) {
            return;
        }
        let names: Vec<String> = self.entity_configs.keys().cloned().collect();
        self.open_fts_handles_for(&names);
    }

    /// **La garde des comptes du plein texte** : chaque index doit porter
    /// autant de documents que son entité a de lignes. Un écart — un document
    /// dont la ligne est revenue absente d'un arrêt brutal (un COPY défait
    /// quand les blobs ou la génération, eux, reviennent par le journal), ou
    /// une ligne sans document — fait rebâtir l'index depuis les lignes : en
    /// mode fichiers par le rebâti par lots, en mode blobs par
    /// `rebuild_pending_fts`. Un écrivain, hors transaction ; rend les
    /// entités à rebâtir. Coût : un `COUNT` par entité (le compte de
    /// documents de lucivy est en mémoire).
    pub fn check_fts_counts(&mut self) -> Result<Vec<String>, CatalogError> {
        if self.lecture_seule || self.in_transaction || self.plein_texte_natif() {
            return Ok(Vec::new());
        }
        let t = std::time::Instant::now();
        let names: Vec<String> = self
            .entity_configs
            .keys()
            .filter(|e| self.resolve_search_target(e).is_ok_and(|t| t.default_signals.bm25()))
            .cloned()
            .collect();
        self.open_fts_handles_for(&names);
        let mut ecarts = Vec::new();
        let mut vues = std::collections::HashSet::new();
        for entity in names {
            let Ok(target) = self.resolve_search_target(&entity) else { continue };
            let table = target.parent_table;
            if self.fts_rebuild.contains(&table) || !vues.insert(table.clone()) {
                continue;
            }
            let Some(docs) = self.fts_handles.get(&table).map(|h| h.num_docs()) else { continue };
            // **Les lignes de la table qui porte l'index**, pas celles de
            // l'entité publique : sous un `searchIndex` à contenu partagé
            // (version de scope), deux occurrences d'un contenu font un seul
            // document, et ce n'est pas une écriture perdue (13 novembre 2026).
            // Without the rows its rule of non-candidates sets aside (2.12): they carry no document by design.
            let lignes = self.candidate_rows_of(&table);
            if docs == lignes {
                continue;
            }
            eprintln!(
                "[rag3weaver] plein texte de {entity} : {docs} documents pour {lignes} lignes — index rebâti depuis les lignes"
            );
            // La marque d'abord, durable : une erreur remonte avant qu'on
            // touche à l'index.
            self.mark_fts_pending(&[entity.as_str()])?;
            if matches!(self.fts_storage, crate::fts_handle::FtsStorage::Files { .. }) {
                // Le dossier part avec l'index ; la réouverture le trouve
                // absent, la marque posée : rebâti par lots.
                self.drop_fts_index(&table);
            }
            ecarts.push(entity);
        }
        crate::ingest_profile::add("garde des comptes du plein texte", t);
        Ok(ecarts)
    }

    /// **La garde des comptes, en lecture** : pour chaque entité au plein
    /// texte, `(entité, documents de l'index, lignes de la table)`. Un écart
    /// est une écriture perdue en silence ; l'index le dit à sa fin
    /// (25 octobre 2026). Sans rien rebâtir, à l'inverse de
    /// [`Self::check_fts_counts`] à l'ouverture.
    pub fn comptes_du_plein_texte(&self) -> Vec<(String, u64, u64)> {
        let mut comptes: Vec<(String, u64, u64)> = Vec::new();
        for entity in self.entity_configs.keys() {
            let Ok(target) = self.resolve_search_target(entity) else { continue };
            if !target.default_signals.bm25() || self.fts_rebuild.contains(&target.parent_table) {
                continue;
            }
            let Some(docs) = self.fts_handles.get(&target.parent_table).map(|h| h.num_docs()) else { continue };
            // Comme `check_fts_counts` : les lignes de la table de l'index.
            comptes.push((entity.clone(), docs, self.candidate_rows_of(&target.parent_table)));
        }
        comptes.sort();
        comptes
    }

    /// Les comptes relevés à la fin du dernier index, pour l'état. Each entity carries `measured_at_ms`, the
    /// date of the reading: a figure from an old index says its age instead of passing for the present state.
    pub fn noter_les_comptes_du_plein_texte(&self, comptes: &[(String, u64, u64)]) -> Result<(), CatalogError> {
        let at = crate::catalog::retard::now_ms();
        let v: serde_json::Map<String, serde_json::Value> = comptes
            .iter()
            .map(|(e, d, l)| (e.clone(), serde_json::json!({ "documents": d, "rows": l, "measured_at_ms": at })))
            .collect();
        self.persist_meta_key(COMPTES_DU_PLEIN_TEXTE_KEY, &serde_json::Value::Object(v).to_string())
    }

    /// **The noted counts, refreshed by a maintenance reading** (ticket of 15 November 2026: the state never
    /// saw orphans born after the last full index). For every entity whose full-text table was read without
    /// error: the documents left after the purge, the candidate rows (`candidate_rows_of`, as the end-of-index guard),
    /// the orphans still there, and the date.
    /// The other entities keep their noted counts.
    fn refresh_noted_counts_from_maintenance(&self, readings: &[serde_json::Value]) -> Result<(), CatalogError> {
        let at = crate::catalog::retard::now_ms();
        let mut noted = match self.comptes_notes_du_plein_texte() {
            Some(serde_json::Value::Object(m)) => m,
            _ => serde_json::Map::new(),
        };
        for reading in readings {
            let (Some(table), Some(live), Some(_all_rows), Some(found)) = (
                reading["table"].as_str(),
                reading["live_docs"].as_u64(),
                reading["graph_docs"].as_u64(),
                reading["orphans_found"].as_u64(),
            ) else {
                continue;
            };
            let purged = reading["purged"].as_u64().unwrap_or(0);
            let table = table.strip_prefix(crate::fts_handle::INDEX_PREFIX).unwrap_or(table);
            for entity in self.entity_configs.keys() {
                if self.resolve_search_target(entity).is_ok_and(|t| t.parent_table == table) {
                    // The rows that carry a document, as the end-of-index guard counts them: `graph_docs` is every row of
                    // the table, and the rows a rule of non-candidates sets aside have no document by design (ticket of
                    // 21 November 2026: 11 327 of them on the repository's base, said as lost writes every morning).
                    noted.insert(entity.clone(), serde_json::json!({
                        "documents": live.saturating_sub(purged),
                        "rows": self.candidate_rows_of(table),
                        "orphans": found.saturating_sub(purged),
                        "measured_at_ms": at,
                    }));
                }
            }
        }
        self.persist_meta_key(COMPTES_DU_PLEIN_TEXTE_KEY, &serde_json::Value::Object(noted).to_string())
    }

    /// Les comptes du dernier index, s'il y en a eu un.
    /// **The files set aside by the last index, by rule**, for the state: `{reason: {count, paths, measured_at_ms}}`.
    pub fn noter_les_fichiers_ecartes(
        &self,
        comptes: &std::collections::BTreeMap<String, usize>,
        chemins: &std::collections::BTreeMap<String, Vec<String>>,
    ) -> Result<(), CatalogError> {
        let at = crate::catalog::retard::now_ms();
        let v: serde_json::Map<String, serde_json::Value> = comptes
            .iter()
            .map(|(raison, n)| {
                (raison.clone(), serde_json::json!({ "count": n, "paths": chemins.get(raison).cloned().unwrap_or_default(), "measured_at_ms": at }))
            })
            .collect();
        self.persist_meta_key(FICHIERS_ECARTES_KEY, &serde_json::Value::Object(v).to_string())
    }

    /// The files set aside noted by the last index, or `None` before any.
    pub fn fichiers_ecartes_notes(&self) -> Option<serde_json::Value> {
        self.read_meta_key(FICHIERS_ECARTES_KEY).ok().flatten().and_then(|v| serde_json::from_str(&v).ok())
    }

    pub fn comptes_notes_du_plein_texte(&self) -> Option<serde_json::Value> {
        self.read_meta_key(COMPTES_DU_PLEIN_TEXTE_KEY).ok().flatten().and_then(|v| serde_json::from_str(&v).ok())
    }

    /// **Vérifier le plein texte en fichiers** avant d'écrire : ouvre l'index
    /// de chaque entité ; un dossier dont la génération n'est pas celle de la
    /// base est rebâti depuis les lignes. À appeler hors transaction (la
    /// synchronisation d'une source le fait en tête). Sans effet hors du mode
    /// `FtsStorage::Files`.
    pub fn verify_fts_files(&mut self) {
        if !matches!(self.fts_storage, crate::fts_handle::FtsStorage::Files { .. }) {
            return;
        }
        self.open_fts_files();
        if self.lecture_seule || self.in_transaction {
            return;
        }
        loop {
            match self.rebuild_fts_step(FTS_REBUILD_BATCH) {
                Ok(true) => continue,
                Ok(false) => break,
                Err(e) => {
                    eprintln!("[rag3weaver] rebâti du plein texte : {e}");
                    break;
                }
            }
        }
    }

    /// Détruit l'index FTS d'une table via `ShardedHandle::drop_index`.
    ///
    /// Nécessaire au reindex : le schéma de l'index est **figé à sa création**,
    /// alors que celui de l'entité évolue (`register_entity` v2). Sans
    /// destruction, un champ ajouté serait silencieusement filtré par
    /// `index_document` et resterait introuvable à la recherche.
    ///
    /// `drop_index` **consomme** le handle : il faut donc en détenir l'unique
    /// référence. S'il en reste d'autres (registre de services d'un graphe
    /// encore vivant), on refuse plutôt que de détruire sous leurs pieds — un
    /// `close()` suivi d'une destruction partielle laisse un index incohérent,
    /// et c'est ce qui provoquait un SIGSEGV à la réouverture.
    pub fn drop_fts_index(&mut self, table: &str) {
        let Some(handle) = self.fts_handles.remove(table) else { return };
        // **La vue de lecture tient une copie de la poignée** (L2) : sans une
        // vue neuve qui ne l'a plus, l'index ne se détruisait jamais, et la
        // garde des comptes rebâtissait par-dessus (661 documents pour 330
        // lignes, `e2e_tx_par_paquet_arret`, 12 octobre 2026). Une lecture en
        // cours rend sa copie en quelques millisecondes : on l'attend un peu.
        self.publish_read_view();
        let attente = std::time::Instant::now();
        while Arc::strong_count(&handle) > 1 && attente.elapsed() < std::time::Duration::from_secs(1) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        match Arc::try_unwrap(handle) {
            Ok(h) => {
                if let Err(e) = h.drop_index() {
                    eprintln!("[rag3weaver] drop_fts_index {table}: {e}");
                }
            }
            Err(still_shared) => {
                eprintln!(
                    "[rag3weaver] drop_fts_index {table}: {} références encore vivantes, \
                     index non détruit",
                    Arc::strong_count(&still_shared)
                );
                // On le remet : mieux vaut un index périmé qu'un index à moitié
                // détruit, et l'appelant peut réessayer.
                self.fts_handles.insert(table.to_string(), still_shared);
                self.publish_read_view();
            }
        }
    }

    /// Handle FTS d'une table, s'il est déjà ouvert.
    pub fn fts_handle(
        &self,
        table: &str,
    ) -> Option<Arc<lucivy_core::sharded_handle::ShardedHandle>> {
        self.fts_handles.get(table).cloned()
    }

    /// Le handle plein texte d'une table, par le nom de sa table ou de son
    /// index (`Scope` ou `Lucivy_Scope`), **ouvert à la demande** par le même
    /// chemin que la recherche (`open_fts_handles_for`). Le catalogue ouvre ses
    /// index paresseusement : juste après un redémarrage de l'hôte, aucune
    /// recherche n'a encore ouvert la table, et la maintenance refusait en 422
    /// (ticket d'arbre principal du 18 novembre 2026). Une table sans plein
    /// texte reste un refus nommé ; un index à rebâtir n'est pas maintenu.
    fn fts_handle_nomme(&mut self, table: &str) -> Result<Arc<lucivy_core::sharded_handle::ShardedHandle>, String> {
        let nom = table.strip_prefix(crate::fts_handle::INDEX_PREFIX).unwrap_or(table).to_string();
        if !self.fts_handles.contains_key(&nom) {
            let Some(entite) = self.entity_of_fts_table(&nom) else {
                return Err(format!("la table « {table} » n'a pas d'index plein texte"));
            };
            self.open_fts_handles_for(&[entite]);
        }
        if self.fts_rebuild.contains(&nom) {
            return Err(format!("le plein texte de « {table} » est à rebâtir : la maintenance attend le rebâti"));
        }
        self.fts_handles.get(&nom).cloned().ok_or_else(|| {
            format!("l'index plein texte de « {table} » ne s'ouvre pas (la raison est dans l'état des index)")
        })
    }

    /// Les documents vivants du plein texte d'une table et le jeton du même
    /// lecteur (`fts_maintenance::live_ids`) : le premier temps d'une
    /// maintenance, avant la lecture du graphe.
    pub fn fts_live_ids(&mut self, table: &str) -> Result<(Vec<u64>, String), String> {
        crate::fts_maintenance::live_ids(&self.fts_handle_nomme(table)?)
    }

    /// **Le relevé à blanc** du plein texte d'une table (`fts_maintenance::releve_a_blanc`) :
    /// ses vivants, ses lignes (les décalages que le graphe porte, toutes cellules) et ses
    /// orphelins, sans rien effacer.
    pub fn fts_releve_a_blanc(&mut self, table: &str) -> Result<serde_json::Value, String> {
        let handle = self.fts_handle_nomme(table)?;
        let nom = table.strip_prefix(crate::fts_handle::INDEX_PREFIX).unwrap_or(table);
        let decalage = self.dialect.node_offset_expr("n");
        let lignes = || -> Result<Vec<u64>, String> {
            let rendu = self.conn.execute(&format!("MATCH (n:{nom}) RETURN {decalage}")).map_err(|e| e.to_string())?;
            rendu.rows.iter()
                .map(|r| r.first().and_then(|v| v.as_i64()).and_then(|n| u64::try_from(n).ok())
                    .ok_or_else(|| format!("décalage illisible dans les lignes de {nom}")))
                .collect()
        };
        crate::fts_maintenance::releve_a_blanc(&handle, nom, lignes)
    }

    /// **La maintenance nocturne** du plein texte de ce catalogue (`fts_maintenance::maintenance_nocturne`),
    /// table par table, notée dans ses métas (`FTS_MAINTENANCE_KEY`) avec la date de la nuit : l'hôte ne
    /// la rejoue pas la même nuit, et l'état d'index la lit. `None` : aucune table au plein texte.
    pub fn fts_maintenance_nocturne(&mut self, maintenant: jiff::civil::DateTime, max_purge_ratio: f64, compact: bool) -> Option<serde_json::Value> {
        // Toutes les tables, pas seulement celles qu'une recherche a déjà ouvertes : juste après un
        // redémarrage de l'hôte, aucune ne l'est. En mode fichiers, sans rien rebâtir (`open_fts_files`).
        self.open_fts_files();
        let mut tables: Vec<String> = self.fts_handles.keys().filter(|t| !self.fts_rebuild.contains(*t)).cloned().collect();
        if tables.is_empty() {
            return None;
        }
        tables.sort();
        let quand = maintenant.strftime("%Y-%m-%d %H:%M").to_string();
        let rendus: Vec<serde_json::Value> = if self.in_transaction {
            vec![serde_json::json!({"table": "*", "error": "une transaction est ouverte : retentée la nuit suivante"})]
        } else {
            tables.iter().map(|table| {
                let handle = self.fts_handles[table].clone();
                let decalage = self.dialect.node_offset_expr("n");
                let lignes = || -> Result<Vec<u64>, String> {
                    let rendu = self.conn.execute(&format!("MATCH (n:{table}) RETURN {decalage}")).map_err(|e| e.to_string())?;
                    rendu.rows.iter()
                        .map(|r| r.first().and_then(|v| v.as_i64()).and_then(|n| u64::try_from(n).ok())
                            .ok_or_else(|| format!("décalage illisible dans les lignes de {table}")))
                        .collect()
                };
                crate::fts_maintenance::maintenance_nocturne(&handle, table, lignes, max_purge_ratio, compact)
                    .unwrap_or_else(|e| serde_json::json!({"table": table, "error": e}))
            }).collect()
        };
        // **La maintenance se clôt par sa propre génération** (lucivy 4.4, (A)) : elle ne crée pas de version de la base
        // et commite sous la génération courante, que `release_below` ne relâche jamais. Sans génération à elle, la
        // génération courante retiendrait l'ancien index entier (une compaction le réécrit) jusqu'au paquet suivant.
        // La frontière étiquette la suivante, la valide en base hors transaction, et relâche en dessous.
        if !self.in_transaction {
            if let Err(e) = self.flush_blob_store("maintenance du plein texte") {
                eprintln!("[rag3weaver] maintenance nocturne : la génération qui la clôt ne se pose pas ({e})");
            }
        }
        let note = serde_json::json!({
            "date": maintenant.date().to_string(),
            "at": quand,
            "tables": rendus,
            "summary": crate::fts_maintenance::phrase_de_la_nuit(&quand, &rendus),
        });
        if let Err(e) = self.persist_meta_key(FTS_MAINTENANCE_KEY, &note.to_string()) {
            eprintln!("[rag3weaver] maintenance nocturne : la note ne s'écrit pas ({e})");
        }
        if let Err(e) = self.refresh_noted_counts_from_maintenance(&rendus) {
            eprintln!("[rag3weaver] maintenance nocturne : les comptes notés ne se rafraîchissent pas ({e})");
        }
        Some(note)
    }

    /// La note de la dernière maintenance nocturne, s'il y en a eu une.
    pub fn derniere_maintenance_fts(&self) -> Option<serde_json::Value> {
        self.read_meta_key(FTS_MAINTENANCE_KEY).ok().flatten().and_then(|t| serde_json::from_str(&t).ok())
    }

    /// La purge et la compaction du plein texte d'une table
    /// (`fts_maintenance::maintain`), refusée dans une transaction ouverte.
    /// L'appelant tient le slot du backend en écriture : avec ce `&mut self`,
    /// aucun écrivain de la table ne passe (voir `fts_maintenance`).
    pub fn fts_maintain(&mut self, table: &str, demande: &crate::fts_maintenance::Demande) -> Result<serde_json::Value, String> {
        if self.in_transaction {
            return Err("une transaction est ouverte : la maintenance attend son COMMIT ou son ROLLBACK".into());
        }
        let rendu = crate::fts_maintenance::maintain(&self.fts_handle_nomme(table)?, demande)?;
        // Close par sa propre génération, comme la maintenance de la nuit (lucivy 4.4, (A)).
        self.flush_blob_store("maintenance du plein texte").map_err(|e| format!("la génération qui clôt la maintenance : {e}"))?;
        Ok(rendu)
    }

    /// Ouvre (ou crée) l'index FTS d'une table, en le mémorisant.
    ///
    /// **Paresseux par conception** : ouvrir un index adossé au BlobStore
    /// télécharge l'intégralité de ses blobs. On ne paie donc ce coût qu'au
    /// premier usage effectif de la table, pas à `initialize()`.
    ///
    /// Même contrat que [`Self::ensure_sparse_handle`] : on tente l'ouverture,
    /// et on ne crée que si l'index n'existe pas encore.
    pub fn ensure_fts_handle(
        &mut self,
        table: &str,
        text_fields: &[String],
        filter_fields: &[(String, String)],
    ) -> Option<Arc<lucivy_core::sharded_handle::ShardedHandle>> {
        if let Some(h) = self.fts_handles.get(table) {
            return Some(h.clone());
        }
        self.open_fts_handle(table, text_fields, filter_fields)
    }

    /// L'entité dont `table` porte le plein texte.
    /// Whether the full text of `table` is created with positions: its entity's declaration
    /// (`ftsPositions`), else the catalog's policy (the manifest's `fts_positions`, false by default).
    fn fts_positions_of(&self, table: &str) -> bool {
        self.entity_of_fts_table(table)
            .and_then(|e| self.entity_configs.get(&e).and_then(|c| c.fts_positions))
            .unwrap_or(self.fts_positions)
    }

    fn entity_of_fts_table(&self, table: &str) -> Option<String> {
        self.entity_configs
            .keys()
            .find(|name| self.resolve_search_target(name).is_ok_and(|t| t.parent_table == table))
            .cloned()
    }

    /// **Le plein texte en fichiers d'une entité est-il à rebâtir ?** Rend la
    /// part déjà rebâtie (documents de l'index sur lignes de la table), ou
    /// `None` s'il n'y a rien à rebâtir. Une lecture : un lecteur seul le
    /// calcule sans rien écrire.
    pub(crate) fn fts_rebuild_percent(&self, entity: &str) -> Option<u8> {
        let table = self.resolve_search_target(entity).ok()?.parent_table;
        if !self.fts_rebuild.contains(&table) {
            // Un lecteur calcule aussi la garde des comptes : un index qui
            // n'a pas autant de documents que la table a de lignes est « à
            // rebâtir » (voir `check_fts_counts`).
            if self.lecture_seule {
                let docs = self.fts_handles.get(&table)?.num_docs();
                if docs != self.candidate_rows_of(&table) {
                    return Some(0);
                }
            }
            return None;
        }
        // Un lecteur sert le dossier tel qu'il l'a trouvé (en avance ou en
        // retard sur la base) et ne rebâtit rien : « à rebâtir », 0 %.
        if self.lecture_seule {
            return Some(0);
        }
        let docs = self.fts_handles.get(&table).map(|h| h.num_docs()).unwrap_or(0);
        let rows = self.candidate_rows_of(&table).max(1);
        Some((100 * docs.min(rows) / rows) as u8)
    }

    /// Reste-t-il un plein texte à rebâtir que ce processus peut rebâtir ?
    pub fn fts_rebuild_pending(&self) -> bool {
        !self.lecture_seule && !self.fts_rebuild.is_empty()
    }

    /// **Un lot du rebâti du plein texte en fichiers** : jusqu'à `lot` lignes
    /// de la première entité à rebâtir, prises après le dernier décalage
    /// indexé, ajoutées à l'index, validées et rendues durables (génération).
    /// Au dernier lot, la marque durable `fts_pending:` est levée. Rend `true`
    /// s'il reste du travail. Le catalogue n'est tenu que le temps d'un lot.
    pub fn rebuild_fts_step(&mut self, lot: usize) -> Result<bool, CatalogError> {
        self.check_ecriture("rebâtir le plein texte")?;
        let Some(table) = self.fts_rebuild.iter().min().cloned() else { return Ok(false) };
        let Some(entity) = self.entity_of_fts_table(&table) else {
            self.fts_rebuild.remove(&table);
            return Ok(!self.fts_rebuild.is_empty());
        };
        let target = self.resolve_search_target(&entity)?;
        let handle = self
            .ensure_fts_handle(&table, &target.bm25_fields, &crate::scope::fts_filter_fields())
            .ok_or_else(|| CatalogError::IndexPersistence(format!("plein texte de {entity} : index introuvable")))?;
        // **Les lignes de la table qui porte l'index**, ses champs et ses
        // décalages : sous un `searchIndex` à contenu partagé, l'index de
        // `ScopeContent` se rebâtit depuis les versions, pas depuis les
        // occurrences `Scope` (13 novembre 2026). `entity` reste le nom de la
        // cible et de la marque `fts_pending:`.
        let source = table.clone();
        let mut field_names: Vec<String> = self.check_entity(&source)?.fields.keys().cloned().collect();
        field_names.sort();
        let fields: Vec<&str> = field_names.iter().map(String::as_str).collect();
        let apres = self.fts_rebuild_cursor.get(&table).copied().unwrap_or(-1);
        let t = std::time::Instant::now();
        let page = self
            .conn
            .execute_with_params(
                &self.dialect.select_page_after_offset(&source, &fields, lot),
                &[QueryParam::new("apres", CypherValue::Int(apres))],
            )
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        crate::ingest_profile::add("rebâti · lire une page de lignes", t);
        let t = std::time::Instant::now();
        let mut dernier = apres;
        for row in &page.rows {
            let Some(offset) = row.first().and_then(|v| v.as_i64()) else { continue };
            dernier = dernier.max(offset);
            let values: Vec<(String, String)> = field_names
                .iter()
                .enumerate()
                .filter_map(|(i, name)| row.get(i + 1).and_then(|v| v.as_str()).map(|sv| (name.clone(), sv.to_string())))
                .collect();
            if self.hors_candidats(&source, &values) {
                continue;
            }
            if let Err(e) = crate::fts_handle::index_document(&handle, &values, offset as u64) {
                eprintln!("[rag3weaver] rebâti du plein texte de {entity} : {e}");
            }
        }
        crate::ingest_profile::add("rebâti · indexer les documents", t);
        let t = std::time::Instant::now();
        handle.commit_keeping_generation().map_err(|e| CatalogError::IndexPersistence(format!("plein texte de {entity} : {e}")))?;
        crate::ingest_profile::add("rebâti · commit lucivy", t);
        self.fts_rebuild_cursor.insert(table.clone(), dernier);
        if page.rows.len() < lot {
            // Rendu durable une fois, à la fin : un rebâti interrompu
            // recommence de zéro (la marque `fts_pending:` est encore là),
            // une génération par lot ne servirait à rien — et coûtait 32 s
            // sur 48 pour le dépôt entier (mesuré le 5 octobre).
            let t = std::time::Instant::now();
            self.flush_blob_store("rebâti du plein texte")?;
            crate::ingest_profile::add("rebâti · rendre durable (génération)", t);
            self.persist_meta_key(&format!("{FTS_PENDING}{entity}"), "")?;
            self.fts_rebuild.remove(&table);
            self.fts_rebuild_cursor.remove(&table);
            eprintln!("[rag3weaver] plein texte de {entity} rebâti depuis les lignes ({} documents)", handle.num_docs());
        }
        Ok(!self.fts_rebuild.is_empty())
    }

    fn open_fts_handle(
        &mut self,
        table: &str,
        text_fields: &[String],
        filter_fields: &[(String, String)],
    ) -> Option<Arc<lucivy_core::sharded_handle::ShardedHandle>> {
        match self.open_fts_handle_or_reason(table, text_fields, filter_fields) {
            Ok(h) => {
                self.forget_index_failure(PLEIN_TEXTE_INDEX, table);
                Some(h)
            }
            // Rien à ouvrir, sans faute : pas de champ texte, pas de magasin, ou
            // un lecteur qui attend le rebâti d'un écrivain.
            Err(None) => None,
            Err(Some(raison)) => {
                eprintln!("[rag3weaver] {raison}");
                self.note_index_failure(PLEIN_TEXTE_INDEX, table, &raison);
                None
            }
        }
    }

    /// L'ouverture (ou la création) de l'index plein texte de `table`, avec la
    /// raison d'un échec ; `Err(None)` quand il n'y a rien à ouvrir.
    fn open_fts_handle_or_reason(
        &mut self,
        table: &str,
        text_fields: &[String],
        filter_fields: &[(String, String)],
    ) -> Result<Arc<lucivy_core::sharded_handle::ShardedHandle>, Option<String>> {
        if text_fields.is_empty() {
            return Err(None);
        }
        let blob_store = self.blob_store.clone().ok_or(None)?;

        use lucivy_core::sharded_handle::{
            BlobShardStorage, FsShardStorage, ShardStorage, ShardedHandle,
        };
        // Un index par cellule (org, project) : jamais partagé (doc 37 §2.2).
        let index_name = self.scope.index_name(&crate::fts_handle::fts_index_name(table));

        // Le mode fichiers : le dossier n'est cru que si sa génération est
        // celle que la base a validée avec ses lignes.
        let mut base_generation = 0u64;
        let mut revert_to_generation: Option<(u64, u64)> = None;
        if let crate::fts_handle::FtsStorage::Files { base_path } = &self.fts_storage {
            let dir = std::path::Path::new(base_path).join(&index_name);
            let marque = self.read_meta_key(&format!("fts_generation:{index_name}")).ok().flatten().and_then(|v| v.parse::<u64>().ok());
            let sur_disque = crate::fts_directory::generation_on_disk(&dir);
            base_generation = marque.unwrap_or(0);
            if let Err(e) = self.reprendre_une_promesse() {
                return Err(Some(format!("plein texte {table} : promesse illisible ou marque impossible ({e}) — index non ouvert")));
            }
            let entite = self.entity_of_fts_table(table);
            // Un rebâti interrompu (marque durable encore posée) recommence.
            let interrompu = entite
                .as_ref()
                .is_some_and(|e| self.fts_pending_entities().map(|p| p.contains(e)).unwrap_or(false));
            // **Un dossier en avance qui garde la génération de la base** (lucivy 4.4, décision (A) du 21 novembre
            // 2026) : un arrêt ou un ROLLBACK entre ses fichiers et la validation du paquet. Il revient à elle, sans
            // rebâti, une fois ouvert. Un dossier en retard, ou qui ne la garde pas, est jeté et rebâti comme avant.
            // Le dossier est en avance aussi quand lucivy a validé une génération que sa marque ne nomme pas encore :
            // une mort entre la synchronisation et les marques (30 novembre 2026).
            if !interrompu && !self.lecture_seule {
                if let (Some(m), Some(d)) = (marque, sur_disque) {
                    let d = d.max(crate::fts_directory::tagged_generation(&dir).unwrap_or(0));
                    if d > m && crate::fts_directory::FtsShardStorage::kept_generations(&dir).contains(&m) {
                        revert_to_generation = Some((m, d));
                    }
                }
            }
            if revert_to_generation.is_none() && ((marque != sur_disque && (marque.is_some() || dir.exists())) || interrompu) {
                if self.lecture_seule {
                    // Un lecteur ne jette rien et n'écrit rien : il sert ce
                    // qui est là, et l'état dit « à rebâtir ».
                    eprintln!(
                        "[rag3weaver] plein texte {table} : génération du dossier {sur_disque:?}, de la base {marque:?} — à rebâtir par un écrivain"
                    );
                    self.fts_rebuild.insert(table.to_string());
                    if !dir.exists() {
                        return Err(None);
                    }
                } else {
                    eprintln!(
                        "[rag3weaver] plein texte {table} : génération du dossier {sur_disque:?}, de la base {marque:?}{} — dossier jeté, rebâti depuis les lignes",
                        if interrompu { ", rebâti interrompu" } else { "" }
                    );
                    // La marque d'abord, durable ; le dossier ensuite. Une mort
                    // ou une erreur entre les deux laisse « à rebâtir », jamais
                    // un index disparu sans marque.
                    if let Some(e) = &entite {
                        if let Err(err) = self.mark_fts_pending(&[e.as_str()]) {
                            return Err(Some(format!("plein texte {table} : marque « à rebâtir » impossible ({err}) — dossier gardé, index non ouvert")));
                        }
                    }
                    if let Err(err) = std::fs::remove_dir_all(&dir) {
                        if err.kind() != std::io::ErrorKind::NotFound {
                            return Err(Some(format!("plein texte {table} : dossier impossible à retirer ({err}) — index non ouvert")));
                        }
                    }
                    self.fts_rebuild.insert(table.to_string());
                    self.fts_rebuild_cursor.remove(table);
                }
            }
        }
        let files: std::cell::RefCell<Vec<Arc<crate::fts_directory::FtsShardStorage>>> = Default::default();
        let storage = || -> Result<Box<dyn ShardStorage>, Option<String>> {
            match &self.fts_storage {
                crate::fts_handle::FtsStorage::BlobBacked { lazy } => {
                    let mut st = BlobShardStorage::new(
                        Arc::new(blob_store.clone()),
                        index_name.clone(),
                        &self.cache_base,
                    );
                    if *lazy {
                        st = st.with_load_mode(
                            lucivy_core::blob_directory::BlobLoadMode::Lazy,
                        );
                    }
                    Ok(Box::new(st))
                }
                crate::fts_handle::FtsStorage::Files { base_path } => {
                    let dir = std::path::Path::new(base_path).join(&index_name);
                    match crate::fts_directory::FtsShardStorage::new(&dir) {
                        Ok(s) => {
                            s.start_after(base_generation);
                            files.borrow_mut().push(s.clone());
                            Ok(Box::new(crate::fts_directory::SharedFtsStorage(s)))
                        }
                        Err(e) => Err(Some(format!("dossier du plein texte {table} : {e}"))),
                    }
                }
                crate::fts_handle::FtsStorage::LocalFs { base_path } => {
                    let dir = std::path::Path::new(base_path).join(&index_name);
                    match FsShardStorage::new(&dir.to_string_lossy()) {
                        Ok(s) => Ok(Box::new(s)),
                        Err(e) => Err(Some(format!("stockage du plein texte {table} : {e}"))),
                    }
                }
            }
        };

        // Blob-backed readers use lucivy's existing immutable snapshot handle.
        // No writable handle, deferred buffer, CREATE fallback or close commit.
        if self.lecture_seule && matches!(self.fts_storage, crate::fts_handle::FtsStorage::BlobBacked { .. }) {
            let handle = crate::fts_handle::open_blob_snapshot(blob_store.as_ref(), &index_name)
                .map_err(|e| Some(format!("lecture du plein texte {table} : {e}")))?;
            let handle = Arc::new(handle);
            self.fts_handles.insert(table.to_string(), handle.clone());
            self.publish_read_view();
            return Ok(handle);
        }

        let handle = match ShardedHandle::open_with_storage(storage()?) {
            Ok(h) => h,
            Err(ouverture) => {
                if self.lecture_seule {
                    return Err(Some(format!("index plein texte {table} absent ou illisible en lecture seule : {ouverture}")));
                }
                let positions = self.fts_positions_of(table);
                let config = match crate::fts_handle::build_schema_config_with_positions(
                    text_fields,
                    filter_fields,
                    crate::fts_handle::DEFAULT_SHARDS,
                    positions,
                ) {
                    // The bounds of lucivy's lookup cache, fixed at the creation (`fts.lookup_cache`); absent, lucivy's.
                    Ok(mut c) => {
                        c.lookup_cache_min_slots = self.fts_lookup_cache.min_slots;
                        c.lookup_cache_max_slots = self.fts_lookup_cache.max_slots;
                        c
                    }
                    Err(e) => return Err(Some(format!("schéma du plein texte invalide pour {table} : {e}"))),
                };
                match ShardedHandle::create_with_storage(storage()?, &config) {
                    Ok(h) => h,
                    Err(e) => {
                        return Err(Some(format!(
                            "création de l'index plein texte de {table} échouée : {e} (ouverture : {ouverture})"
                        )))
                    }
                }
            }
        };

        let handle = Arc::new(handle);
        if let Some((g, d)) = revert_to_generation {
            match handle.revert_to(g) {
                Ok(()) => {
                    if let Some(storage) = files.borrow().last() {
                        if let Err(e) = storage.rewind_to(g) {
                            return Err(Some(format!("plein texte {table} : revenu à la génération {g}, marque du dossier impossible ({e})")));
                        }
                    }
                    eprintln!("[rag3weaver] plein texte {table} : génération du dossier {d}, de la base {g} — dossier revenu à la génération {g}, sans rebâti");
                }
                Err(e) => {
                    // Le retour a échoué, tout ou rien : le dossier est resté où il était. Il est marqué à rebâtir, et
                    // la prochaine ouverture le jette comme avant.
                    eprintln!("[rag3weaver] plein texte {table} : retour à la génération {g} impossible ({e}) — marqué à rebâtir");
                    if let Some(entite) = self.entity_of_fts_table(table) {
                        let _ = self.mark_fts_pending(&[entite.as_str()]);
                    }
                    return Err(Some(format!("plein texte {table} : retour à la génération {g} impossible ({e}) — à rouvrir")));
                }
            }
        }
        // **La génération de la base, étiquetée si l'index ne la garde pas** : la dernière marque d'un processus (sa
        // fermeture) est posée après la fermeture de ses index, sans étiquette. Le dossier et la base sont d'accord sur
        // elle : son état est celui du dossier, et l'étiqueter maintenant la rend disponible à un retour.
        if !self.lecture_seule && base_generation > 0 && handle.is_tagged() && revert_to_generation.is_none() {
            let dossier = files.borrow().last().map(|s| s.key());
            if let Some(key) = dossier {
                let dir = match &self.fts_storage {
                    crate::fts_handle::FtsStorage::Files { base_path } => std::path::Path::new(base_path).join(&key),
                    _ => std::path::PathBuf::new(),
                };
                let gardees = crate::fts_directory::FtsShardStorage::kept_generations(&dir);
                if crate::fts_directory::generation_on_disk(&dir) == Some(base_generation) && !gardees.contains(&base_generation) {
                    if let Err(e) = handle.commit_tagged(base_generation) {
                        eprintln!("[rag3weaver] plein texte {table} : étiqueter la génération {base_generation} de la base : {e}");
                    }
                }
            }
        }
        // Ce qui reste d'une génération que la base a validée depuis : relâché.
        if !self.lecture_seule && base_generation > 0 && handle.is_tagged() {
            if let Err(e) = handle.release_below(base_generation) {
                eprintln!("[rag3weaver] plein texte {table} : relâcher sous la génération {base_generation} : {e}");
            }
        }
        // Un seul stockage par dossier : le dernier créé, celui de l'ouverture qui a réussi (une ouverture ratée puis
        // une création en font deux). Deux compteurs de génération pour un dossier étiquetteraient deux fois la même.
        if let Some(storage) = files.into_inner().pop() {
            let key = storage.key();
            self.fts_files.retain(|s| s.key() != key);
            self.fts_files.push(storage);
        }
        self.fts_handles.insert(table.to_string(), handle.clone());
        self.publish_read_view();
        Ok(handle)
    }

    /// Note qu'un index n'a pas pu s'ouvrir ou se créer, avec sa raison.
    fn note_index_failure(&self, genre: &str, table: &str, raison: &str) {
        self.index_echecs.lock().unwrap_or_else(|p| p.into_inner()).insert((genre.to_string(), table.to_string()), raison.to_string());
    }

    /// Un index qui s'ouvre n'est plus en échec.
    fn forget_index_failure(&self, genre: &str, table: &str) {
        self.index_echecs.lock().unwrap_or_else(|p| p.into_inner()).remove(&(genre.to_string(), table.to_string()));
    }

    /// **Les index qui n'ont pas pu s'ouvrir ou se créer** : (genre, table) →
    /// raison. Genres : [`PLEIN_TEXTE_INDEX`], [`CREUX_INDEX`], [`VECTEUR_INDEX`].
    pub fn index_failures(&self) -> BTreeMap<(String, String), String> {
        self.index_echecs.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }

    /// Gracefully close all lucivy FTS indexes to release file locks.
    /// Must be called before dropping the Catalog when the DB will be reopened
    /// in the same process (e.g. tests, hot reload).
    pub fn shutdown(&mut self) -> Result<(), CatalogError> {
        self.check_reopen()?;
        // La vue de lecture lâche ses poignées avant leur fermeture.
        self.read_view.clear();
        // Collect table names for FTS and sparse.
        let mut fts_tables: Vec<String> = Vec::new();
        for name in self.entity_configs.keys() {
            fts_tables.push(name.clone());
        }
        let sparse_tables: Vec<String> = self.sparse_handles.keys().cloned().collect();

        self.emit_event(CatalogEvent::ShutdownStarted {
            fts_tables: fts_tables.clone(),
            sparse_tables: sparse_tables.clone(),
        });

        // 1. Close lucivy FTS indexes (release writer locks).
        let mut fts_closed: usize = 0;
        let mut fts_failed: Vec<String> = Vec::new();
        // Handles Rust d'abord, via le même chemin que `Drop` — voir
        // `close_fts_handles` pour la raison (drainage des merges avant que la
        // connexion C++ disparaisse).
        let (closed, failed) = self.close_fts_handles();
        fts_closed += closed;
        for f in &failed {
            eprintln!("[rag3weaver] shutdown: fermeture FTS incomplète — {f}");
        }
        fts_failed.extend(failed);

        // Le chemin C++ (`CALL CLOSE_LUCIVY_INDEX`) est retiré : plus aucun index
        // C++ n'est créé, donc il n'y a rien à fermer de ce côté.

        // 2. Commit and drop sparse handles (release writer locks).
        let mut sparse_committed: usize = 0;
        let mut sparse_failed: Vec<String> = Vec::new();
        let mut all_sparse: Vec<(String, Arc<sparse_vector::handle::SparseHandle>)> =
            self.sparse_handles.drain().collect();
        for (scope, handles) in self.parked_sparse.drain() {
            all_sparse.extend(handles.into_iter().map(|(t, h)| (format!("{t}@{}/{}", scope.org, scope.project), h)));
        }
        for (table, handle) in all_sparse {
            match handle.commit_inner() {
                Ok(_) => sparse_committed += 1,
                Err(e) => {
                    eprintln!("[rag3weaver] shutdown: failed to commit sparse handle {table}: {e}");
                    sparse_failed.push(format!("{table}: {e}"));
                }
            }
        }

        // 3. Everything above committed into the buffer; this is the last
        //    boundary before the connection goes away.
        self.flush_blob_store("shutdown")?;

        let close_error = if fts_failed.is_empty() && sparse_failed.is_empty() { None }
            else { Some(format!("index shutdown incomplete: FTS {fts_failed:?}; sparse {sparse_failed:?}")) };
        self.emit_event(CatalogEvent::ShutdownCompleted {
            fts_closed,
            fts_failed,
            sparse_committed,
            sparse_failed,
        });
        match close_error { Some(error) => Err(CatalogError::IndexPersistence(error)), None => Ok(()) }
    }

    fn check_model_capabilities(&self) -> Result<(), CatalogError> {
        if self.embedder.is_none() && (self.config.embedding.is_some()
            || self.sparse_embedder.is_some() || self.dual_embedder.is_some()
            || self.config.knowledge_bases.values().any(|kb| kb.signals.vector() || kb.signals.sparse()))
        {
            return Err(CatalogError::EmbeddingModelUnavailable(
                "catalogue sans modèle : profil lexical seul, fournisseur ou déclaration dense/sparse refusé".into(),
            ));
        }
        Ok(())
    }

    pub fn initialize(&mut self) -> Result<(), CatalogError> {
        self.check_reopen()?;
        self.check_model_capabilities()?;
        #[cfg(feature = "rag3db-native")]
        if self.dialect.speaks_cypher() {
            crate::dataflow::migrations::physical_index::refuse_normal_catalog_open(self.conn.as_ref())
                .map_err(|e| CatalogError::SchemaError(e.to_string()))?;
        }
        self.initialize_storage()
    }

    #[cfg(feature = "rag3db-native")]
    pub(crate) fn initialize_owned_physical(
        &mut self,
        access: &crate::dataflow::migrations::physical_index::PhysicalAccess,
    ) -> Result<(), CatalogError> {
        self.check_reopen()?;
        self.check_model_capabilities()?;
        access.validate(self.conn.as_ref()).map_err(|e| CatalogError::SchemaError(e.to_string()))?;
        self.lecture_seule = access.readonly();
        self.initialize_storage()
    }

    fn initialize_storage(&mut self) -> Result<(), CatalogError> {
        // The COPY files a killed process left behind (ticket of 11 November 2026).
        let swept = crate::dataflow::record_nodes::sweep_dead_copy_files();
        if swept > 0 {
            eprintln!("[rag3weaver] {swept} fichier(s) CSV de COPY d'un processus mort retiré(s) du dossier temporaire");
        }
        if let Ok(Some(rate)) = self.read_meta_key(INDEX_RATE_KEY) {
            if let Ok(rate) = rate.parse::<f64>() {
                self.file_lag().set_rate(&self.scope().clone(), rate);
            }
        }
        self.choisir_le_stockage_du_plein_texte();
        self.dire_l_embarqueur_absent();
        if self.lecture_seule {
            return self.initialiser_en_lecture();
        }
        // 0. Backend setup (CREATE EXTENSION, CREATE SCHEMA, etc.)
        for stmt in self.dialect.setup_statements() {
            self.conn.execute(&stmt)
                .map_err(|e| CatalogError::DbError(e.to_string()))?;
        }

        // 1. Validate schema
        let validation = validate_schema(&self.config);
        if !validation.valid {
            return Err(CatalogError::ValidationFailed(
                validation.errors.join("; "),
            ));
        }

        // 2. Generate DDL (using dialect for backend-specific statements)
        let schema = generate_full_schema_with_dialect(&self.config, self.dialect.as_ref())
            .map_err(|e| CatalogError::SchemaError(e.to_string()))?;

        // 3. Execute DDL statements (tables first)
        for ddl in &schema.ddl {
            self.conn
                .execute(ddl)
                .map_err(|e| CatalogError::DbError(e.to_string()))?;
        }

        // 4. Execute index statements
        for idx in &schema.indexes {
            self.conn
                .execute(idx)
                .map_err(|e| CatalogError::DbError(e.to_string()))?;
        }

        // 6. Pre-warm chunker cache for ingestion nodes
        self.warm_chunker_cache();

        // 7. Initialize checkpoint store for crash-recovery (unless already set by tests)
        //
        // `CypherCheckpointStore` porte son dialecte dans son nom : ses DDL et
        // ses MERGE sont du Cypher en dur. Devant un backend SQL il échoue dès
        // le `CREATE NODE TABLE` — on ne le monte donc que là où il tourne, et
        // on dit ce qui manque quand on ne le monte pas.
        if self.checkpoint_store.is_none() {
            // **C'est le dialecte qui dit ce qu'il sait offrir.** Choisir ici
            // sur son nom serait refaire la fragilité qu'on a payée toute la
            // journée : un backend neuf n'aurait qu'à s'appeler autrement pour
            // repartir en silence sans reprise après incident.
            let dossier = self
                .config
                .checkpoint_dir
                .clone()
                .unwrap_or_else(crate::dataflow::checkpoint_store::Spiller::dossier_par_defaut);
            match self.dialect.nouveau_magasin_de_checkpoints(self.conn.clone(), dossier) {
                Some(cp_store) => {
                    cp_store.initialize().map_err(CatalogError::DbError)?;
                    self.checkpoint_store = Some(cp_store);
                }
                None => {
                    // Aucun des dialectes livrés n'en arrive là : c'est la
                    // porte d'un dialecte neuf, qui doit la fermer avant
                    // d'ouvrir une base.
                    return Err(CatalogError::DurableStoreMissing(format!(
                        "aucun magasin de points de reprise pour le dialecte « {} » : une \
                         ingestion interrompue ne pourrait pas reprendre. Fournis-en un avec \
                         set_checkpoint_store() avant initialize().",
                        self.dialect.name()
                    )));
                }
            }
        }

        // 8. Initialize blob store for lucivy/sparse index persistence
        //    Must be before ensure_sparse_handle() which needs blob_store.
        //
        // La **table** vient du dialecte, donc elle se pose partout — y compris
        // quand l'appelant a fourni son propre magasin, qui écrit dedans.
        let blob_ddl = self.dialect.create_blob_table();
        self.conn.execute(&blob_ddl).map_err(|e| CatalogError::DbError(e.to_string()))?;
        // La mise de côté avant purge (`keepFor`) : interne, idempotente,
        // posée à chaque ouverture — une base d'avant la reçoit sans migration.
        self.conn
            .execute(&self.dialect.create_aside_table())
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        self.poser_index(self.dialect.blob_store_indexes(&self.dialect.internal_table("_index_blobs")));

        if self.blob_store.is_none() && !self.dialect.speaks_cypher() {
            // Même raison qu'en 7 : `CypherBlobStore` parle Cypher. Sans
            // magasin, les index FTS et sparse ne se posent nulle part — ce
            // qui se voyait *plus tard*, sous forme de recherche vide après
            // réouverture. Un refus maintenant, qui dit quoi fournir.
            return Err(CatalogError::DurableStoreMissing(format!(
                "aucun magasin de blobs pour le dialecte « {} » (le seul livré d'office parle \
                 Cypher) : les index plein texte et creux ne survivraient pas à la fermeture. \
                 Fournis-en un avec set_blob_store() avant initialize() — \
                 PostgresBlobStore pour PostgreSQL.",
                self.dialect.name()
            )));
        }
        if self.blob_store.is_none() && self.dialect.speaks_cypher() {
            // `sync_conn` est un vestige de l'époque async : depuis la migration
            // sync, `self.conn` EST une connexion synchrone, et
            // `from_sync_connection` prend justement un `Arc<dyn DbConnection>`.
            //
            // On l'utilise donc directement. Le repli MemBlobStore rendait le
            // store **volatile** dès que `set_sync_connection` n'était pas
            // appelé — ce que ne font ni les tests ni le chemin nominal. Les
            // index FTS et sparse vivant dans le BlobStore, ils ne survivaient
            // alors pas à une réouverture de la base.
            // `sync_conn` est typé Arc<dyn SyncDbConnection> et `conn`
            // Arc<dyn DbConnection> : deux objets-traits distincts, sans upcast
            // automatique. On construit donc le store depuis l'un ou l'autre.
            let store = match self.sync_conn.clone() {
                Some(sc) => CypherBlobStore::from_sync_connection(sc),
                None => CypherBlobStore::from_sync_connection(self.conn.clone()),
            };
            // Write-back buffer: lucivy rewrites `.managed.json` once per
            // registered file during a commit, and every write-through was a
            // MERGE round-trip. The buffer collapses them; `flush_blob_store`
            // pushes the survivors at the end of each drain.
            let buffer = Arc::new(BufferedBlobStore::new(store));
            self.blob_buffer = Some(buffer.clone());
            self.blob_store = Some(buffer);
        }

        // 10. Load persisted entity configs, relations, and KB configs from _catalog_meta
        self.load_entity_configs()?;
        self.load_relations()?;
        self.load_kb_configs()?;
        // **Les bases de connaissances sont des entités dérivées** : les
        // entités du schéma reçoivent leur config d'enregistrement, puis
        // chaque KB — du schéma ou persistée — est traduite et posée.
        let version_avant = self.read_meta_key(crate::scope::SCHEMA_VERSION_KEY)?;
        self.traduire_les_kb(true)?;

        // 11. Les index sparse de toute entité découpée à signal sparse —
        //     dérivées comprises — rouverts depuis les blobs.
        if self.sparse_embedder.is_some() || self.dual_embedder.is_some() {
            let mut tables_sparse: Vec<String> = self
                .entity_configs
                .iter()
                .filter(|(_, c)| c.has_simple_pipeline() && c.signals.sparse() && c.chunked != Some(false))
                .map(|(nom, _)| format!("{nom}_Chunk"))
                .collect();
            tables_sparse.sort();
            for table in tables_sparse {
                self.ensure_sparse_handle(&table);
            }
        }

        // 10 ter. Un chargement en masse interrompu a pu laisser un index
        // vectoriel détruit : on le rebâtit avant de servir la moindre requête.
        self.restore_dropped_vector_indexes()?;

        // 10 quater. Et ce qu'une mort brutale a emporté : un index retiré par
        //     le rejeu du journal, ou laissé derrière sa table. Aucun drapeau
        //     ne le dit — c'est le moteur qu'on interroge, par la sonde qui le
        //     répare du même geste.
        self.rebuild_detached_vector_indexes()?;

        // 10 bis. Multi-tenant (doc 37) : tables _Org/_Project, colonnes de scope
        // sur les bases d'avant, nœuds de la cellule courante.
        for ddl in crate::schema::generate_scope_tables_ddl(self.dialect.as_ref()) {
            self.conn.execute(&ddl).map_err(|e| CatalogError::DbError(e.to_string()))?;
        }
        self.migrate_scope_columns()?;
        self.migrer_les_kb_v7(version_avant.as_deref())?;
        self.noter_la_dette_du_modele_courant();
        self.ensure_scope_nodes()?;
        self.multi_cell = self.multi_cell || self.count_scope_nodes()? > 1;

        // 11. Initialize search backend (default: Rag3dbSearchBackend)
        if self.search_backend.is_none() {
            self.search_backend = Some(Arc::new(
                crate::rag3db_search_backend::Rag3dbSearchBackend::new(self.conn.clone()),
            ));
            self.search_backend_par_defaut = true;
        }

        // Ce qu'on accepte sans l'appliquer, on le dit au montage — pas quand
        // quelqu'un s'étonnera d'un classement inchangé.
        self.signaler_les_options_inertes();

        // Un processus neuf ne sait pas ce que le précédent a laissé en
        // dette de rendu : la première passe de rattrapage regardera.
        self.peut_devoir_un_rendu = self.entity_configs.values().any(|c| c.derived.is_some());
        self.initialized = true;
        Ok(())
    }

    /// Get the search backend.
    pub fn search_backend(&self) -> Option<Arc<dyn crate::search_backend::SearchBackend>> {
        self.search_backend.clone()
    }

    // ── Entity Registration ──────────────────────────────────────────────

    /// Register an entity. Supports simple pipeline, KB participation, or both.
    ///
    /// For entities with simple pipeline fields (`is_content`/`is_title`):
    /// creates entity table, chunk table, FTS/vector/sparse indexes.
    ///
    /// For KB-only entities (`content_for`/`title_for`): creates only the
    /// entity table. Indexes are created by `register_kb()`.
    ///
    /// Order-independent: if a KB mentioned by this entity is already registered,
    /// it will be re-triggered to pick up the new fields.
    /// **Ce qu'une dérivation exige des autres entités** : la racine est
    /// enregistrée et n'est pas elle-même dérivée (pas de chaîne pour
    /// l'instant : une dérivée de dérivée se re-rendrait en cascade, on le
    /// décidera quand un cas le demandera) ; chaque règle `gather` nomme une
    /// relation déclarée qui touche la racine dans le sens dit, et les champs
    /// relus existent sur la voisine.
    fn verifier_la_derivation(&self, entity_name: &str, derivee: &crate::config::DerivedConfig) -> Result<(), String> {
        derivee.validate_context(entity_name, |n| self.entity_configs.get(n), |n| self.config.relations.get(n))
    }

    pub fn register_entity(
        &mut self,
        entity_name: &str,
        config: crate::config::EntityConfig,
    ) -> Result<(), CatalogError> {
        self.check_initialized()?;
        self.enregistrer_l_entite(entity_name, config)
    }

    /// Le corps de [`Self::register_entity`], sans exiger que le catalogue
    /// soit déclaré initialisé : `initialize` s'en sert pour poser les
    /// entités dérivées traduites des bases de connaissances.
    fn enregistrer_l_entite(
        &mut self,
        entity_name: &str,
        config: crate::config::EntityConfig,
    ) -> Result<(), CatalogError> {
        // Validate field definitions
        config.validate().map_err(|e| CatalogError::SchemaError(e))?;
        if !self.dialect.capabilities().structured_fields && config.fields.values().any(|f| matches!(f.field_type, FieldType::Money | FieldType::List(_) | FieldType::Struct(_))) {
            return Err(CatalogError::SchemaError("native structured payloads currently require rag3db".into()));
        }

        if let Some(derivee) = &config.derived {
            self.verifier_la_derivation(entity_name, derivee).map_err(CatalogError::SchemaError)?;
        }

        // **Le même modèle des deux côtés, ou rien.**
        //
        // `Catalog::rechercher` n'embarque la requête avec le dual que si `vector`
        // **et** `sparse` sont demandés — un seul passage sert alors les deux.
        // Partout ailleurs, `bm25+vector` compris, la requête passe par
        // l'embedder du catalogue. Un factice là, un vrai modèle pour indexer :
        // deux espaces vectoriels sans rapport, des scores plausibles et faux,
        // et **aucune erreur**. Trouvé le 29 août 2026 après trois briques de
        // dichotomie (`docs/issues/29-08-2026/01`) ; le montage était copié
        // dans quatre fichiers de tests.
        //
        // C'est ici qu'on peut trancher, et pas quand le dual est posé : les
        // signaux d'une entité ne sont connus qu'à sa déclaration.
        if (config.signals.vector() || config.signals.sparse()) && self.embedder.is_none() {
            return Err(CatalogError::EmbeddingModelUnavailable(
                format!("'{entity_name}' demande dense/sparse dans un catalogue lexical sans modèle"),
            ));
        }
        let requete_par_le_dual = config.signals.vector() && config.signals.sparse();
        if config.signals.vector()
            && !requete_par_le_dual
            && self.dual_embedder.is_some()
            && self.embedder.as_ref().is_some_and(|e| e.is_mock())
            && !self.config.allow_mock_embedder
        {
            return Err(CatalogError::SchemaError(format!(
                "'{entity_name}' demande le signal `vector` sans `sparse` : ses requêtes seront                  embarquées par '{}', l'embedder factice du catalogue, pendant que l'embedder                  dual indexera ses documents. Deux espaces vectoriels sans rapport — les scores                  seraient plausibles et faux. Passer le même modèle à `Catalog::new` (un                  `Arc<dyn Embedder>` convient), ou déclarer `allow_mock_embedder: true`.",
                self.embedder.as_ref().expect("mock capability checked").name()
            )));
        }

        if !config.signals.is_empty() && !config.has_simple_pipeline() && !config.has_kb_participation() {
            return Err(CatalogError::SchemaError(
                format!("Entity '{}' has no content fields — need at least is_content=true (simple pipeline) or content_for/title_for (KB participation)", entity_name),
            ));
        }

        let entity_def = Self::entity_config_to_entity_def(&config);

        let mut nouveau_rendu = false;
        if let Some(old_config) = self.entity_configs.get(entity_name) {
            nouveau_rendu = config.derived.as_ref().is_some_and(|d| matches!(d.identity, crate::config::DerivedIdentity::Content { .. })) && (
                old_config.derived != config.derived || old_config.chunked != config.chunked ||
                old_config.content_fields() != config.content_fields() || old_config.title_field() != config.title_field() ||
                serde_json::to_value(&old_config.chunking).ok() != serde_json::to_value(&config.chunking).ok()
            );
            // ── Idempotent path: entity already registered ──
            if old_config.derived.as_ref().map(|d| &d.identity) != config.derived.as_ref().map(|d| &d.identity) {
                return Err(CatalogError::SchemaError(format!("{entity_name} : changement d'identité dérivée interdit sans migration déclarée")));
            }
            if old_config.search_index != config.search_index {
                // Changer la représentation publique d'une base peuplée exige
                // une migration explicite, y compris lors d'une réouverture
                // avec un ancien schéma qui omettrait l'association persistée.
                let rows = self.conn.execute(&self.dialect.count_rows(entity_name))
                    .map_err(|e| CatalogError::DbError(e.to_string()))?;
                let count = rows.rows.first().and_then(|r| r.first()).and_then(|v| v.as_i64())
                    .ok_or_else(|| CatalogError::DbError(format!("{entity_name} : comptage avant changement d'index public illisible")))?;
                let declaree = self.bascule_declaree.as_ref()
                    .is_some_and(|(entite, index)| entite == entity_name && index == &config.search_index);
                if count > 0 && !declaree {
                    return Err(CatalogError::SchemaError(format!("{entity_name} : changement d'index public interdit sur une entité peuplée sans migration déclarée")));
                }
            }
            self.migrate_entity(entity_name, old_config.clone(), &config)?;
        } else {
            // ── Fresh registration: create tables + indexes ──
            self.create_entity_tables(entity_name, &config, &entity_def)?;
        }

        // Create sparse handle if needed (simple pipeline with sparse signal)
        if config.has_simple_pipeline() && config.signals.sparse() {
            let chunk_table = format!("{entity_name}_Chunk");
            self.ensure_sparse_handle(&chunk_table);
        }

        // Persist + update in-memory
        self.persist_entity_config(entity_name, &config)?;
        self.config.entities.insert(entity_name.to_string(), entity_def);
        self.entity_configs.insert(entity_name.to_string(), config.clone());
        if let Some(derived) = config.derived.as_ref().filter(|d| matches!(d.identity, crate::config::DerivedIdentity::Content { .. })) {
            // La relation générée rejoint les contrats communs de lien, d'annulation
            // et de fermeture de ressources ; aucune écriture parallèle au graphe.
            let relation = crate::config::RelationDef {
                from: entity_name.to_string(), to: derived.from.clone(),
                properties: Some(HashMap::from([(crate::config::DerivedConfig::RENDER_HASH.to_string(), crate::config::FieldDef { currency: None, scale: None,
                    field_type: FieldType::Text, title_for: None, content_for: None, boost: None, default_value: None,
                })])),
                key: Vec::new(),
            };
            let name = crate::schema::derived_rel_name(entity_name);
            self.persist_relation(&name, &relation)?;
            self.config.relations.insert(name, relation);
        }
        self.publish_read_view();
        if nouveau_rendu {
            let derived = config.derived.as_ref().expect("nouveau rendu d'une dérivée");
            let result = self.conn.execute(&self.dialect.select_all_uuids(&derived.from))
                .map_err(|e| CatalogError::DbError(format!("racines à re-rendre : {e}")))?;
            let roots: Vec<String> = result.rows.iter().filter_map(|r| r.first().and_then(|v| v.as_str()).map(str::to_string)).collect();
            // Ici la définition nouvelle est persistée : contrairement à une
            // mise à jour seulement en file, sa dette doit survivre au processus.
            let query = self.dialect.mark_derived_references_pending(entity_name, &derived.from, &crate::schema::derived_rel_name(entity_name));
            for batch in roots.chunks(5_000) {
                self.conn.execute_with_params(&query, &[QueryParam::new("uuids", CypherValue::List(batch.iter().cloned().map(CypherValue::String).collect()))])
                    .map_err(|e| CatalogError::DbError(format!("dette de la nouvelle recette : {e}")))?;
            }
            // La recette concerne toutes les cellules, mais la file n'appartient
            // qu'à la cellule courante. Le rattrapage relira la dette persistée
            // de chaque cellule ; aucune racine étrangère n'entre dans ce lot.
            self.peut_devoir_un_rendu = true;
        }
        if config.derived.is_some() {
            // Une dérivée neuve sur des racines déjà posées : à rendre.
            self.peut_devoir_un_rendu = true;
        }

        // Les bases que cette entité alimente (`title_for` / `content_for`) :
        // leur dérivée est (re)traduite — c'est l'entité qui porte `title_for`
        // qui donne sa racine à une base enregistrée avant elle.
        let mut kbs: Vec<String> = Vec::new();
        for f in config.fields.values() {
            if let Some(ref kb) = f.title_for {
                if kb != "self" && self.config.knowledge_bases.contains_key(kb) {
                    kbs.push(kb.clone());
                }
            }
            if let Some(ref liste) = f.content_for {
                for kb in liste {
                    if kb != "self" && self.config.knowledge_bases.contains_key(kb) {
                        kbs.push(kb.clone());
                    }
                }
            }
        }
        kbs.sort();
        kbs.dedup();
        for kb in kbs {
            let kb_config = self.config.knowledge_bases.get(&kb).cloned().unwrap_or_default();
            self.traduire_une_kb(&kb, &kb_config)?;
        }
        // Its chunks may already owe their vectors (a vector signal gained since they were written).
        self.note_the_debt_of_the_entity(entity_name);

        Ok(())
    }

    /// Convert an EntityConfig (simple fields) to an EntityDef (catalog-level definition).
    fn entity_config_to_entity_def(config: &crate::config::EntityConfig) -> crate::config::EntityDef {
        let mut entity_fields = HashMap::new();
        for (name, sfd) in &config.fields {
            entity_fields.insert(name.clone(), crate::config::FieldDef { currency: sfd.currency.clone(), scale: sfd.scale,
                field_type: sfd.field_type.clone(),
                title_for: sfd.title_for.clone(),
                content_for: sfd.content_for.clone(),
                boost: None,
                default_value: None,
            });
        }
        crate::config::EntityDef {
            fields: entity_fields,
            hashsafe: config.hashsafe.clone(),
            derived_from: config.derived.as_ref().map(|d| d.from.clone()),
        }
    }

    /// L'`_uuid` qu'aura une ligne de `entity_name` portant `data` — le même
    /// calcul que `ingest_entities`, exposé pour que ceux qui relient des
    /// entités par identité (l'ingestion de code) n'aient pas à le deviner.
    pub fn entity_uuid(&self, entity_name: &str, data: &BTreeMap<String, CypherValue>) -> Result<String, CatalogError> {
        self.entity_uuid_in(&self.scope.clone(), entity_name, data)
    }

    /// [`entity_uuid`](Self::entity_uuid) dans une cellule donnée : celle de la
    /// requête (marche 1 bis), et non celle du catalogue.
    pub fn entity_uuid_in(
        &self,
        cell: &crate::scope::Scope,
        entity_name: &str,
        data: &BTreeMap<String, CypherValue>,
    ) -> Result<String, CatalogError> {
        let entity_def = self.config.entities.get(entity_name)
            .ok_or_else(|| CatalogError::UnknownEntity(entity_name.to_string()))?;
        Ok(Self::uuid_for_in(cell, entity_name, entity_def, data))
    }

    /// L'identité dans la cellule par défaut : celle d'avant les cellules.
    #[cfg(test)]
    fn uuid_for(entity_name: &str, entity_def: &crate::config::EntityDef, data: &BTreeMap<String, CypherValue>) -> String {
        Self::uuid_for_in(&crate::scope::Scope::default(), entity_name, entity_def, data)
    }

    /// **L'identité d'une ligne : (cellule, identité déclarée)** (migration (a)
    /// de la marche 1 bis, tranchée par Lucie le 11 octobre 2026). La cellule
    /// par défaut garde exactement la formule d'avant, et aucune base existante
    /// ne change d'identité ; une autre cellule entre dans le hachage, et la
    /// même fiche écrite dans deux cellules fait deux lignes.
    pub(crate) fn uuid_for_in(
        cell: &crate::scope::Scope,
        entity_name: &str,
        entity_def: &crate::config::EntityDef,
        data: &BTreeMap<String, CypherValue>,
    ) -> String {
        let mut field_values: Vec<String> = if let Some(ref hashsafe_fields) = entity_def.hashsafe {
            hashsafe_fields
                .iter()
                .map(|f| data.get(f).map(identity_text).unwrap_or_default())
                .collect()
        } else {
            // Tous les champs de la ligne, sauf sa cellule : elle n'y était pas
            // avant les cellules (posée après le calcul), et elle n'entre dans
            // l'identité que par la règle ci-dessous.
            let mut v: Vec<String> = data
                .iter()
                .filter(|(k, _)| k.as_str() != crate::scope::ORG_COLUMN && k.as_str() != crate::scope::PROJECT_COLUMN)
                // A system column (`_…`) as before: its formula is the existing bases' identity.
                .map(|(k, v)| if k.starts_with('_') { format!("{}={}", k, v.as_str().unwrap_or("")) } else { format!("{}={}", k, identity_text(v)) })
                .collect();
            v.sort();
            v
        };
        if !cell.is_default() {
            field_values.insert(0, format!("_cellule={}/{}", cell.org, cell.project));
        }
        // **La naissance d'une ligne à générations** (2a′-2, page 06, § 11) : une ligne née à un rang
        // au-delà de 0, ou dans une autre couche que celle du backend, porte sa couche et son rang dans
        // son identité. Une ligne de la génération 0 du backend garde l'uuid de sa seule clé.
        let depuis = data.get(crate::generations::DEPUIS).and_then(|v| v.as_i64()).unwrap_or(0);
        let couche = data.get(crate::generations::COUCHE).and_then(|v| v.as_str()).unwrap_or(crate::generations::COUCHE_DU_BACKEND);
        if depuis > 0 || couche != crate::generations::COUCHE_DU_BACKEND {
            field_values.push(format!("{}={couche}", crate::generations::COUCHE));
            field_values.push(format!("{}={depuis}", crate::generations::DEPUIS));
        }
        let refs: Vec<&str> = field_values.iter().map(|s| s.as_str()).collect();
        hashsafe_uuid(entity_name, &refs)
    }

    /// La cellule que porte une ligne, sinon celle du catalogue.
    fn cellule_de(&self, data: &BTreeMap<String, CypherValue>) -> crate::scope::Scope {
        let champ = |c: &str| data.get(c).and_then(|v| v.as_str()).map(str::to_string);
        match (champ(crate::scope::ORG_COLUMN), champ(crate::scope::PROJECT_COLUMN)) {
            (Some(org), Some(project)) => crate::scope::Scope::new(org, project),
            _ => self.scope.clone(),
        }
    }

    /// Create all tables and indexes for a new entity.
    ///
    /// Always creates the entity node table. Only creates chunk table, FTS,
    /// vector and sparse indexes if the entity has simple pipeline content
    /// fields (is_content=true). KB-only entities get their indexes through
    /// `register_kb()` instead.
    /// Poser des index secondaires, en absorbant le seul échec attendu.
    ///
    /// Le dialecte propose les mêmes index pour toute table de données, dont un
    /// sur `_parent_uuid` — qui n'existe que sur les tables de chunks. Cet
    /// échec-là est normal et se tait ; **tout autre remonte**, parce qu'un
    /// index qui ne se pose pas sans qu'on le sache est une lenteur qu'on
    /// cherchera ailleurs pendant des heures.
    fn poser_index(&self, ddls: Vec<String>) {
        for ddl in ddls {
            if let Err(e) = self.conn.execute(&ddl) {
                let msg = e.to_string().to_lowercase();
                let colonne_absente = msg.contains("does not exist")
                    || msg.contains("42703")
                    || msg.contains("not found");
                if !colonne_absente {
                    self.emit_event(CatalogEvent::Warning {
                        context: "index".into(),
                        message: format!("index non posé — {ddl} : {e}"),
                    });
                }
            }
        }
    }

    fn create_entity_tables(
        &self,
        entity_name: &str,
        config: &crate::config::EntityConfig,
        entity_def: &crate::config::EntityDef,
    ) -> Result<(), CatalogError> {
        // 1. Entity node table (always)
        let entity_ddl = crate::schema::generate_node_table_ddl_with_dialect(entity_name, entity_def, self.dialect.as_ref())
            .map_err(|e| CatalogError::SchemaError(e.to_string()))?;
        self.conn.execute(&entity_ddl)
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        self.poser_index(self.dialect.secondary_indexes(entity_name));

        // Une dérivée pointe sa racine : `{Entité}_DERIVED_FROM`.
        if let Some(racine) = &entity_def.derived_from {
            let rel_ddl = if config.derived.as_ref().is_some_and(|d| matches!(d.identity, crate::config::DerivedIdentity::Content { .. })) {
                crate::schema::generate_content_derived_rel_ddl_with_dialect(entity_name, racine, self.dialect.as_ref())
            } else {
                crate::schema::generate_derived_rel_ddl_with_dialect(entity_name, racine, self.dialect.as_ref())
            }.map_err(|e| CatalogError::SchemaError(e.to_string()))?;
            self.conn.execute(&rel_ddl).map_err(|e| CatalogError::DbError(e.to_string()))?;
            self.poser_index(self.dialect.relation_indexes(&crate::schema::derived_rel_name(entity_name)));
        }

        // Skip chunk/FTS/vector/sparse for KB-only entities (no simple pipeline)
        if !config.has_simple_pipeline() {
            return Ok(());
        }

        // 2. Chunk table
        let chunk_ddl = crate::schema::generate_simple_chunk_table_ddl_with_dialect(
            entity_name, config, self.config.embedding_dim, self.dialect.as_ref(),
        ).map_err(|e| CatalogError::SchemaError(e.to_string()))?;
        self.conn.execute(&chunk_ddl)
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        self.poser_index(self.dialect.secondary_indexes(&format!("{entity_name}_Chunk")));

        // 3. CHUNKED_FROM relation
        let rel_ddl = crate::schema::generate_simple_chunk_rel_ddl_with_dialect(entity_name, self.dialect.as_ref())
            .map_err(|e| CatalogError::SchemaError(e.to_string()))?;
        self.conn.execute(&rel_ddl)
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        self.poser_index(self.dialect.relation_indexes(&format!("{entity_name}_CHUNKED_FROM")));

        // 4. Pas d'index FTS C++ : depuis le débranchement du repli, la recherche
        //    passe exclusivement par `ShardedHandle`. En créer un ici revenait à
        //    indexer chaque document deux fois pour ne jamais lire le second —
        //    ~60 % du temps des suites E2E (32,1 s -> 12,3 s sur e2e_symbol_search,
        //    80,9 s -> 34,1 s sur e2e_idempotent_registration).

        // 5. Le stockage de chaque modèle déjà enregistré, sur la table de
        //    chunks : colonne, marqueur, index HNSW. Une table naît sans aucune
        //    colonne de vecteurs ; elles arrivent avec les modèles.
        if config.signals.vector() && config.chunked != Some(false) {
            let chunk_table = format!("{entity_name}_Chunk");
            for entry in self.registered_embedding_models()? {
                self.add_model_storage_to_table(&chunk_table, &entry)?;
            }
        }

        // 6. Sparse vector index — handled by ensure_sparse_handle() in register_entity()

        Ok(())
    }

    // ── Chargement en masse de l'index vectoriel (doc 18) ────────────────

    /// Les index vectoriels des entités citées, **pour le modèle courant** :
    /// `(table de chunks, colonne, index)`. Seule une entité à pipeline simple
    /// et à signal vectoriel en a un — et seul l'index du modèle courant reçoit
    /// des vecteurs pendant un lot, donc c'est le seul qu'on détruit.
    pub(crate) fn vector_indexes_of(&self, entities: &[&str]) -> Vec<(String, String, String)> {
        let Some(slug) = self.current_embedding_slug() else { return vec![] };
        let Some(entry) = self.registered_embedding_models().ok().and_then(|m| m.into_iter().find(|e| e.slug() == slug)) else {
            return vec![];
        };
        entities
            .iter()
            .filter(|e| {
                self.entity_configs
                    .get(**e)
                    .map_or(false, |c| c.has_simple_pipeline() && c.signals.vector())
            })
            .map(|e| {
                let table = format!("{e}_Chunk");
                let s = crate::embedding_storage::VectorStorage::resolve(&table, &entry);
                (table, s.column, s.index)
            })
            .collect()
    }

    /// Détruit les index vectoriels des entités citées, exécute `f`, puis les
    /// reconstruit sur les tables pleines.
    ///
    /// C'est le mode nominal de HNSW : construire sur une table déjà remplie
    /// coûte 24 fois moins que l'insertion ligne par ligne — 16 663 ms contre
    /// 5 366 + 550 ms sur notre propre module dataflow (doc 18, mesuré par
    /// `building_the_vector_index_in_bulk_beats_row_by_row`).
    ///
    /// La bascule est **explicite** et jamais devinée : l'appelant sait si son
    /// lot est gros. Une première ingestion la veut, un `edit` qui réingère
    /// trois vecteurs certainement pas — il paierait une reconstruction
    /// complète pour économiser trois insertions.
    ///
    /// Pendant l'opération un drapeau `vector_index_dropped:{table}` est posé :
    /// si le processus meurt entre la destruction et la reconstruction,
    /// l'ouverture suivante rebâtit ([`Self::restore_dropped_vector_indexes`])
    /// au lieu de chercher en silence dans un index absent.
    pub fn bulk_vector_index<T>(
        &mut self,
        entities: &[&str],
        f: impl FnOnce(&mut Self) -> T,
    ) -> Result<T, CatalogError> {
        if self.in_transaction {
            // Pas de DDL dans la transaction de l'appelant : l'index reste
            // et se tient à jour ligne à ligne.
            return Ok(f(self));
        }
        let indexes = self.vector_indexes_of(entities);
        for (table, column, index) in &indexes {
            // Le drapeau est **par index**, et porte la colonne : avec
            // plusieurs modèles sur la même table, un drapeau par table en
            // écraserait N−1, et un processus mort laisserait des index
            // détruits sans trace.
            self.persist_meta_key(&format!("vector_index_dropped:{table}:{index}"), column)?;
            let ddl = self.dialect.drop_vector_index(table, index);
            self.conn
                .execute(&ddl)
                .map_err(|e| CatalogError::DbError(e.to_string()))?;
        }
        let out = f(self);
        for (table, column, index) in &indexes {
            self.rebuild_vector_index(table, column, index)?;
        }
        Ok(out)
    }

    /// Reconstruit un index vectoriel sur une table pleine, et lève le drapeau.
    ///
    /// **Le `DROP` devant n'est pas une précaution, c'est une correction.**
    /// `CREATE_VECTOR_INDEX` porte `skip_if_exists := true`, ce qui donne
    /// envie de le croire idempotent. Il ne l'est pas sur un index *détaché* :
    /// le moteur le refuse par [`INDEX_BEHIND_ITS_TABLE`], `skip_if_exists` ou
    /// non. Or c'est exactement l'état qu'une mort brutale peut laisser — donc
    /// l'appel que faisait la restauration d'ouverture
    /// ([`Self::restore_dropped_vector_indexes`]) était celui qui ne pouvait
    /// pas marcher, et son échec remontait jusqu'à faire **refuser
    /// l'ouverture** : pire que le défaut qu'elle corrigeait.
    ///
    /// Le `DROP` porte `skip_if_not_exists := true`, et les trois appelants
    /// sont des endroits où l'index est *censé* être absent — celui qui vient
    /// de le détruire, celui qui croit qu'il l'est, et celui qui vient de
    /// l'entendre refuser. Un `DROP` de plus n'y coûte rien, et répare les
    /// trois chemins d'une ligne.
    fn rebuild_vector_index(&self, table: &str, column: &str, index: &str) -> Result<(), CatalogError> {
        let retrait = self.dialect.drop_vector_index(table, index);
        if let Err(e) = self.conn.execute(&retrait) {
            // **Le seul refus attendu se tait ; tout le reste remonte.** Les
            // deux dialectes rendent aujourd'hui un `DROP` qui tolère
            // l'absence (`skip_if_not_exists := true`, `DROP INDEX IF
            // EXISTS`), donc le cas nominal — un index déjà absent — ne lève
            // rien. On absorbe quand même, parce que si ce `skip_if_not_exists`
            // disparaît un jour du dialecte, le défaut qui apparaît est une
            // **ouverture refusée** : le pire des deux côtés.
            //
            // Le jeu de motifs est celui de `poser_index`, et pas celui
            // d'`alter_absorbing` : ce dernier absorbe tout ce qui contient
            // « exist », donc aussi « existe déjà » — ce qu'on ne veut pas
            // taire ici, puisqu'un index qui existe encore après un `DROP`
            // signifie que le retrait n'a pas eu lieu.
            let msg = e.to_string().to_lowercase();
            let deja_absent = msg.contains("does not exist")
                || msg.contains("42703")
                || msg.contains("not found");
            if !deja_absent {
                return Err(CatalogError::DbError(e.to_string()));
            }
        }
        let ddl = self.dialect.create_vector_index(table, column, index);
        self.conn
            .execute(&ddl)
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        self.persist_meta_key(&format!("vector_index_dropped:{table}:{index}"), "")
    }

    /// À l'ouverture : rebâtir ce qu'une ingestion en masse interrompue a
    /// laissé détruit. Sans cela la recherche vectorielle rendrait moins de
    /// résultats **en silence** — exactement le défaut qu'on s'est promis de
    /// ne plus écrire.
    fn restore_dropped_vector_indexes(&mut self) -> Result<(), CatalogError> {
        for (table, column, index) in self.index_vectoriels_retires()? {
            eprintln!(
                "[rag3weaver] index vectoriel '{index}' laissé détruit par un chargement en masse interrompu — reconstruction"
            );
            self.rebuild_vector_index(&table, &column, &index)?;
        }
        Ok(())
    }

    /// **Les index vectoriels retirés** — pour un chargement en masse ou le
    /// temps d'un rattrapage : `(table de chunks, colonne, index)`, d'après
    /// leur drapeau en méta (`vector_index_dropped:…`, non vide).
    pub fn index_vectoriels_retires(&self) -> Result<Vec<(String, String, String)>, CatalogError> {
        let stmt = self.dialect.load_meta_by_prefix("prefix");
        let result = self
            .conn
            .execute_with_params(
                &stmt,
                &[QueryParam::new(
                    "prefix",
                    CypherValue::String("vector_index_dropped:".into()),
                )],
            )
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        let pending: Vec<(String, String, String)> = result
            .rows
            .iter()
            .filter_map(|row| {
                let (Some(CypherValue::String(k)), Some(CypherValue::String(v))) =
                    (row.get(0), row.get(1))
                else {
                    return None;
                };
                if v.is_empty() {
                    return None;
                }
                let reste = k.strip_prefix("vector_index_dropped:")?;
                // Forme d'aujourd'hui : `{table}:{index}` → colonne. Forme
                // d'avant : `{table}` → index, sur la colonne `embedding`.
                Some(match reste.split_once(':') {
                    Some((table, index)) => (table.to_string(), v.clone(), index.to_string()),
                    None => (reste.to_string(), "embedding".to_string(), v.clone()),
                })
            })
            .collect();
        Ok(pending)
    }

    /// Tous les index vectoriels déclarés, **tous modèles confondus** :
    /// `(table de chunks, colonne, index)`.
    ///
    /// Le pendant d'[`Self::vector_indexes_of`], qui ne rend que ceux du
    /// modèle courant — parce qu'un lot n'écrit de vecteurs que dans
    /// celui-là. Ici la question n'est pas « où va-t-on écrire » mais
    /// « qu'est-ce qu'une mort brutale a pu emporter », et elle a pu emporter
    /// l'index d'un modèle d'avant. Celui-là, **personne** ne le recrée : les
    /// DDL d'ouverture ne portent que le schéma déclaré, et le drapeau
    /// `vector_index_dropped:` ne connaît que les index que *nous* avons
    /// retirés.
    fn all_vector_indexes(&self) -> Vec<(String, String, String)> {
        let Ok(modeles) = self.registered_embedding_models() else {
            return vec![];
        };
        let mut entites: Vec<String> = self
            .entity_configs
            .iter()
            .filter(|(_, c)| c.has_simple_pipeline() && c.signals.vector())
            .map(|(nom, _)| nom.clone())
            .collect();
        entites.sort();
        let mut sortie = Vec::new();
        for entite in entites {
            let table = format!("{entite}_Chunk");
            for entry in &modeles {
                let s = crate::embedding_storage::VectorStorage::resolve(&table, entry);
                sortie.push((table.clone(), s.column, s.index));
            }
        }
        sortie
    }

    /// **À l'ouverture : un index vectoriel absent ou détaché se reconnaît, se
    /// rebâtit, et le dit.**
    ///
    /// Le cas, qui n'est pas celui du drapeau : après une mort brutale, le
    /// rejeu du journal écrit dans la table pendant que l'extension
    /// vectorielle n'est pas encore chargée. Le moteur retire alors l'index,
    /// ou le laisse derrière sa table ; dans les deux cas rien de ce que
    /// *nous* avons écrit ne le dit.
    ///
    /// **Pourquoi une sonde et pas un drapeau.** La restauration voisine lit
    /// `vector_index_dropped:`, un drapeau que nous posons nous-mêmes. Le
    /// rejeu du moteur n'en pose aucun. La sonde, c'est le
    /// `CREATE … skip_if_exists` lui-même, et c'est pour ça qu'elle ne coûte
    /// rien : muette sur un index sain, réparatrice sur un index absent,
    /// refusée par le fragment sur un détaché. Une seule question, qui est
    /// aussi sa réponse.
    ///
    /// **Pourquoi à l'ouverture et pas à la première recherche.** Une
    /// recherche qui répare paie la réparation dans la latence d'un agent, et
    /// n'a personne à qui le dire. À l'ouverture, le reçu la porte.
    ///
    /// Un catalogue en lecture ne rebâtit pas — il n'en a pas le droit, et une
    /// base qu'un écrivain rouvrira se répare là. Il se tait ici, et c'est la
    /// recherche vectorielle qui refuse en nommant quoi faire
    /// ([`CatalogError::IndexDetache`]) : jamais moins de lignes en silence.
    fn rebuild_detached_vector_indexes(&self) -> Result<(), CatalogError> {
        if self.lecture_seule {
            return Ok(());
        }
        for (table, column, index) in self.all_vector_indexes() {
            self.ensure_vector_index(&table, &column, &index)?;
        }
        Ok(())
    }

    /// **Poser un index vectoriel, et reconnaître le seul refus qui se répare.**
    ///
    /// Le passage obligé : c'est le seul endroit du catalogue qui exécute un
    /// `CREATE_VECTOR_INDEX`, pour que la reconnaissance du refus n'ait pas à
    /// être répétée — ni oubliée au prochain appelant.
    ///
    /// **Ce qu'il corrige, mesuré le 4 octobre 2026.** Sur un index détaché,
    /// `CREATE_VECTOR_INDEX` refuse par [`INDEX_BEHIND_ITS_TABLE`] malgré
    /// `skip_if_exists`, et l'ancien chemin (`poser_index`) transformait ce
    /// refus en un avertissement que personne ne lit. Le montage du catalogue
    /// annonçait donc `ok` sur une base dont la recherche vectorielle allait
    /// refuser en Cypher brut — `CATALOGUE=ok` d'un côté, « is behind its
    /// table » de l'autre, dans la même seconde, par
    /// `tests/e2e_arret_brutal.rs`. L'information existait, et rien ne la
    /// consultait.
    ///
    /// Et la raison pour laquelle rien ne le voyait : nous demandions
    /// **« l'index existe-t-il ? »**, à quoi le catalogue répond oui — l'entrée
    /// y reste. La question juste est **« la table le porte-t-elle ? »**, et
    /// seul le moteur sait y répondre. D'où une sonde qui est un ordre : on ne
    /// lui demande pas l'état, on lui demande de poser l'index, et c'est son
    /// refus qui renseigne.
    ///
    /// Tout autre refus garde l'ancien comportement — un avertissement, sans
    /// interrompre une ouverture pour un index qu'on saura absent.
    fn ensure_vector_index(&self, table: &str, column: &str, index: &str) -> Result<(), CatalogError> {
        let ddl = self.dialect.create_vector_index(table, column, index);
        let Err(refus) = self.conn.execute(&ddl) else {
            self.forget_index_failure(VECTEUR_INDEX, table);
            return Ok(());
        };
        let refus = refus.to_string();
        if !refus.contains(INDEX_BEHIND_ITS_TABLE) {
            // Un index déjà posé n'est pas un échec ; tout autre refus en est un,
            // gardé pour l'état de l'index au lieu d'un avertissement que personne
            // ne lit.
            if !refus.to_lowercase().contains("already exist") {
                self.note_index_failure(VECTEUR_INDEX, table, &format!("index vectoriel de {table} non posé : {refus}"));
            }
            self.emit_event(CatalogEvent::Warning {
                context: "index".into(),
                message: format!("index vectoriel non posé — {ddl} : {refus}"),
            });
            return Ok(());
        }
        let depart = std::time::Instant::now();
        self.rebuild_vector_index(table, column, index)?;
        let duree_ms = depart.elapsed().as_millis();
        // La durée se dit **avec le volume**. Sur une base d'essai le rebâti
        // est instantané, et un « 3 ms » sans les lignes qui vont avec ferait
        // croire que c'est toujours gratuit — sur une grosse base, ce n'est
        // pas vrai, et c'est la ligne qui préviendra.
        let lignes = self
            .conn
            .execute(&self.dialect.count_rows(table))
            .ok()
            .and_then(|r| r.rows.first().and_then(|l| l.first()).and_then(|v| v.as_i64()))
            .unwrap_or(-1);
        let dit = format!(
            "index vectoriel « {index} » rebâti : il était détaché de « {table} » \
             (un arrêt brutal, ou une extension notée qui ne s'est pas chargée à l'ouverture) — \
             {lignes} lignes, {duree_ms} ms"
        );
        eprintln!("[rag3weaver] {dit}");
        self.emit_event(CatalogEvent::Warning {
            context: format!("ouverture/{table}"),
            message: dit,
        });
        Ok(())
    }

    /// Migrate an existing entity: add new fields, detect removed/changed fields.
    fn migrate_entity(
        &self,
        entity_name: &str,
        old_config: crate::config::EntityConfig,
        new_config: &crate::config::EntityConfig,
    ) -> Result<(), CatalogError> {
        let old_fields = &old_config.fields;
        let new_fields = &new_config.fields;

        // Detect removed fields → error
        for name in old_fields.keys() {
            if !new_fields.contains_key(name) {
                return Err(CatalogError::SchemaError(
                    format!("Entity '{entity_name}': cannot remove field '{name}' (destructive migration not supported)")
                ));
            }
        }

        // Detect type changes → error
        for (name, old_f) in old_fields {
            if let Some(new_f) = new_fields.get(name) {
                if old_f.field_type != new_f.field_type {
                    return Err(CatalogError::SchemaError(
                        format!("Entity '{entity_name}': cannot change type of field '{name}' from {:?} to {:?}", old_f.field_type, new_f.field_type)
                    ));
                }
                if old_f.money_spec().map_err(CatalogError::SchemaError)? != new_f.money_spec().map_err(CatalogError::SchemaError)? {
                    return Err(CatalogError::SchemaError(format!("{entity_name}.{name}: changing money currency or scale requires an explicit conversion")));
                }
            }
        }

        // Add new fields via ALTER TABLE
        let mut content_changed = false;
        for (name, new_f) in new_fields {
            if !old_fields.contains_key(name) {
                use crate::dialect::{ColumnDef, ColumnType};
                let col = ColumnDef {
                    name: name.to_string(),
                    col_type: ColumnType::from_field_type(&new_f.field_type),
                };
                let alter_ddl = self.dialect.alter_add_column(entity_name, &col);
                self.conn.execute(&alter_ddl)
                    .map_err(|e| CatalogError::DbError(e.to_string()))?;

                if new_f.is_content || new_f.is_title || new_f.content_for.is_some() || new_f.title_for.is_some() {
                    content_changed = true;
                }
            }
        }

        // Check if content/title annotations changed on existing fields
        if !content_changed {
            for (name, new_f) in new_fields {
                if let Some(old_f) = old_fields.get(name) {
                    if old_f.is_content != new_f.is_content
                        || old_f.is_title != new_f.is_title
                        || old_f.content_for != new_f.content_for
                        || old_f.title_for != new_f.title_for
                    {
                        content_changed = true;
                        break;
                    }
                }
            }
        }

        // Rebuild FTS if content fields changed (only for simple pipeline entities)
        if content_changed {
            if new_config.has_simple_pipeline() {
                // Drop + recreate FTS index on entity table
                // TODO: migrate to Rust LucivyHandle when FTS migration is done (doc 02).
                // For now, FTS rebuild is rag3db-only (lucivy extension C++).
                // On PostgreSQL, FTS will be managed by lucivy handles directly.
                // L'index FTS n'est plus tenu côté C++ ; le handle Rust est
                // reconstruit par `reindex()`, que le drapeau ci-dessous demande.
            }

            // Flag needs_reindex (for both simple and KB pipelines)
            self.persist_meta_key(
                &format!("needs_reindex:{entity_name}"),
                "true",
            )?;
            eprintln!("[rag3weaver] warning: Entity '{entity_name}' needs reindex after schema change — run catalog.reindex('{entity_name}')");
        }

        // Create missing indexes (new signals) — only if simple pipeline
        if new_config.has_simple_pipeline() && new_config.signals.vector() && !old_config.signals.vector() {
            let chunk_table = format!("{entity_name}_Chunk");
            for entry in self.registered_embedding_models()? {
                self.add_model_storage_to_table(&chunk_table, &entry)?;
            }
        }
        // Sparse handle creation is handled by register_entity() after migrate_entity().

        Ok(())
    }

    /// **Enregistrer une entité peuplée sous un autre index public, par une migration déclarée**
    /// (1b) : la seule voie qui passe la garde de `register_entity` sur ce changement, pour cette
    /// entité et cet index seulement, le temps de cet enregistrement. Les autres gardes restent.
    /// Sous `code`, comme son seul appelant (`migration_des_versions`).
    #[cfg(feature = "code")]
    pub(crate) fn basculer_l_index_public_par_migration(
        &mut self,
        entity_name: &str,
        config: crate::config::EntityConfig,
    ) -> Result<(), CatalogError> {
        self.bascule_declaree = Some((entity_name.to_string(), config.search_index.clone()));
        let fait = self.register_entity(entity_name, config);
        self.bascule_declaree = None;
        fait
    }

    /// La connexion et le dialecte, pour une migration qui écrit hors des graphes d'ingestion. Sous
    /// `code`, comme son seul appelant.
    #[cfg(feature = "code")]
    pub(crate) fn connexion_et_dialecte(&self) -> (Arc<dyn DbConnection>, Arc<dyn crate::dialect::SchemaDialect>) {
        (self.conn.clone(), self.dialect.clone())
    }

    /// Check if a name is a registered entity (simple or KB-only).
    pub fn is_registered_entity(&self, name: &str) -> bool {
        self.entity_configs.contains_key(name)
    }

    /// Check if a name is a registered simple entity (has simple pipeline with chunk table).
    pub fn is_simple_entity(&self, name: &str) -> bool {
        self.entity_configs.get(name).map_or(false, |ec| ec.has_simple_pipeline())
    }

    /// Get a simple entity config, if registered.
    pub fn entity_config(&self, name: &str) -> Option<&crate::config::EntityConfig> {
        self.entity_configs.get(name)
    }

    // ── Relation Registration ───────────────────────────────────────────

    /// Register a relation between two entities. Idempotent (IF NOT EXISTS).
    ///
    /// Both `from` and `to` must be known entities (registered via `register_entity()`
    /// or declared in `CatalogConfig`).
    pub fn register_relation(
        &mut self,
        rel_name: &str,
        from: &str,
        to: &str,
    ) -> Result<(), CatalogError> {
        self.register_relation_with(rel_name, from, to, HashMap::new())
    }

    /// Comme [`Self::register_relation`], mais avec des **propriétés** sur
    /// l'arête. Additif et idempotent, comme la migration d'entité : une
    /// propriété ajoutée à une relation déjà déclarée arrive par
    /// `ALTER TABLE` plutôt que de casser l'ouverture.
    pub fn register_relation_with(
        &mut self,
        rel_name: &str,
        from: &str,
        to: &str,
        properties: HashMap<String, crate::config::FieldDef>,
    ) -> Result<(), CatalogError> {
        self.register_keyed_relation(rel_name, from, to, properties, Vec::new())
    }

    /// Comme [`Self::register_relation_with`], avec **l'identité d'un lien au-delà de sa paire** (`key`, voir
    /// [`RelationDef::key`]) : les propriétés qui distinguent plusieurs liens entre deux mêmes nœuds. Vide, c'est
    /// [`Self::register_relation_with`].
    pub fn register_keyed_relation(
        &mut self,
        rel_name: &str,
        from: &str,
        to: &str,
        mut properties: HashMap<String, crate::config::FieldDef>,
        key: Vec<String>,
    ) -> Result<(), CatalogError> {
        self.check_initialized()?;
        self.verifier_ecriture_de_reference(rel_name)?;

        // Validate identifiers
        for (name, field) in &properties {
            field.money_spec().map_err(|e| CatalogError::SchemaError(format!("{rel_name}.{name}: {e}")))?;
        }
        crate::schema::validate_declared_name(rel_name, "relation")
            .map_err(|e| CatalogError::SchemaError(e.to_string()))?;

        // Check that both endpoints exist
        if !self.config.entities.contains_key(from) {
            return Err(CatalogError::UnknownEntity(from.to_string()));
        }
        if !self.config.entities.contains_key(to) {
            return Err(CatalogError::UnknownEntity(to.to_string()));
        }

        // **The key** (21 November 2026, the keyed links): each name a property of the relation, declared now or
        // before; a key once given is never taken back nor changed — a base may hold several links per pair, and
        // PostgreSQL a primary key over the pair and the key.
        let declared_before: Vec<String> =
            self.config.relations.get(rel_name).and_then(|r| r.properties.as_ref()).map(|p| p.keys().cloned().collect()).unwrap_or_default();
        if let Some(k) = key.iter().find(|k| !properties.contains_key(*k) && !declared_before.contains(k)) {
            return Err(CatalogError::SchemaError(format!("la clé « {k} » de la relation « {rel_name} » n'est pas une de ses propriétés")));
        }
        if let Some(existing) = self.config.relations.get(rel_name) {
            if !existing.key.is_empty() && existing.key != key {
                let avant = existing.key.join(", ");
                return Err(CatalogError::SchemaError(if key.is_empty() {
                    format!("la relation « {rel_name} » portait la clé {avant} ; la retirer n'est pas pris en charge")
                } else {
                    format!("la relation « {rel_name} » portait la clé {avant} ; la changer en {} n'est pas pris en charge", key.join(", "))
                }));
            }
        }

        // The key becomes the identity of a row when the relation is created with it, or an existing one takes it.
        let takes_its_key = !key.is_empty() && self.config.relations.get(rel_name).is_none_or(|r| r.key.is_empty());

        // If already registered, check consistency
        if let Some(existing) = self.config.relations.get(rel_name) {
            if existing.from != from || existing.to != to {
                return Err(CatalogError::SchemaError(format!(
                    "Relation '{rel_name}' already registered as ({} → {}), cannot re-register as ({from} → {to})",
                    existing.from, existing.to,
                )));
            }
            // Same definition → no-op, but persist anyway for idempotence
            // Les propriétés manquantes arrivent par ALTER : une relation
            // déclarée hier sans `kind` ne doit pas empêcher d'ouvrir la base.
            let known = existing.properties.clone().unwrap_or_default();
            for (name, field) in &properties {
                if let Some(before) = known.get(name) {
                    if before.money_spec().map_err(CatalogError::SchemaError)? != field.money_spec().map_err(CatalogError::SchemaError)? {
                        return Err(CatalogError::SchemaError(format!("{rel_name}.{name}: changing money currency, scale or type requires an explicit conversion")));
                    }
                }
            }
            // Par ordre de nom : le chemin COPY des liens écrit les colonnes
            // de propriétés triées par nom, sans liste de colonnes. Ajoutées
            // dans l'ordre d'une HashMap, deux colonnes texte pouvaient
            // s'échanger sans erreur. Cela ne règle que les ajouts d'un même
            // appel : une colonne ajoutée plus tard, de nom plus petit, reste
            // derrière les autres (le COPY devrait nommer ses colonnes).
            let mut nouvelles: Vec<(&String, &crate::config::FieldDef)> =
                properties.iter().filter(|(name, _)| !known.contains_key(*name)).collect();
            nouvelles.sort_by(|a, b| a.0.cmp(b.0));
            for (name, def) in nouvelles {
                let col = crate::dialect::ColumnDef {
                    name: name.clone(),
                    col_type: crate::dialect::ColumnType::from_field_type(&def.field_type),
                };
                let ddl = self.dialect.alter_add_column(rel_name, &col);
                self.conn.execute(&ddl).map_err(|e| CatalogError::DbError(e.to_string()))?;
            }
            // Ce qui était déclaré hier reste déclaré : on ajoute, on n'ôte pas.
            for (name, def) in known {
                properties.entry(name).or_insert(def);
            }
        } else {
            // Create the rel table
            let mut cols: Vec<crate::dialect::ColumnDef> = properties
                .iter()
                .map(|(name, def)| crate::dialect::ColumnDef {
                    name: name.clone(),
                    col_type: crate::dialect::ColumnType::from_field_type(&def.field_type),
                })
                .collect();
            cols.sort_by(|a, b| a.name.cmp(&b.name));
            let ddl = self.dialect.create_rel_table(&rel_name, from, to, &cols);
            self.conn.execute(&ddl)
                .map_err(|e| CatalogError::DbError(e.to_string()))?;
        }

        if takes_its_key {
            let cles: Vec<&str> = key.iter().map(String::as_str).collect();
            if let Some(ddl) = self.dialect.add_rel_key(rel_name, &cles) {
                self.conn.execute(&ddl).map_err(|e| {
                    CatalogError::SchemaError(format!(
                        "la relation « {rel_name} » ne peut pas prendre la clé {} : une ligne existante l'a nulle, ou deux lignes ont la même paire et la même clé ({e})",
                        key.join(", ")
                    ))
                })?;
            }
        }

        // Persist + update in-memory
        let rel_def = RelationDef {
            from: from.to_string(),
            to: to.to_string(),
            properties: (!properties.is_empty()).then_some(properties),
            key,
        };
        self.persist_relation(rel_name, &rel_def)?;
        let (de, vers) = (rel_def.from.clone(), rel_def.to.clone());
        self.config.relations.insert(rel_name.to_string(), rel_def);
        self.publish_read_view();

        // Une relation de plus peut lier une contributrice à la racine d'une
        // base : les bases dont un bout est la racine sont retraduites.
        let mut kbs: Vec<(String, crate::config::KBConfig)> = self
            .config
            .knowledge_bases
            .iter()
            .filter(|(kb, _)| {
                self.entity_configs
                    .get(*kb)
                    .and_then(|c| c.derived.as_ref())
                    .is_some_and(|d| d.from == de || d.from == vers)
            })
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        kbs.sort_by(|a, b| a.0.cmp(&b.0));
        for (kb, kb_config) in kbs {
            self.traduire_une_kb(&kb, &kb_config)?;
        }

        Ok(())
    }

    // ── KB Registration ─────────────────────────────────────────────────

    /// **Enregistrer une base de connaissances : une entité dérivée.**
    /// Idempotent. La base se traduit depuis les entités qui portent
    /// `title_for` / `content_for` vers son nom (`derived_kb`) : l'entité
    /// titre est la racine, chaque contributrice une règle `gather`, et les
    /// gabarits rendent `title` et `content`. Ses tables sont celles de toute
    /// entité (`{KB}`, `{KB}_Chunk`, `{KB}_DERIVED_FROM`).
    ///
    /// Indépendant de l'ordre avec `register_entity()` : une entité
    /// enregistrée après la base retraduit la base. Une contribution de plus
    /// re-rend toutes les racines.
    pub fn register_kb(
        &mut self,
        kb_name: &str,
        kb_config: crate::config::KBConfig,
    ) -> Result<(), CatalogError> {
        self.check_initialized()?;

        crate::schema::validate_identifier(kb_name, "knowledge_base")
            .map_err(|e| CatalogError::SchemaError(e.to_string()))?;

        // **Ce qu'on accepte sans l'appliquer, on le dit au moment où on
        // l'accepte.** `title_boost` est BRANCHÉ depuis le 4 octobre 2026 :
        // il coule dans le `boost` du champ titre de l'entité dérivée (le
        // mécanisme unique, voir `derived_kb.rs`) — un hit dont le titre
        // matche multiplie son score. `content_boost`, lui, reste copié et
        // jamais relu — le taire serait laisser quelqu'un régler un cadran
        // débranché et conclure que le moteur ne fait pas la différence.
        //
        // On ne se plaint que d'une valeur **choisie**, pas du défaut : sinon
        // l'avertissement se déclencherait sur chaque KB et cesserait d'être lu.
        {
            let defauts = crate::config::KBConfig::default();
            let mut poses: Vec<String> = Vec::new();
            if kb_config.content_boost != defauts.content_boost {
                poses.push(format!("content_boost = {}", kb_config.content_boost));
            }
            if kb_config.special_ops.is_some() {
                self.emit_event(CatalogEvent::Warning {
                    context: "register_kb".to_string(),
                    message: format!(
                        "« {kb_name} » : « special_ops » est posé — désérialisé et \
                         **jamais lu**. C'est l'emplacement prévu pour des opérations \
                         comme grep et read, qui n'y sont pas encore branchées."
                    ),
                });
            }
            if !poses.is_empty() {
                self.emit_event(CatalogEvent::Warning {
                    context: "register_kb".to_string(),
                    message: format!(
                        "« {kb_name} » : {} — accepté(s) et **jamais appliqué(s)**. Ces \
                         poids sont copiés dans les métadonnées et plus jamais relus ; \
                         le classement sera le même que sans eux. Une pondération par \
                         champ demande une branche de recherche par champ, pesée à la \
                         fusion, ce que le moteur ne fait pas encore.",
                        poses.join(", ")
                    ),
                });
            }
        }

        // **Une KB est une entité dérivée.** Traduite depuis `title_for` /
        // `content_for` des entités connues et les relations déclarées ; sans
        // racine encore, la config est gardée et la traduction viendra avec
        // l'entité qui portera `title_for` (par `register_entity`).
        self.persist_kb_config(kb_name, &kb_config)?;
        self.config.knowledge_bases.insert(kb_name.to_string(), kb_config.clone());
        self.traduire_une_kb(kb_name, &kb_config)?;
        self.warm_chunker_cache();
        Ok(())
    }

    /// **Traduire les bases de connaissances en entités dérivées**, à
    /// l'initialisation. Les entités du schéma qui n'ont pas de config
    /// d'enregistrement en reçoivent une (des données, sans pipeline simple :
    /// ce que les dérivées rassemblent), puis chaque KB — du schéma ou
    /// persistée — est traduite. Un écrivain la pose (`ecrire`), un lecteur
    /// ne fait que la connaître.
    fn traduire_les_kb(&mut self, ecrire: bool) -> Result<(), CatalogError> {
        let mut noms: Vec<String> = self.config.entities.keys().cloned().collect();
        noms.sort();
        for nom in noms {
            if self.entity_configs.contains_key(&nom) {
                continue;
            }
            let def = &self.config.entities[&nom];
            if def.derived_from.is_some() {
                continue;
            }
            let cfg = crate::derived_kb::entity_config_from_def(def);
            self.entity_configs.insert(nom, cfg);
            self.publish_read_view();
        }
        let mut kbs: Vec<(String, crate::config::KBConfig)> =
            self.config.knowledge_bases.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        kbs.sort_by(|a, b| a.0.cmp(&b.0));
        for (kb, kb_config) in kbs {
            if ecrire {
                self.traduire_une_kb(&kb, &kb_config)?;
            } else if !self.entity_configs.contains_key(&kb) {
                if let Some(derivee) = crate::derived_kb::derived_config_for_kb(&kb, &kb_config, &self.config) {
                    self.config.entities.insert(kb.clone(), Self::entity_config_to_entity_def(&derivee));
                    self.entity_configs.insert(kb, derivee);
                    self.publish_read_view();
                }
            }
        }
        Ok(())
    }

    /// **Migration v7** : une base ouverte au schéma 6 ou avant avait ses
    /// tables `_Index*`, `_IN_`, `_SOURCED_` ; elles sont supprimées, et
    /// chaque base traduite est re-rendue depuis ses racines au drain suivant.
    /// Rien à faire sur une base neuve ou déjà au schéma 7.
    fn migrer_les_kb_v7(&mut self, version_avant: Option<&str>) -> Result<(), CatalogError> {
        let avant: u32 = match version_avant {
            None => return Ok(()),
            Some(v) => v.parse().unwrap_or(0),
        };
        if avant >= 7 {
            return Ok(());
        }
        let mut kbs: Vec<String> = self.config.knowledge_bases.keys().cloned().collect();
        kbs.sort();
        let mut entites: Vec<String> = self.config.entities.keys().cloned().collect();
        entites.sort();
        for kb in &kbs {
            // Les relations d'abord, puis les nœuds ; une table absente est
            // une erreur qu'on ignore : la base n'avait peut-être jamais eu
            // cette KB matérialisée.
            let mut tables: Vec<String> = Vec::new();
            for e in &entites {
                tables.push(format!("{e}_IN_{kb}"));
                tables.push(format!("{e}_SOURCED_{kb}"));
            }
            tables.push(format!("{kb}_Index_HAS_CHUNK"));
            tables.push(format!("{kb}_Index_Chunk"));
            tables.push(format!("{kb}_Index"));
            let mut supprimees = 0usize;
            for t in tables {
                if self.conn.execute(&self.dialect.drop_table(&t)).is_ok() {
                    supprimees += 1;
                }
            }
            if self.entity_configs.get(kb).is_some_and(|c| c.derived.is_some()) {
                self.rederiver_tout(kb)?;
            }
            eprintln!(
                "[rag3weaver] schéma v7: base « {kb} » repliée en entité dérivée — {supprimees} table(s) d'avant supprimée(s), racines à re-rendre au prochain drain"
            );
        }
        Ok(())
    }

    /// Traduire **une** base et poser sa dérivée. Si la dérivée existait et
    /// a changé (une contribution de plus, un gabarit qui bouge), toutes ses
    /// racines sont re-rendues. Sans racine, rien : la base attend.
    fn traduire_une_kb(&mut self, kb: &str, kb_config: &crate::config::KBConfig) -> Result<(), CatalogError> {
        let Some(derivee) = crate::derived_kb::derived_config_for_kb(kb, kb_config, &self.config) else {
            return Ok(());
        };
        let deja = self.entity_configs.get(kb).cloned();
        // `EntityConfig` ne se compare pas ; sa forme sérialisée, si.
        let meme = deja.as_ref().is_some_and(|d| {
            serde_json::to_value(d).ok() == serde_json::to_value(&derivee).ok()
        });
        if meme {
            return Ok(());
        }
        self.enregistrer_l_entite(kb, derivee)?;
        if deja.is_some() {
            self.rederiver_tout(kb)?;
        }
        Ok(())
    }

    /// **Re-rendre toutes les lignes d'une entité dérivée** : chaque racine
    /// est mise en file. Le court-circuit par `_render_hash` évite d'écrire
    /// ce qui n'a pas bougé.
    pub(crate) fn rederiver_tout(&mut self, entity: &str) -> Result<(), CatalogError> {
        let Some(racine) = self.entity_configs.get(entity).and_then(|c| c.derived.as_ref()).map(|d| d.from.clone()) else {
            return Ok(());
        };
        let lu = self
            .conn
            .execute(&self.dialect.select_all_uuids(&racine))
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        let derivations: Vec<crate::records::Derivation> = lu
            .rows
            .iter()
            .filter_map(|r| r.first().and_then(|v| v.as_str()))
            .map(|u| crate::records::Derivation { entity: entity.to_string(), root_uuid: u.to_string() })
            .collect();
        if !derivations.is_empty() {
            self.mettre_en_file_les_derivations(derivations);
        }
        Ok(())
    }

    // ── Reindex ─────────────────────────────────────────────────────────

    /// Re-process all records of an entity after a schema change.
    ///
    /// Queries all existing records, enqueues them as updates, and drains.
    /// UpdateRecordNode handles the rest: rechunk for simple entities,
    /// re-aggregate for KB entities.
    ///
    /// Clears the `needs_reindex:{entity}` flag on success.
    pub fn reindex(&mut self, entity_name: &str) -> Result<ReindexStats, CatalogError> {
        self.check_initialized()?;
        self.verifier_ecriture_de_version(entity_name)?;
        let entity_def = self.check_entity(entity_name)?.clone();

        // Reindex = reconstruire, pas compléter. On détruit l'index FTS pour
        // qu'il soit recréé au schéma courant : celui de l'index est figé à sa
        // création, donc un champ ajouté depuis (register_entity v2) serait
        // sinon filtré en silence par `index_document` et introuvable.
        if let Ok(target) = self.resolve_search_target(entity_name) {
            if target.default_signals.bm25() {
                let table = target.parent_table.clone();
                self.drop_fts_index(&table);
            }
        }

        // Build field list for the query
        let mut field_names: Vec<&String> = entity_def.fields.keys().collect();
        field_names.sort();

        let mut all_fields = vec!["_uuid"];
        all_fields.extend(field_names.iter().map(|s| s.as_str()));
        let cypher = self.dialect.select_all(entity_name, &all_fields, None);

        let result = self.conn.execute(&cypher)
            .map_err(|e| CatalogError::DbError(e.to_string()))?;

        let mut records_enqueued = 0usize;

        for row in &result.rows {
            // First column is _uuid
            let uuid = match row.get(0) {
                Some(CypherValue::String(s)) => s.clone(),
                _ => continue,
            };

            // Build data map from remaining columns
            let mut data = BTreeMap::new();
            for (i, field_name) in field_names.iter().enumerate() {
                if let Some(val) = row.get(i + 1) {
                    data.insert((*field_name).clone(), val.clone());
                }
            }

            // Enqueue as update (same as catalog.update())
            let new_content = self.build_content_text(entity_name, &data);
            let new_content_hash = content_hash(&new_content);
            self.pending.updates.push(crate::records::UpdateRecord {
                entity_name: entity_name.to_string(),
                uuid,
                data,
                new_content_hash,
            });
            self.devoir(entity_name, crate::disponibilite::Disponibilites::TOUT);
            records_enqueued += 1;
        }

        // Drain if there's work to do
        if records_enqueued > 0 {
            self.drain();
        }

        // Réindexation FTS explicite.
        //
        // On ne peut pas s'en remettre à `UpdateRecordNode` : il saute les
        // enregistrements dont le hash de contenu est inchangé, ce qui est
        // précisément le cas d'un reindex. Or l'index vient d'être détruit —
        // il resterait vide.
        //
        // `reindex` veut dire « reconstruire », donc on indexe chaque ligne
        // sans condition, depuis les valeurs qu'on vient de lire.
        // Un index GIN se reconstruit tout seul à l'écriture : « réindexer »
        // n'a de sens que pour un corpus tenu à côté.
        let natif = self.plein_texte_natif();
        if let Ok(target) = self.resolve_search_target(entity_name) {
            if target.default_signals.bm25() && !natif {
                let table = target.parent_table.clone();
                let fields = target.bm25_fields.clone();
                if let Some(handle) = self.ensure_fts_handle(&table, &fields, &crate::scope::fts_filter_fields()) {
                    let uuid_items = CypherValue::List(
                        result.rows.iter().filter_map(|row| {
                            row.first().and_then(|v| v.as_str()).map(|u| {
                                let mut m = BTreeMap::new();
                                m.insert("uuid".to_string(), CypherValue::String(u.to_string()));
                                CypherValue::Map(m)
                            })
                        }).collect()
                    );
                    let off_q = self.dialect.embed_get_offset(&table);
                    if let Ok(offs) = self.conn.execute_with_params(
                        &off_q,
                        &[QueryParam { name: "items".into(), value: uuid_items }],
                    ) {
                        let mut by_uuid: HashMap<String, u64> = HashMap::new();
                        for row in &offs.rows {
                            if let (Some(u), Some(o)) = (
                                row.first().and_then(|v| v.as_str()),
                                row.get(1).and_then(|v| v.as_i64()),
                            ) {
                                by_uuid.insert(u.to_string(), o as u64);
                            }
                        }
                        for row in &result.rows {
                            let Some(uuid) = row.first().and_then(|v| v.as_str()) else { continue };
                            let Some(&offset) = by_uuid.get(uuid) else { continue };
                            let values: Vec<(String, String)> = field_names
                                .iter()
                                .enumerate()
                                .filter_map(|(i, name)| {
                                    row.get(i + 1)
                                        .and_then(|v| v.as_str())
                                        .map(|sv| ((*name).clone(), sv.to_string()))
                                })
                                .collect();
                            if self.hors_candidats(&table, &values) {
                                continue;
                            }
                            if let Err(e) =
                                crate::fts_handle::index_document(&handle, &values, offset)
                            {
                                eprintln!("[rag3weaver] reindex FTS {table}: {e}");
                            }
                        }
                        if let Err(e) = handle.commit_keeping_generation() {
                            eprintln!("[rag3weaver] reindex commit {table}: {e}");
                        }
                    }
                }
            }
        }

        // The per-table commits above wrote into the buffer; make them durable
        // before declaring the reindex done.
        self.flush_blob_store("reindex")?;

        // Clear the needs_reindex flag
        self.persist_meta_key(
            &format!("needs_reindex:{entity_name}"),
            "false",
        )?;

        Ok(ReindexStats {
            entity: entity_name.to_string(),
            records_processed: records_enqueued,
        })
    }

    // ── Le modèle d'embarquement de la base ─────────────────────────────

    /// La signature du modèle qui embarque : `nom:dimension`. `None` pour un
    /// factice — un index de test ne s'engage sur rien.
    // ── Plusieurs modèles d'embarquement par index (7 septembre 2026) ─────

    /// Ce que le modèle courant déclarerait en s'enregistrant.
    ///
    /// **Les factices s'enregistrent aussi.** Le `None` sur `is_mock()`
    /// existait pour qu'un vrai modèle puisse arriver après un test sans
    /// conflit — avec plusieurs modèles par index, ce conflit n'existe plus,
    /// et la raison du cas spécial s'est évaporée avec lui.
    fn current_embedding_entry(&self) -> Option<crate::embedding_storage::EmbeddingModelEntry> {
        self.embedder.as_ref().map(|embedder| crate::embedding_storage::EmbeddingModelEntry {
            name: embedder.name().to_string(),
            dim: embedder.dim(),
            storage: crate::embedding_storage::StorageKind::Suffixed,
        })
    }

    /// Le slug du modèle configuré, absent pour un catalogue lexical seul.
    pub fn current_embedding_slug(&self) -> Option<String> {
        self.current_embedding_entry().map(|entry| entry.slug())
    }

    /// Les clés de `_catalog_meta` qui commencent par `prefixe`, avec leur valeur (une valeur vide vaut
    /// absente et n'est pas rendue).
    pub(crate) fn meta_par_prefixe(&self, prefixe: &str) -> Result<Vec<(String, String)>, CatalogError> {
        self.check_reopen()?;
        let stmt = self.dialect.load_meta_by_prefix("prefix");
        let result = self
            .conn
            .execute_with_params(&stmt, &[QueryParam::new("prefix", CypherValue::String(prefixe.into()))])
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        Ok(result
            .rows
            .iter()
            .filter_map(|row| match (row.get(0), row.get(1)) {
                (Some(CypherValue::String(k)), Some(CypherValue::String(v))) if k.starts_with(prefixe) && !v.is_empty() => Some((k.clone(), v.clone())),
                _ => None,
            })
            .collect())
    }

    /// **Les modèles que cet index sait servir**, tels qu'ils se sont déclarés.
    pub fn registered_embedding_models(&self) -> Result<Vec<crate::embedding_storage::EmbeddingModelEntry>, CatalogError> {
        self.check_reopen()?;
        let stmt = self.dialect.load_meta_by_prefix("prefix");
        let result = self
            .conn
            .execute_with_params(
                &stmt,
                &[QueryParam::new("prefix", CypherValue::String(crate::embedding_storage::META_PREFIX.into()))],
            )
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        let mut out = Vec::new();
        for row in &result.rows {
            let (Some(CypherValue::String(k)), Some(CypherValue::String(v))) = (row.get(0), row.get(1)) else { continue };
            if !k.starts_with(crate::embedding_storage::META_PREFIX) {
                continue;
            }
            match serde_json::from_str::<crate::embedding_storage::EmbeddingModelEntry>(v) {
                Ok(e) => out.push(e),
                // Une entrée illisible se dit ; elle ne fait pas disparaître les autres.
                Err(e) => eprintln!("[rag3weaver] entrée de modèle illisible dans _catalog_meta ({k}) : {e}"),
            }
        }
        // Ce que ce processus a enregistré lui-même compte, même si la base ne
        // le rend pas (encore, ou jamais sur une connexion factice). La méta
        // gagne sur un même slug : c'est elle qui fait foi entre processus.
        if let Ok(cache) = self.embedding_models_cache.lock() {
            for e in cache.iter() {
                if !out.iter().any(|o| o.slug() == e.slug()) {
                    out.push(e.clone());
                }
            }
        }
        out.sort_by(|a, b| a.slug().cmp(&b.slug()));
        Ok(out)
    }

    /// **Où le modèle courant range ses vecteurs sur `chunk_table`** — colonne,
    /// marqueur, index. Résolu depuis la méta, jamais dérivé : c'est ce que
    /// tout consommateur prend en entrée au lieu d'un `format!`.
    ///
    /// Un modèle absent est refusé en nommant ceux qui sont là.
    pub fn vector_storage(&self, chunk_table: &str) -> Result<crate::embedding_storage::VectorStorage, CatalogError> {
        let slug = self.current_embedding_slug().ok_or_else(|| CatalogError::EmbeddingModelUnavailable("aucun modèle dense configuré".into()))?;
        let registered = self.registered_embedding_models()?;
        match registered.iter().find(|e| e.slug() == slug) {
            Some(entry) => Ok(crate::embedding_storage::VectorStorage::resolve(chunk_table, entry)),
            None => Err(CatalogError::EmbeddingModelUnavailable(
                crate::embedding_storage::unavailable_message(&slug, &registered),
            )),
        }
    }

    /// **S'assurer que le modèle courant a sa place sur cet index** — ou la lui
    /// faire.
    ///
    /// Appelé avant tout embarquement — ingestion, rattrapage, requête. Un
    /// modèle connu passe ; un modèle inconnu s'enregistre, avec ses colonnes
    /// et ses index, à la volée et **hors version de schéma**. Le seul refus
    /// qui reste : le même nom avec une autre dimension.
    ///
    /// Un catalogue en lecture seule n'enregistre rien : un modèle absent y
    /// est refusé en nommant ceux qui sont là, plutôt que de chercher dans
    /// une colonne qui n'existe pas et de rendre zéro.
    pub fn ensure_embedding_model(&self) -> Result<(), CatalogError> {
        self.check_reopen()?;
        let Some(current) = self.current_embedding_entry() else { return Ok(()) };
        let slug = current.slug();
        crate::embedding_storage::validate_slug(&slug).map_err(CatalogError::EmbeddingModelRejected)?;
        let registered = self.registered_embedding_models()?;
        if let Some(known) = registered.iter().find(|e| e.slug() == slug) {
            if known.dim != current.dim {
                return Err(CatalogError::EmbeddingModelMismatch {
                    indexed: known.signature(),
                    current: current.signature(),
                });
            }
            return self.ensure_shared_text_storage().map(|_| ());
        }
        if self.lecture_seule {
            return Err(CatalogError::EmbeddingModelUnavailable(
                crate::embedding_storage::unavailable_message(&slug, &registered),
            ));
        }
        self.register_embedding_model(&current)?;
        self.ensure_shared_text_storage().map(|_| ())
    }

    /// L'ancien nom. Il vérifiait qu'un index n'avait qu'un modèle ; il
    /// s'assure maintenant que le modèle a sa place.
    pub fn check_embedding_model(&self) -> Result<(), CatalogError> {
        self.ensure_embedding_model()
    }

    /// La clé `embedding_model` d'avant (`nom:dim`), en lecture seule depuis
    /// la v6. `None` sur un index qui n'en a jamais eu.
    pub fn indexed_embedding_model(&self) -> Result<Option<String>, CatalogError> {
        self.read_meta_key(crate::scope::EMBEDDING_MODEL_KEY)
    }

    /// **Pourquoi ce modèle est là le premier.** `embedding_model:{slug}` dit
    /// ce que l'index porte ; ceci dit ce qui a décidé du premier — la
    /// variable posée, 50 000 documents, une carte faible. Écrit **une fois**,
    /// au premier index : le seuil décide du premier index, et le premier
    /// index a eu lieu. Un lecteur n'écrit rien.
    pub fn note_embedding_choice(&self, choice: &crate::embedding_choice::Choice) -> Result<(), CatalogError> {
        if self.lecture_seule || self.read_meta_key(EMBEDDING_CHOICE_KEY)?.is_some() {
            return Ok(());
        }
        let noted = EmbeddingChoiceRecord {
            model: choice.model.clone(),
            reason: choice.reason.clone(),
            at: crate::dataflow::checkpoint::timestamp_ms(),
        };
        let json = serde_json::to_string(&noted).map_err(|e| CatalogError::DbError(e.to_string()))?;
        self.persist_meta_key(EMBEDDING_CHOICE_KEY, &json)
    }

    /// Le choix du premier index, tel qu'il a été noté — `None` sur un index
    /// dont personne n'a dit pourquoi il a commencé ainsi.
    pub fn embedding_choice(&self) -> Result<Option<EmbeddingChoiceRecord>, CatalogError> {
        let Some(json) = self.read_meta_key(EMBEDDING_CHOICE_KEY)? else { return Ok(None) };
        serde_json::from_str(&json).map(Some).map_err(|e| CatalogError::DbError(format!("embedding_choice illisible : {e}")))
    }

    /// Les tables qui portent des vecteurs : les chunks des entités à signal
    /// vectoriel — les dérivées (anciennes bases de connaissances) comprises.
    fn vector_tables(&self) -> Vec<String> {
        let mut t: Vec<String> = self
            .entity_configs
            .iter()
            .filter(|(_, c)| c.has_simple_pipeline() && c.signals.vector() && c.chunked != Some(false))
            .map(|(e, _)| format!("{e}_Chunk"))
            .collect();
        t.sort();
        t
    }

    /// **Enregistrer un modèle** : ses colonnes et ses index sur chaque table
    /// à vecteurs, puis son entrée en méta. Idempotent — deux écrivains qui
    /// enregistrent le même modèle en même temps font deux fois la même chose
    /// sans se gêner ; c'est le patron de `migrate_scope_columns`, rendu
    /// paramétrique.
    fn register_embedding_model(&self, entry: &crate::embedding_storage::EmbeddingModelEntry) -> Result<(), CatalogError> {
        for table in self.vector_tables() {
            self.add_model_storage_to_table(&table, entry)?;
        }
        let json = serde_json::to_string(entry).map_err(|e| CatalogError::DbError(e.to_string()))?;
        self.persist_meta_key(&entry.meta_key(), &json)?;
        if let Ok(mut cache) = self.embedding_models_cache.lock() {
            if !cache.iter().any(|e| e.slug() == entry.slug()) {
                cache.push(entry.clone());
            }
        }
        self.embedding_model_registered_here.store(true, std::sync::atomic::Ordering::Relaxed);
        eprintln!(
            "[rag3weaver] modèle d'embarquement `{}` ({}) enregistré sur cet index — colonne `{}`",
            entry.name,
            entry.dim,
            crate::embedding_storage::VectorStorage::resolve("X_Chunk", entry).column.replace("X_Chunk", "…")
        );
        Ok(())
    }

    /// La colonne de vecteurs, son marqueur, son index HNSW — sur une table.
    /// Les `ALTER` absorbent « existe déjà » : un stockage `legacy` y passe
    /// sans rien changer, et c'est ce qui rend l'appel uniforme.
    fn add_model_storage_to_table(&self, table: &str, entry: &crate::embedding_storage::EmbeddingModelEntry) -> Result<(), CatalogError> {
        use crate::dialect::{ColumnDef, ColumnType};
        let s = crate::embedding_storage::VectorStorage::resolve(table, entry);
        // La colonne de vecteurs naît **nulle** : « pas encore embarqué par ce
        // modèle ». Un vecteur de zéros serait un mensonge cherchable.
        let column = ColumnDef { name: s.column.clone(), col_type: ColumnType::Vector(s.dim) };
        self.alter_absorbing(table, &self.dialect.alter_add_column_default(table, &column, "NULL"))?;
        let marker = ColumnDef { name: s.marker.clone(), col_type: ColumnType::Text };
        self.alter_absorbing(table, &self.dialect.alter_add_column_default(table, &marker, "''"))?;
        // **Pas par `poser_index`.** Son commentaire portait ici une prémisse
        // fausse — « les deux dialectes rendent ce DDL idempotent, donc une
        // erreur est un index absent, pas un doublon ». Sur un index
        // *détaché*, `CREATE_VECTOR_INDEX` refuse malgré `skip_if_exists`, et
        // ce refus-là se répare.
        self.ensure_vector_index(table, &s.column, &s.index)?;
        Ok(())
    }

    /// **The shared text storage** (21 November 2026, lot L1, `crate::shared_text`) : under
    /// `shared_text_vectors`, `<E>_Text` beside each chunk table, filled from its chunks, its
    /// edges, and one vector per text and registered model. Idempotent, and noted in the meta
    /// per table and models : a table done is not read again. Off, or read only : nothing.
    pub fn ensure_shared_text_storage(&self) -> Result<Vec<crate::shared_text::TableReport>, CatalogError> {
        if !self.config.shared_text_vectors || self.lecture_seule {
            return Ok(Vec::new());
        }
        let entries = self.registered_embedding_models()?;
        let slugs: Vec<String> = entries.iter().map(|e| e.slug()).collect();
        let mut reports = Vec::new();
        for table in self.vector_tables() {
            let key = format!("shared_text:{table}:{}", slugs.join(","));
            if self.read_meta_key(&key)?.is_some() {
                continue;
            }
            let create_index = |t: &str, c: &str, i: &str| self.ensure_vector_index(t, c, i).map_err(|e| e.to_string());
            let report = crate::shared_text::migrate_to_shared_text(self.conn.as_ref(), self.dialect.as_ref(), &table, &entries, &create_index)
                .map_err(|e| CatalogError::DbError(format!("{table} : textes partagés : {e}")))?;
            eprintln!("[rag3weaver] textes partagés de {table} : {} textes, {:?} arêtes, vecteurs {:?}, {} ms", report.texts, report.edges, report.vectors, report.ms);
            self.persist_meta_key(&key, "done")?;
            reports.push(report);
        }
        Ok(reports)
    }

    /// **The chunk tables whose texts are shared** (lots L2a, L3) : under the setting, those the
    /// migration has done for the registered models. A read-only catalog reads them too ; it
    /// writes none (its writes are refused before).
    pub(crate) fn shared_text_tables(&self) -> std::collections::HashSet<String> {
        if !self.config.shared_text_vectors {
            return Default::default();
        }
        let Ok(entries) = self.registered_embedding_models() else { return Default::default() };
        let slugs = entries.iter().map(|e| e.slug()).collect::<Vec<_>>().join(",");
        self.vector_tables()
            .into_iter()
            .filter(|t| self.read_meta_key(&format!("shared_text:{t}:{slugs}")).ok().flatten().is_some())
            .collect()
    }

    /// The fingerprints of the chunks of `parents`, when `chunk_table` shares its texts ; read
    /// before the chunks go.
    pub(crate) fn shared_text_hashes_of_parents(&self, chunk_table: &str, parents: &[String]) -> Result<Vec<String>, CatalogError> {
        if parents.is_empty() || !self.shared_text_tables().contains(chunk_table) {
            return Ok(Vec::new());
        }
        crate::shared_text::hashes_of_chunks_of(self.conn.as_ref(), self.dialect.as_ref(), chunk_table, parents).map_err(CatalogError::DbError)
    }

    /// The texts among `hashes` left without a chunk, removed (`crate::shared_text::remove_orphan_texts`).
    pub(crate) fn remove_orphan_texts_of(&self, chunk_table: &str, hashes: &[String]) -> Result<(), CatalogError> {
        crate::shared_text::remove_orphan_texts(self.conn.as_ref(), self.dialect.as_ref(), chunk_table, hashes).map_err(CatalogError::DbError)
    }

    /// Un `ALTER` dont « existe déjà » n'est pas une erreur.
    fn alter_absorbing(&self, table: &str, ddl: &str) -> Result<(), CatalogError> {
        match self.conn.execute(ddl) {
            Ok(_) => Ok(()),
            Err(e) => {
                let msg = e.to_string().to_lowercase();
                if msg.contains("exist") || msg.contains("already has") || msg.contains("not found") || msg.contains("does not") {
                    Ok(())
                } else {
                    Err(CatalogError::DbError(format!("{table}: {e}")))
                }
            }
        }
    }

    // ── L'arbre indexé ───────────────────────────────────────────────────

    /// **Noter l'arbre et le commit d'un index réussi** dans la cellule
    /// `cell` : la valeur que rend [`indexed_tree_of`], calculée **hors du
    /// verrou du catalogue** (`git status` coûte sur un gros arbre). Chaque
    /// réponse de lecture de cette cellule les dit ([`Self::indexed_tree_line`]).
    pub fn note_indexed_tree(&self, cell: &crate::scope::Scope, v: &serde_json::Value) -> Result<(), CatalogError> {
        self.persist_meta_key(&indexed_tree_key(cell), &v.to_string())
    }

    /// **The indexed tree of a layer**: the backend's layer keeps the cell's key of today; another layer has its own
    /// (`indexed_tree:<org>/<project>@<layer>`). Written at the end of the layer's index, read by a view without a watch.
    pub fn note_indexed_tree_of_layer(&self, cell: &crate::scope::Scope, layer: &str, v: &serde_json::Value) -> Result<(), CatalogError> {
        self.persist_meta_key(&indexed_tree_key_of_layer(cell, layer), &v.to_string())
    }

    /// The indexed tree noted for `layer` of `cell`, or `None`.
    pub fn indexed_tree_of_layer(&self, cell: &crate::scope::Scope, layer: &str) -> Option<serde_json::Value> {
        serde_json::from_str(&self.read_meta_key(&indexed_tree_key_of_layer(cell, layer)).ok()??).ok()
    }

    /// L'arbre indexé noté pour la cellule (`root`, `commit`, `branch`, `dirty`, `at_ms`), ou
    /// `None` sans index noté.
    pub fn indexed_tree(&self, cell: &crate::scope::Scope) -> Option<serde_json::Value> {
        serde_json::from_str(&self.read_meta_key(&indexed_tree_key(cell)).ok()??).ok()
    }

    /// La ligne « index : racine @ commit de branche, indexé il y a … » de la cellule,
    /// ou `None` sans index noté.
    pub fn indexed_tree_line(&self, cell: &crate::scope::Scope, now_ms: u64) -> Option<String> {
        indexed_tree_line_of(&self.indexed_tree(cell)?, now_ms)
    }

    // ── Persistence (_catalog_meta) ─────────────────────────────────────

    /// Persist a key-value pair to `_catalog_meta`.
    pub(crate) fn persist_meta_key(&self, key: &str, value: &str) -> Result<(), CatalogError> {
        self.check_reopen()?;
        metadata::write_value(self.conn.as_ref(), self.dialect.as_ref(), key, value)
            .map_err(|e| CatalogError::DbError(e.to_string()))
    }

    // ── La marque de travail en attente ────────────────────────────────
    //
    // **Ce que `Consistency` ne peut pas promettre seule.** `Strict` veut dire
    // « vide la file avant de chercher ». La file vit dans `Catalog::pending`,
    // en mémoire : un lecteur d'un autre processus a son propre catalogue, dont
    // la file est vide. Il demandait `Strict` et obtenait `Immediate`, **sans
    // que rien ne le dise**.
    //
    // Le verrou de fichier n'a jamais protégé de ça : il rendait l'accès
    // concurrent *impossible*, pas *ordonné*. Ça devient visible maintenant
    // qu'on peut le franchir.
    //
    // Un lecteur ne peut pas vider la file d'un autre. Il peut seulement
    // **attendre qu'elle soit vide** — encore faut-il que l'écrivain le
    // publie. D'où ces deux gestes : marquer à la transition file vide → non
    // vide, effacer après chaque drain réussi.

    /// Le préfixe des marques, un enregistrement par écrivain vivant.
    const PREFIXE_MARQUE: &'static str = "_ingestion/pending/";

    /// Au-delà de ce délai sans nouvelle, une marque est tenue pour
    /// **abandonnée** — le processus qui l'a posée est probablement mort.
    /// L'attendre indéfiniment transformerait une panne en gel.
    const MARQUE_PERIMEE_MS: u64 = 60_000;

    /// **Ce que notre file doit encore, table par table.** C'est la dette en
    /// mémoire — invisible d'un autre processus tant qu'elle n'est pas
    /// publiée. La dette d'embarquement, elle, est dans la base et se lit de
    /// partout ; elle n'a pas à être ici.
    ///
    /// - une entité, une relation, une mise à jour, une suppression en file :
    ///   la table ne tient **rien**, pas même la donnée ;
    /// - un agrégat en file : la ligne d'index est peut-être posée, mais son
    ///   contenu, son plein texte et ses vecteurs ne le sont pas.
    fn ce_que_je_dois(&self) -> BTreeMap<String, crate::disponibilite::Disponibilites> {
        use crate::disponibilite::Disponibilites as D;
        let mut dette: BTreeMap<String, D> = BTreeMap::new();
        let mut doit = |table: &str, d: D| {
            let e = dette.entry(table.to_string()).or_insert(D::AUCUNE);
            *e |= d;
        };
        for pending in std::iter::once(&self.pending).chain(self.parked_pending.values()) {
            for e in &pending.entities {
                doit(&e.entity_name, D::TOUT);
            }
            let bouts = Self::bouts_des_relations(&self.config);
            for r in &pending.relations {
                if let Some((de, vers)) = bouts(&r.rel_name) {
                    doit(&de, D::TOUT);
                    doit(&vers, D::TOUT);
                }
            }
            for u in &pending.updates {
                doit(&u.entity_name, D::TOUT);
            }
            for d in &pending.deletes {
                doit(&d.entity_name, D::TOUT);
            }
            for d in &pending.derivations {
                doit(&d.entity, D::TOUT);
            }
        }
        dette
    }

    /// Le texte d'une marque : `horodatage|Table:data,textsearch|Autre:dense`.
    ///
    /// Un lecteur d'une version antérieure y lit un nombre suivi d'autre
    /// chose et le rejette ; c'est voulu — il attendra comme avant, sur tout.
    /// Un lecteur d'aujourd'hui qui lit une marque ancienne (un nombre seul)
    /// la tient pour « doit tout, partout ».
    fn texte_de_la_marque(dette: &BTreeMap<String, crate::disponibilite::Disponibilites>) -> String {
        let mut texte = crate::dataflow::checkpoint::timestamp_ms().to_string();
        for (table, d) in dette {
            texte.push('|');
            texte.push_str(table);
            texte.push(':');
            texte.push_str(&d.noms().join(","));
        }
        texte
    }

    /// Lit une marque : `(horodatage, dette)` — `None` pour une marque effacée
    /// (`"0"`) ou illisible. Une dette `None` veut dire « tout, partout »
    /// (le format d'avant le 6 septembre 2026).
    fn lire_une_marque(
        valeur: &str,
    ) -> Option<(u64, Option<BTreeMap<String, crate::disponibilite::Disponibilites>>)> {
        if valeur == "0" {
            return None;
        }
        let mut parts = valeur.split('|');
        let ts = parts.next()?.parse::<u64>().ok()?;
        let mut dette = BTreeMap::new();
        let mut a_des_tables = false;
        for part in parts {
            a_des_tables = true;
            let (table, noms) = part.split_once(':')?;
            let d = crate::disponibilite::Disponibilites::depuis_liste(noms).ok()?;
            dette.insert(table.to_string(), d);
        }
        Some((ts, a_des_tables.then_some(dette)))
    }

    /// Publie la dette telle qu'elle est — une écriture, seulement si elle a
    /// changé ou si `rafraichir` (l'horodatage fait office de battement de
    /// cœur : une marque figée plus de [`Self::MARQUE_PERIMEE_MS`] passe pour
    /// celle d'un mort).
    fn publier_la_dette(
        &mut self,
        dette: BTreeMap<String, crate::disponibilite::Disponibilites>,
        rafraichir: bool,
    ) {
        if dette.is_empty() {
            self.effacer_la_marque();
            return;
        }
        if dette == self.dette_publiee && self.marque_posee && !rafraichir {
            return;
        }
        let cle = format!("{}{}", Self::PREFIXE_MARQUE, self.writer_id);
        let texte = Self::texte_de_la_marque(&dette);
        match self.persist_meta_key(&cle, &texte) {
            Ok(()) => {
                self.marque_posee = true;
                self.dette_publiee = dette;
            }
            Err(e) => {
                // Ne pas faire échouer une mise en file pour ça — mais ne pas
                // se taire non plus : sans la marque, un lecteur d'un autre
                // processus croira la base à jour.
                self.emit_event(CatalogEvent::Warning {
                    context: "marque_ingestion".into(),
                    message: format!(
                        "marque de travail en attente non publiée ({e}) — un lecteur \
                         d'un autre processus croira la base à jour"
                    ),
                });
            }
        }
    }

    /// **Une écriture vient d'être mise en file** pour `table`, qui doit
    /// donc `dispo`. Incrémental et bon marché : une écriture en base
    /// seulement quand une table ou un niveau apparaît — pas à chaque
    /// enregistrement, sinon quarante-six mille liens paieraient quarante-six
    /// mille marques.
    fn devoir(&mut self, table: &str, dispo: crate::disponibilite::Disponibilites) {
        let deja = self
            .dette_publiee
            .get(table)
            .copied()
            .unwrap_or(crate::disponibilite::Disponibilites::AUCUNE);
        if self.marque_posee && deja.contient(dispo) {
            return;
        }
        // Après une annulation, le cache n'est plus une base de cumul :
        // les autres cellules peuvent encore porter du travail accepté.
        let mut dette = if self.marque_posee {
            self.dette_publiee.clone()
        } else {
            self.ce_que_je_dois()
        };
        *dette.entry(table.to_string()).or_insert(crate::disponibilite::Disponibilites::AUCUNE) |= dispo;
        self.publier_la_dette(dette, false);
    }

    /// Republie **ce que la file doit vraiment**, recalculé. À appeler quand
    /// la file a changé autrement que par une mise en file — après un drain
    /// borné, qui en a retiré une partie — et comme filet quand un chemin a
    /// oublié de déclarer sa dette.
    fn annoncer_travail_en_attente(&mut self) {
        let dette = self.ce_que_je_dois();
        self.publier_la_dette(dette, true);
    }

    /// Effacer la marque : plus rien n'attend chez nous.
    fn effacer_la_marque(&mut self) {
        if self.parked_pending.values().any(|pending| !pending.is_empty()) {
            self.annoncer_travail_en_attente();
            return;
        }
        if !self.marque_posee {
            return;
        }
        let cle = format!("{}{}", Self::PREFIXE_MARQUE, self.writer_id);
        match self.persist_meta_key(&cle, "0") {
            Ok(()) => {
                self.marque_posee = false;
                self.dette_publiee.clear();
            }
            Err(e) => self.emit_event(CatalogEvent::Warning {
                context: "marque_ingestion".into(),
                message: format!(
                    "marque de travail en attente non effacée ({e}) — les lecteurs \
                     `Strict` attendront pour rien jusqu'à péremption"
                ),
            }),
        }
    }

    /// **Attendre que plus aucun écrivain n'ait de travail non publié.**
    ///
    /// C'est ce que `Strict` peut honnêtement offrir à travers la frontière du
    /// processus. Rend `true` si l'attente a abouti.
    ///
    /// Trois façons de ne pas aboutir, et toutes se **disent** :
    /// le délai expire, une marque est périmée (processus mort), ou la lecture
    /// des marques échoue. Aucune ne se déguise en succès.
    /// **Tout ce qu'un graphe d'ingestion peut lire**, à un seul endroit.
    ///
    /// Quatre registres étaient écrits à la main — `ingest_entities`,
    /// `build_ingestion_graph`, `drain_resume`, `embarquer_le_retard` — et ils
    /// divergeaient : `ingest_entities` et `drain_resume` n'enregistraient ni
    /// `kb_metadata`, ni `event_bus`, ni `run_topic`. Le matin du 6 septembre
    /// 2026 j'avais extrait le noyau identique en laissant la divergence
    /// « faute de savoir si elle est voulue ». L'après-midi, vérifié :
    ///
    /// - `kb_metadata` (retiré depuis avec le repli des KB) : aucun nœud du
    ///   graphe d'`ingest_entities` ne le lisait. L'absence était sans effet.
    /// - `event_bus` : c'est le **runtime** qui le lit, pour publier
    ///   `RunStarted` / `RunFinished` sur le sujet `catalog`. Les runs du drain
    ///   étaient donc sur le bus, ceux d'`ingest_entities` et de `drain_resume`
    ///   **non** — un graphe de trace voyait la moitié des ingestions. Ce n'était
    ///   pas voulu, c'était oublié.
    ///
    /// Un seul registre, donc. Ce qui est propre à **un** graphe reste chez son
    /// appelant, nommé : les résultats partagés du drain, le cache de
    /// découpage (qu'on *prend* au catalogue, donc pas deux fois), `fail_node`.
    fn enregistrer_les_services_d_ingestion(
        &self,
        services: &mut ServiceRegistry,
    ) -> Arc<Mutex<Vec<crate::records::EchecDeGroupe>>> {
        if !self.lecture_seule {
            if let Err(e) = self.ensure_embedding_model() {
                eprintln!("[rag3weaver] le modèle courant n'a pas pu être enregistré : {e}");
            }
        }
        self.enregistrer_les_services_avec_modeles(
            services, self.registered_embedding_models().unwrap_or_default(),
        )
    }

    /// Qualified callers propagate every model-registry read/registration error.
    pub(crate) fn migration_ingestion_services(
        &self,
        services: &mut ServiceRegistry,
    ) -> Result<Arc<Mutex<Vec<crate::records::EchecDeGroupe>>>, CatalogError> {
        self.check_initialized()?;
        self.ensure_embedding_model()?;
        let models = self.registered_embedding_models()?;
        Ok(self.enregistrer_les_services_avec_modeles(services, models))
    }

    fn enregistrer_les_services_avec_modeles(
        &self,
        services: &mut ServiceRegistry,
        models: Vec<crate::embedding_storage::EmbeddingModelEntry>,
    ) -> Arc<Mutex<Vec<crate::records::EchecDeGroupe>>> {
        services.register("conn", self.conn.clone());
        services.register("dialect", self.dialect.clone());
        services.register(crate::fautes_de_test::SERVICE, self.fautes_de_test.clone());
        if let Some(seuil) = self.link_copy_threshold {
            services.register(crate::dataflow::record_nodes::LINK_COPY_THRESHOLD_SERVICE, seuil);
        }
        services.register(crate::dataflow::record_nodes::DANGLING_LINKS_SERVICE, self.dangling_links.clone());
        services.register("scope", self.scope.clone());
        services.register("node_id_cache", self.node_id_cache.clone());
        if let Some(ref prouves) = self.proven_present {
            services.register(crate::dataflow::record_nodes::PROVEN_PRESENT, prouves.clone());
        }
        if let Some(embedder) = &self.embedder {
            services.register("embedder", embedder.clone());
            services.register("embedding_dim", embedder.dim());
        }
        services.register::<usize>(crate::search::QUERY_MAX_CHARS_SERVICE, self.query_max_chars());
        if let Some(ref ocr) = self.ocr {
            services.register(crate::dataflow::OCR_SERVICE, ocr.clone());
        }
        if let Some(ref llm) = self.llm {
            services.register(crate::dataflow::LLM_SERVICE, llm.clone());
            let mut tool_registry = NodeRegistry::new();
            register_builtins(&mut tool_registry);
            services.register(crate::dataflow::NODE_REGISTRY_SERVICE, Arc::new(tool_registry));
        }
        services.register("embedding_models", models);
        if let Some(slug) = self.current_embedding_slug() {
            services.register("embedding_slug", slug);
        }
        services.register("config", self.config.clone());
        services.register("entity_configs", self.entity_configs.clone());
        services.register("has_sparse",
            self.sparse_embedder.is_some() || self.dual_embedder.is_some());
        services.register("has_dual", self.dual_embedder.is_some());
        services.register(crate::shared_text::SERVICE_SHARED_TEXT_TABLES, crate::shared_text::SharedTextTables::new(self.shared_text_tables()));
        services.register("sparse_handles", self.sparse_handles.clone());
        services.register("fts_handles", self.fts_handles.clone());
        if let Some(t) = &self.fts_tampon {
            services.register(crate::fts_tampon::FTS_TAMPON_SERVICE, t.clone());
        }
        // Un nœud ne peut pas savoir seul si l'absence de handle est normale :
        // sur le chemin natif l'index vit avec les données et il n'y a rien à
        // ouvrir, sur le chemin lucivy c'est une indexation perdue. Même forme
        // que `has_sparse` et `has_dual` juste au-dessus.
        services.register("plein_texte_natif", self.plein_texte_natif());
        services.register(crate::ecritures::SERVICE, self.journal_des_ecritures.clone());
        // Le plein texte servi par la base : présent **seulement** si c'est le
        // chemin choisi. Passer par un service et non par le catalogue est
        // nécessaire, pas cosmétique — `search()` tient déjà son verrou quand
        // le graphe s'exécute, et un `lock()` depuis un nœud rendrait `None`,
        // c'est-à-dire un repli silencieux sur lucivy.
        if self.plein_texte_natif() {
            if let Some(b) = self.search_backend.clone() {
                services.register("texte_natif", b);
            }
            // La cellule voyage avec le backend, pour la même raison : le nœud
            // ne peut pas la demander au catalogue, dont le verrou est déjà
            // tenu quand le graphe s'exécute. Absente = base à une cellule.
            if self.multi_cell {
                services.register("cellule", self.scope.clone());
            }
        }
        if let Some(ref sparse_emb) = self.sparse_embedder {
            services.register("sparse_embedder", sparse_emb.clone());
        }
        if let Some(budget) = self.highlight_sparse_timeout {
            services.register("highlight_sparse_timeout", budget);
        }
        if let Some(ref dual_emb) = self.dual_embedder {
            services.register("dual_embedder", dual_emb.clone());
        }
        // Le bus, pour ce que les nœuds émettent et pour les `RunStarted` /
        // `RunFinished` que le runtime publie. Sur le sujet `catalog`, pas
        // `dataflow` : un graphe de trace qui écrit ici ne doit pas se voir
        // écrire.
        services.register("event_bus", Arc::new(self.event_bus.in_scope(&self.scope)));
        services.register("run_topic", crate::events::topic::CATALOG.to_string());
        Self::ouvrir_le_canal_d_echecs(services)
    }

    /// **Le canal d'échecs par groupe**, ouvert pour un graphe et relu après
    /// (`FlushResult::absorber_les_echecs`). Voir `EchecDeGroupe`.
    fn ouvrir_le_canal_d_echecs(
        services: &mut ServiceRegistry,
    ) -> Arc<Mutex<Vec<crate::records::EchecDeGroupe>>> {
        let canal: Arc<Mutex<Vec<crate::records::EchecDeGroupe>>> = Arc::new(Mutex::new(Vec::new()));
        services.register(crate::records::SERVICE_ECHECS, canal.clone());
        canal
    }

    /// Vide le canal d'échecs d'un graphe qui vient de tourner.
    fn relever_les_echecs(
        canal: &Arc<Mutex<Vec<crate::records::EchecDeGroupe>>>,
    ) -> Vec<crate::records::EchecDeGroupe> {
        std::mem::take(&mut *canal.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// Les tables des deux bouts d'une relation, d'après la config. Ce que
    /// [`PendingWork::extraire_les_tables`] demande pour juger une relation.
    ///
    /// Deux familles : les relations **déclarées** (`config.relations`), et les
    /// liens `{Dérivée}_DERIVED_FROM` d'une entité dérivée vers sa racine —
    /// ceux-là ne sont dans aucune déclaration, et les oublier laisserait la
    /// dérivée hors de la fermeture de sa racine.
    fn bouts_des_relations(config: &CatalogConfig) -> impl Fn(&str) -> Option<(String, String)> + '_ {
        move |nom: &str| {
            if let Some(d) = config.relations.get(nom) {
                return Some((d.from.clone(), d.to.clone()));
            }
            let derivee = nom.strip_suffix("_DERIVED_FROM")?;
            let racine = config.entities.get(derivee).and_then(|d| d.derived_from.clone())?;
            Some((derivee.to_string(), racine))
        }
    }

    /// **La fermeture d'une ressource** : les tables qu'un drain de `graine`
    /// doit emporter, et pas une de plus.
    ///
    /// C'est la règle qui écrit l'invariant de Lucie — *jamais deux
    /// ressources sans lien bloquées l'une par l'autre*. Deux ressources **en
    /// lien** s'attendent, et la fermeture est la définition du lien :
    ///
    /// - une entité dérivée dépend de sa **racine** et de ses **voisines** :
    ///   son rendu les relit, elles doivent donc être posées ;
    /// - une relation en file dont un bout est dans l'ensemble y amène
    ///   **l'autre bout** — on ne pose pas un lien vers une ligne absente ;
    /// - et pour un **écrivain** (`pour_ecrire`), une racine ou une voisine
    ///   amène les dérivées qui en dépendent : ce qu'un `ingest_entities` a
    ///   mis en file pour elles, c'est à lui de le solder.
    ///
    /// Un **lecteur** ne prend pas la troisième règle : chercher dans une
    /// entité qu'une dérivée rassemble n'oblige pas à rendre cette dérivée —
    /// c'est le dérivé de la dérivée, pas de l'entité, et c'est son lecteur
    /// qui le paiera. C'est exactement la différence entre « ce que ma lecture
    /// exige » et « ce que mon écriture a causé ».
    ///
    /// Seules les relations **en file** comptent : un type de relation déclaré
    /// entre A et B sans enregistrement en attente ne lie rien.
    pub fn fermeture(&self, graine: &str, pour_ecrire: bool) -> HashSet<String> {
        let mut tables: HashSet<String> = HashSet::new();
        tables.insert(graine.to_string());
        loop {
            let avant = tables.len();
            let instantane: Vec<String> = tables.iter().cloned().collect();
            for t in &instantane {
                // L'index public est une dépendance de lecture, pas de
                // création du schéma : la cohérence doit rendre son contenu.
                if let Some(index) = self.entity_configs.get(t).and_then(|c| c.search_index.as_ref()) {
                    tables.insert(index.clone());
                }
                // **Les entités dérivées** : lire une dérivée dépend de sa racine
                // et de ses voisines ; écrire une racine ou une voisine emporte
                // les dérivées qui en dépendent.
                if let Some(derivee) = self.entity_configs.get(t).and_then(|c| c.derived.as_ref()) {
                    tables.insert(derivee.from.clone());
                    for regle in &derivee.gather {
                        if let Some(rel) = self.config.relations.get(&regle.relation) {
                            tables.insert(match regle.direction {
                                crate::config::GatherDirection::Out => rel.to.clone(),
                                crate::config::GatherDirection::In => rel.from.clone(),
                            });
                        }
                    }
                }
                if pour_ecrire {
                    for (nom, cfg) in &self.entity_configs {
                        let Some(derivee) = cfg.derived.as_ref() else { continue };
                        let touche = derivee.from == *t
                            || derivee.gather.iter().any(|r| {
                                self.config.relations.get(&r.relation).is_some_and(|rel| match r.direction {
                                    crate::config::GatherDirection::Out => rel.to == *t,
                                    crate::config::GatherDirection::In => rel.from == *t,
                                })
                            });
                        if touche {
                            tables.insert(nom.clone());
                        }
                    }
                }
            }
            let bouts = Self::bouts_des_relations(&self.config);
            for r in &self.pending.relations {
                // Un lien **implicite** vers une ligne d'index est la
                // plomberie de la base de connaissances, pas un lien que
                // l'utilisateur a posé : il ne tire un lecteur nulle part.
                // Il tire l'écrivain, qui doit solder ce qu'il a causé.
                let implicite = !self.config.relations.contains_key(&r.rel_name);
                if implicite && !pour_ecrire {
                    continue;
                }
                if let Some((de, vers)) = bouts(&r.rel_name) {
                    if tables.contains(&de) || tables.contains(&vers) {
                        tables.insert(de);
                        tables.insert(vers);
                    }
                }
            }
            if tables.len() == avant {
                return tables;
            }
        }
    }

    /// **Réclame jusqu'à `limite` chunks en retard sur `marqueur`**, pour ce
    /// processus, et les rend avec ce qu'il faut pour les embarquer.
    ///
    /// C'est la réclamation avec péremption (réconciliation, C4) — la forme
    /// exacte de la marque d'ingestion, appliquée à la dette d'embarquement :
    /// deux processus qui rattrapent ne calculent plus deux fois le même
    /// vecteur. La réclamation vaut `horodatage|écrivain`, périme après
    /// [`Self::MARQUE_PERIMEE_MS`], et une passe reprend les siennes.
    ///
    /// Une seule instruction sélectionne et pose (voir
    /// `SchemaDialect::reclamer_chunks_sans_marqueur`) : c'est ce qui rend la
    /// prise atomique par rapport à une autre passe.
    pub fn reclamer_le_retard(
        &mut self,
        table: &str,
        marqueur: &str,
        limite: usize,
    ) -> Result<Vec<BTreeMap<String, CypherValue>>, CatalogError> {
        self.reclamer_le_retard_sauf(table, marqueur, limite, &HashSet::new())
    }

    /// **Rend les réclamations de cet écrivain** sur toutes les tables de morceaux : une
    /// passe arrêtée ou finie laissait jusqu'à un lot par table réclamé à son nom, que
    /// l'écrivain suivant (un catalogue rouvert) sautait pendant
    /// [`Self::MARQUE_PERIMEE_MS`] ; un rattrapage fini dans ce délai se disait
    /// « terminé » sur une dette laissée (9 novembre 2026). Rend combien, quand le
    /// dialecte sait le dire.
    pub fn rendre_mes_reclamations(&mut self) -> Result<usize, String> {
        let mien = format!("|{}", self.writer_id);
        let mut rendues = 0usize;
        // **An error is said, table and cause** (ticket of 11 November 2026): it used to be swallowed, and the
        // release returned zero. The other tables are still released.
        let mut erreurs: Vec<String> = Vec::new();
        for table in self.vector_tables() {
            let requete = self.dialect.rendre_reclamations(&table);
            let r = if self.fautes_de_test.release {
                Err(crate::connection::DbError::QueryError("échec simulé de la libération".into()))
            } else {
                self.conn.execute_with_params(&requete, &[QueryParam::new("mien", CypherValue::String(mien.clone()))])
            };
            match r {
                Ok(r) => rendues += r.rows.first().and_then(|l| l.first()).and_then(|v| v.as_i64()).unwrap_or(0) as usize,
                Err(e) => erreurs.push(format!("{table} : {e}")),
            }
        }
        if erreurs.is_empty() { Ok(rendues) } else { Err(erreurs.join(" ; ")) }
    }

    /// [`Self::reclamer_le_retard`], sans les morceaux de `exclus` : ceux qu'un
    /// run a vus sans réponse du service d'embarquement.
    pub fn reclamer_le_retard_sauf(
        &mut self,
        table: &str,
        marqueur: &str,
        limite: usize,
        exclus: &HashSet<String>,
    ) -> Result<Vec<BTreeMap<String, CypherValue>>, CatalogError> {
        let maintenant = crate::dataflow::checkpoint::timestamp_ms();
        let reclamation = format!("{maintenant:020}|{}", self.writer_id);
        let perime = format!("{:020}|", maintenant.saturating_sub(Self::MARQUE_PERIMEE_MS));
        let mien = format!("|{}", self.writer_id);
        let requete = self
            .dialect
            .reclamer_chunks_sans_marqueur(table, marqueur, limite);
        let res = self
            .conn
            .execute_with_params(
                &requete,
                &[
                    QueryParam::new("reclamation", CypherValue::String(reclamation)),
                    QueryParam::new("perime", CypherValue::String(perime)),
                    QueryParam::new("mien", CypherValue::String(mien)),
                    QueryParam::new("exclus", CypherValue::List(exclus.iter().map(|u| CypherValue::String(u.clone())).collect())),
                ],
            )
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        let mut pris = Vec::with_capacity(res.rows.len());
        for ligne in &res.rows {
            let Some(uuid) = ligne.first().and_then(|v| v.as_str()) else { continue };
            let mut data = BTreeMap::new();
            data.insert("_uuid".to_string(), CypherValue::String(uuid.to_string()));
            if let Some(t) = ligne.get(1).and_then(|v| v.as_str()) {
                data.insert("_text".to_string(), CypherValue::String(t.to_string()));
            }
            if let Some(h) = ligne.get(2).and_then(|v| v.as_str()) {
                data.insert("_text_hash".to_string(), CypherValue::String(h.to_string()));
            }
            pris.push(data);
        }
        Ok(pris)
    }

    /// **La passe de rattrapage** : embarquer ce que la coupe a laissé dû.
    ///
    /// Quand une recherche n'exige que `data` ou `textsearch`, le drain
    /// s'arrête avant l'étage GPU et les chunks partent avec un marqueur vide.
    /// Cette dette **n'est pas gardée en mémoire** — elle est dans la base, donc
    /// elle survit à un processus qui meurt, et c'est ici qu'on la retrouve :
    /// une requête, pas un état.
    ///
    /// C'est aussi la brique du tick : la même passe, appelée périodiquement,
    /// ramasse ce qui traîne **à travers toutes les tables** et le passe au GPU
    /// en un seul lot. Un ramassage global bat en une passe ce que dix
    /// ingestions font en dix — et c'est là que sont les 99 % du coût.
    ///
    /// `limite` borne chaque table : une base qui doit des millions de chunks
    /// doit pouvoir avancer par morceaux sans tout tenir en mémoire ni
    /// monopoliser la carte. Rend le nombre de chunks passés au graphe.
    ///
    /// `tables` : les tables parentes à rattraper, ou `None` pour toutes. Un
    /// **lecteur** rattrape sa fermeture et rien d'autre — payer le GPU des
    /// autres serait le couplage que l'invariant interdit. Le balayage global
    /// est pour qui paie déjà une passe GPU (voir `drainer`).
    /// **À l'ouverture : le modèle courant doit-il déjà quelque chose ?**
    ///
    /// Un processus qui a enregistré un modèle puis est mort avant de l'avoir
    /// embarqué laisse une dette en base et aucun indice en mémoire. Un `COUNT`
    /// par table à vecteurs, une fois, pour que la porte du rattrapage la
    /// voie — sans quoi une recherche exigeant « dense » rendrait zéro en
    /// disant qu'il faut exiger « dense ».
    fn noter_la_dette_du_modele_courant(&mut self) {
        if self.lecture_seule {
            return;
        }
        let Some(slug) = self.current_embedding_slug() else { return };
        let Ok(models) = self.registered_embedding_models() else { return };
        let Some(entry) = models.into_iter().find(|e| e.slug() == slug) else { return };
        for table in self.vector_tables() {
            let s = crate::embedding_storage::VectorStorage::resolve(&table, &entry);
            if self.count_marqueur_manquant(&table, &s.marker) > 0 {
                self.peut_devoir_un_embarquement = true;
                return;
            }
        }
    }

    /// **An entity registered after the opening owes its vectors too** (ticket
    /// `2026-11-23-un-tour-ecrit-avant-le-signal-dense-n-a-pas-de-vecteur`, 2 December 2026): the check of
    /// [`Self::noter_la_dette_du_modele_courant`] runs once, at the opening, before the entities are registered — an
    /// entity that gains the vector signal (a memory whose `Turn` was bm25 only, reopened under the template that
    /// declares `vector`) had its chunks in debt in the base and nothing to say so: the catch-up gate never opened, and
    /// even a strict search found nothing by meaning. The same `COUNT`, on this entity's chunks, at its registration.
    fn note_the_debt_of_the_entity(&mut self, entity_name: &str) {
        if self.lecture_seule || self.peut_devoir_un_embarquement {
            return;
        }
        let table = format!("{entity_name}_Chunk");
        if !self.vector_tables().contains(&table) {
            return;
        }
        let Some(slug) = self.current_embedding_slug() else { return };
        let Ok(models) = self.registered_embedding_models() else { return };
        let Some(entry) = models.into_iter().find(|e| e.slug() == slug) else { return };
        let s = crate::embedding_storage::VectorStorage::resolve(&table, &entry);
        if self.count_marqueur_manquant(&table, &s.marker) > 0 {
            self.peut_devoir_un_embarquement = true;
        }
    }

    /// Combien de chunks de `table` doivent encore `marqueur`. Zéro si la
    /// requête échoue : on ne bloque pas un rattrapage sur un compteur.
    /// **Les morceaux enregistrés sans texte**, par table de morceaux qui en
    /// a : ni cherchables par leur texte, ni embarqués (la dette ne les compte
    /// pas). Le 11 octobre 2026, 20 % des morceaux d'un index de code : un
    /// défaut d'écriture à trouver, que l'indexation dit désormais.
    pub fn chunks_sans_texte(&self) -> Vec<(String, usize)> {
        let mut out = Vec::new();
        for (nom, cfg) in &self.entity_configs {
            if cfg.chunked == Some(false) {
                continue;
            }
            let table = format!("{nom}_Chunk");
            let n = self
                .conn
                .execute(&self.dialect.count_chunks_sans_texte(&table))
                .ok()
                .and_then(|r| r.rows.first().and_then(|l| l.first()).and_then(|v| v.as_i64()))
                .unwrap_or(0) as usize;
            if n > 0 {
                out.push((table, n));
            }
        }
        out.sort();
        out
    }

    /// **Réécrire les morceaux enregistrés sans texte** : marquer leurs
    /// entités à redécouper, puis la passe de rattrapage du découpage
    /// supprime les anciens morceaux et les réécrit depuis le contenu de
    /// l'entité ; les morceaux neufs partent en dette d'embarquement. La
    /// montre ne les reverrait jamais (le fichier n'a pas changé). Rend
    /// (entités marquées, entités redécoupées).
    pub fn reecrire_les_morceaux_sans_texte(&mut self) -> Result<(usize, usize), CatalogError> {
        let mut marquees = 0usize;
        let entites: Vec<String> =
            self.entity_configs.iter().filter(|(_, c)| c.chunked != Some(false)).map(|(n, _)| n.clone()).collect();
        let mut touchees: HashSet<String> = HashSet::new();
        for entite in &entites {
            let requete = self.dialect.marquer_les_parents_des_morceaux_vides(&format!("{entite}_Chunk"), entite);
            let n = self
                .conn
                .execute(&requete)
                .map_err(|e| CatalogError::DbError(format!("marquer les entités de « {entite} » à redécouper : {e}")))?
                .rows
                .first()
                .and_then(|l| l.first())
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as usize;
            if n > 0 {
                marquees += n;
                touchees.insert(entite.clone());
            }
        }
        let mut redecoupees = 0usize;
        if !touchees.is_empty() {
            loop {
                let n = self.rattraper_le_decoupage(Some(&touchees), RATTRAPAGE_PAR_PASSE, false)?;
                redecoupees += n;
                if n == 0 || redecoupees >= marquees {
                    break;
                }
            }
        }
        Ok((marquees, redecoupees))
    }

    /// Noter le compte des morceaux sans texte (fin d'indexation) : l'en-tête
    /// des lectures et l'état de l'index le disent sans recompter.
    pub fn note_chunks_sans_texte(&self, n: usize) -> Result<(), CatalogError> {
        self.persist_meta_key(CHUNKS_SANS_TEXTE_KEY, &n.to_string())
    }

    /// Le dernier compte noté des morceaux sans texte (0 sans note).
    pub fn chunks_sans_texte_notes(&self) -> usize {
        self.read_meta_key(CHUNKS_SANS_TEXTE_KEY).ok().flatten().and_then(|v| v.parse().ok()).unwrap_or(0)
    }

    pub(crate) fn count_marqueur_manquant(&self, table: &str, marqueur: &str) -> usize {
        let requete = self.dialect.count_marqueur_manquant(table, marqueur);
        self.conn
            .execute(&requete)
            .ok()
            .and_then(|r| r.rows.first().and_then(|l| l.first()).and_then(|v| v.as_i64()))
            .unwrap_or(0) as usize
    }

    /// **L'index d'une colonne, tombé le temps d'un gros rattrapage.**
    ///
    /// Appelé à chaque passe, par table, avant d'embarquer. Le drapeau vit en
    /// méta (`vector_index_dropped:{table}:{index}` → colonne), donc il
    /// traverse les passes de 512 et les processus : la passe qui trouve un
    /// retard nul reconstruit, et un processus mort laisse
    /// [`Self::restore_dropped_vector_indexes`] finir à l'ouverture suivante.
    fn ajuster_l_index_pour_le_retard(&self, table: &str, storage: &crate::embedding_storage::VectorStorage, retard: usize) -> Result<(), CatalogError> {
        if self.in_transaction {
            return Ok(());
        }
        let cle = format!("vector_index_dropped:{table}:{}", storage.index);
        let tombe = self.read_meta_key(&cle)?.is_some_and(|v| !v.is_empty());
        if tombe && retard == 0 {
            eprintln!("[rag3weaver] retard soldé sur « {table} » — reconstruction de l'index `{}`", storage.index);
            self.rebuild_vector_index(table, &storage.column, &storage.index)?;
        } else if !tombe && retard > rebuild_threshold(storage.dim) {
            eprintln!(
                "[rag3weaver] {retard} chunks à embarquer sur « {table} » (seuil {}) — l'index `{}` tombe le temps du rattrapage",
                rebuild_threshold(storage.dim),
                storage.index
            );
            self.persist_meta_key(&cle, &storage.column)?;
            let ddl = self.dialect.drop_vector_index(table, &storage.index);
            self.conn.execute(&ddl).map_err(|e| CatalogError::DbError(e.to_string()))?;
        }
        Ok(())
    }

    /// **Embarquer, si un embarqueur est là.** Avec un [`AbsentEmbedder`],
    /// jamais : les chunks s'écrivent sans vecteur, et la dette d'embarquement
    /// naît comme pour une ingestion qui ne l'exige pas.
    ///
    /// [`AbsentEmbedder`]: crate::embedder::AbsentEmbedder
    fn peut_embarquer(&self, demande: bool) -> bool {
        let Some(embedder) = &self.embedder else { return false };
        if demande && embedder.is_absent() {
            if !self.absent_signale.swap(true, std::sync::atomic::Ordering::Relaxed) {
                self.emit_event(CatalogEvent::Warning {
                    context: "ingest".to_string(),
                    message: format!(
                        "vecteurs demandés, {} : cette écriture se replie sur le plein texte, \
                         les vecteurs de « {} » restent en dette",
                        crate::embedder::AVERTISSEMENT_EMBARQUEUR_ABSENT,
                        embedder.name()
                    ),
                });
            }
            return false;
        }
        demande
    }

    pub fn embarquer_le_retard(
        &mut self,
        exige: crate::disponibilite::Disponibilites,
        limite: usize,
        tables: Option<&HashSet<String>>,
    ) -> Result<usize, CatalogError> {
        self.embarquer_le_retard_suivi(exige, limite, tables, None)
    }

    /// **L'embarquement du retard, l'appel au service hors du verrou.** Une
    /// réaction de la montre tenait le catalogue pendant tout l'embarquement
    /// de son lot (relevé de l'arbre principal, 12 octobre 2026) : les lectures
    /// attendaient le modèle. La dette se réclame sous le verrou, le modèle est
    /// appelé sans lui, et les vecteurs s'écrivent sous lui, en une écriture
    /// courte qui laisse dû ce dont le texte a changé entre-temps.
    pub fn embarquer_le_retard_hors_verrou(
        catalog: &std::sync::Mutex<Catalog>,
        exige: crate::disponibilite::Disponibilites,
        limite: usize,
        tables: Option<&HashSet<String>>,
    ) -> Result<usize, CatalogError> {
        let verrou = || catalog.lock().unwrap_or_else(|e| e.into_inner());
        // (a) sous le verrou ; (b) sans lui ; (c) sous le verrou.
        let lots = verrou().preparer_l_embarquement(exige, limite, tables, None)?;
        let calcules: Vec<EmbarquementCalcule> = lots.into_iter().map(Self::calculer_l_embarquement).collect();
        let mut cat = verrou();
        let mut total = 0usize;
        for c in calcules {
            total += cat.poser_l_embarquement(c, None)?;
        }
        cat.finir_l_embarquement(total, limite)
    }

    /// [`Self::embarquer_le_retard`], **suivi** par une indexation : les
    /// morceaux restés sans réponse dans ce run ne sont pas re-réclamés, le
    /// suivi est donné aux nœuds d'embarquement (l'arrêt entre deux appels, le
    /// lot en cours, les morceaux muets), et l'échec d'une table entière y est
    /// relevé au lieu d'être seulement émis — le journal de l'indexation le dira.
    pub fn embarquer_le_retard_suivi(
        &mut self,
        exige: crate::disponibilite::Disponibilites,
        limite: usize,
        tables: Option<&HashSet<String>>,
        suivi: Option<&Arc<crate::dataflow::record_nodes::EmbedWatch>>,
    ) -> Result<usize, CatalogError> {
        // Les trois temps, enchaînés sous `&mut self` : la réclamation, le
        // calcul, l'écriture. `embarquer_le_retard_hors_verrou` fait les mêmes
        // en rendant le verrou pendant le calcul.
        let lots = self.preparer_l_embarquement(exige, limite, tables, suivi)?;
        let mut total = 0usize;
        for lot in lots {
            let calcule = Self::calculer_l_embarquement(lot);
            total += self.poser_l_embarquement(calcule, suivi)?;
        }
        self.finir_l_embarquement(total, limite)
    }

    /// **(a) Réclamer la dette**, sous le verrou : les morceaux en retard, par
    /// table, groupés par ce qu'ils doivent (le dense, le sparse, les deux) —
    /// chaque groupe est calculé avec ces seuls signaux. Rend les lots prêts
    /// à calculer, avec leurs services (des clones, sans lien au catalogue).
    fn preparer_l_embarquement(
        &mut self,
        exige: crate::disponibilite::Disponibilites,
        limite: usize,
        tables: Option<&HashSet<String>>,
        suivi: Option<&Arc<crate::dataflow::record_nodes::EmbedWatch>>,
    ) -> Result<Vec<LotDEmbarquement>, CatalogError> {
        self.check_embedding_model()?;
        let exclus: HashSet<String> = suivi.map(|w| w.silent_uuids()).unwrap_or_default();
        if !exige.dense() && !exige.sparse() {
            return Ok(Vec::new());
        }
        // Sans service, rien à rattraper : la dette reste notée, et l'index
        // n'est ni tombé ni rebâti pour un retard qu'on ne paiera pas.
        if self.embedder.as_ref().is_none_or(|e| e.is_absent()) {
            return Ok(Vec::new());
        }

        // Les tables de chunks et ce que chacune déclare. Clonées d'abord :
        // la suite prend `&mut self`.
        let retenue = |parent: &str| tables.is_none_or(|t| t.contains(parent));
        let mut cibles: Vec<(String, search::SearchSignals)> = Vec::new();
        for (nom, cfg) in &self.entity_configs {
            if cfg.has_simple_pipeline() && cfg.chunked != Some(false) && retenue(nom) {
                cibles.push((format!("{nom}_Chunk"), cfg.signals));
            }
        }

        let mut lots = Vec::new();
        for (table, signaux) in cibles {
            let dense_marker: String = {
                let storage = self.vector_storage(&table)?;
                if exige.dense() && signaux.vector() {
                    let retard = self.count_marqueur_manquant(&table, &storage.marker);
                    self.ajuster_l_index_pour_le_retard(&table, &storage, retard)?;
                }
                storage.marker
            };
            let mut marqueurs: Vec<&str> = Vec::new();
            if exige.dense() && signaux.vector() {
                marqueurs.push(dense_marker.as_str());
            }
            if exige.sparse() && signaux.sparse() {
                marqueurs.push("_sparse_hash");
            }
            if marqueurs.is_empty() {
                continue;
            }

            // Par uuid, ce que chaque morceau doit : il peut devoir les deux, et
            // il ne passe qu'une fois.
            let mut par_uuid: BTreeMap<String, (BTreeMap<String, CypherValue>, bool, bool)> = BTreeMap::new();
            for marqueur in marqueurs {
                // **Réclamés, pas seulement lus** : une autre passe, dans un
                // autre processus, ne les prendra pas tant que la réclamation
                // n'est pas périmée. Et **ne pas avaler cette erreur** : la
                // première version le faisait, et elle a caché son propre
                // défaut pendant une demi-heure.
                let pris = match self.reclamer_le_retard_sauf(&table, marqueur, limite, &exclus) {
                    Ok(p) => p,
                    Err(e) => {
                        self.emit_event(CatalogEvent::Warning {
                            context: "rattrapage".to_string(),
                            message: format!(
                                "réclamation du retard sur « {table} » ({marqueur}) : {e} — \
                                 ces chunks ne seront pas rattrapés"
                            ),
                        });
                        continue;
                    }
                };
                let sparse = marqueur == "_sparse_hash";
                for data in pris {
                    let Some(uuid) = data.get("_uuid").and_then(|v| v.as_str()).map(str::to_string) else { continue };
                    let entree = par_uuid.entry(uuid).or_insert_with(|| (data.clone(), false, false));
                    if sparse {
                        entree.2 = true;
                    } else {
                        entree.1 = true;
                    }
                }
            }
            if par_uuid.is_empty() {
                continue;
            }

            // Sans handle ouvert, les vecteurs sparse seraient calculés puis
            // jetés — l'avertissement le dirait, mais autant l'éviter.
            if exige.sparse() && signaux.sparse() {
                self.ensure_sparse_handle(&table);
            }

            // Un groupe par besoin : le nœud lit ses signaux dans la
            // configuration de l'entité, que chaque groupe reçoit restreinte.
            let mut groupes: BTreeMap<(bool, bool), Vec<EntityRecord>> = BTreeMap::new();
            for (uuid, (data, dense, sparse)) in par_uuid {
                groupes.entry((dense, sparse)).or_default().push(EntityRecord::deja_resolu(table.clone(), data, &uuid));
            }
            let parent = table.strip_suffix("_Chunk").unwrap_or(&table).to_string();
            for ((dense, sparse), records) in groupes {
                let mut restreints = if signaux.bm25() { search::SearchSignals::BM25 } else { search::SearchSignals::NONE };
                if dense {
                    restreints |= search::SearchSignals::VECTOR;
                }
                if sparse {
                    restreints |= search::SearchSignals::SPARSE;
                }
                let mut graphe = DataflowGraph::new();
                graphe
                    .add_node(Box::new(EmbedNode::new("rattrapage", restreints, 32).with_mode(crate::dataflow::record_nodes::EmbedMode::Compute)))
                    .map_err(|e| CatalogError::DbError(e.to_string()))?;
                let nombre = records.len();
                graphe.set_initial_input("rattrapage", "entities", PortValue::new(BatchPayload::new(PortType::Entities, records)));
                let mut services = ServiceRegistry::new();
                let canal = self.enregistrer_les_services_d_ingestion(&mut services);
                let mut configs = self.entity_configs.clone();
                if let Some(cfg) = configs.get_mut(&parent) {
                    cfg.signals = restreints;
                }
                services.register("entity_configs", configs);
                if let Some(w) = suivi {
                    services.register(crate::dataflow::record_nodes::SERVICE_EMBED_WATCH, w.clone());
                }
                lots.push(LotDEmbarquement { table: table.clone(), nombre, graphe, services, canal });
            }
        }
        Ok(lots)
    }

    /// **(b) Calculer**, sans le catalogue : le nœud en mode `Compute` ne
    /// touche pas la connexion. C'est ce temps-là qui peut s'exécuter hors du
    /// verrou (l'appel au service d'embarquement).
    fn calculer_l_embarquement(lot: LotDEmbarquement) -> EmbarquementCalcule {
        let LotDEmbarquement { table, nombre, mut graphe, services, canal } = lot;
        let runtime = DataflowRuntime::with_services(8, services);
        let mut ecoute = runtime.subscribe();
        let issue = runtime.execute(&mut graphe).map_err(|e| e.to_string()).and_then(|sortie| {
            sortie
                .get("rattrapage", "embedded")
                .cloned()
                .and_then(|pv| pv.downcast::<BatchPayload>().and_then(|b| b.take::<EntityRecord>()))
                .ok_or_else(|| "le calcul n'a rendu aucun lot".to_string())
        });
        let echecs = Self::relever_les_echecs(&canal);
        let avertissements = ramasser_les_avertissements(&mut ecoute);
        EmbarquementCalcule { table, nombre, issue, echecs, avertissements }
    }

    /// **(c) Écrire**, sous le verrou, en une écriture courte : les vecteurs et
    /// leurs marqueurs. Rend le nombre de morceaux posés.
    fn poser_l_embarquement(
        &mut self,
        calcule: EmbarquementCalcule,
        suivi: Option<&Arc<crate::dataflow::record_nodes::EmbedWatch>>,
    ) -> Result<usize, CatalogError> {
        let EmbarquementCalcule { table, nombre, issue, echecs, avertissements } = calcule;
        // Le calcul n'avait pas la base : ses morceaux muets portent un nom
        // provisoire, que le verrou repris permet de lire.
        let avertissements: Vec<String> = avertissements.iter().map(|a| self.nommer_les_muets(&table, a)).collect();
        if let Some(w) = suivi {
            // The truncated chunks too (19 November 2026) : their file and line, not an uuid.
            for (uuid, nom) in w.truncated.lock().unwrap_or_else(|p| p.into_inner()).iter_mut() {
                if *nom == crate::dataflow::record_nodes::nom_provisoire(&table, uuid) {
                    *nom = crate::dataflow::record_nodes::nom_du_morceau(
                        self.conn.as_ref(),
                        self.dialect.as_ref(),
                        Some(&self.entity_configs),
                        &table,
                        uuid,
                    );
                }
            }
            for (uuid, nom) in w.silent.lock().unwrap_or_else(|p| p.into_inner()).iter_mut() {
                if *nom == crate::dataflow::record_nodes::nom_provisoire(&table, uuid) {
                    *nom = crate::dataflow::record_nodes::nom_du_morceau(
                        self.conn.as_ref(),
                        self.dialect.as_ref(),
                        Some(&self.entity_configs),
                        &table,
                        uuid,
                    );
                }
            }
        }
        for e in echecs {
            self.emit_event(CatalogEvent::Warning {
                context: "rattrapage".to_string(),
                message: format!("{} : « {} » — {}", e.noeud, e.table, e.cause),
            });
        }
        self.relever_les_replis(&avertissements);
        for a in avertissements {
            self.emit_event(CatalogEvent::Warning { context: "rattrapage".to_string(), message: a });
        }
        match issue {
            Ok(records) => self.poser_les_vecteurs(&table, records),
            Err(e) => {
                let message = format!("embarquement du retard sur « {table} » ({nombre} morceaux) : {e}");
                if let Some(w) = suivi {
                    w.errors.lock().unwrap_or_else(|p| p.into_inner()).push(message.clone());
                }
                self.emit_event(CatalogEvent::Error { context: "rattrapage".to_string(), message });
                Ok(0)
            }
        }
    }

    /// Remplace dans `texte` chaque nom provisoire d'un morceau de `table`
    /// (la table, puis un uuid) par son nom pour un humain, lu en base.
    fn nommer_les_muets(&self, table: &str, texte: &str) -> String {
        let prefixe = format!("{table} ");
        let mut rendu = String::with_capacity(texte.len());
        let mut reste = texte;
        while let Some(i) = reste.find(&prefixe) {
            rendu.push_str(&reste[..i]);
            let apres = &reste[i + prefixe.len()..];
            let uuid = &apres[..apres.find(char::is_whitespace).unwrap_or(apres.len())];
            if uuid.len() == 36 && uuid.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
                rendu.push_str(&crate::dataflow::record_nodes::nom_du_morceau(
                    self.conn.as_ref(),
                    self.dialect.as_ref(),
                    Some(&self.entity_configs),
                    table,
                    uuid,
                ));
                reste = &apres[uuid.len()..];
            } else {
                rendu.push_str(&prefixe);
                reste = apres;
            }
        }
        rendu.push_str(reste);
        rendu
    }

    /// **Poser des vecteurs calculés hors du verrou** : seulement sur les
    /// morceaux dont le texte n'a pas changé depuis leur réclamation (même
    /// `_text_hash`). Un morceau changé entre-temps garde sa dette, et la
    /// passe suivante le reprend.
    fn poser_les_vecteurs(&mut self, table: &str, records: Vec<EntityRecord>) -> Result<usize, CatalogError> {
        if records.is_empty() {
            return Ok(0);
        }
        let uuids: Vec<String> = records.iter().filter_map(|r| r.data.get("_uuid").and_then(|v| v.as_str()).map(str::to_string)).collect();
        // L'empreinte actuelle de chaque morceau (une table de morceaux n'est
        // pas une entité déclarée : une sélection par uuids, par le dialecte).
        let lecture = rag3weaver_ir::Select::by_uuids(table, vec![rag3weaver_ir::Column::Node("_text_hash".into())]);
        let requete = self.dialect_arc().select(&lecture).map_err(|e| CatalogError::DbError(e.to_string()))?;
        let liste = CypherValue::List(uuids.iter().map(|u| CypherValue::String(u.clone())).collect());
        let actuels: HashMap<String, String> = self
            .execute_raw_with_params(&requete, &[QueryParam::new("uuids", liste)])?
            .rows
            .into_iter()
            .filter_map(|row| {
                Some((row.first()?.as_str()?.to_string(), row.get(1).and_then(|v| v.as_str()).unwrap_or("").to_string()))
            })
            .collect();
        let marqueur = self.vector_storage(table)?.marker;
        let mut denses: BTreeMap<String, Vec<CypherValue>> = BTreeMap::new();
        let mut creux: Vec<(String, String, crate::sparse_index::SparseVector)> = Vec::new();
        let mut poses = 0usize;
        for rec in records {
            let Some(uuid) = rec.data.get("_uuid").and_then(|v| v.as_str()).map(str::to_string) else { continue };
            let hash = rec.data.get("_text_hash").and_then(|v| v.as_str()).unwrap_or("").to_string();
            // Le texte a changé depuis la réclamation : la dette reste.
            if actuels.get(&uuid) != Some(&hash) {
                continue;
            }
            let Some(vecteurs) = rec.vectors else { continue };
            if let Some(d) = vecteurs.dense {
                denses.entry(d.column).or_default().push(CypherValue::Map(BTreeMap::from([
                    ("uuid".to_string(), CypherValue::String(uuid.clone())),
                    ("hash".to_string(), CypherValue::String(hash.clone())),
                    ("emb".to_string(), CypherValue::List(d.values.iter().map(|&f| CypherValue::Float(f as f64)).collect())),
                ])));
            }
            if let Some(sv) = vecteurs.sparse {
                creux.push((uuid, hash, sv));
            }
            poses += 1;
        }
        // The texts of a table that shares them take the current model's vector too (lot L2a).
        let shared = self.current_embedding_entry().filter(|_| self.shared_text_tables().contains(table));
        for (colonne, items) in denses {
            let for_texts = shared
                .as_ref()
                .filter(|e| crate::embedding_storage::VectorStorage::resolve(table, e).column == colonne)
                .map(|e| (crate::shared_text::text_storage(table, e).column, items.clone()));
            crate::dataflow::record_nodes::write_vectors(self.conn.as_ref(), self.dialect.as_ref(), table, &colonne, &marqueur, items)
                .map_err(CatalogError::DbError)?;
            if let Some((column, items)) = for_texts {
                crate::shared_text::set_text_vectors(self.conn.as_ref(), self.dialect.as_ref(), table, &column, items).map_err(CatalogError::DbError)?;
            }
        }
        if !creux.is_empty() {
            let items: Vec<(String, String, &crate::sparse_index::SparseVector)> = creux.iter().map(|(u, h, sv)| (u.clone(), h.clone(), sv)).collect();
            crate::dataflow::record_nodes::poser_le_creux(self.conn.as_ref(), self.dialect.as_ref(), Some(&self.sparse_handles), table, &items)
                .map_err(CatalogError::DbError)?;
        }
        Ok(poses)
    }

    /// La fin d'une passe : le plein texte rendu durable, les troncatures
    /// dites, et l'indice de dette levé si la passe a tout soldé.
    fn finir_l_embarquement(&mut self, total: usize, limite: usize) -> Result<usize, CatalogError> {
        self.flush_blob_store("rattrapage")?;
        self.signaler_les_troncatures("rattrapage");
        // **Un index retiré le temps du rattrapage revient dès que sa dette
        // est soldée**, par la passe qui la solde — celle d'un index comme
        // celle de la montre, qui n'en fait qu'une. Avant, seule une passe
        // qui *commençait* sans dette le rebâtissait : la montre ne le
        // faisait jamais, et l'index restait absent jusqu'à un `index` lancé
        // à la main (hôte de Lucie, 25 octobre 2026).
        for (table, _, index) in self.index_vectoriels_retires()? {
            let Ok(storage) = self.vector_storage(&table) else { continue };
            if storage.index == index {
                let retard = self.count_marqueur_manquant(&table, &storage.marker);
                self.ajuster_l_index_pour_le_retard(&table, &storage, retard)?;
            }
        }
        // Le tour est fait. S'il restait plus que la borne quelque part, il en
        // reste encore : l'indice reste posé et la passe suivante reprendra.
        if total < limite {
            self.peut_devoir_un_embarquement = false;
        }
        Ok(total)
    }

    /// **La passe de rattrapage du découpage** : redécouper les entités dont
    /// les chunks sont en retard sur le contenu (`_chunked_hash <>
    /// _content_hash`), bornée par table, sur `tables` ou toutes.
    ///
    /// C'est le pendant de [`Catalog::embarquer_le_retard`] pour la dette de
    /// découpage (réconciliation, C5) : rien n'est gardé en mémoire, une
    /// requête retrouve les parents, et le même graphe que la mise à jour —
    /// suppression des anciens chunks, découpage, insertion, liens, marqueur,
    /// commit plein texte — les remet à jour. Avec `embarquer`, l'étage GPU
    /// suit ; sans, les chunks neufs partent en dette d'embarquement.
    ///
    /// Rend le nombre d'entités redécoupées.
    pub fn rattraper_le_decoupage(
        &mut self,
        tables: Option<&HashSet<String>>,
        limite: usize,
        embarquer: bool,
    ) -> Result<usize, CatalogError> {
        let embarquer = self.peut_embarquer(embarquer);
        let retenue = |nom: &str| tables.is_none_or(|t| t.contains(nom));
        let cibles: Vec<(String, search::SearchSignals)> = self
            .entity_configs
            .iter()
            .filter(|(nom, cfg)| cfg.chunked != Some(false) && retenue(nom))
            .map(|(nom, cfg)| (nom.clone(), cfg.signals))
            .collect();

        let mut total = 0usize;
        for (table, signaux) in cibles {
            let uuids: Vec<CypherValue> = {
                let requete = self.dialect.select_entites_a_redecouper(&table, limite);
                let res = self.conn.execute(&requete).map_err(|e| CatalogError::DbError(format!(
                    "lecture de la dette de découpage sur « {table} » : {e}"
                )))?;
                res.rows
                    .iter()
                    .filter_map(|l| l.first().and_then(|v| v.as_str()).map(|u| CypherValue::String(u.to_string())))
                    .collect()
            };
            if uuids.is_empty() {
                continue;
            }
            // Les lignes entières : le découpage lit les champs de contenu.
            let lecture = self.dialect.select_entity_all_by_uuids(&table);
            let res = self
                .conn
                .execute_with_params(&lecture, &[QueryParam::new("uuids", CypherValue::List(uuids))])
                .map_err(|e| CatalogError::DbError(e.to_string()))?;
            let mut records: Vec<EntityRecord> = Vec::new();
            for ligne in &res.rows {
                let Some(CypherValue::Map(props)) = ligne.first() else { continue };
                let Some(uuid) = props.get("_uuid").and_then(|v| v.as_str()) else { continue };
                let data: BTreeMap<String, CypherValue> = props
                    .iter()
                    .filter(|(k, _)| !matches!(k.as_str(), "_id" | "_label"))
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                records.push(EntityRecord::deja_resolu(table.clone(), data, uuid));
            }
            if records.is_empty() {
                continue;
            }
            let nombre = records.len();

            self.warm_chunker_cache();
            let mut graph = DataflowGraph::new();
            graph.add_node(Box::new(RechunkDeleteNode::new("rechunk_delete"))).unwrap();
            graph.set_initial_input("rechunk_delete", "entities",
                PortValue::new(BatchPayload::new(PortType::Entities, records)));
            graph.add_node(Box::new(ChunkRecordNode::new("rechunk_chunk"))).unwrap();
            graph.connect("rechunk_delete", "entities", "rechunk_chunk", "entities").unwrap();
            graph.add_node(Box::new(InsertRecordNode::new("rechunk_insert"))).unwrap();
            graph.connect("rechunk_chunk", "chunks", "rechunk_insert", "entities").unwrap();
            graph.add_node(Box::new(LinkRecordNode::new("rechunk_link"))).unwrap();
            graph.connect("rechunk_chunk", "chunk_links", "rechunk_link", "relations").unwrap();
            graph.connect("rechunk_insert", "done", "rechunk_link", "trigger").unwrap();
            graph.add_node(Box::new(MarquerDecoupeNode::new("rechunk_marquer"))).unwrap();
            graph.connect("rechunk_chunk", "parents", "rechunk_marquer", "entities").unwrap();
            graph.connect("rechunk_link", "done", "rechunk_marquer", "trigger").unwrap();
            graph.add_node(Box::new(FlushNode::new("rechunk_flush", vec![table.clone()]))).unwrap();
            if embarquer {
                graph.add_node(Box::new(EmbedNode::new("rechunk_embed", signaux, 32))).unwrap();
                graph.connect("rechunk_insert", "inserted", "rechunk_embed", "entities").unwrap();
                graph.connect("rechunk_link", "done", "rechunk_embed", "trigger").unwrap();
                graph.connect("rechunk_embed", "done", "rechunk_flush", "trigger").unwrap();
            } else {
                graph.connect("rechunk_link", "done", "rechunk_flush", "trigger").unwrap();
            }

            let mut services = ServiceRegistry::new();
            let canal = self.enregistrer_les_services_d_ingestion(&mut services);
            services.register("chunker_cache", Arc::new(std::mem::take(&mut self.chunker_cache)));
            services.register("chunk_counts",
                Arc::new(Mutex::new(HashMap::<String, (usize, usize)>::new())));

            let runtime = DataflowRuntime::with_services(12, services);
            let mut ecoute = runtime.subscribe();
            let issue = runtime.execute(&mut graph);
            for e in Self::relever_les_echecs(&canal) {
                self.emit_event(CatalogEvent::Warning {
                    context: "rattrapage_decoupage".to_string(),
                    message: format!("{} : « {} » — {}", e.noeud, e.table, e.cause),
                });
            }
            let vus = ramasser_les_avertissements(&mut ecoute);
            self.relever_les_replis(&vus);
            for a in vus {
                self.emit_event(CatalogEvent::Warning {
                    context: "rattrapage_decoupage".to_string(),
                    message: a,
                });
            }
            match issue {
                Ok(_) => total += nombre,
                Err(e) => self.emit_event(CatalogEvent::Error {
                    context: "rattrapage_decoupage".to_string(),
                    message: format!("redécoupage de « {table} » : {e}"),
                }),
            }
        }
        self.flush_blob_store("rattrapage_decoupage")?;
        if total < limite {
            self.peut_devoir_un_redecoupage = false;
        }
        Ok(total)
    }

    /// **Pourquoi un signal n'a rien rendu : parce qu'il n'a pas encore été
    /// calculé.**
    ///
    /// Distinguer « ça n'existe pas » de « je n'ai pas encore embarqué ça » est
    /// la même règle que partout ailleurs, appliquée à la dette d'embarquement.
    /// Sans elle, une recherche vectorielle sur des chunks non embarqués rend
    /// zéro, sans erreur, et l'appelant conclut que le contenu n'existe pas.
    ///
    /// **Appelée seulement quand le signal a rendu zéro.** Un `COUNT` à chaque
    /// recherche serait un coût payé pour rien dans le cas nominal ; ici il
    /// n'est payé que lorsqu'il y a quelque chose à expliquer.
    ///
    /// `signals` est ce que la requête a **demandé** : on ne se plaint pas d'un
    /// index dense en retard si personne n'a demandé le dense.
    pub fn expliquer_le_silence_d_un_signal(
        &self,
        chunk_table: &str,
        signals: search::SearchSignals,
        warnings: &mut Vec<String>,
    ) {
        // Le marqueur dense est celui du modèle courant ; à défaut (modèle non
        // enregistré, table de KB), celui d'avant.
        let dense_marker = self.vector_storage(chunk_table).map(|s| s.marker).unwrap_or_else(|_| "_embed_hash".to_string());
        self.forme().expliquer_le_silence_d_un_signal(chunk_table, &dense_marker, signals, warnings)
    }

    /// Applique la consigne de cohérence d'une recherche, et rend de quoi le
    /// dire honnêtement.
    ///
    /// **Unique écrivain des trois branches.** Elles vivaient dans le corps de
    /// `Catalog::search` (parti le 18 septembre 2026), c'est-à-dire nulle part pour le chemin composable :
    /// l'outil `search` offert aux agents passe par `search_base.mmd`, donc par
    /// `SearchSourceNode`, qui ne les traversait pas. `Consistency::Strict`
    /// n'était d'ailleurs construit nulle part dans `src/` — la marque d'eau
    /// d'ingestion, éprouvée sur deux processus réels, n'avait aucun appelant.
    /// C'est la famille de défauts qui revient : une pièce écrite mais jamais
    /// appelée se dégrade sans bruit.
    ///
    /// Rend `(reste_en_file, partiel)` :
    /// - **reste_en_file** — ce qui reste dans *notre* file une fois la consigne
    ///   appliquée. Mesuré après, jamais avant : en `Strict` un compte pris
    ///   avant annonçait une file que le drain venait de vider.
    /// - **partiel** — le résultat doit s'annoncer incomplet, soit parce qu'il
    ///   reste du travail ici, soit parce que celui des autres processus n'a pas
    ///   pu être attendu.
    ///
    /// Et quand c'est partiel, elle le **dit** dans `warnings` : ces
    /// avertissements-là remontent jusqu'à la fiche rendue à l'agent, alors
    /// qu'un `partial: true` dans la méta ne s'affiche nulle part.
    pub fn appliquer_la_consigne(
        &mut self,
        exige: crate::disponibilite::Disponibilites,
        attendre_les_autres: bool,
        timeout_ms: u64,
        warnings: &mut Vec<String>,
    ) -> (usize, bool) {
        self.consigne(None, exige, attendre_les_autres, timeout_ms, warnings)
    }

    /// La même consigne, **bornée à la fermeture d'une cible** : c'est celle
    /// des deux chemins de recherche. Une recherche sur A ne pose, ne draine et
    /// ne rattrape que ce dont A dépend ; ce que B a en file attend le lecteur
    /// de B. Et le « reste en file » qu'elle annonce est celui de sa
    /// fermeture, pas celui de la base entière.
    pub fn appliquer_la_consigne_pour(
        &mut self,
        cible: &str,
        exige: crate::disponibilite::Disponibilites,
        attendre_les_autres: bool,
        timeout_ms: u64,
        warnings: &mut Vec<String>,
    ) -> (usize, bool) {
        self.consigne(Some(cible), exige, attendre_les_autres, timeout_ms, warnings)
    }

    fn consigne(
        &mut self,
        cible: Option<&str>,
        exige: crate::disponibilite::Disponibilites,
        attendre_les_autres: bool,
        timeout_ms: u64,
        warnings: &mut Vec<String>,
    ) -> (usize, bool) {
        // La fermeture est recalculée à chaque étape et non gardée : une
        // étape peut la changer (une relation posée n'y lie plus rien).
        let fermeture = |moi: &Self| cible.map(|c| moi.fermeture(c, false));
        // **What a dead first index held back** (the mark of held derivations): rendered before anything is read.
        if !self.lecture_seule && self.derivations_held() {
            if let Err(e) = self.repair_held_derivations(exige.dense() || exige.sparse()) {
                warnings.push(format!("les dérivées retenues par un index arrêté n'ont pas pu être rendues : {e}"));
            }
        }

        // **Ce que le moteur sait tenir, et où il approxime.** Voir la table en
        // tête de `disponibilite` : la garantie est conservatrice — on ne dit
        // jamais « prêt » quand ça ne l'est pas — mais on attend parfois plus
        // que demandé.
        if exige.exige_un_derive() {
            // **La coupe.** `textsearch` seul s'arrête quand les chunks sont
            // posés et indexés en plein texte ; `dense` ou `sparse` emmènent
            // l'étage GPU. Ce qui n'est pas fait devient une dette dans la
            // base, pas en mémoire, et une recherche qui bute dessus le dit
            // (`expliquer_le_silence_d_un_signal`).
            let gpu = exige.dense() || exige.sparse();
            self.drainer(gpu, true, cible.map(|c| (c, false)));
            // Ce que la file contenait est fait. Reste ce que des coupes
            // précédentes ont laissé dû — dans la base, pas en mémoire. Un
            // lecteur ne rattrape que sa fermeture. Le découpage d'abord : les
            // chunks qu'il crée sont eux-mêmes une dette d'embarquement.
            // Le rendu des dérivées d'abord : une ligne rendue est découpée
            // et embarquée par le même graphe, les deux dettes suivantes n'ont
            // plus qu'à la voir.
            if self.lecture_seule {
                if self.peut_devoir_un_rendu {
                    warnings.push(
                        "catalogue en lecture seule : une dette de rendu éventuelle ne peut \
                         pas être soldée d'ici"
                            .to_string(),
                    );
                }
            } else if self.peut_devoir_un_rendu {
                let tables = fermeture(self);
                if let Err(e) = self.rendre_le_retard(tables.as_ref(), RATTRAPAGE_PAR_PASSE, gpu) {
                    warnings.push(format!(
                        "le rattrapage de rendu a échoué ({e}) : des dérivées restent en \
                         retard sur leurs sources"
                    ));
                }
            }
            if self.lecture_seule {
                if self.peut_devoir_un_redecoupage {
                    warnings.push(
                        "catalogue en lecture seule : une dette de découpage éventuelle ne \
                         peut pas être soldée d'ici"
                            .to_string(),
                    );
                }
            } else if self.peut_devoir_un_redecoupage {
                let tables = fermeture(self);
                match self.rattraper_le_decoupage(tables.as_ref(), RATTRAPAGE_PAR_PASSE, gpu) {
                    Ok(n) if n > 0 => self.peut_devoir_un_embarquement |= !gpu,
                    Ok(_) => {}
                    Err(e) => warnings.push(format!(
                        "le rattrapage de découpage a échoué ({e}) : des entités gardent \
                         des chunks périmés"
                    )),
                }
            }
            if gpu && self.lecture_seule {
                // Un lecteur ne solde pas la dette d'un écrivain. Il la voit
                // comme tout le monde — `expliquer_le_silence_d_un_signal` la
                // dira si un signal rend zéro — mais il ne peut pas l'écrire.
                warnings.push(
                    "catalogue en lecture seule : la dette d'embarquement éventuelle ne \
                     peut pas être soldée d'ici ; un écrivain exigeant « dense » ou \
                     « sparse » le fera"
                        .to_string(),
                );
            } else if gpu
                && (self.peut_devoir_un_embarquement
                    || self.embedding_model_registered_here.load(std::sync::atomic::Ordering::Relaxed))
            {
                let tables = fermeture(self);
                if let Err(e) = self.embarquer_le_retard(exige, RATTRAPAGE_PAR_PASSE, tables.as_ref()) {
                    warnings.push(format!(
                        "le rattrapage d'embarquement a échoué ({e}) : des chunks \
                         restent sans vecteur et la recherche peut rendre moins que ce \
                         qui existe"
                    ));
                }
            }
        } else if exige.donnee() && self.has_pending() {
            // La donnée : les entités et les relations entre elles. Mais une
            // **mise à jour** ou une **suppression** ne se pose pas seule :
            // ses conséquences sur les chunks et les lignes d'index passent par
            // le graphe. Quand il y en a dans la fermeture, on draine le graphe
            // **sans l'étage GPU** — plus que demandé, jamais moins, et sans
            // toucher à ce qui n'est pas en lien. (Le jour où la dette de
            // découpage vivra dans la base comme celle d'embarquement, la
            // mise à jour pourra se poser seule ; voir la réconciliation, C5.)
            let tables = fermeture(self);
            let a_des_mises_a_jour = match tables.as_ref() {
                Some(t) => self.pending.a_des_mises_a_jour_dans(t),
                None => !self.pending.updates.is_empty() || !self.pending.deletes.is_empty(),
            };
            if a_des_mises_a_jour {
                // Sans GPU et **sans redécouper** : la donnée, exactement.
                self.drainer(false, false, cible.map(|c| (c, false)));
            } else {
                match cible {
                    Some(c) => { self.flush_insertions_de(c); }
                    None => { self.flush_insertions(); }
                }
            }
        }

        // Les écritures des **autres** processus. Question indépendante de la
        // précédente : on ne peut pas vider la file d'un autre processus, on
        // peut seulement attendre qu'il la vide — et **dire** quand on n'y
        // arrive pas. Son verdict était calculé puis jeté : une attente qui
        // expirait rendait un résultat annoncé complet.
        let mut ecritures_ailleurs_atteintes = true;
        if attendre_les_autres {
            let tables = fermeture(self);
            ecritures_ailleurs_atteintes =
                self.attendre_les_ecritures_pour(tables.as_ref(), exige, timeout_ms, warnings);
        }

        // Le reste **de cette fermeture** : ce que B a en file ne rend pas
        // partielle une recherche sur A.
        let reste = match fermeture(self) {
            Some(t) => self
                .pending
                .compter_les_tables(&t, &Self::bouts_des_relations(&self.config)),
            None => self.pending.total_count(),
        };
        let partiel = reste > 0 || !ecritures_ailleurs_atteintes;

        if reste > 0 {
            warnings.push(format!(
                "{reste} écriture(s) sont encore en file au moment de cette recherche \
                 (agrégats de base de connaissances, entités non posées, ou relations \
                 vers une entité encore en file) : le résultat peut être incomplet. \
                 Vous avez exigé « {exige} » ; exigez « tout » pour attendre le reste \
                 avant de chercher."
            ));
        }

        (reste, partiel)
    }

    pub fn attendre_les_ecritures(&self, timeout_ms: u64, warnings: &mut Vec<String>) -> bool {
        self.attendre_les_ecritures_pour(
            None,
            crate::disponibilite::Disponibilites::TOUT,
            timeout_ms,
            warnings,
        )
    }

    /// Un écrivain nous concerne-t-il ? Il nous concerne s'il doit, sur une
    /// de **nos** tables, un niveau que **nous** exigeons. Une marque
    /// ancienne (sans détail) concerne tout le monde.
    fn marque_nous_concerne(
        dette: Option<&BTreeMap<String, crate::disponibilite::Disponibilites>>,
        tables: Option<&HashSet<String>>,
        exige: crate::disponibilite::Disponibilites,
    ) -> bool {
        let Some(dette) = dette else { return true };
        dette.iter().any(|(table, d)| {
            tables.is_none_or(|t| t.contains(table)) && exige.recouvre(*d)
        })
    }

    /// **Attendre les écrivains qui nous concernent** — ceux qui doivent, sur
    /// une table de notre fermeture, un niveau que nous exigeons. Les autres
    /// ne nous font pas attendre : c'est l'invariant, à travers la frontière
    /// du processus. `tables: None` = toutes.
    pub fn attendre_les_ecritures_pour(
        &self,
        tables: Option<&HashSet<String>>,
        exige: crate::disponibilite::Disponibilites,
        timeout_ms: u64,
        warnings: &mut Vec<String>,
    ) -> bool {
        let debut = std::time::Instant::now();
        let stmt = self.dialect.load_meta_by_prefix("prefix");
        loop {
            let result = self.conn.execute_with_params(
                &stmt,
                &[QueryParam::new(
                    "prefix",
                    CypherValue::String(Self::PREFIXE_MARQUE.to_string()),
                )],
            );
            let rows = match result {
                Ok(r) => r.rows,
                Err(e) => {
                    warnings.push(format!(
                        "cohérence stricte impossible : les marques d'ingestion sont \
                         illisibles ({e}) — les résultats peuvent ignorer des écritures \
                         en cours"
                    ));
                    return false;
                }
            };

            let maintenant = crate::dataflow::checkpoint::timestamp_ms();
            let mut vivants = 0usize;
            let mut perimes: Vec<String> = Vec::new();
            for row in &rows {
                let (Some(k), Some(v)) = (
                    row.first().and_then(|v| v.as_str()),
                    row.get(1).and_then(|v| v.as_str()),
                ) else {
                    continue;
                };
                if !k.starts_with(Self::PREFIXE_MARQUE) || v == "0" {
                    continue;
                }
                // Ne pas s'attendre soi-même : notre propre file vient d'être
                // vidée par le `drain()` qui précède.
                if k.ends_with(&self.writer_id) {
                    continue;
                }
                let Some((pose, dette)) = Self::lire_une_marque(v) else {
                    // Illisible : on la tient pour vivante et totale. Une
                    // marque qu'on ne sait pas lire n'est pas une marque qu'on
                    // peut ignorer.
                    vivants += 1;
                    continue;
                };
                if !Self::marque_nous_concerne(dette.as_ref(), tables, exige) {
                    continue;
                }
                let depuis = maintenant.saturating_sub(pose);
                if depuis > Self::MARQUE_PERIMEE_MS {
                    perimes.push(k.trim_start_matches(Self::PREFIXE_MARQUE).to_string());
                } else {
                    vivants += 1;
                }
            }

            if !perimes.is_empty() {
                warnings.push(format!(
                    "cohérence stricte partielle : {} écrivain(s) marqué(s) depuis plus de \
                     {} s — probablement morts, leur travail est ignoré ({})",
                    perimes.len(),
                    Self::MARQUE_PERIMEE_MS / 1000,
                    perimes.join(", ")
                ));
            }
            if vivants == 0 {
                return true;
            }
            if debut.elapsed().as_millis() as u64 >= timeout_ms {
                warnings.push(format!(
                    "cohérence stricte non tenue : {vivants} écrivain(s) ont encore du \
                     travail non publié après {timeout_ms} ms — les résultats qui suivent \
                     les ignorent"
                ));
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    /// Read a single `_catalog_meta` value.
    pub(crate) fn read_meta_key(&self, key: &str) -> Result<Option<String>, CatalogError> {
        Self::read_meta_key_on(self.dialect.as_ref(), self.conn.as_ref(), key)
    }

    // ── Multi-tenant : scope (doc 37) ────────────────────────────────────

    /// La cellule (org, project) courante.
    pub fn scope(&self) -> &crate::scope::Scope {
        &self.scope
    }

    /// Le registre du retard de l'index sur le disque (la montre y note, la
    /// réindexation y efface, les lectures le disent).
    /// **A reindexed batch observed** (point 7 of Lucie's vision): `files` in
    /// `held`, for the rate the read tools estimate from.
    /// The rate is kept in `_catalog_meta` (`index_rate_ms_per_file`), and read
    /// back at the opening: the first read of a session has an estimate.
    pub fn observe_index_rate(&self, files: usize, held: std::time::Duration) {
        let cell = self.scope().clone();
        self.file_lag().observe(&cell, files, held);
        if let Some(rate) = self.file_lag().rate(&cell) {
            if let Err(e) = self.persist_meta_key(INDEX_RATE_KEY, &format!("{rate:.3}")) {
                eprintln!("[rag3weaver] the observed index rate is not kept: {e}");
            }
        }
    }

    pub fn file_lag(&self) -> Arc<retard::Lag> {
        self.file_lag.clone()
    }

    /// Change la cellule courante : les ingestions suivantes sont estampillées
    /// avec, les recherches y sont limitées par défaut. Les nœuds `_Org` /
    /// `_Project` sont créés s'ils manquent.
    pub fn set_scope(&mut self, scope: crate::scope::Scope) -> Result<(), CatalogError> {
        self.check_reopen()?;
        scope.validate().map_err(CatalogError::SchemaError)?;
        if scope != self.scope && self.in_transaction {
            return Err(CatalogError::SchemaError("changement de cellule interdit dans une transaction ouverte".into()));
        }
        if !scope.is_default() {
            self.multi_cell = true;
        }
        // Un index par cellule : on gare ceux de la cellule qu'on quitte, on
        // reprend ceux de la cellule qu'on rejoint (ouverts paresseusement sinon).
        self.basculer(scope);
        self.publish_read_view();
        if self.initialized {
            self.ensure_scope_nodes()?;
        }
        Ok(())
    }

    /// **La bascule interne** : la cellule et ses index, sans rien écrire en
    /// base (pas de nœuds `_Org` / `_Project`, donc permise en lecture seule).
    fn basculer(&mut self, scope: crate::scope::Scope) {
        if scope == self.scope {
            return;
        }
        let old = std::mem::replace(&mut self.scope, scope);
        let pending = std::mem::take(&mut self.pending);
        if !pending.is_empty() {
            self.parked_pending.insert(old.clone(), pending);
        }
        self.pending = self.parked_pending.remove(&self.scope).unwrap_or_default();
        let fts = std::mem::take(&mut self.fts_handles);
        let sparse = std::mem::take(&mut self.sparse_handles);
        if !fts.is_empty() {
            self.parked_fts.insert(old.clone(), fts);
        }
        if !sparse.is_empty() {
            self.parked_sparse.insert(old, sparse);
        }
        self.fts_handles = self.parked_fts.remove(&self.scope).unwrap_or_default();
        self.sparse_handles = self.parked_sparse.remove(&self.scope).unwrap_or_default();
    }

    /// **Faire `f` dans une cellule** (marche 1 bis, pas b), puis revenir. Sous
    /// `&mut self`, donc sous le verrou que l'appelant tient de bout en bout :
    /// la bascule ne se voit de personne, contrairement à celle qu'on faisait
    /// autour d'un graphe dont les nœuds relâchent le verrou.
    pub(crate) fn dans_la_cellule<T>(
        &mut self,
        cell: &crate::scope::Scope,
        f: impl FnOnce(&mut Self) -> Result<T, CatalogError>,
    ) -> Result<T, CatalogError> {
        if *cell == self.scope {
            return f(self);
        }
        cell.validate().map_err(CatalogError::SchemaError)?;
        if self.in_transaction {
            return Err(CatalogError::SchemaError("emprunt d'une autre cellule interdit dans une transaction ouverte".into()));
        }
        let avant = self.scope.clone();
        let deja = self.cellule_empruntee;
        self.cellule_empruntee = true;
        self.basculer(cell.clone());
        let r = f(self);
        self.basculer(avant);
        self.cellule_empruntee = deja;
        r
    }

    /// **Les services de recherche d'une cellule** : ses index plein texte et
    /// creux (ouverts s'il le faut), sa cellule, sous le verrou de l'appelant.
    pub fn register_search_services_in(
        &mut self,
        cell: &crate::scope::Scope,
        services: &mut crate::dataflow::services::ServiceRegistry,
    ) -> Result<(), CatalogError> {
        self.dans_la_cellule(cell, |c| {
            let noms: Vec<String> = c.entity_configs.keys().cloned().collect();
            c.open_fts_handles_for(&noms);
            c.register_search_services(services);
            Ok(())
        })
    }

    /// Les handles FTS d'une cellule (courante ou garée), par table.
    pub fn fts_handles_in(
        &self,
        scope: &crate::scope::Scope,
    ) -> Option<&HashMap<String, Arc<lucivy_core::sharded_handle::ShardedHandle>>> {
        if *scope == self.scope { Some(&self.fts_handles) } else { self.parked_fts.get(scope) }
    }

    /// Les handles sparse d'une cellule (courante ou garée), par table.
    pub fn sparse_handles_in(
        &self,
        scope: &crate::scope::Scope,
    ) -> Option<&HashMap<String, Arc<sparse_vector::handle::SparseHandle>>> {
        if *scope == self.scope { Some(&self.sparse_handles) } else { self.parked_sparse.get(scope) }
    }

    /// Nombre de cellules connues (max des orgs et des projets).
    /// **Une table sans aucune ligne.** Une erreur vaut « non » : dans le
    /// doute, on prend le chemin éprouvé.
    fn table_vide(&self, table: &str) -> bool {
        self.conn
            .execute(&self.dialect.count_rows(table))
            .ok()
            .and_then(|res| res.rows.first().and_then(|r| r.first()).and_then(|v| v.as_i64()))
            .is_some_and(|n| n == 0)
    }

    /// **Le chemin de masse est-il permis pour cette ingestion ?** Oui quand
    /// le moteur sait charger un fichier, que la table de l'entité et celle
    /// de ses chunks sont vides, que l'entité n'alimente pas une base de
    /// connaissances (ce pipeline a ses propres nœuds), et que personne n'a
    /// demandé le ligne à ligne (`RAG3WEAVER_INGESTION_LIGNE_A_LIGNE`, pour
    /// mesurer l'un contre l'autre).
    /// Le chemin de masse pour un lot de naissances (table non vide, aucune
    /// ligne du lot en base) : mêmes interrupteurs que la première ingestion,
    /// sans la condition de table vide.
    ///
    /// **Désactivé par défaut** (`RAG3WEAVER_COPY_NAISSANCES=1` pour l'essayer) :
    /// mesuré le 27 septembre 2026 sur le catalogue MTG, le COPY des chunks sur
    /// une table non vide croît avec la table (781 → 4 474 ms par lot de 512),
    /// et l'ingestion complète finit plus lente que par MERGE. Voir
    /// docs/27-septembre-2026-03h57/01.
    fn naissances_par_copy_possibles(&self) -> bool {
        std::env::var_os("RAG3WEAVER_COPY_NAISSANCES").is_some()
            && std::env::var_os("RAG3WEAVER_INGESTION_LIGNE_A_LIGNE").is_none()
            && self.dialect.supports_copy_from()
    }

    fn premiere_ingestion_possible(&self, entity_name: &str, config: &crate::config::EntityConfig) -> bool {
        if std::env::var_os("RAG3WEAVER_INGESTION_LIGNE_A_LIGNE").is_some() {
            return false;
        }
        if !self.dialect.supports_copy_from() {
            return false;
        }
        if !self.table_vide(entity_name) {
            return false;
        }
        config.chunked == Some(false) || self.table_vide(&format!("{entity_name}_Chunk"))
    }

    fn count_scope_nodes(&self) -> Result<usize, CatalogError> {
        let mut max = 0usize;
        for table in [crate::scope::ORG_TABLE, crate::scope::PROJECT_TABLE] {
            let res = self.conn.execute(&self.dialect.count_rows(table))
                .map_err(|e| CatalogError::DbError(e.to_string()))?;
            let n = res.rows.first().and_then(|r| r.get(0)).and_then(|v| v.as_i64()).unwrap_or(0) as usize;
            max = max.max(n);
        }
        Ok(max)
    }

    /// MERGE des nœuds `_Org {_uuid: org}` et `_Project {_uuid: project}`.
    fn ensure_scope_nodes(&self) -> Result<(), CatalogError> {
        self.ensure_scope_nodes_for(&self.scope.clone())
    }

    /// Les nœuds `_Org` / `_Project` d'une cellule donnée.
    fn ensure_scope_nodes_for(&self, cell: &crate::scope::Scope) -> Result<(), CatalogError> {
        for (table, id) in [
            (crate::scope::ORG_TABLE, &cell.org),
            (crate::scope::PROJECT_TABLE, &cell.project),
        ] {
            let stmt = self.dialect.upsert_scope_node(table, "id");
            self.conn.execute_with_params(
                &stmt,
                &[QueryParam::new("id", CypherValue::String(id.clone()))],
            ).map_err(|e| CatalogError::DbError(e.to_string()))?;
        }
        Ok(())
    }

    /// **Les migrations de schéma**, gardées par la clé méta `schema_version`.
    ///
    /// - **v2** : `_org` / `_project` sur toutes les tables de données, défaut
    ///   `"default"` — les bases créées avant le cloisonnement.
    /// - **v3** : `_sparse_hash` sur les tables de **chunks**, défaut vide — le
    ///   marqueur d'embarquement sparse, séparé du dense.
    ///
    /// Les deux étapes rejouent à chaque montée de version : les `ALTER` sont
    /// idempotents et leurs erreurs « existe déjà » sont avalées ici, à cet
    /// endroit précis et pour cette raison précise.
    ///
    /// **Ce que la v3 coûte une fois** : les chunks déjà embarqués en sparse
    /// reçoivent un `_sparse_hash` vide, donc ils seront réembarqués au prochain
    /// passage. C'est le choix honnête — supposer qu'ils sont faits, c'est
    /// exactement le mensonge que cette colonne existe pour supprimer.
    fn migrate_scope_columns(&self) -> Result<(), CatalogError> {
        use crate::scope::{SCHEMA_VERSION, SCHEMA_VERSION_KEY};
        if self.read_meta_key(SCHEMA_VERSION_KEY)?.as_deref() == Some(SCHEMA_VERSION) {
            return Ok(());
        }
        let mut tables: Vec<String> = Vec::new();
        for entity in self.entity_configs.keys() {
            tables.push(entity.clone());
            tables.push(format!("{entity}_Chunk"));
        }
        let default_literal = format!("'{}'", crate::scope::DEFAULT_ID);
        let mut altered = 0usize;
        for table in &tables {
            for col in crate::scope::scope_columns() {
                let ddl = self.dialect.alter_add_column_default(table, &col, &default_literal);
                match self.conn.execute(&ddl) {
                    Ok(_) => altered += 1,
                    // Table absente (chunk d'entité KB-only) ou colonne déjà là.
                    Err(e) => {
                        let msg = e.to_string().to_lowercase();
                        if !(msg.contains("exist") || msg.contains("already has") || msg.contains("not found") || msg.contains("does not")) {
                            return Err(CatalogError::DbError(format!("migration scope {table}.{}: {e}", col.name)));
                        }
                    }
                }
            }
        }
        if altered > 0 {
            eprintln!("[rag3weaver] schéma v{SCHEMA_VERSION}: colonnes de scope ajoutées ({altered} ALTER)");
        }

        // ── v3 : `_sparse_hash` sur les tables de chunks ────────────────
        let marqueur = crate::dialect::ColumnDef {
            name: "_sparse_hash".into(),
            col_type: crate::dialect::ColumnType::Text,
        };
        let mut sparse_ajoutes = 0usize;
        for table in tables.iter().filter(|t| t.ends_with("_Chunk")) {
            let ddl = self.dialect.alter_add_column_default(table, &marqueur, "''");
            match self.conn.execute(&ddl) {
                Ok(_) => sparse_ajoutes += 1,
                Err(e) => {
                    let msg = e.to_string().to_lowercase();
                    if !(msg.contains("exist") || msg.contains("already has")
                        || msg.contains("not found") || msg.contains("does not")) {
                        return Err(CatalogError::DbError(format!(
                            "migration _sparse_hash {table}: {e}"
                        )));
                    }
                }
            }
        }
        if sparse_ajoutes > 0 {
            eprintln!(
                "[rag3weaver] schéma v{SCHEMA_VERSION}: _sparse_hash ajouté sur \
                 {sparse_ajoutes} table(s) de chunks — les chunks déjà embarqués en \
                 sparse seront réembarqués une fois"
            );
        }

        // ── v4 : `_embed_claim` sur les tables de chunks ────────────────
        let reclamation = crate::dialect::ColumnDef {
            name: "_embed_claim".into(),
            col_type: crate::dialect::ColumnType::Text,
        };
        let mut reclamations_ajoutees = 0usize;
        for table in tables.iter().filter(|t| t.ends_with("_Chunk")) {
            let ddl = self.dialect.alter_add_column_default(table, &reclamation, "''");
            match self.conn.execute(&ddl) {
                Ok(_) => reclamations_ajoutees += 1,
                Err(e) => {
                    let msg = e.to_string().to_lowercase();
                    if !(msg.contains("exist") || msg.contains("already has")
                        || msg.contains("not found") || msg.contains("does not")) {
                        return Err(CatalogError::DbError(format!(
                            "migration _embed_claim {table}: {e}"
                        )));
                    }
                }
            }
        }
        if reclamations_ajoutees > 0 {
            eprintln!(
                "[rag3weaver] schéma v{SCHEMA_VERSION}: _embed_claim ajouté sur \
                 {reclamations_ajoutees} table(s) de chunks"
            );
        }

        // ── v5 : `_chunked_hash` sur les tables d'entités simples ──────
        //
        // **Copié depuis `_content_hash`**, pas laissé vide : avant cette
        // colonne, le redécoupage était toujours synchrone de la mise à jour,
        // donc l'invariant « chunks issus du contenu courant » tenait pour
        // toute ligne existante. Le laisser vide déclarerait toute la base en
        // retard et la redécouperait — puis la réembarquerait — entière.
        let decoupe = crate::dialect::ColumnDef {
            name: "_chunked_hash".into(),
            col_type: crate::dialect::ColumnType::Text,
        };
        let mut decoupes_ajoutes = 0usize;
        for table in tables.iter().filter(|t| !t.ends_with("_Chunk") && !t.ends_with("_Index")) {
            let ddl = self.dialect.alter_add_column_default(table, &decoupe, "''");
            match self.conn.execute(&ddl) {
                Ok(_) => {
                    decoupes_ajoutes += 1;
                    let copie = self.dialect.copier_colonne(table, "_content_hash", "_chunked_hash");
                    self.conn.execute(&copie).map_err(|e| CatalogError::DbError(format!(
                        "migration _chunked_hash {table} (copie) : {e}"
                    )))?;
                }
                Err(e) => {
                    let msg = e.to_string().to_lowercase();
                    if !(msg.contains("exist") || msg.contains("already has")
                        || msg.contains("not found") || msg.contains("does not")) {
                        return Err(CatalogError::DbError(format!(
                            "migration _chunked_hash {table}: {e}"
                        )));
                    }
                }
            }
        }
        if decoupes_ajoutes > 0 {
            eprintln!(
                "[rag3weaver] schéma v{SCHEMA_VERSION}: _chunked_hash ajouté sur \
                 {decoupes_ajoutes} table(s) d'entités, copié depuis _content_hash"
            );
        }

        // ── v8 : `_snapshot` sur les tables d'entités ──────────────────
        //
        // Vide sur les lignes existantes : aucune n'a été portée par une
        // session de synchronisation. Une fin de synchronisation ne regarde
        // que le périmètre qu'on lui donne, et refuse un instantané vide.
        let marque = crate::dialect::ColumnDef {
            name: "_snapshot".into(),
            col_type: crate::dialect::ColumnType::Text,
        };
        let mut marques_ajoutees = 0usize;
        for table in tables.iter().filter(|t| !t.ends_with("_Chunk") && !t.ends_with("_Index")) {
            let ddl = self.dialect.alter_add_column_default(table, &marque, "''");
            match self.conn.execute(&ddl) {
                Ok(_) => {
                    marques_ajoutees += 1;
                    // La marque d'absence, nulle : rien n'a encore été
                    // constaté absent.
                    let absence = crate::dialect::ColumnDef {
                        name: "_absent_since".into(),
                        col_type: crate::dialect::ColumnType::Int64,
                    };
                    self.conn.execute(&self.dialect.alter_add_column(table, &absence)).map_err(|e| {
                        CatalogError::DbError(format!("migration _absent_since {table}: {e}"))
                    })?;
                    // `alter_add_column` pose la valeur par défaut du type
                    // (0 pour un entier) sur les lignes existantes : « pas
                    // d'absence constatée » s'écrit NULL, pas 0.
                    self.conn.execute(&self.dialect.set_column_null(table, "_absent_since")).map_err(|e| {
                        CatalogError::DbError(format!("migration _absent_since {table} (NULL) : {e}"))
                    })?;
                }
                Err(e) => {
                    let msg = e.to_string().to_lowercase();
                    if !(msg.contains("exist") || msg.contains("already has")
                        || msg.contains("not found") || msg.contains("does not")) {
                        return Err(CatalogError::DbError(format!(
                            "migration _snapshot {table}: {e}"
                        )));
                    }
                }
            }
        }
        if marques_ajoutees > 0 {
            eprintln!(
                "[rag3weaver] schéma v{SCHEMA_VERSION}: _snapshot et _absent_since ajoutés sur \
                 {marques_ajoutees} table(s) d'entités"
            );
        }

        // ── v6 : `embedding_model` devient `embedding_model:{slug}` ──────
        //
        // **Une seule chose, et pas celle qu'on croit.** Un index porte
        // plusieurs modèles ; celui d'avant garde ses noms — `embedding`,
        // `_embed_hash`, `{table}_vec` — sous un stockage `legacy` que la
        // résolution sait lire. Aucun `ALTER`, aucun index reconstruit. Ajouter
        // un modèle est une opération hors version (`ensure_embedding_model`).
        if let Some(signature) = self.read_meta_key(crate::scope::EMBEDDING_MODEL_KEY)? {
            match crate::embedding_storage::EmbeddingModelEntry::from_legacy_signature(&signature) {
                Some(entry) => {
                    if self.read_meta_key(&entry.meta_key())?.is_none() {
                        let json = serde_json::to_string(&entry).map_err(|e| CatalogError::DbError(e.to_string()))?;
                        self.persist_meta_key(&entry.meta_key(), &json)?;
                        eprintln!(
                            "[rag3weaver] schéma v{SCHEMA_VERSION}: modèle `{}` requalifié en stockage legacy — aucun DDL",
                            entry.name
                        );
                    }
                }
                None => eprintln!(
                    "[rag3weaver] schéma v{SCHEMA_VERSION}: clé embedding_model illisible (`{signature}`) — ignorée, à enregistrer à la main"
                ),
            }
        }

        self.persist_meta_key(SCHEMA_VERSION_KEY, SCHEMA_VERSION)
    }

    /// Persist an entity config to `_catalog_meta`.
    fn persist_entity_config(
        &self,
        entity_name: &str,
        config: &crate::config::EntityConfig,
    ) -> Result<(), CatalogError> {
        let json = serde_json::to_string(config)
            .map_err(|e| CatalogError::SchemaError(format!("serialize entity config: {e}")))?;
        self.persist_meta_key(&format!("entity_config:{entity_name}"), &json)
    }

    /// Load all persisted entity configs from `_catalog_meta`.
    /// Called at the end of `initialize()` to restore simple entities.
    fn load_entity_configs(&mut self) -> Result<(), CatalogError> {
        let stmt = self.dialect.load_meta_by_prefix("prefix");
        let result = self.conn.execute_with_params(
            &stmt,
            &[QueryParam::new("prefix", CypherValue::String("entity_config:".into()))],
        ).map_err(|e| CatalogError::DbError(e.to_string()))?;

        let metadata = metadata::decode_rows(result).map_err(CatalogError::SchemaError)?;
        for (entity_name, config) in metadata::entity_configs(&metadata).map_err(CatalogError::SchemaError)? {
            let entity_def = Self::entity_config_to_entity_def(&config);
            self.config.entities.insert(entity_name.clone(), entity_def);
            self.entity_configs.insert(entity_name, config);
            self.publish_read_view();
        }

        Ok(())
    }

    /// Persist a relation definition to `_catalog_meta`.
    fn persist_relation(
        &self,
        rel_name: &str,
        rel_def: &RelationDef,
    ) -> Result<(), CatalogError> {
        let json = serde_json::to_string(rel_def)
            .map_err(|e| CatalogError::SchemaError(format!("serialize relation: {e}")))?;
        self.persist_meta_key(&format!("relation:{rel_name}"), &json)
    }

    /// Persist a KB config to `_catalog_meta`.
    fn persist_kb_config(
        &self,
        kb_name: &str,
        kb_config: &crate::config::KBConfig,
    ) -> Result<(), CatalogError> {
        let json = serde_json::to_string(kb_config)
            .map_err(|e| CatalogError::SchemaError(format!("serialize kb config: {e}")))?;
        self.persist_meta_key(&format!("kb_config:{kb_name}"), &json)
    }

    /// Les configs de bases persistées (`kb_config:`), remises dans
    /// `config.knowledge_bases` ; leur traduction en dérivée suit.
    fn load_kb_configs(&mut self) -> Result<(), CatalogError> {
        let stmt = self.dialect.load_meta_by_prefix("prefix");
        let result = self.conn.execute_with_params(
            &stmt,
            &[QueryParam::new("prefix", CypherValue::String("kb_config:".into()))],
        ).map_err(|e| CatalogError::DbError(e.to_string()))?;

        for row in &result.rows {
            let key = match row.get(0) {
                Some(CypherValue::String(s)) => s.clone(),
                _ => continue,
            };
            let value = match row.get(1) {
                Some(CypherValue::String(s)) => s.clone(),
                _ => continue,
            };
            let kb_name = key.strip_prefix("kb_config:").unwrap_or(&key);

            // Une base du schéma garde la config du schéma.
            if self.config.knowledge_bases.contains_key(kb_name) {
                continue;
            }
            let kb_config: crate::config::KBConfig = serde_json::from_str(&value)
                .map_err(|e| CatalogError::SchemaError(
                    format!("deserialize kb config for '{kb_name}': {e}")
                ))?;

            self.config.knowledge_bases.insert(kb_name.to_string(), kb_config);
        }

        Ok(())
    }

    /// Load all persisted relations from `_catalog_meta`.
    /// Called at the end of `initialize()` to restore dynamically registered relations.
    fn load_relations(&mut self) -> Result<(), CatalogError> {
        let stmt = self.dialect.load_meta_by_prefix("prefix");
        let result = self.conn.execute_with_params(
            &stmt,
            &[QueryParam::new("prefix", CypherValue::String("relation:".into()))],
        ).map_err(|e| CatalogError::DbError(e.to_string()))?;

        let metadata = metadata::decode_rows(result).map_err(CatalogError::SchemaError)?;
        for (rel_name, rel_def) in metadata::relations(&metadata).map_err(CatalogError::SchemaError)? {
            self.config.relations.insert(rel_name, rel_def);
            self.publish_read_view();
        }

        Ok(())
    }

    // ── SearchTarget resolution ─────────────────────────────────────────

    /// Resolve a name (entité simple ou dérivée) into a [`SearchTarget`](search::SearchTarget).
    pub fn resolve_search_target(&self, name: &str) -> Result<search::SearchTarget, CatalogError> {
        self.forme().resolve_search_target(name)
    }

    // ── Simple Entity Ingestion ────────────────────────────────────────

    /// Ingest records into a simple entity (registered via `register_entity`).
    ///
    /// Builds and executes a dataflow graph:
    /// ```text
    /// InsertRecordNode("insert")
    ///     →|inserted:entities| ChunkRecordNode("chunk")
    ///         →|chunks| InsertRecordNode("chunk_insert")
    ///             →|inserted:entities| EmbedNode("embed")
    ///         →|chunk_links| LinkRecordNode("chunk_link")
    ///             ←|trigger| chunk_insert.done
    ///     →|done:trigger| FlushNode("flush_fts", tables=["{Entity}"])
    /// ```
    /// **Le filtre du chemin vectoriel** : `(WHERE, paramètres, MATCH)`.
    ///
    /// Le vecteur ne se pré-filtre pas par offsets comme le plein texte — le
    /// HNSW ne connaît pas nos identités. Il se filtre par du Cypher, sur
    /// l'entité **parente**, et le moteur choisit ensuite entre index et
    /// balayage selon la sélectivité.
    ///
    /// La clause de cellule est ajoutée ici, pas chez l'appelant : le HNSW
    /// est par table, donc l'isolation multi-locataire **vient de ce filtre**
    /// (doc 37 §3). L'oublier ne rend pas moins de résultats, il en rend
    /// d'autres locataires.
    ///
    /// Extrait de `search` pour que les nœuds de graphe l'appellent aussi.
    /// **Le filtre utilisateur seul**, compilé pour une table de chunks.
    ///
    /// La condition porte sur les champs du **parent** (`price`, `language`,
    /// `file_path`…), qui n'existent pas sur un chunk : elle vient donc avec la
    /// jointure qui rend `p` disponible, rendue par le dialecte.
    ///
    /// La cellule n'y est **pas** : elle reste un paramètre à part, pour qu'une
    /// frontière de locataire ne dépende jamais de la présence d'un filtre.
    /// C'est `compile_filter_for_vector` qui la recolle, et le chemin texte
    /// natif qui la passe de son côté.
    pub fn compile_filter_utilisateur(
        &self,
        entity: &str,
        condition: Option<&FilterCondition>,
    ) -> Result<(Option<String>, Vec<QueryParam>, Option<String>), CatalogError> {
        self.forme().compile_filter_utilisateur(entity, condition)
    }

    pub fn compile_filter_for_vector(
        &self,
        entity: &str,
        condition: Option<&FilterCondition>,
    ) -> Result<(Option<String>, Vec<QueryParam>, Option<String>), CatalogError> {
        self.compile_filter_for_vector_in(&self.scope.clone(), entity, condition)
    }

    /// [`compile_filter_for_vector`](Self::compile_filter_for_vector) dans la
    /// cellule de la requête (marche 1 bis, pas b), et non celle du catalogue.
    pub fn compile_filter_for_vector_in(
        &self,
        cell: &crate::scope::Scope,
        entity: &str,
        condition: Option<&FilterCondition>,
    ) -> Result<(Option<String>, Vec<QueryParam>, Option<String>), CatalogError> {
        self.forme().compile_filter_for_vector_in(cell, entity, condition)
    }

    /// **Le pré-filtre** : résoudre une condition de filtre en offsets
    /// lucivy, ce que `search_bm25_chunked` et le sparse appellent `allowed_ids`.
    ///
    /// Ce n'est pas un filtrage après coup : le jeu d'ids descend jusqu'aux
    /// résolveurs, la `doc_freq` est comptée sur le sous-ensemble et le `N`
    /// suit (`with_subset_docs` côté lucivy, depuis leur 3.0.4). Un document
    /// score donc comme si l'index ne contenait que ce qui est autorisé —
    /// c'est ce qui rend un domaine de travail juste et pas seulement
    /// esthétique.
    ///
    /// Extrait de `search` pour que le chemin par signal (les nœuds de
    /// graphe) puisse l'appeler aussi : il jetait les options en silence.
    pub fn resolve_filter_to_ids(
        &self,
        entity: &str,
        condition: &FilterCondition,
        target: &crate::search::SearchTarget,
    ) -> Result<Option<Vec<u64>>, CatalogError> {
        self.forme().resolve_filter_to_ids(entity, condition, target)
    }

    /// Les offsets des morceaux des lignes que le filtre admet (voir
    /// [`crate::read_view::Forme::resolve_filter_to_chunk_ids`]).
    pub fn resolve_filter_to_chunk_ids(
        &self,
        entity: &str,
        chunk_table: &str,
        condition: &FilterCondition,
        target: &crate::search::SearchTarget,
    ) -> Result<Option<Vec<u64>>, CatalogError> {
        self.forme().resolve_filter_to_chunk_ids(entity, chunk_table, condition, target)
    }

    /// Le court-circuit de l'inchangé
    /// ([doc 17](../../docs/25-aout-2026-18h58/17-relations-a-travers-les-lots.md) §6).
    ///
    /// Sépare le lot en `(à faire, déjà à jour)`. Un enregistrement est déjà
    /// à jour **si et seulement si** deux conditions tiennent :
    ///
    /// 1. sa ligne existe et **tous** ses champs y sont identiques — pas
    ///    seulement `_content_hash`, qui ne porte que sur les *champs de
    ///    contenu* : le champ de contenu de `File` est `path`, le texte vit
    ///    dans un champ utilisateur, et un enregistrement peut donc changer
    ///    sans que ce hash bouge ;
    /// 2. ses **artefacts dérivés existent** — au moins un chunk, et tous
    ///    embarqués si l'entité a un signal vectoriel. Un hash identique
    ///    prouve que le contenu est le même, pas que les chunks sont là :
    ///    après une annulation, ils ne le sont pas.
    ///
    /// Ces deux conditions sont, dans l'ordre, les deux échecs de la première
    /// tentative — celle qui gardait la garde dans `InsertRecordNode`, qui ne
    /// connaît ni la configuration de l'entité ni sa table de chunks.
    ///
    /// En cas de doute — requête qui échoue, entité participant à une base de
    /// connaissance — tout le lot repart au chemin complet : refaire coûte du
    /// temps, sauter à tort donne un index faux.
    /// Rend aussi **l'état d'avant** de chaque ligne relue, quand l'entité
    /// déclare une machine à états.
    ///
    /// C'est gratuit : la requête lit déjà tous les champs déclarés pour
    /// comparer. Payer une seconde lecture pour vérifier une transition
    /// serait payer deux fois la même chose — et la seconde mentirait, parce
    /// qu'elle verrait un état que les écritures en attente du même lot ont
    /// peut-être déjà changé.
    /// Rend aussi **combien de lignes du lot existaient déjà en base** :
    /// `Some(n)` quand la relecture a réussi, `None` quand on ne sait pas
    /// (entité inconnue, relecture impossible). `Some(0)`, c'est un lot de
    /// naissances : aucune clé ne peut heurter, le chemin de masse est permis.
    /// **Les morceaux d'une version de contenu, complets comme ceux d'une
    /// racine** (version de scope, 13 novembre 2026). Une racine routée par
    /// `searchIndex` vers un contenu partagé n'a pas de morceaux à elle : la
    /// complétude de l'inchangé ([`Self::split_unchanged`]) la jugeait complète
    /// même quand les morceaux de sa version avaient perdu leur arête ou leur
    /// texte (un groupe revenu à moitié d'une mort), et rien ne les refaisait.
    /// Les versions des racines du lot dont un morceau manque son arête ou son
    /// texte passent en dette de découpage (`_chunked_hash` nul), que
    /// [`Self::rattraper_le_decoupage`] solde : anciens morceaux retirés,
    /// redécoupage, liens. Une lecture qui échoue ne marque rien : la dette
    /// sera vue à la prochaine passe, jamais inventée.
    fn redecouper_les_versions_incompletes(
        &mut self,
        entity_name: &str,
        config: &crate::config::EntityConfig,
        racines: &[String],
    ) {
        let Some(index) = config.search_index.as_deref() else { return };
        let Some(cible) = self.entity_configs.get(index) else { return };
        let contenu = cible.derived.as_ref().is_some_and(|d| {
            d.from == entity_name && matches!(d.identity, crate::config::DerivedIdentity::Content { .. })
        });
        if !contenu || cible.chunked == Some(false) || racines.is_empty() {
            return;
        }
        let index = index.to_string();
        let lien_de_version = crate::schema::derived_rel_name(&index);
        let references = self.dialect.derived_references(&index, entity_name, &lien_de_version);
        let liste = CypherValue::List(racines.iter().cloned().map(CypherValue::String).collect());
        let Ok(res) = self.conn.execute_with_params(&references, &[QueryParam::new("uuids", liste)]) else { return };
        let versions: std::collections::BTreeSet<String> =
            res.rows.iter().filter_map(|l| l.get(1).and_then(|v| v.as_str()).map(str::to_string)).collect();
        if versions.is_empty() {
            return;
        }
        let morceaux = self.dialect.batch_select_chunks_with_parent_link(
            &format!("{index}_Chunk"),
            "uuid",
            &format!("{index}_CHUNKED_FROM"),
            &index,
            &["_parent_uuid"],
        );
        let items = CypherValue::List(
            versions
                .iter()
                .map(|v| CypherValue::Map(BTreeMap::from([("uuid".to_string(), CypherValue::String(v.clone()))])))
                .collect(),
        );
        let Ok(res) = self.conn.execute_with_params(&morceaux, &[QueryParam::new("items", items)]) else { return };
        // Par version : morceaux, reliés à elle, avec un texte.
        let mut compte: HashMap<String, (usize, usize, usize)> = HashMap::new();
        for l in &res.rows {
            let Some(version) = l.first().and_then(|v| v.as_str()) else { continue };
            let e = compte.entry(version.to_string()).or_insert((0, 0, 0));
            e.0 += 1;
            e.1 += usize::from(l.get(1).and_then(|v| v.as_str()) == Some(version));
            e.2 += usize::from(l.get(2).and_then(|v| v.as_bool()) == Some(true));
        }
        let incompletes: Vec<CypherValue> = compte
            .into_iter()
            .filter(|(_, (n, relies, textes))| *n > 0 && (relies < n || textes < n))
            .map(|(v, _)| CypherValue::String(v))
            .collect();
        if incompletes.is_empty() {
            return;
        }
        let n = incompletes.len();
        match self.conn.execute_with_params(
            &self.dialect.batch_set_null(&index, "_chunked_hash"),
            &[QueryParam::new("uuids", CypherValue::List(incompletes))],
        ) {
            Ok(_) => {
                self.peut_devoir_un_redecoupage = true;
                // Soldée tout de suite, comme la réingestion d'une racine
                // incomplète refait ses morceaux dans le même appel : la
                // consigne ne passe pas par une synchronisation.
                let table = HashSet::from([index.clone()]);
                if let Err(e) = self.rattraper_le_decoupage(Some(&table), n, true) {
                    self.emit_event(CatalogEvent::Warning {
                        context: "split_unchanged".into(),
                        message: format!("{index} : {n} version(s) à redécouper, rattrapage en échec ({e}) — la dette reste en base"),
                    });
                }
            }
            Err(e) => self.emit_event(CatalogEvent::Warning {
                context: "split_unchanged".into(),
                message: format!("{index} : {n} version(s) aux morceaux incomplets, dette non posée ({e})"),
            }),
        }
    }

    fn split_unchanged(
        &self,
        entity_name: &str,
        config: &crate::config::EntityConfig,
        records: Vec<EntityRecord>,
    ) -> (Vec<EntityRecord>, usize, PreviousState, Option<usize>) {
        const NULL: CypherValue = CypherValue::Null;

        let Some(entity_def) = self.config.entities.get(entity_name) else {
            self.emit_event(CatalogEvent::Warning {
                context: "split_unchanged".into(),
                message: format!("{entity_name} : entité absente de la configuration, court-circuit de l'inchangé sauté"),
            });
            Self::trace_previous_state(entity_name, "entité absente de la configuration");
            return (
                records,
                0,
                PreviousState::Unknown("entité absente de la configuration".into()),
                None,
            );
        };

        // Les colonnes comparées : les champs déclarés, le hash de contenu, et
        // les colonnes de cellule — la même clé dans une autre cellule est un
        // autre enregistrement.
        let mut columns: Vec<String> = entity_def.fields.keys().cloned().collect();
        columns.sort();
        columns.push("_content_hash".into());
        columns.extend(crate::scope::scope_columns().into_iter().map(|c| c.name));

        let uuid_of = |r: &EntityRecord| -> String {
            r.data.get("_uuid").and_then(|v| v.as_str()).unwrap_or("").to_string()
        };
        let items = || {
            CypherValue::List(
                records
                    .iter()
                    .map(|r| {
                        CypherValue::Map(BTreeMap::from([(
                            "uuid".to_string(),
                            CypherValue::String(uuid_of(r)),
                        )]))
                    })
                    .collect(),
            )
        };

        // Compté ici : la boucle du partage consomme `records` plus bas, et
        // ce chiffre est le premier que la trace demande.
        let uuids_non_vides = records.iter().filter(|r| !uuid_of(r).is_empty()).count();
        let lignes_demandees = records.len();

        // ── 1. La ligne stockée, champ pour champ ───────────────────────
        let mut select: Vec<&str> = vec!["_uuid"];
        select.extend(columns.iter().map(|c| c.as_str()));
        let cypher = self.dialect.batch_select(entity_name, "uuid", "_uuid", &select);
        // **Ce silence coûtait plus qu'une économie.** Ces trois sorties
        // rendaient « rien n'a changé, rien n'est relu » sans le dire : le
        // court-circuit de l'inchangé ne faisait plus rien, ce qui ne se voit
        // pas — son seul effet visible est du temps gagné. Depuis que l'état
        // d'avant sort d'ici, un silence fait passer une transition interdite.
        let result = match self
            .conn
            .execute_with_params(&cypher, &[QueryParam::new("items", items())])
        {
            Ok(r) => r,
            Err(e) => {
                self.emit_event(CatalogEvent::Warning {
                    context: "split_unchanged".into(),
                    message: format!(
                        "{entity_name} : relecture impossible ({e}), court-circuit de l'inchangé sauté et état d'avant inconnu"
                    ),
                });
                Self::trace_previous_state(entity_name, &format!("relecture impossible : {e}"));
                return (
                    records,
                    0,
                    PreviousState::Unknown(format!("relecture impossible : {e}")),
                    None,
                );
            }
        };
        let stored: HashMap<String, Vec<CypherValue>> = result
            .rows
            .iter()
            .filter_map(|row| match row.first() {
                Some(CypherValue::String(u)) if row.len() == columns.len() + 1 => {
                    Some((u.clone(), row[1..].to_vec()))
                }
                _ => None,
            })
            .collect();

        // Une relecture qui ne rend **aucune** ligne alors qu'on en demandait
        // n'est pas une erreur de requête : c'est soit des uuids vides, soit
        // une table qui ne contient pas ce qu'on croit. Les deux méritent
        // d'être dits, parce qu'aucun des deux ne lève.
        // Un lot de naissances (uuids présents, aucun en base) n'est muet que
        // s'il part effectivement par le chemin de masse : sans lui, rien ne
        // distingue des naissances d'une table qui ne contient pas ce qu'on croit.
        let naissances_par_copy = uuids_non_vides == lignes_demandees && self.naissances_par_copy_possibles();
        if stored.is_empty() && !records.is_empty() && !naissances_par_copy {
            self.emit_event(CatalogEvent::Warning {
                context: "split_unchanged".into(),
                message: format!(
                    "{entity_name} : {lignes_demandees} ligne(s) demandée(s) dont {uuids_non_vides} avec un uuid, \
                     0 relue — ni court-circuit de l'inchangé, ni état d'avant"
                ),
            });
            // Compté à part : celui-ci **passe**, parce que la relecture a
            // répondu et n'a rien rendu — des naissances prouvées. C'est le cas
            // qu'il ne faut surtout pas durcir avec les deux autres.
            Self::trace_previous_state(entity_name, "relu, zéro ligne — naissances prouvées");
        }

        // ── 2. Les artefacts dérivés ────────────────────────────────────
        let with_chunks = config.chunked != Some(false);
        let mut complete: std::collections::HashSet<String> = std::collections::HashSet::new();
        if with_chunks {
            let chunk_table = format!("{entity_name}_Chunk");
            // Le marqueur dense est celui du modèle courant : `_embed_hash` en
            // dur rendait tout chunk « incomplet » dès que le premier modèle
            // d'un index neuf était rangé en `suffixed`, et une seconde
            // ingestion identique réingérait tout (trouvé par
            // e2e_chemin_de_masse le 8 septembre 2026).
            //
            // **On ne demande que les marqueurs des signaux déclarés.** Les
            // réclamer tous rendait la requête *impossible* pour une entité
            // qui n'en veut aucun : la colonne dense n'existe pas sur sa table
            // de chunks, le moteur refuse (« Cannot find property
            // `_embed_hash__…` »), et cette fonction sortait par l'échec. Donc
            // **aucune entité en BM25 seul n'a jamais bénéficié du
            // court-circuit de l'inchangé** — elle réingérait tout, à chaque
            // fois, en silence, puisque le seul symptôme est du temps perdu
            // (trouvé le 18 septembre 2026 en cherchant pourquoi l'état
            // d'avant n'arrivait pas).
            let veut_dense = config.signals.vector();
            let veut_sparse = config.signals.sparse();
            let dense_marker = veut_dense
                .then(|| {
                    self.vector_storage(&chunk_table)
                        .map(|s| s.marker)
                        .unwrap_or_else(|_| "_embed_hash".to_string())
                })
                .unwrap_or_default();
            let mut colonnes: Vec<&str> = vec!["_parent_uuid"];
            if veut_dense {
                colonnes.push(dense_marker.as_str());
            }
            if veut_sparse {
                colonnes.push("_sparse_hash");
            }
            // Les positions suivent la liste, qui n'est plus fixe.
            let i_dense = veut_dense.then_some(1);
            let i_sparse = veut_sparse.then_some(if veut_dense { 2 } else { 1 });
            // **L'arête vers le parent compte aussi** (5 octobre 2026) : des
            // morceaux sans leur `{E}_CHUNKED_FROM` ne se retrouvent pas par
            // la recherche, et un parent dont les morceaux existaient sans
            // elle était jugé complet, donc sauté à chaque relance — rien ne
            // recréait l'arête (un groupe revenu à moitié d'une mort pendant
            // sa validation). La même requête, une jointure de plus.
            let i_lien = colonnes.len();
            let i_texte = i_lien + 1;
            let cypher = self.dialect.batch_select_chunks_with_parent_link(
                &chunk_table,
                "uuid",
                &format!("{entity_name}_CHUNKED_FROM"),
                entity_name,
                &colonnes,
            );
            // **Des chunks illisibles ne valent pas qu'on jette la ligne
            // parente.** Cette lecture ne sert qu'à une question : les
            // artefacts dérivés sont-ils complets ? Si elle échoue, la réponse
            // prudente est « non », et c'est exactement ce que donne un
            // `complete` vide : plus rien n'est court-circuité, tout est
            // réécrit. Rendre `(records, 0)` faisait la même chose côté
            // court-circuit **et** perdait au passage l'état d'avant, déjà lu
            // et parfaitement valide — ce qui laissait passer une transition
            // interdite. Le 18 septembre 2026 : c'est ce qui a fait échouer la
            // garde d'ingestion, et le défaut dormait avant elle.
            let result = match self
                .conn
                .execute_with_params(&cypher, &[QueryParam::new("items", items())])
            {
                Ok(r) => Some(r),
                Err(e) => {
                    self.emit_event(CatalogEvent::Warning {
                        context: "split_unchanged".into(),
                        message: format!(
                            "{entity_name} : chunks illisibles ({e}), rien n'est court-circuité"
                        ),
                    });
                    None
                }
            };
            let Some(result) = result else {
                // `complete` reste vide : aucune ligne ne sera sautée.
                // **Celui-là reste `Relu`** : `stored` vient d'une relecture
                // qui a réussi ; ce sont les *chunks* qui sont illisibles. La
                // garde de cycle de vie tient. À ne pas confondre avec les deux
                // sorties `Inconnu` ci-dessus, ce que le voisinage des messages
                // invite à faire.
                return (
                    records,
                    0,
                    PreviousState::Read(Self::previous_states_de(config, &columns, &stored)),
                    Some(stored.len()),
                );
            };
            // Par parent : combien de chunks, combien embarqués **en dense**,
            // combien **en sparse**, combien reliés à lui par leur arête,
            // combien **ont un texte**. Un morceau sans texte n'est ni
            // cherchable ni embarqué : son parent n'est pas complet, et une
            // réingestion le redécoupe au lieu de le sauter en silence (le
            // 11 octobre 2026, 20 % des morceaux d'un index de code avaient
            // perdu leur texte et l'inchangé les gardait tels quels).
            //
            // Les deux se comptent séparément depuis le schéma v3. Avant, un
            // seul `_embed_hash` répondait pour les deux signaux : une entité
            // dont les chunks avaient un vecteur dense mais pas de vecteur
            // sparse était déclarée complète, et le court-circuit de l'inchangé
            // la sautait — définitivement.
            let mut tally: HashMap<String, (usize, usize, usize, usize, usize)> = HashMap::new();
            for row in &result.rows {
                let Some(parent) = row.first().and_then(|v| v.as_str()) else { continue };
                let pose = |i: usize| {
                    row.get(i).and_then(|v| v.as_str()).is_some_and(|h| !h.is_empty())
                };
                let e = tally.entry(parent.to_string()).or_insert((0, 0, 0, 0, 0));
                e.0 += 1;
                e.1 += i_dense.map_or(0, |i| usize::from(pose(i)));
                e.2 += i_sparse.map_or(0, |i| usize::from(pose(i)));
                e.3 += usize::from(row.get(i_lien).and_then(|v| v.as_str()) == Some(parent));
                e.4 += usize::from(row.get(i_texte).and_then(|v| v.as_bool()) == Some(true));
            }
            complete = tally
                .into_iter()
                .filter(|(_, (chunks, dense, sparse, relies, textes))| {
                    *chunks > 0
                        && (!veut_dense || dense == chunks)
                        && (!veut_sparse || sparse == chunks)
                        && relies == chunks
                        && textes == chunks
                })
                .map(|(uuid, _)| uuid)
                .collect();
        }

        // ── 3. Le partage ───────────────────────────────────────────────
        let mut todo = Vec::with_capacity(records.len());
        let mut skipped = 0usize;
        for rec in records {
            let uuid = uuid_of(&rec);
            let identical = stored.get(&uuid).is_some_and(|values| {
                columns.iter().zip(values).all(|(col, was)| {
                    let now = rec.data.get(col).unwrap_or(&NULL);
                    match (now.as_str(), was.as_str()) {
                        (Some(a), Some(b)) => a == b,
                        _ => now == was,
                    }
                })
            });
            if identical && (!with_chunks || complete.contains(&uuid)) {
                skipped += 1;
            } else {
                todo.push(rec);
            }
        }
        // ── 4. L'état d'avant, pour la machine à états ──────────────────
        //
        // `stored` porte les valeurs dans l'ordre de `columns` ; le champ
        // d'état en est un. On ne le sort que si une machine est déclarée —
        // sinon c'est une table vide qu'on promènerait pour rien.
        (
            todo,
            skipped,
            PreviousState::Read(Self::previous_states_de(config, &columns, &stored)),
            Some(stored.len()),
        )
    }

    /// **L'état d'avant, pour la machine à états.**
    ///
    /// `stored` porte les valeurs dans l'ordre de `columns` ; le champ d'état
    /// en est un. Sorti seulement si une machine est déclarée — sinon c'est une
    /// table vide qu'on promènerait pour rien.
    ///
    /// Fonction libre parce qu'elle sert à **deux** sorties de
    /// `split_unchanged` : la normale, et celle où les chunks sont illisibles.
    /// La seconde a coûté une soirée le 18 septembre 2026 — elle jetait un
    /// état d'avant parfaitement lu.
    fn previous_states_de(
        config: &crate::config::EntityConfig,
        columns: &[String],
        stored: &HashMap<String, Vec<CypherValue>>,
    ) -> HashMap<String, String> {
        config
            .lifecycle
            .as_ref()
            .and_then(|lc| columns.iter().position(|c| *c == lc.field))
            .map(|at| {
                stored
                    .iter()
                    .filter_map(|(uuid, values)| {
                        values.get(at).and_then(|v| v.as_str()).map(|s| (uuid.clone(), s.to_string()))
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// **La machine à états, appliquée avant l'écriture.**
    ///
    /// `previous_states` donne l'état d'avant des lignes qui existent déjà ;
    /// une ligne absente de cette table est une **naissance**.
    ///
    /// Trois issues par ligne, et une seule refuse :
    ///
    /// - le champ d'état est absent → on pose `initial`. C'est ce qui rend ce
    ///   mot effectif : jusqu'ici il ne décrivait rien que le code applique.
    /// - il n'y a pas d'état d'avant → l'état écrit doit être **déclaré**,
    ///   rien de plus. Une naissance n'est pas un passage, et exiger `initial`
    ///   interdirait d'importer un lot de tickets déjà fermés sans les rouvrir
    ///   un par un. La faute de frappe reste attrapée.
    /// - il y a un état d'avant et il diffère → ce doit être une transition
    ///   **déclarée**, sinon la ligne est écartée.
    ///
    /// Une ligne refusée ne fait pas tomber le lot : elle sort, elle compte, et
    /// sa cause est nommée — comme les refus des nœuds de record. Et la cause
    /// **dit ce qui aurait été permis**, sinon l'appelant doit aller relire la
    /// déclaration pour comprendre un mur.
    /// Dire les trois chemins quand on les compte.
    ///
    /// Posé pour la mesure que l'orchestration a exigée avant la fusion :
    /// transformer un silence en panne demande de savoir à quelle fréquence le
    /// silence se produit. `RAG3WEAVER_TRACE_ETAT_DAVANT=1` et la batterie le
    /// dit ; sans la variable, rien ne s'imprime.
    fn trace_previous_state(entity_name: &str, cas: &str) {
        if std::env::var("RAG3WEAVER_TRACE_ETAT_DAVANT").is_ok() {
            eprintln!("[etat-davant] {entity_name} : {cas}");
        }
    }

    fn apply_lifecycle(
        entity_name: &str,
        config: &crate::config::EntityConfig,
        records: Vec<EntityRecord>,
        avant: &PreviousState,
    ) -> (Vec<EntityRecord>, Vec<String>) {
        let Some(lc) = config.lifecycle.as_ref() else {
            return (records, Vec::new());
        };
        let mut kept = Vec::with_capacity(records.len());
        let mut refused = Vec::new();

        for mut rec in records {
            let uuid = rec.data.get("_uuid").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let written = rec.data.get(&lc.field).and_then(|v| v.as_str()).map(str::to_string);
            let Some(to) = written else {
                // Rien de dit : l'état initial s'applique.
                rec.data.insert(lc.field.clone(), CypherValue::String(lc.initial.clone()));
                kept.push(rec);
                continue;
            };
            // **Un état écrit sur une ligne dont on ignore l'état d'avant ne
            // se vérifie pas.** On ne le présume donc plus naissance : le refus
            // dit pourquoi on ne sait pas, et quoi faire — c'est la relecture
            // qui a échoué, pas l'écriture, donc rejouer le lot a un sens.
            let from = match avant {
                PreviousState::Read(carte) => carte.get(&uuid).map(String::as_str),
                PreviousState::Unknown(raison) => {
                    refused.push(format!(
                        "{entity_name} '{uuid}' : état d'avant inconnu ({raison}) — la \
                         transition vers '{to}' ne peut pas être vérifiée, et une garde qui \
                         ne sait pas dit non. Rejouer le lot : c'est la relecture qui a \
                         échoué, pas l'écriture."
                    ));
                    continue;
                }
            };
            match Self::lifecycle_verdict(entity_name, lc, &uuid, &to, from) {
                LifecycleVerdict::Same | LifecycleVerdict::Allowed => kept.push(rec),
                LifecycleVerdict::Refused(cause) => refused.push(cause),
            }
        }
        (kept, refused)
    }

    /// **La règle d'une ligne**, écrite une seule fois et rendue **en donnée** :
    /// l'ingestion écarte un refus, un lot refuse tout, une fin de
    /// synchronisation le rapporte. Une naissance doit prendre un état
    /// déclaré ; un état qui change doit suivre une transition déclarée. Le
    /// refus dit ce qui aurait été permis.
    pub(crate) fn lifecycle_verdict(
        entity_name: &str,
        lc: &crate::config::Lifecycle,
        uuid: &str,
        to: &str,
        from: Option<&str>,
    ) -> LifecycleVerdict {
        match from {
            None => {
                if lc.states().contains(&to) {
                    LifecycleVerdict::Allowed
                } else {
                    LifecycleVerdict::Refused(format!(
                        "{entity_name} '{uuid}' : état '{to}' non déclaré (déclarés : {})",
                        lc.states().join(", ")
                    ))
                }
            }
            Some(from) if from == to => LifecycleVerdict::Same,
            Some(from) => {
                if lc.allows(from, to).is_some() {
                    return LifecycleVerdict::Allowed;
                }
                let allowed: Vec<String> = lc
                    .next_from(from)
                    .iter()
                    .map(|t| format!("{} → {}", t.name, t.to))
                    .collect();
                let allowed = if allowed.is_empty() {
                    format!("'{from}' est un état terminal")
                } else {
                    format!("depuis '{from}' : {}", allowed.join(", "))
                };
                LifecycleVerdict::Refused(format!(
                    "{entity_name} '{uuid}' : transition '{from}' → '{to}' non déclarée ({allowed})"
                ))
            }
        }
    }

    /// **Les refus de la machine à états pour un lot, sans rien écrire.** Pour
    /// un écrivain qui veut tout ou rien (`EntityBatchNode`) : relit l'état
    /// d'avant des lignes du lot et applique la même règle que l'ingestion, qui
    /// la réapplique de toute façon en écrivant. Une entité sans `lifecycle` ne
    /// refuse rien.
    pub fn lifecycle_refusals(
        &self,
        entity_name: &str,
        records: &[BTreeMap<String, CypherValue>],
    ) -> Result<Vec<String>, CatalogError> {
        let config = self
            .entity_configs()
            .get(entity_name)
            .ok_or_else(|| CatalogError::UnknownEntity(entity_name.to_string()))?;
        let Some(lc) = config.lifecycle.as_ref() else {
            return Ok(Vec::new());
        };
        let uuids = records
            .iter()
            .map(|r| self.entity_uuid(entity_name, r))
            .collect::<Result<Vec<_>, _>>()?;
        let previous: HashMap<String, String> = self
            .get_many(entity_name, &uuids)?
            .into_iter()
            .filter_map(|row| {
                let uuid = row.get("_uuid")?.as_str()?.to_string();
                let state = row.get(&lc.field)?.as_str()?.to_string();
                Some((uuid, state))
            })
            .collect();
        Ok(records
            .iter()
            .zip(&uuids)
            .filter_map(|(record, uuid)| {
                let to = record.get(&lc.field)?.as_str()?;
                match Self::lifecycle_verdict(entity_name, lc, uuid, to, previous.get(uuid).map(String::as_str)) {
                    LifecycleVerdict::Refused(cause) => Some(cause),
                    LifecycleVerdict::Same | LifecycleVerdict::Allowed => None,
                }
            })
            .collect())
    }

    /// **The identities that come twice in a batch** (30 November 2026): each with the positions of its records, its
    /// declared identity (`hashsafe`) said when there is one. An ingestion of records refuses them by default
    /// ([`crate::dataflow::ingest_node`]), never merged in silence.
    pub fn duplicate_identities(&self, entity_name: &str, records: &[BTreeMap<String, CypherValue>]) -> Result<Vec<DuplicateIdentity>, CatalogError> {
        let entity_def = self.config.entities.get(entity_name).ok_or_else(|| CatalogError::UnknownEntity(entity_name.to_string()))?;
        let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
        for (i, data) in records.iter().enumerate() {
            let uuid = Self::uuid_for_in(&self.cellule_de(data), entity_name, entity_def, data);
            match groups.iter_mut().find(|(u, _)| *u == uuid) {
                Some((_, at)) => at.push(i),
                None => groups.push((uuid, vec![i])),
            }
        }
        Ok(groups
            .into_iter()
            .filter(|(_, at)| at.len() > 1)
            .map(|(uuid, positions)| {
                let identity = match &entity_def.hashsafe {
                    Some(fields) => fields
                        .iter()
                        .map(|f| format!("{f}={}", records[positions[0]].get(f).map(identity_text).unwrap_or_default()))
                        .collect::<Vec<_>>()
                        .join(", "),
                    None => format!("_uuid={uuid}"),
                };
                DuplicateIdentity { identity, positions }
            })
            .collect())
    }

    /// **The values outside a closed vocabulary in a batch** (30 November 2026): for each field that declares its
    /// `values`, each value or list element it does not name, with the positions of its records. An absent value is
    /// not outside. An ingestion of records refuses them by default ([`crate::dataflow::ingest_node`]); an entity
    /// without a declared configuration has no vocabulary.
    pub fn values_outside_vocabulary(&self, entity_name: &str, records: &[BTreeMap<String, CypherValue>]) -> Result<Vec<OutsideValue>, CatalogError> {
        if !self.config.entities.contains_key(entity_name) {
            return Err(CatalogError::UnknownEntity(entity_name.to_string()));
        }
        let Some(config) = self.entity_config(entity_name) else { return Ok(Vec::new()) };
        let mut fields: Vec<(&String, &Vec<String>)> = config.fields.iter().filter_map(|(k, f)| f.values.as_ref().map(|v| (k, v))).collect();
        fields.sort_by_key(|(k, _)| k.as_str());
        let mut out: Vec<OutsideValue> = Vec::new();
        for (field, vocabulary) in fields {
            for (i, record) in records.iter().enumerate() {
                let written: Vec<&str> = match record.get(field.as_str()) {
                    Some(CypherValue::String(s)) => vec![s.as_str()],
                    Some(CypherValue::List(items)) => items.iter().filter_map(|v| if let CypherValue::String(s) = v { Some(s.as_str()) } else { None }).collect(),
                    _ => Vec::new(),
                };
                for value in written.into_iter().filter(|v| !vocabulary.iter().any(|w| w == v)) {
                    match out.iter_mut().find(|o| o.field == *field && o.value == value) {
                        Some(o) if o.positions.last() == Some(&i) => {}
                        Some(o) => o.positions.push(i),
                        None => {
                            let mut said = vocabulary.clone();
                            said.sort();
                            out.push(OutsideValue { field: field.clone(), value: value.to_string(), vocabulary: said, positions: vec![i] });
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    /// Le verbe de lot, **complet** : quand il rend, tout est prêt, étage GPU
    /// compris. C'est son contrat depuis toujours et il ne bouge pas.
    pub fn ingest_entities(
        &mut self,
        entity_name: &str,
        records: Vec<BTreeMap<String, CypherValue>>,
    ) -> Result<FlushResult, CatalogError> {
        self.ingest_entities_jusqu_a(
            entity_name,
            records,
            crate::disponibilite::Disponibilites::TOUT,
        )
    }

    /// **Le même verbe, qui rend moins — et qui le dit.**
    ///
    /// Pour l'écrivain que Lucie décrit le 6 septembre 2026 : celui qui ingère
    /// « tout plein tout le temps, un par un », et qu'il faut chaperonner. Poser
    /// la ligne et l'indexer en plein texte est bon marché à l'unité ;
    /// l'embarquement, lui, est **moins cher à calculer en groupe** — c'est une
    /// passe GPU sur un tenseur, cent textes d'un coup ne coûtent pas cent fois
    /// un texte. La mesure du 6 septembre le dit sans ambiguïté : 99,1 % du
    /// temps d'une ingestion est dans le découpage et l'embarquement.
    ///
    /// Sans `dense` ni `sparse` dans `exige`, l'étage GPU est sauté et la dette
    /// part dans la base — chunks au marqueur vide. Rien n'est gardé en
    /// mémoire, donc rien n'est perdu si le processus meurt, et
    /// [`Catalog::embarquer_le_retard`] la soldera : périodiquement pour un
    /// tick, ou tout de suite si quelqu'un exige le signal.
    ///
    /// **Ce n'est pas une entorse au contrat, c'est le contrat qui se nomme.**
    /// Le `FlushResult` rendu porte `rendu_pret` : l'appelant sait ce qu'il a,
    /// au lieu de croire qu'il a tout. Un verbe qui rend moins sans le dire
    /// serait le mensonge qu'on a passé la nuit à enlever.
    pub fn ingest_entities_jusqu_a(
        &mut self,
        entity_name: &str,
        records: Vec<BTreeMap<String, CypherValue>>,
        exige: crate::disponibilite::Disponibilites,
    ) -> Result<FlushResult, CatalogError> {
        self.check_initialized()?;
        self.verifier_ecriture_de_version(entity_name)?;
        // **Un lot écrit dans une autre cellule que celle du catalogue**
        // (marche 1 bis) : ses lignes portent déjà leur cellule, posée par le
        // nœud de l'appel. Il s'écrit dans cette cellule, ses index plein texte
        // et creux compris, sous le verrou que `&mut self` tient.
        let lire = |data: &BTreeMap<String, CypherValue>| -> Option<crate::scope::Scope> {
            let champ = |c: &str| data.get(c).and_then(|v| v.as_str()).map(str::to_string);
            Some(crate::scope::Scope::new(champ(crate::scope::ORG_COLUMN)?, champ(crate::scope::PROJECT_COLUMN)?))
        };
        let mut cellules: Vec<crate::scope::Scope> = Vec::new();
        for r in &records {
            if let Some(c) = lire(r) {
                if !cellules.contains(&c) {
                    cellules.push(c);
                }
            }
        }
        match cellules.as_slice() {
            [] => {}
            [seule] if *seule == self.scope => {}
            [seule] => {
                let seule = seule.clone();
                seule.validate().map_err(CatalogError::SchemaError)?;
                self.ensure_scope_nodes_for(&seule)?;
                self.multi_cell = true;
                // Une fois basculé, le lot est dans sa cellule : cet appel passe
                // la garde ci-dessus sans y revenir. Le corps reste ici, et le
                // graphe d'appels garde sa profondeur (`e2e_impact` le mesure).
                return self.dans_la_cellule(&seule, |c| c.ingest_entities_jusqu_a(entity_name, records, exige));
            }
            plusieurs => {
                return Err(CatalogError::SchemaError(format!(
                    "un lot de « {entity_name} » porte {} cellules : un lot ne s'écrit que dans une cellule",
                    plusieurs.len()
                )))
            }
        }
        let avec_embarquement = self.peut_embarquer(exige.dense() || exige.sparse());
        let t_appel = std::time::Instant::now();
        let t = std::time::Instant::now();
        self.check_initialized()?;
        self.check_ecriture("ingest_entities")?;
        if avec_embarquement {
            self.check_embedding_model()?;
        }

        let entity_config = self.entity_configs.get(entity_name)
            .ok_or_else(|| CatalogError::UnknownEntity(entity_name.to_string()))?
            .clone();

        if records.is_empty() {
            return Ok(FlushResult::default());
        }

        // Refuse the whole batch before writing or computing identities; never rescale money.
        for record in &records {
            self.validate_money_record(entity_name, record)?;
        }

        // Le graphe direct écrit la source avant de lancer ses dérivations.
        // Le même L3 doit donc commencer ici, pas seulement au second drain.
        // Ticket : docs/arbre-principal/tickets/2026-11-11-deux-occurrences-identiques-reembarquent-le-meme-contenu.md
        if !self.in_transaction {
            let tables = self.fermeture(entity_name, true);
            let partage = tables.iter().any(|name| self.entity_configs.get(name).and_then(|c| c.derived.as_ref())
                .is_some_and(|d| matches!(d.identity, crate::config::DerivedIdentity::Content { .. })));
            if partage {
                return self.ecrire_un_lot_atomique(Some(&tables), |catalog| catalog.ingest_entities_jusqu_a(entity_name, records, exige));
            }
        }

        // Même contrat que `drain()` : sans handle ouvert, l'indexation FTS est
        // sautée en silence. `ingest_entities` a son propre graphe, il faut donc
        // l'ouvrir ici aussi.
        crate::ingest_profile::add("entités · gardes", t);
        let t = std::time::Instant::now();
        self.open_fts_handles_for(&[entity_name.to_string()]);
        crate::ingest_profile::add("entités · ouvrir les index plein texte", t);
        let t = std::time::Instant::now();

        // Ensure chunker is cached for this entity's config
        let chunker_key = ChunkerConfig::from(&entity_config.chunking);
        if !self.chunker_cache.contains_key(&chunker_key) {
            let chunker = Chunker::try_new(chunker_key.clone()).map_err(CatalogError::EmbeddingModelUnavailable)?;
            self.chunker_cache.insert(chunker_key, chunker);
        }

        // Build entity records with UUIDs and content hashes
        let entity_def = self.config.entities.get(entity_name)
            .ok_or_else(|| CatalogError::UnknownEntity(entity_name.to_string()))?
            .clone();

        let mut entity_records: Vec<EntityRecord> = Vec::with_capacity(records.len());
        // Toutes les lignes du lot, inchangées comprises : la marque à
        // l'écriture les vise toutes (une réécriture identique dit aussi que
        // la source a la ligne).
        let mut uuids_du_lot: Vec<String> = Vec::with_capacity(records.len());
        for mut data in records {
            // Generate deterministic UUID from hashsafe fields or all content fields
            let uuid = Self::uuid_for_in(&self.cellule_de(&data), entity_name, &entity_def, &data);
            uuids_du_lot.push(uuid.clone());
            data.insert("_uuid".into(), CypherValue::String(uuid.clone()));

            // Content hash from content fields
            let content_fields = entity_config.content_fields();
            let content_text: String = content_fields.iter()
                .filter_map(|f| data.get(*f).and_then(|v| v.as_str()))
                .collect::<Vec<_>>()
                .join("\n\n");
            data.insert("_content_hash".into(), CypherValue::String(content_hash(&content_text)));
            self.scope.stamp(&mut data);

            let (entity_ref, resolver) = EntityRef::new(entity_name);
            entity_records.push(EntityRecord {
                entity_name: entity_name.to_string(),
                data,
                entity_ref,
                resolver: Some(resolver),
                vectors: None,
            });
        }

        // **Une écriture dans la cellule de sa requête** (marche 1 bis, pas a) :
        // un nœud a pu poser une autre cellule que celle du catalogue sur ses
        // lignes. La base devient alors à plusieurs cellules, avec leurs nœuds.
        self.reconnaitre_les_cellules_ecrites(&entity_records)?;
        // **Une identité ne vit que dans une cellule** : une base à plusieurs
        // cellules vérifie, avant d'écrire, qu'aucune ligne du lot n'existe
        // déjà dans une autre cellule. Une base à une seule cellule (presque
        // toutes) ne paie rien.
        if self.multi_cell {
            self.refuser_une_identite_d_une_autre_cellule(entity_name, &entity_records)?;
        }

        // **Une première indexation en cours** : seules les naissances partent,
        // avec leur marque de session ; ce que cette indexation a déjà écrit
        // ne repart pas (`begin_fresh_ingest`).
        let fraiche = self.fresh_ingest_covers(entity_name);
        if fraiche {
            let f = self.fresh_ingest.as_mut().expect("couverte");
            let ecrits = f.written.get_mut(entity_name).expect("couverte");
            entity_records.retain(|r| {
                r.data.get("_uuid").and_then(|v| v.as_str()).is_some_and(|u| ecrits.insert(u.to_string()))
            });
            if let Some(mark) = f.marks.get(entity_name) {
                for r in &mut entity_records {
                    r.data.insert("_snapshot".into(), CypherValue::String(mark.clone()));
                }
            }
        }
        let record_count = entity_records.len();

        // **Première ingestion : le chemin de masse.** La table est vide,
        // donc rien n'est à comparer, aucune clé ne peut heurter, et le
        // moteur sait charger un fichier d'un bloc : les lignes partent par
        // COPY, l'embarquement précède l'insertion des chunks pour que le
        // vecteur se pose avec la ligne. Au moindre doute (table non vide,
        // moteur sans COPY, entité d'une base de connaissances), le chemin
        // de toujours. Mesuré le 6 septembre 2026 sur le cœur C++ de rag3db.
        crate::ingest_profile::add("entités · construire les enregistrements (uuid, hash)", t);
        let t = std::time::Instant::now();
        let premiere_ingestion = fraiche || self.premiere_ingestion_possible(entity_name, &entity_config);
        crate::ingest_profile::add("entités · la table est-elle vide ? (COUNT)", t);
        let t = std::time::Instant::now();
        let profil = std::env::var("RAG3WEAVER_INGEST_PROFILE").is_ok();
        if premiere_ingestion && profil {
            eprintln!("[ingest-profile] {entity_name} : première ingestion, {record_count} lignes par le chemin de masse");
        }

        // Le court-circuit de l'inchangé : ce qui est déjà en base, identique
        // et complet, ne redescend pas dans le graphe (doc 17 §6). Le compte
        // rendu ne bouge pas — ces enregistrements *sont* ingérés, ils
        // l'étaient déjà. Sur une table vide, il n'y a rien à relire.
        let (entity_records, unchanged, avant, deja_en_base) = if premiere_ingestion {
            // Table vide : rien à relire, donc aucun état d'avant. Toutes les
            // lignes sont des naissances, et c'est la règle des naissances qui
            // s'applique — pas l'absence de règle. Il n'y a pas de transition à
            // vérifier, mais il y a toujours un état à **écrire**.
            // `Relu(vide)` et non `Inconnu` : la table a été interrogée et
            // elle est vide. Ce sont des naissances **prouvées**.
            (entity_records, 0, PreviousState::Read(HashMap::new()), Some(0))
        } else {
            let racines: Vec<String> = entity_records
                .iter()
                .filter_map(|r| r.data.get("_uuid").and_then(|v| v.as_str()).map(str::to_string))
                .collect();
            let separees = self.split_unchanged(entity_name, &entity_config, entity_records);
            self.redecouper_les_versions_incompletes(entity_name, &entity_config, &racines);
            separees
        };
        crate::ingest_profile::add("entités · relire ce qui est en base (inchangés)", t);
        let t = std::time::Instant::now();

        // **Un lot de naissances : le chemin de masse aussi.** La table n'est
        // pas vide, mais aucune ligne de ce lot n'y est : la relecture vient de
        // le dire. Rien à comparer, aucune clé ne peut heurter — c'est le cas de
        // la première ingestion, lot après lot (les outils `ingest_*` plafonnent
        // à 512 lignes par appel : sans ça, seul le premier lot prenait COPY).
        // Si le moteur refuse malgré tout un COPY (clé orpheline d'un chunk,
        // p. ex.), le groupe repasse par le MERGE avec un avertissement.
        let lot_de_naissances = !premiere_ingestion
            && deja_en_base == Some(0)
            && self.naissances_par_copy_possibles();
        if lot_de_naissances && profil {
            eprintln!("[ingest-profile] {entity_name} : lot de naissances, {record_count} lignes par le chemin de masse");
        }
        // Une table repliée sur MERGE dans cette transaction ne repasse pas
        // par COPY avant sa validation (voir `merge_in_transaction`).
        let chemin_de_masse = (premiere_ingestion || lot_de_naissances) && !self.merge_in_transaction.contains(entity_name);

        // **La machine à états, avant toute écriture.** Ici plutôt que dans un
        // nœud : sur le chemin de masse les lignes partent en CSV, et une
        // valeur écrite par COPY n'est plus rattrapable. Une ligne refusée sort
        // du lot, les autres passent.
        let (mut entity_records, refus) =
            Self::apply_lifecycle(entity_name, &entity_config, entity_records, &avant);
        if !refus.is_empty() && profil {
            eprintln!("[ingest-profile] {entity_name} : {} ligne(s) refusée(s) par la machine à états", refus.len());
        }
        let uuids_ingeres: Vec<String> = entity_records
            .iter()
            .filter_map(|r| r.data.get("_uuid").and_then(|v| v.as_str()).map(|s| s.to_string()))
            .collect();
        // **La marque de découpe voyage avec la ligne** sur une première
        // ingestion : `_chunked_hash = _content_hash` dans le CSV du parent,
        // au lieu d'un SET par parent après les chunks (825 ms sur 18 140
        // scopes). Le contrat « la marque ne dit vrai qu'une fois les chunks
        // posés » tient quand même : si ce graphe meurt entre les deux, la
        // table n'est plus vide, l'ingestion suivante relit la ligne et son
        // absence de chunks (`split_unchanged`), et la redécoupe.
        if chemin_de_masse {
            for rec in &mut entity_records {
                if let Some(hash) = rec.data.get("_content_hash").cloned() {
                    rec.data.insert("_chunked_hash".into(), hash);
                }
            }
        }
        if entity_records.is_empty() {
            if !fraiche {
                self.marquer_les_ecritures(entity_name, &uuids_du_lot)?;
            }
            self.flush_blob_store("ingest")?;
            // Un lot entièrement refusé ne doit pas se lire comme un lot
            // entièrement inchangé : c'est la différence entre « rien à
            // faire » et « rien n'a été fait ».
            return Ok(FlushResult {
                processed: record_count - refus.len(),
                unchanged: record_count - refus.len(),
                failed: refus.len(),
                warnings: refus,
                ..Default::default()
            });
        }
        if unchanged > 0 && profil {
            eprintln!("[ingest-profile] {entity_name} : {unchanged}/{record_count} inchangés, travail dérivé sauté");
        }

        // **Le retour depuis la mise de côté** (`keepFor`), décidé avant le
        // graphe : une ligne reparue avec le contenu qu'elle avait au retrait
        // s'écrit par le chemin de toujours, et ses chunks retrouvent leurs
        // vecteurs denses au lieu d'être réembarqués (`EmbedNode`, service
        // `known_vectors`). Le découpage, lui, se refait : il est déterministe
        // et bon marché.
        let pairs: Vec<(String, String)> = entity_records
            .iter()
            .filter_map(|r| {
                Some((
                    r.data.get("_uuid")?.as_str()?.to_string(),
                    r.data.get("_content_hash")?.as_str()?.to_string(),
                ))
            })
            .collect();
        crate::ingest_profile::add("entités · cycle de vie et tri du lot", t);
        let t = std::time::Instant::now();
        let aside_return = self.take_from_aside(entity_name, &pairs)?;
        crate::ingest_profile::add("entités · reprendre la mise de côté", t);
        let t = std::time::Instant::now();

        // Build dataflow graph
        let mut graph = DataflowGraph::new();
        let signals = entity_config.signals;
        let mode_insert = if chemin_de_masse { InsertMode::Copy } else { InsertMode::Upsert };

        // 1. Insert entities
        graph.add_node(Box::new(InsertRecordNode::new("insert").with_mode(mode_insert))).unwrap();
        graph.set_initial_input("insert", "entities",
            PortValue::new(BatchPayload::new(PortType::Entities, entity_records)));

        // 2. Chunk entities (uses entity_configs service)
        graph.add_node(Box::new(ChunkRecordNode::new("chunk"))).unwrap();
        graph.connect("insert", "inserted", "chunk", "entities").unwrap();

        // 3. Insert chunks. Sur une première ingestion avec embarquement,
        // l'embarquement passe **avant** : les chunks arrivent à l'insertion
        // avec leurs vecteurs et leurs marqueurs, et se posent en une fois.
        graph.add_node(Box::new(InsertRecordNode::new("chunk_insert").with_mode(mode_insert))).unwrap();
        if chemin_de_masse && avec_embarquement {
            graph.add_node(Box::new(EmbedNode::new("embed", signals, 32).with_mode(EmbedMode::Enrich))).unwrap();
            graph.connect("chunk", "chunks", "embed", "entities").unwrap();
            graph.connect("embed", "embedded", "chunk_insert", "entities").unwrap();
        } else {
            graph.connect("chunk", "chunks", "chunk_insert", "entities").unwrap();
        }

        // 4. Link chunks → parent (CHUNKED_FROM)
        graph.add_node(Box::new(LinkRecordNode::new("chunk_link"))).unwrap();
        graph.connect("chunk", "chunk_links", "chunk_link", "relations").unwrap();
        graph.connect("chunk_insert", "done", "chunk_link", "trigger").unwrap();

        // 4 bis. Le marqueur de découpage, **après** les liens : `_chunked_hash`
        // dit que les chunks de ce contenu existent, il ne le dit qu'une fois
        // que c'est vrai. Sur une première ingestion, il est déjà dans la ligne.
        if !chemin_de_masse {
            graph.add_node(Box::new(MarquerDecoupeNode::new("marquer_decoupe"))).unwrap();
            graph.connect("chunk", "parents", "marquer_decoupe", "entities").unwrap();
            graph.connect("chunk_link", "done", "marquer_decoupe", "trigger").unwrap();
        }

        // 5. Embed chunks — après leur insertion, sur le chemin de toujours.
        // Une feuille : le flush FTS se déclenche depuis l'insertion, pas
        // depuis l'embarquement. L'omettre ne déséquilibre donc rien, et les
        // chunks restent posés et indexés en plein texte.
        if avec_embarquement && !chemin_de_masse {
            graph.add_node(Box::new(EmbedNode::new("embed", signals, 32))).unwrap();
            graph.connect("chunk_insert", "inserted", "embed", "entities").unwrap();
            graph.connect("chunk_link", "done", "embed", "trigger").unwrap();
        } else if !avec_embarquement && self.embedder.is_some() && signals.vector() {
            self.peut_devoir_un_embarquement = true;
        }

        // 6. Flush FTS on entity table
        graph.add_node(Box::new(FlushNode::new("flush_fts", vec![entity_name.to_string()]))).unwrap();
        graph.connect("insert", "done", "flush_fts", "trigger").unwrap();

        crate::ingest_profile::add("entités · monter le graphe", t);
        let t = std::time::Instant::now();
        // Build services
        let mut services = ServiceRegistry::new();
        let canal = self.enregistrer_les_services_d_ingestion(&mut services);
        crate::ingest_profile::add("entités · enregistrer les services (méta, clones de config)", t);
        let t = std::time::Instant::now();
        services.register("chunker_cache", Arc::new(std::mem::take(&mut self.chunker_cache)));
        if !aside_return.known.by_chunk.is_empty() {
            services.register(aside::SERVICE_KNOWN_VECTORS, Arc::new(aside_return.known.clone()));
        }

        // Execute
        let node_count = graph.nodes.len();
        let runtime = DataflowRuntime::with_services(node_count + 20, services);

        // `RAG3WEAVER_INGEST_PROFILE=1` : la durée de chaque nœud du pipeline
        // d'ingestion, sur la sortie d'erreur. « L'ingestion est lente » sans
        // ventilation n'a pas de suite possible — et la ventilation existe
        // déjà, le runtime la publie.
        // Sous la variable, ou pendant un `ingest_profile::record` sur ce fil
        // (la ligne [montre] d'un fichier réindexé, qui veut « nœud embed »).
        let profile = crate::ingest_profile::enabled() || crate::ingest_profile::recording();
        let mut rx = profile.then(|| runtime.subscribe());
        // Un second abonné, avec son propre curseur : le bloc de profilage
        // ci-dessous n'existe que sous variable d'environnement, et les
        // avertissements des nœuds ne peuvent pas dépendre de ça.
        let mut ecoute = runtime.subscribe();

        let graph_def = graph.to_definition();
        let execution_id = crate::dataflow::checkpoint::execution_id("ingest", &graph_def.hash());

        let mode = entity_config.checkpoint.unwrap_or(self.config.checkpoint_mode);
        crate::ingest_profile::add("entités · runtime, définition et empreinte du graphe", t);
        let t = std::time::Instant::now();
        let result = match (self.checkpoint_store_for_execution(), mode) {
            (Some(store), crate::config::CheckpointMode::Full | crate::config::CheckpointMode::Operations) => runtime
                .execute_with_checkpoint_mode(&mut graph, store.as_ref(), &execution_id, mode),
            _ => runtime.execute(&mut graph),
        };
        // Ce que le graphe d'ingestion a posé est annoncé par « ingested »,
        // plus bas : son journal ne doit pas ressortir en « created ». À
        // l'échec, il dit ce que les nœuds terminés ont posé quand même.
        let journal_de_l_ingestion = self.journal_des_ecritures.prendre();
        // Le total de l'exécution ; les nœuds eux-mêmes sont ajoutés plus bas.
        // La différence est ce que le runtime fait autour d'eux — les points
        // de reprise, surtout.
        crate::ingest_profile::add("entités · exécuter le graphe (nœuds + points de reprise)", t);

        if let Some(rx) = rx.as_mut() {
            let mut by_node: Vec<(String, u64)> = Vec::new();
            while let Ok(event) = rx.try_recv() {
                if let crate::dataflow::DataflowEvent::NodeCompleted { node, duration_ms, metrics, .. } = event {
                    let extra: Vec<String> = metrics
                        .iter()
                        .map(|(k, v)| format!("{k}={v}"))
                        .collect();
                    by_node.push((format!("{node} {}", extra.join(" ")), duration_ms));
                }
            }
            by_node.sort_by(|a, b| b.1.cmp(&a.1));
            for (node, ms) in &by_node {
                let name = node.split(' ').next().unwrap_or(node);
                crate::ingest_profile::add_duration(crate::ingest_profile::node_stage(name), std::time::Duration::from_millis(*ms));
            }
            if crate::ingest_profile::enabled() {
                for (node, ms) in by_node {
                    eprintln!("[ingest-profile] {ms:>6} ms  {node}");
                }
            }
        }

        let mut kb_failed = 0usize;
        match result {
            Ok(_output) => {
                // Les entités dérivées de celle-ci, ou qui la rassemblent : à
                // rendre, dans un drain borné à sa fermeture.
                let t = std::time::Instant::now();
                let mut derivations = self.derivations_pour_racine(entity_name, &uuids_ingeres);
                derivations.extend(self.derivations_pour_voisine(entity_name, &uuids_ingeres));
                if !derivations.is_empty() && self.defer_derivations {
                    // **Held back** (decision C): the debt goes to the base now, the rendering after the relations.
                    self.marquer_la_dette_des_derivations(&derivations);
                    self.deferred_derivations.extend(derivations);
                } else if !derivations.is_empty() {
                    self.mettre_en_file_les_derivations_avec_dette(derivations);
                    kb_failed += self
                        .drainer(avec_embarquement, Self::decoupage_pour(exige), Some((entity_name, true)))
                        .failed;
                }

                // The KB aggregation runs as a second drain, and its result used
                // to be discarded while this returned `failed: 0` unconditionally.
                // A cross-entity KB failing to aggregate was therefore invisible
                // to the caller — Ok(..) with a clean count, and only a line on
                // stderr to show for it.
                // Frontière de durabilité : sans ce flush, les fichiers d'index
                // commités par ce graphe restaient dans le tampon jusqu'au
                // prochain drain — ou au Drop.
                crate::ingest_profile::add("entités · dérivations", t);
                let t = std::time::Instant::now();
                self.flush_blob_store("ingest")?;
                crate::ingest_profile::add("entités · pousser les blobs d'index en base", t);
                self.signaler_les_troncatures("ingest_entities");
                // Les copies lues sont vidées une fois l'écriture faite.
                let t = std::time::Instant::now();
                self.clear_aside(entity_name, &aside_return.consumed)?;
                crate::ingest_profile::add("entités · vider la mise de côté", t);
                let t = std::time::Instant::now();
                if !fraiche {
                    self.marquer_les_ecritures(entity_name, &uuids_du_lot)?;
                }
                crate::ingest_profile::add("entités · marquer les écritures de la session (relit le lot)", t);
                crate::ingest_profile::add("entités · TOTAL des appels", t_appel);
                // **Dire ce qui a changé**, et seulement au succès : une
                // ingestion qui échoue n'a rien changé, et l'annoncer ferait
                // relire des mémoires pour rien.
                //
                // `uuids_ingeres` et non `uuids_du_lot` : le second porte tout
                // le lot, parce qu'une ligne inchangée a quand même été **vue**
                // par la session ; le premier ne porte que ce qui est descendu
                // dans le graphe, les refus de la machine à états retirés. Vu
                // n'est pas changé.
                if !uuids_ingeres.is_empty() {
                    self.publier(CatalogEvent::entites_changees(entity_name, uuids_ingeres.clone(), "ingested"));
                }
                // Les lignes refusées par la machine à états ne sont jamais
                // descendues dans le graphe : elles sortent du compte des
                // traitées et entrent dans celui des échecs, avec leur cause.
                let mut warnings = ramasser_les_avertissements(&mut ecoute);
                self.relever_les_replis(&warnings);
                if self.in_transaction {
                    let replie = |table: &str| {
                        warnings.iter().any(|w| {
                            w.contains(crate::dataflow::record_nodes::REPLI_EN_MASSE) && w.contains(&format!("« {table} »"))
                        })
                    };
                    if !chemin_de_masse || replie(entity_name) || replie(&format!("{entity_name}_Chunk")) {
                        self.merge_in_transaction.insert(entity_name.to_string());
                    }
                }
                warnings.extend(refus.iter().cloned());
                let mut res = FlushResult {
                    processed: record_count - refus.len(),
                    failed: kb_failed + refus.len(),
                    unchanged,
                    warnings,
                    rendu_pret: Some(if avec_embarquement {
                        crate::disponibilite::Disponibilites::TOUT
                    } else {
                        crate::disponibilite::Disponibilites::RECHERCHE_TEXTE
                    }),
                    restored: aside_return.restored,
                    ..Default::default()
                };
                res.absorber_les_echecs(&Self::relever_les_echecs(&canal));
                Ok(res)
            }
            Err(e) => {
                // **Un graphe tombé a pu écrire** : rien ne défait les nœuds
                // terminés (le point de reprise les garde pour la reprise). Ce
                // qu'ils ont posé s'annonce — retenu sous une transaction, que
                // son rollback jette (ticket « des écritures ne passent pas par
                // le journal », 19 octobre 2026).
                for (entite, uuids) in journal_de_l_ingestion.posees {
                    if self.entity_configs.contains_key(&entite) && !uuids.is_empty() {
                        self.publier(CatalogEvent::entites_changees(&entite, uuids.into_iter().collect(), "ingested"));
                    }
                }
                Err(CatalogError::DbError(format!("ingest_entities failed: {e}")))
            }
        }
    }

    // ── La lecture seule ────────────────────────────────────────────────

    /// **Un catalogue qui lit, et ne peut rien d'autre.**
    ///
    /// C'est la pièce qui manquait à `crate::acces` : un lecteur savait
    /// choisir son chemin vers la base — direct, ou par le démon — et rien ne
    /// construisait un catalogue dessus. Celui-ci se monte sur n'importe
    /// quelle connexion (`Rag3dbConnection::read_only`, `DaemonConnection`,
    /// PostgreSQL), et son `initialize` **ne pose rien** : pas de DDL, pas de
    /// migration, pas de magasin de checkpoints, pas de marque. Il charge ce
    /// qu'un écrivain a persisté — entités, relations, bases de connaissances
    /// — et lit les index depuis le magasin de blobs sans jamais les réécrire.
    ///
    /// Une base au schéma en retard est **refusée**, pas migrée : migrer est
    /// un acte d'écrivain. Un verbe d'écriture rend
    /// [`CatalogError::LectureSeule`] avec le nom du verbe.
    ///
    /// Ce qu'un lecteur exige d'être prêt s'applique comme partout, avec une
    /// borne dite : il ne peut pas solder une dette d'embarquement, il la
    /// signale.
    pub fn ouvrir_en_lecture(
        conn: Box<dyn DbConnection>,
        embedder: Box<dyn Embedder>,
        config: CatalogConfig,
    ) -> Self {
        let mut c = Self::new(conn, embedder, config);
        c.lecture_seule = true;
        c
    }

    /// Ce catalogue est-il ouvert en lecture seule ?
    pub fn en_lecture_seule(&self) -> bool {
        self.lecture_seule
    }

    /// Refuse un verbe d'écriture sur un catalogue en lecture — en le nommant.
    fn check_ecriture(&self, verbe: &str) -> Result<(), CatalogError> {
        self.check_reopen()?;
        if self.lecture_seule {
            return Err(CatalogError::LectureSeule(verbe.to_string()));
        }
        self.promettre_le_plein_texte()
    }

    /// **Promettre une génération** avant d'écrire des lignes, en mode
    /// fichiers : une fois par génération (levée à la synchronisation
    /// suivante, `flush_blob_store`).
    fn promettre_le_plein_texte(&self) -> Result<(), CatalogError> {
        use std::sync::atomic::Ordering;
        if !matches!(self.fts_storage, crate::fts_handle::FtsStorage::Files { .. })
            || self.fts_promise.swap(true, Ordering::SeqCst)
        {
            return Ok(());
        }
        // Une promesse d'un mort ne s'écrase pas sans être notée.
        let avant = self.read_meta_key(FTS_PROMISE)?.unwrap_or_default();
        if !avant.is_empty() && promise_token(&avant) != self.fts_promise_token {
            self.fts_promise_orphan.store(true, Ordering::SeqCst);
        }
        // Pendant une synchronisation par paquet en transaction, les lignes du plein texte et sa marque de génération se
        // valident ensemble ; ce qui s'écrit entre deux paquets n'a pas de plein texte. La promesse le dit (`|tx`), et
        // une reprise ne la prend pas pour des lignes en avance (lucivy 4.4, (A)).
        let promesse = if self.in_transaction || self.packet_sync { format!("{}{PROMISE_IN_TRANSACTION}", self.fts_promise_token) } else { self.fts_promise_token.clone() };
        self.persist_meta_key(FTS_PROMISE, &promesse)
    }

    /// **Une promesse orpheline** (posée par un processus mort avant de la
    /// tenir) : toutes les entités au plein texte sont marquées à rebâtir,
    /// durablement, puis la promesse est levée. Un écrivain seulement.
    fn reprendre_une_promesse(&mut self) -> Result<(), CatalogError> {
        if self.lecture_seule {
            return Ok(());
        }
        let promesse = self.read_meta_key(FTS_PROMISE)?.unwrap_or_default();
        let orpheline = self.fts_promise_orphan.swap(false, std::sync::atomic::Ordering::SeqCst)
            || (!promesse.is_empty() && promise_token(&promesse) != self.fts_promise_token);
        if !orpheline {
            return Ok(());
        }
        // **Une promesse faite sous la transaction d'un paquet** (lucivy 4.4, décision (A) du 21 novembre 2026) : elle a
        // été validée avec ses lignes et avec la marque de génération du plein texte. Des lignes validées ont donc leur
        // plein texte à une génération que la base nomme ; un dossier en avance revient à elle à l'ouverture (la garde
        // de génération), et la garde des comptes rattrape un document manquant. Rien à rebâtir pour elle.
        if promesse.ends_with(PROMISE_IN_TRANSACTION) {
            eprintln!("[rag3weaver] plein texte : une promesse d'un paquet en transaction, validée avec ses lignes — levée sans rebâti");
            self.persist_meta_key(FTS_PROMISE, "")?;
            return Ok(());
        }
        let entites: Vec<String> = self
            .entity_configs
            .keys()
            .filter(|e| self.resolve_search_target(e).is_ok_and(|t| t.default_signals.bm25()))
            .cloned()
            .collect();
        eprintln!(
            "[rag3weaver] plein texte : une génération promise n'a pas été tenue (arrêt entre les lignes et le plein texte ; promesse « {promesse} ») — {} entités à rebâtir",
            entites.len()
        );
        let refs: Vec<&str> = entites.iter().map(String::as_str).collect();
        // La marque d'abord, durable : si elle échoue, la promesse reste, et
        // la prochaine ouverture la reprend. On ne l'efface qu'une fois les
        // rebâtis dus posés.
        if let Err(e) = self.mark_fts_pending(&refs) {
            self.fts_promise_orphan.store(true, std::sync::atomic::Ordering::SeqCst);
            return Err(e);
        }
        if promise_token(&promesse) != self.fts_promise_token {
            self.persist_meta_key(FTS_PROMISE, "")?;
        }
        Ok(())
    }

    /// `initialize` d'un catalogue en lecture : tout ce qui **lit**, rien de
    /// ce qui écrit. Les numéros renvoient aux étapes de [`Catalog::initialize`].
    fn initialiser_en_lecture(&mut self) -> Result<(), CatalogError> {
        // 1. Le schéma déclaré doit être valide — c'est de la logique, pas
        //    une écriture.
        let validation = validate_schema(&self.config);
        if !validation.valid {
            return Err(CatalogError::ValidationFailed(validation.errors.join("; ")));
        }

        // Une base en retard de schéma n'est pas à nous à migrer.
        {
            use crate::scope::{SCHEMA_VERSION, SCHEMA_VERSION_KEY};
            let lue = self.read_meta_key(SCHEMA_VERSION_KEY)?;
            if lue.as_deref() != Some(SCHEMA_VERSION) {
                return Err(CatalogError::SchemaError(format!(
                    "base au schéma {} alors que cette bibliothèque attend le schéma \
                     v{SCHEMA_VERSION} : à migrer par un écrivain, un lecteur ne pose rien",
                    lue.map(|v| format!("v{v}")).unwrap_or_else(|| "sans version".to_string())
                )));
            }
        }

        self.warm_chunker_cache();

        // 8. Le magasin de blobs, **sans sa table** : elle existe, un écrivain
        //    l'a posée. Ce qu'on y lirait d'un tampon jamais vidé n'existe
        //    pas : un lecteur ne commite aucun index.
        if self.blob_store.is_none() && self.dialect.speaks_cypher() {
            let store = match self.sync_conn.clone() {
                Some(sc) => CypherBlobStore::from_sync_connection(sc),
                None => CypherBlobStore::from_sync_connection(self.conn.clone()),
            };
            self.blob_store = Some(Arc::new(store.read_only()));
        }

        // 10. Ce que l'écrivain a persisté : entités, relations, bases.
        self.load_entity_configs()?;
        self.load_relations()?;
        self.load_kb_configs()?;
        self.traduire_les_kb(false)?;

        // 9. Les index sparse, ouverts depuis les blobs.
        let mut tables_sparse: Vec<String> = Vec::new();
        for (nom, cfg) in &self.entity_configs {
            if cfg.has_simple_pipeline() && cfg.signals.sparse() && cfg.chunked != Some(false) {
                tables_sparse.push(format!("{nom}_Chunk"));
            }
        }
        for table in tables_sparse {
            self.ensure_sparse_handle(&table);
        }

        // 10 bis. Plusieurs cellules ? On le lit, on ne pose rien.
        self.multi_cell = self.multi_cell || self.count_scope_nodes().unwrap_or(1) > 1;

        // 11. Le moteur de recherche.
        if self.search_backend.is_none() {
            self.search_backend = Some(Arc::new(crate::rag3db_search_backend::Rag3dbSearchBackend::new(self.conn.clone())));
            self.search_backend_par_defaut = true;
        }
        self.signaler_les_options_inertes();
        self.initialized = true;
        Ok(())
    }

    // ── Les verbes unitaires ────────────────────────────────────────────

    /// **Déclare le régime d'écriture** — au tick (défaut) ou par lot. Voir
    /// [`RegimeEcriture`]. Se déclare, ne se devine pas.
    pub fn regime_d_ecriture(&mut self, regime: crate::disponibilite::RegimeEcriture) {
        self.regime_d_ecriture = regime;
    }

    /// La même déclaration, à la construction : `Catalog::new(…).avec_regime(…)`.
    pub fn avec_regime(mut self, regime: crate::disponibilite::RegimeEcriture) -> Self {
        self.regime_d_ecriture = regime;
        self
    }

    /// Ce que ce catalogue rend prêt sur un verbe unitaire sans consigne.
    pub fn exigence_d_ecriture_par_defaut(&self) -> crate::disponibilite::Disponibilites {
        self.regime_d_ecriture.exigence_par_defaut()
    }

    /// **Tient l'exigence d'un verbe unitaire** après sa mise en file : rien,
    /// la donnée, ou le dérivé jusqu'au GPU — sur la **fermeture d'écrivain**
    /// de `graine`, c'est-à-dire ce que cette écriture a causé et rien de ce
    /// qu'un autre a laissé.
    ///
    /// Une mise à jour ou une suppression dans cette fermeture emmène le
    /// graphe sans GPU même au niveau donnée : ses conséquences sur les
    /// chunks n'ont pas encore de place en base (réconciliation, C5).
    pub(crate) fn tenir_l_exigence_d_ecriture(
        &mut self,
        graine: &str,
        exige: crate::disponibilite::Disponibilites,
    ) -> FlushResult {
        use crate::disponibilite::Disponibilites as D;
        if exige.est_vide() {
            return FlushResult { rendu_pret: Some(D::AUCUNE), ..Default::default() };
        }
        if exige.exige_un_derive() {
            return self.drainer(
                exige.dense() || exige.sparse(),
                Self::decoupage_pour(exige),
                Some((graine, true)),
            );
        }
        let tables = self.fermeture(graine, true);
        if self.pending.a_des_mises_a_jour_dans(&tables) {
            // La donnée, **sans redécouper** : les champs sont posés, les
            // chunks restent en dette en base (C5). Le graphe est encore
            // nécessaire pour la mise à jour elle-même et la suppression.
            self.drainer(false, false, Some((graine, true)))
        } else {
            self.poser_la_donnee_de(graine, true)
        }
    }

    /// Les avertissements d'un verbe qui ne rend pas de `FlushResult` partent
    /// sur le bus du catalogue — là où tout ce qu'il dit de lui-même va.
    fn dire_les_avertissements(&self, contexte: &str, res: &FlushResult) {
        for a in &res.warnings {
            self.emit_event(CatalogEvent::Warning {
                context: contexte.to_string(),
                message: a.clone(),
            });
        }
    }

    /// **Crée une entité, et pose sa donnée avant de rendre** — sous le régime
    /// au tick, qui est le défaut. Le `EntityRef` rendu est résolu :
    /// `uuid()` répond tout de suite. Ce qui reste en file est le dérivé
    /// (l'agrégat de sa base de connaissances), et `has_pending` le dit.
    ///
    /// Sous le régime par lot, ou par [`Catalog::create_jusqu_a`] avec
    /// `AUCUNE`, l'entité est seulement mise en file — c'est le lot déclaré,
    /// pour qui empile puis draine. **Dix mille `create` au tick paient dix
    /// mille graphes** : qui ingère en masse le dit, par `ingest_entities` ou
    /// par le lot ; le défaut protège l'achat d'un client, pas l'importateur
    /// qui ne se nomme pas.
    ///
    /// L'identité de la ligne est celle de l'entité — sa clé déclarée
    /// (`hashsafe`), sinon son contenu — la même règle qu'`ingest_entities`.
    pub fn create(
        &mut self,
        entity_name: &str,
        data: BTreeMap<String, CypherValue>,
    ) -> Result<EntityRef, CatalogError> {
        let exige = self.exigence_d_ecriture_par_defaut();
        let (r, res) = self.create_jusqu_a(entity_name, data, exige)?;
        self.dire_les_avertissements("create", &res);
        Ok(r)
    }

    /// Le même verbe, en disant **ce qui doit être prêt** quand il rend :
    /// `AUCUNE` met en file, `DONNEE` pose la ligne, `TOUT` va jusqu'au GPU.
    /// Le `FlushResult` rendu porte `rendu_pret` et les avertissements.
    pub fn create_jusqu_a(
        &mut self,
        entity_name: &str,
        data: BTreeMap<String, CypherValue>,
        exige: crate::disponibilite::Disponibilites,
    ) -> Result<(EntityRef, FlushResult), CatalogError> {
        let r = self.mettre_en_file_la_creation(entity_name, data)?;
        let res = self.tenir_l_exigence_d_ecriture(entity_name, exige);
        Ok((r, res))
    }

    // ─── Les dérivations ─────────────────────────────────────────────────

    /// **Les dérivées dont cette entité est la racine** : une dérivation par
    /// uuid et par entité dérivée.
    fn derivations_pour_racine(&self, entity: &str, uuids: &[String]) -> Vec<crate::records::Derivation> {
        let mut out = Vec::new();
        for (nom, cfg) in &self.entity_configs {
            if cfg.derived.as_ref().is_some_and(|d| d.from == entity) {
                out.extend(uuids.iter().map(|u| crate::records::Derivation { entity: nom.clone(), root_uuid: u.clone() }));
            }
        }
        out
    }

    /// **Les dérivées qui rassemblent cette entité comme voisine** : la
    /// racine se retrouve par la relation de la règle, en base — donc après
    /// que les liens sont posés. Une erreur de lecture vaut « rien » : la
    /// dérivée sera en retard, pas fausse.
    fn derivations_pour_voisine(&self, entity: &str, uuids: &[String]) -> Vec<crate::records::Derivation> {
        use crate::config::GatherDirection;
        use crate::search_strategy::ExpansionDirection;
        let mut out = Vec::new();
        if uuids.is_empty() {
            return out;
        }
        for (nom, cfg) in &self.entity_configs {
            let Some(derivee) = cfg.derived.as_ref() else { continue };
            for regle in &derivee.gather {
                let Some(rel) = self.config.relations.get(&regle.relation) else { continue };
                // La racine est de l'autre côté de la relation que la voisine.
                let (voisine, vers_la_racine) = match regle.direction {
                    GatherDirection::Out => (&rel.to, ExpansionDirection::Incoming),
                    GatherDirection::In => (&rel.from, ExpansionDirection::Outgoing),
                };
                if voisine != entity {
                    continue;
                }
                let Ok(racines) = crate::dataflow::search_nodes::fetch_related_in(self.dialect.as_ref(), self.conn.as_ref(), uuids, &regle.relation, vers_la_racine, usize::MAX) else {
                    continue;
                };
                for enfants in racines.values() {
                    for r in enfants {
                        out.push(crate::records::Derivation { entity: nom.clone(), root_uuid: r.uuid.clone() });
                    }
                }
            }
        }
        out
    }

    /// **Les dérivées qu'un lien touche** : si la relation est une règle
    /// `gather` d'une dérivée, le bout racine du lien est à re-rendre. Rien à
    /// lire en base : le lien dit lui-même où est la racine.
    fn derivations_pour_lien(&self, rel_name: &str, from_uuid: Option<&str>, to_uuid: Option<&str>) -> Vec<crate::records::Derivation> {
        use crate::config::GatherDirection;
        let mut out = Vec::new();
        for (nom, cfg) in &self.entity_configs {
            let Some(derivee) = cfg.derived.as_ref() else { continue };
            for regle in derivee.gather.iter().filter(|r| r.relation == rel_name) {
                let racine = match regle.direction {
                    GatherDirection::Out => from_uuid,
                    GatherDirection::In => to_uuid,
                };
                if let Some(r) = racine {
                    out.push(crate::records::Derivation { entity: nom.clone(), root_uuid: r.to_string() });
                }
            }
        }
        out
    }

    /// Mettre des dérivations en file, sans doublon, et déclarer la dette.
    pub(crate) fn mettre_en_file_les_derivations(&mut self, derivations: Vec<crate::records::Derivation>) {
        if derivations.is_empty() {
            return;
        }
        let mut vues: HashSet<(String, String)> = self.pending.derivations.iter().map(|d| (d.entity.clone(), d.root_uuid.clone())).collect();
        let mut entites: HashSet<String> = HashSet::new();
        for d in derivations {
            if vues.insert((d.entity.clone(), d.root_uuid.clone())) {
                entites.insert(d.entity.clone());
                self.pending.derivations.push(d);
                self.drain_counters.total_queued += 1;
            }
        }
        for e in entites {
            self.devoir(&e, crate::disponibilite::Disponibilites::TOUT);
        }
    }

    /// **Mettre en file des dérivations et poser leur dette en base** :
    /// `_render_hash = ''` sur les lignes dérivées qui existent déjà pour ces
    /// racines. Si le processus meurt avant le drain, `rendre_le_retard`
    /// retrouve la dette dans la base ; sinon le rendu la solde. Pour une
    /// racine qui naît (`create`), il n'y a rien à marquer : sa ligne
    /// dérivée n'existe pas encore, et `rendre_le_retard` sait retrouver
    /// une racine posée sans dérivée.
    fn mettre_en_file_les_derivations_avec_dette(&mut self, derivations: Vec<crate::records::Derivation>) {
        if derivations.is_empty() {
            return;
        }
        self.marquer_la_dette_des_derivations(&derivations);
        self.mettre_en_file_les_derivations(derivations);
    }

    /// The debt of `derivations`, put in the base (`_render_hash` emptied, or the references marked pending in a
    /// transaction), without queueing them: their rendering is owed, whoever drains them later.
    fn marquer_la_dette_des_derivations(&mut self, derivations: &[crate::records::Derivation]) {
        let mut par_entite: BTreeMap<String, Vec<CypherValue>> = BTreeMap::new();
        for d in derivations {
            par_entite.entry(d.entity.clone()).or_default().push(CypherValue::String(d.root_uuid.clone()));
        }
        for (entite, uuids) in par_entite {
            let derived = self.entity_configs.get(&entite).and_then(|c| c.derived.as_ref());
            let requete = if let Some(d) = derived.filter(|d| matches!(d.identity, crate::config::DerivedIdentity::Content { .. })) {
                // Avant L3, seules des écritures en file existent : aucune dette
                // persistante n'est née. Son rollback doit garder l'état validé.
                if !self.in_transaction { continue; }
                self.dialect.mark_derived_references_pending(&entite, &d.from, &crate::schema::derived_rel_name(&entite))
            } else { self.dialect.marquer_derivees_a_rendre(&entite) };
            if let Err(e) = self.conn.execute_with_params(&requete, &[QueryParam::new("uuids", CypherValue::List(uuids))]) {
                // La dette reste en mémoire ; seule sa trace en base manque.
                self.emit_event(CatalogEvent::Warning {
                    context: "derivations".to_string(),
                    message: format!("la dette de rendu de « {entite} » n'a pas pu être posée en base : {e}"),
                });
            }
        }
        self.peut_devoir_un_rendu = true;
    }

    /// **La passe de rattrapage du rendu** (pas B du repli des KB) : les
    /// lignes dérivées en dette (`_render_hash` vide) et les racines posées
    /// sans ligne dérivée sont re-rendues, par le graphe de toujours, bornées
    /// par entité dérivée, sur `tables` ou toutes. Rien n'est gardé en
    /// mémoire : deux requêtes retrouvent la dette.
    ///
    /// C'est le pendant de [`Catalog::rattraper_le_decoupage`] pour les
    /// dérivées. Avec `embarquer`, l'étage GPU suit ; sans, les chunks neufs
    /// partent en dette d'embarquement. Rend le nombre de racines re-rendues.
    pub fn rendre_le_retard(
        &mut self,
        tables: Option<&HashSet<String>>,
        limite: usize,
        embarquer: bool,
    ) -> Result<usize, CatalogError> {
        let embarquer = self.peut_embarquer(embarquer);
        let retenue = |nom: &str| tables.is_none_or(|t| t.contains(nom));
        let mut derivees: Vec<(String, String)> = self
            .entity_configs
            .iter()
            .filter_map(|(nom, cfg)| cfg.derived.as_ref().map(|d| (nom.clone(), d.from.clone())))
            .filter(|(nom, _)| retenue(nom))
            .collect();
        derivees.sort();

        let mut total = 0usize;
        for (entite, racine) in derivees {
            let mut uuids: Vec<String> = Vec::new();
            let content = self.entity_configs.get(&entite).and_then(|c| c.derived.as_ref()).is_some_and(|d| matches!(d.identity, crate::config::DerivedIdentity::Content { .. }));
            let lire = |moi: &Self, requete: String| -> Result<Vec<String>, CatalogError> {
                let result = if content {
                    moi.conn.execute_with_params(&requete, &[
                        QueryParam::new("render_org", CypherValue::String(moi.scope.org.clone())),
                        QueryParam::new("render_project", CypherValue::String(moi.scope.project.clone())),
                    ])
                } else {
                    moi.conn.execute(&requete)
                };
                let res = result.map_err(|e| CatalogError::DbError(format!(
                    "lecture de la dette de rendu sur « {entite} » : {e}"
                )))?;
                Ok(res.rows.iter().filter_map(|l| l.first().and_then(|v| v.as_str()).map(str::to_string)).collect())
            };
            let rel = crate::schema::derived_rel_name(&entite);
            if content {
                uuids.extend(lire(self, self.dialect.pending_derived_references(&entite, &racine, &rel, limite))?);
                uuids.extend(lire(self, self.dialect.missing_derived_references(&entite, &racine, &rel, limite))?);
            } else {
                uuids.extend(lire(self, self.dialect.select_derivees_a_rendre(&entite, limite))?);
                uuids.extend(lire(self, self.dialect.select_racines_sans_derivee(&racine, &entite, &rel, limite))?);
            }
            uuids.sort();
            uuids.dedup();
            if uuids.is_empty() {
                continue;
            }
            let nombre = uuids.len();
            let derivations: Vec<crate::records::Derivation> = uuids
                .into_iter()
                .map(|u| crate::records::Derivation { entity: entite.clone(), root_uuid: u })
                .collect();
            self.mettre_en_file_les_derivations(derivations);
            let res = self.drainer(embarquer, true, Some((&entite, false)));
            if res.failed > 0 {
                self.emit_event(CatalogEvent::Warning {
                    context: "rattrapage_rendu".to_string(),
                    message: format!("re-rendu de « {entite} » : {} racine(s) en échec — {:?}", res.failed, res.warnings),
                });
            }
            total += nombre;
        }
        if total < limite && !self.multi_cell {
            self.peut_devoir_un_rendu = false;
        }
        Ok(total)
    }

    fn verifier_ecriture_de_reference(&self, relation: &str) -> Result<(), CatalogError> {
        if let Some(entity) = relation.strip_suffix("_DERIVED_FROM") {
            self.verifier_ecriture_de_version(entity)?;
        }
        Ok(())
    }

    fn verifier_ecriture_de_version(&self, entity: &str) -> Result<(), CatalogError> {
        if self.entity_configs.get(entity).and_then(|c| c.derived.as_ref())
            .is_some_and(|d| matches!(d.identity, crate::config::DerivedIdentity::Content { .. })) {
            return Err(CatalogError::SchemaError(format!("{entity} : version de contenu immuable ; modifier sa racine")));
        }
        Ok(())
    }

    fn mettre_en_file_la_creation(
        &mut self,
        entity_name: &str,
        data: BTreeMap<String, CypherValue>,
    ) -> Result<EntityRef, CatalogError> {
        self.check_initialized()?;
        self.verifier_ecriture_de_version(entity_name)?;
        self.check_ecriture("create")?;
        let entity_def = self.check_entity(entity_name)?.clone();
        self.validate_money_record(entity_name, &data)?;

        // **L'identité est une propriété de l'entité, pas du verbe.** La même
        // règle que `ingest_entities` : la clé déclarée (`hashsafe`) si elle
        // existe, sinon le contenu. Deux verbes, une identité — une ligne
        // posée par `create` puis réingérée par lot est la même ligne.
        //
        // Jusqu'au 6 septembre 2026, sans clé déclarée, `create` prenait la
        // clé de corrélation du ref comme `_uuid` : blake3 d'un compteur qui
        // repart de zéro à chaque processus. Deux runs se donnaient donc les
        // **mêmes** `_uuid` dans le même ordre, et le second écrasait le
        // premier. Ce qui n'a pas de clé déclarée et doit rester distinct à
        // contenu égal — un achat sans numéro — déclare une clé ; le moteur
        // ne peut pas la deviner, et il ne l'invente plus.
        let uuid = Self::uuid_for_in(&self.cellule_de(&data), entity_name, &entity_def, &data);

        // Compute content hash
        let content_text = self.build_content_text(entity_name, &data);
        let hash = content_hash(&content_text);

        // Build full data with system columns
        let mut full_data = data.clone();
        full_data.insert("_uuid".to_string(), CypherValue::String(uuid.clone()));
        full_data.insert(
            "_content_hash".to_string(),
            CypherValue::String(hash),
        );
        self.scope.stamp(&mut full_data);

        // Create entity ref pair
        let (entity_ref, resolver) = EntityRef::new(entity_name);

        let record = EntityRecord::new(entity_name.to_string(), full_data, resolver, entity_ref.clone());
        // Comme l'ingestion : une identité qui vit dans une autre cellule est
        // refusée avant d'entrer en file.
        self.reconnaitre_les_cellules_ecrites(std::slice::from_ref(&record))?;
        if self.multi_cell {
            self.refuser_une_identite_d_une_autre_cellule(entity_name, std::slice::from_ref(&record))?;
        }
        // Push entity record with resolver into PendingWork
        self.pending.entities.push(record);
        self.devoir(entity_name, crate::disponibilite::Disponibilites::TOUT);
        self.drain_counters.total_queued += 1;
        let derivations = self.derivations_pour_racine(entity_name, std::slice::from_ref(&uuid));
        self.mettre_en_file_les_derivations(derivations);

        Ok(entity_ref)
    }

    /// **Pose une relation, et sa donnée avant de rendre** — même contrat que
    /// [`Catalog::create`]. La fermeture d'écrivain part de l'entité source
    /// et amène l'autre bout : une entité encore en file à l'un des bouts est
    /// posée avec le lien.
    pub fn link(
        &mut self,
        rel_name: &str,
        from: impl Into<RefOrUuid>,
        to: impl Into<RefOrUuid>,
        properties: BTreeMap<String, CypherValue>,
    ) -> Result<RelationRef, CatalogError> {
        let exige = self.exigence_d_ecriture_par_defaut();
        let (r, res) = self.link_jusqu_a(rel_name, from, to, properties, exige)?;
        self.dire_les_avertissements("link", &res);
        Ok(r)
    }

    /// Le même verbe, en disant ce qui doit être prêt quand il rend.
    pub fn link_jusqu_a(
        &mut self,
        rel_name: &str,
        from: impl Into<RefOrUuid>,
        to: impl Into<RefOrUuid>,
        properties: BTreeMap<String, CypherValue>,
        exige: crate::disponibilite::Disponibilites,
    ) -> Result<(RelationRef, FlushResult), CatalogError> {
        let (from, to): (RefOrUuid, RefOrUuid) = (from.into(), to.into());
        // **Un bout absent se refuse, en le nommant** (11 octobre 2026, ticket
        // « un lien vers un bout absent rend Ok sans rien écrire »). Le lien se
        // pose par `MATCH … MERGE`, qui ne dit rien quand un bout manque : le
        // verbe rendait `Ok` pour un lien qui n'existait pas.
        //
        // Deux bornes, dites :
        // - seulement quand le lien **se pose maintenant** (une exigence non
        //   vide) : sous le régime par lot, un bout peut arriver plus tard dans
        //   le même lot, et le refuser à la mise en file serait faux ;
        // - un bout encore désigné par une **référence non résolue** est en file
        //   par construction (c'est un `create` de ce catalogue) : il n'est pas
        //   lu.
        // Une lecture par bout résolu (`Select::by_uuids`), pas plus : ce verbe
        // pose un lien. Le chemin de masse (`mettre_en_file_les_liens`) ne passe
        // pas par ici.
        if !exige.est_vide() {
            let rel_def = self
                .config
                .relations
                .get(rel_name)
                .ok_or_else(|| CatalogError::UnknownRelation(rel_name.to_string()))?;
            let (de_entite, vers_entite) = (rel_def.from.clone(), rel_def.to.clone());
            for (entite, bout) in [(de_entite, &from), (vers_entite, &to)] {
                let Ok(uuid) = bout.try_resolve() else { continue };
                if !self.bouts_absents_de(&entite, std::slice::from_ref(&uuid))?.is_empty() {
                    return Err(CatalogError::ValidationFailed(format!(
                        "le lien « {rel_name} » vise un bout absent : {entite} {uuid}, ni en base ni \
                         en file — rien n'est posé"
                    )));
                }
            }
        }
        let r = self.mettre_en_file_le_lien(rel_name, from, to, properties)?;
        let graine = self
            .config
            .relations
            .get(rel_name)
            .map(|d| d.from.clone())
            .unwrap_or_else(|| rel_name.to_string());
        let res = self.tenir_l_exigence_d_ecriture(&graine, exige);
        Ok((r, res))
    }

    /// **Mettre en file beaucoup de liens d'une même relation.** Le même
    /// résultat que [`Self::link_jusqu_a`] sans exigence, sans payer par lien
    /// les vérifications, la recherche de la relation et l'annonce de dette :
    /// 380 000 liens à 3,5 µs, c'était 1,3 s sur le cœur C++ (6 septembre
    /// 2026). Les bases de connaissances écoutent chaque lien : quand il y en
    /// a, on repasse lien à lien. Rend le nombre mis en file.
    #[cfg_attr(not(feature = "code"), allow(dead_code))]
    pub(crate) fn mettre_en_file_les_liens(
        &mut self,
        rel_name: &str,
        liens: impl IntoIterator<Item = (String, String, BTreeMap<String, CypherValue>)>,
    ) -> Result<usize, CatalogError> {
        self.check_initialized()?;
        self.verifier_ecriture_de_reference(rel_name)?;
        self.check_ecriture("link")?;
        let rel_def = self
            .config
            .relations
            .get(rel_name)
            .ok_or_else(|| CatalogError::UnknownRelation(rel_name.to_string()))?;
        let (from_entity, to_entity) = (rel_def.from.clone(), rel_def.to.clone());
        let mut n = 0usize;
        let mut derivations = Vec::new();
        let liens: Vec<(String, String, BTreeMap<String, CypherValue>)> = liens.into_iter().collect();
        for (_, _, props) in &liens {
            Self::validate_money_fields(rel_name, rel_def.properties.as_ref(), props)?;
        }
        if !self.deliaisons_en_file.is_empty() {
            let visees: HashSet<(&str, &str)> = liens
                .iter()
                .filter(|(de, vers, _)| self.deliaisons_en_file.contains(&(rel_name.to_string(), de.clone(), vers.clone())))
                .map(|(de, vers, _)| (de.as_str(), vers.as_str()))
                .collect();
            if !visees.is_empty() {
                let visees: HashSet<(String, String)> = visees.into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
                self.annuler_en_file(rel_name, true, |de, vers| visees.contains(&(de.to_string(), vers.to_string())));
            }
        }
        for (de, vers, props) in liens {
            derivations.extend(self.derivations_pour_lien(rel_name, Some(&de), Some(&vers)));
            let (relation_ref, resolver) = RelationRef::new(rel_name);
            self.pending.relations.push(RelationRecord::new(
                rel_name.to_string(),
                RefOrUuid::Uuid(de),
                RefOrUuid::Uuid(vers),
                props,
                resolver,
                relation_ref,
            ));
            n += 1;
        }
        if n > 0 {
            self.devoir(&from_entity, crate::disponibilite::Disponibilites::TOUT);
            self.devoir(&to_entity, crate::disponibilite::Disponibilites::TOUT);
            self.drain_counters.total_queued += n;
        }
        self.mettre_en_file_les_derivations_avec_dette(derivations);
        Ok(n)
    }

    /// **Les bouts absents d'un lot de liens** : ceux qui ne sont **ni en base
    /// ni en file**. Rend `(entité, uuid)` pour chacun, une fois ; vide si tous
    /// existent.
    ///
    /// Le verbe de lien pose ses arêtes par `MATCH … MERGE` : un bout absent
    /// n'y est pas une erreur, et le lien ne s'écrit pas, sans un mot (mesuré
    /// le 11 octobre 2026, `tests/e2e_garde_des_liens.rs`). Ceci est la
    /// vérification qu'un appelant fait **avant** d'écrire, pour refuser en
    /// nommant le bout manquant — ce qu'aucun compte d'arêtes après coup ne
    /// peut faire.
    ///
    /// Trois règles, pour que « existe » soit juste (relecture de rag3db-97) :
    ///
    /// - **en file compte comme existant** : un bout créé plus tôt dans le même
    ///   run et pas encore drainé sera posé par la fermeture du lien. On lit
    ///   son `_uuid` dans ses données, pas dans sa référence, que le drain seul
    ///   résout ;
    /// - **une suppression en file l'emporte** : un bout présent en base mais
    ///   en file de suppression est absent — sinon le lien viserait une ligne
    ///   qui part au même drain, et selon l'ordre du drain il se perdrait ou
    ///   resterait pendant ;
    /// - les mises à jour en file ne comptent pas : la ligne est déjà en base.
    ///
    /// La lecture passe par l'IR (`Select::by_uuids`, une colonne), par
    /// tranches de 512, une requête par entité et par tranche — jamais une
    /// par lien. Un dialecte qui ne la traduit pas se refuse en le disant,
    /// jamais en rendant « tout existe ».
    pub fn bouts_absents(
        &self,
        rel_name: &str,
        paires: &[(String, String)],
    ) -> Result<Vec<(String, String)>, CatalogError> {
        let rel_def = self
            .config
            .relations
            .get(rel_name)
            .ok_or_else(|| CatalogError::UnknownRelation(rel_name.to_string()))?;
        // Les bouts distincts de chaque côté, dans l'ordre où ils viennent.
        let mut par_entite: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for (de, vers) in paires {
            for (entite, u) in [(rel_def.from.as_str(), de), (rel_def.to.as_str(), vers)] {
                let liste = par_entite.entry(entite).or_default();
                if !liste.contains(u) {
                    liste.push(u.clone());
                }
            }
        }
        let mut absents = Vec::new();
        for (entite, uuids) in par_entite {
            absents.extend(self.bouts_absents_de(entite, &uuids)?.into_iter().map(|u| (entite.to_string(), u)));
        }
        Ok(absents)
    }

    /// Les uuids d'**une** entité qui ne sont ni en base ni en file — les règles
    /// de [`Self::bouts_absents`], pour un côté.
    pub(crate) fn bouts_absents_de(&self, entite: &str, uuids: &[String]) -> Result<Vec<String>, CatalogError> {
        let supprime = |u: &str| self.pending.deletes.iter().any(|d| d.entity_name == entite && d.uuid == u);
        let en_file = |u: &str| {
            self.pending.entities.iter().any(|e| {
                e.entity_name == entite && e.data.get("_uuid").and_then(CypherValue::as_str) == Some(u)
            })
        };
        let mut absents = Vec::new();
        let mut a_lire: Vec<&str> = Vec::new();
        for u in uuids {
            if supprime(u) {
                absents.push(u.clone());
            } else if !en_file(u) {
                a_lire.push(u);
            }
        }
        if a_lire.is_empty() {
            return Ok(absents);
        }
        let requete = self
            .dialect_arc()
            .select(&rag3weaver_ir::Select::by_uuids(
                entite,
                vec![rag3weaver_ir::Column::Node("_uuid".into())],
            ))
            .map_err(|e| {
                CatalogError::SchemaError(format!(
                    "vérifier les bouts de « {entite} » : ce dialecte ne traduit pas la lecture par \
                     uuids ({e}) — le lien n'est pas posé plutôt que posé sans savoir"
                ))
            })?;
        for tranche in a_lire.chunks(512) {
            let liste = CypherValue::List(tranche.iter().map(|u| CypherValue::String((*u).to_string())).collect());
            let lignes =
                self.execute_raw_with_params(&requete, &[crate::connection::QueryParam::new("uuids", liste)])?;
            // Une ligne par uuid présent ; on retient toute chaîne de la ligne,
            // pour ne dépendre ni de l'ordre ni du nombre de colonnes que le
            // dialecte rend.
            let trouves: HashSet<&str> = lignes.rows.iter().flatten().filter_map(CypherValue::as_str).collect();
            absents.extend(tranche.iter().filter(|u| !trouves.contains(**u)).map(|u| (*u).to_string()));
        }
        Ok(absents)
    }

    /// **L'état de cycle de vie de chaque bout**, tel qu'il sera après la file :
    /// en base, recouvert par une création en file (son état, ou l'initial du
    /// cycle s'il n'en donne pas) puis par une mise à jour en file qui change
    /// l'état — la dernière l'emporte. `None` pour un bout introuvable.
    ///
    /// La lecture passe par l'IR (`Select::by_uuids`, une colonne) : le dialecte
    /// rend l'uuid demandé en première colonne, puis l'état.
    pub fn etats_des_bouts(
        &self,
        entite: &str,
        uuids: &[String],
    ) -> Result<HashMap<String, Option<String>>, CatalogError> {
        let cycle = self
            .entity_configs()
            .get(entite)
            .ok_or_else(|| CatalogError::UnknownEntity(entite.to_string()))?
            .lifecycle
            .as_ref()
            .ok_or_else(|| {
                CatalogError::SchemaError(format!("« {entite} » n'a pas de cycle de vie : pas d'état à lire"))
            })?;
        let champ = cycle.field.as_str();
        let mut etats: HashMap<String, Option<String>> =
            uuids.iter().map(|u| (u.clone(), None)).collect();
        let requete = self
            .dialect_arc()
            .select(&rag3weaver_ir::Select::by_uuids(
                entite,
                vec![rag3weaver_ir::Column::Node(champ.to_string())],
            ))
            .map_err(|e| {
                CatalogError::SchemaError(format!(
                    "lire l'état des bouts de « {entite} » : ce dialecte ne traduit pas la lecture \
                     par uuids ({e})"
                ))
            })?;
        for tranche in uuids.chunks(512) {
            let liste = CypherValue::List(tranche.iter().map(|u| CypherValue::String(u.clone())).collect());
            let lignes = self.execute_raw_with_params(
                &requete,
                &[crate::connection::QueryParam::new("uuids", liste)],
            )?;
            for ligne in &lignes.rows {
                if let (Some(u), Some(e)) = (
                    ligne.first().and_then(CypherValue::as_str),
                    ligne.get(1).and_then(CypherValue::as_str),
                ) {
                    etats.insert(u.to_string(), Some(e.to_string()));
                }
            }
        }
        for e in &self.pending.entities {
            if e.entity_name != entite {
                continue;
            }
            let Some(u) = e.data.get("_uuid").and_then(CypherValue::as_str) else { continue };
            if let Some(etat) = etats.get_mut(u) {
                *etat = Some(
                    e.data
                        .get(champ)
                        .and_then(CypherValue::as_str)
                        .unwrap_or(cycle.initial.as_str())
                        .to_string(),
                );
            }
        }
        for m in &self.pending.updates {
            if m.entity_name != entite {
                continue;
            }
            if let (Some(etat), Some(nouveau)) =
                (etats.get_mut(&m.uuid), m.data.get(champ).and_then(CypherValue::as_str))
            {
                *etat = Some(nouveau.to_string());
            }
        }
        Ok(etats)
    }

    /// **Vérifier les bouts d'un lot de liens, en une fois** : les absents
    /// ([`Self::bouts_absents`]) et ceux qui ne sont pas dans les états permis
    /// de leur côté. Une seule fonction pour tous les nœuds qui écrivent un
    /// lien, pour qu'une garde déclarée tienne quel que soit l'outil qui lie
    /// (relecture de rag3db-97).
    ///
    /// Les états permis sont une **politique du backend** (`from_states` /
    /// `to_states` d'une relation du manifeste), comme `writes` pour une entité :
    /// le catalogue les reçoit en paramètre et ne les garde pas. **Un appel nu à
    /// [`Self::link`] ne les voit pas** — c'est un verbe brut, comme du SQL, et
    /// c'est voulu.
    pub fn verifier_les_bouts(
        &self,
        rel_name: &str,
        paires: &[(String, String)],
        from_states: Option<&[String]>,
        to_states: Option<&[String]>,
    ) -> Result<BoutsVerifies, CatalogError> {
        let absents = self.bouts_absents(rel_name, paires)?;
        let rel_def = self
            .config
            .relations
            .get(rel_name)
            .ok_or_else(|| CatalogError::UnknownRelation(rel_name.to_string()))?;
        let mut hors_etat = Vec::new();
        for (cote, entite, permis) in [
            (0usize, rel_def.from.as_str(), from_states),
            (1usize, rel_def.to.as_str(), to_states),
        ] {
            let Some(permis) = permis else { continue };
            let mut uuids: Vec<String> = Vec::new();
            for paire in paires {
                let u = if cote == 0 { &paire.0 } else { &paire.1 };
                let absent = absents.iter().any(|(e, a)| e == entite && a == u);
                if !absent && !uuids.contains(u) {
                    uuids.push(u.clone());
                }
            }
            if uuids.is_empty() {
                continue;
            }
            let etats = self.etats_des_bouts(entite, &uuids)?;
            for u in uuids {
                let etat = etats.get(&u).cloned().flatten().unwrap_or_default();
                if !permis.iter().any(|p| *p == etat) {
                    hors_etat.push((entite.to_string(), u, etat));
                }
            }
        }
        Ok(BoutsVerifies { absents, hors_etat })
    }

    fn mettre_en_file_le_lien(
        &mut self,
        rel_name: &str,
        from: impl Into<RefOrUuid>,
        to: impl Into<RefOrUuid>,
        properties: BTreeMap<String, CypherValue>,
    ) -> Result<RelationRef, CatalogError> {
        self.check_initialized()?;
        self.verifier_ecriture_de_reference(rel_name)?;
        self.check_ecriture("link")?;

        let rel_def = self.config.relations.get(rel_name)
            .ok_or_else(|| CatalogError::UnknownRelation(rel_name.to_string()))?;
        Self::validate_money_fields(rel_name, rel_def.properties.as_ref(), &properties)?;
        let from_entity = rel_def.from.clone();
        let to_entity = rel_def.to.clone();

        let from_ref: RefOrUuid = from.into();
        let to_ref: RefOrUuid = to.into();

        let (relation_ref, resolver) = RelationRef::new(rel_name);

        // Un lien après une déliaison en file de la même paire : la dernière
        // demande gagne, la déliaison tombe.
        if !self.deliaisons_en_file.is_empty() {
            if let (Ok(de), Ok(vers)) = (from_ref.try_resolve(), to_ref.try_resolve()) {
                if self.deliaisons_en_file.contains(&(rel_name.to_string(), de.clone(), vers.clone())) {
                    self.annuler_en_file(rel_name, true, |a, b| a == de && b == vers);
                }
            }
        }

        // Push relation record with resolver into PendingWork
        self.pending.relations.push(RelationRecord::new(
            rel_name.to_string(),
            from_ref.clone(),
            to_ref.clone(),
            properties,
            resolver,
            relation_ref.clone(),
        ));
        // Un lien en file : ses deux tables ne tiennent pas encore leur donnée.
        self.devoir(&from_entity, crate::disponibilite::Disponibilites::TOUT);
        self.devoir(&to_entity, crate::disponibilite::Disponibilites::TOUT);
        self.drain_counters.total_queued += 1;
        let derivations = self.derivations_pour_lien(
            rel_name,
            from_ref.try_resolve().ok().as_deref(),
            to_ref.try_resolve().ok().as_deref(),
        );
        self.mettre_en_file_les_derivations_avec_dette(derivations);

        Ok(relation_ref)
    }

    /// **Retire une relation, et pose le retrait avant de rendre** — même
    /// contrat que [`Catalog::link`], son symétrique (19 octobre 2026). La paire
    /// est retirée si elle existe ; sinon rien, et rien ne s'annonce. Un lien
    /// en file vers la même paire tombe : la dernière demande gagne.
    pub fn unlink(&mut self, rel_name: &str, from_uuid: &str, to_uuid: &str) -> Result<(), CatalogError> {
        let exige = self.exigence_d_ecriture_par_defaut();
        let res = self.unlink_jusqu_a(rel_name, from_uuid, to_uuid, exige)?;
        self.dire_les_avertissements("unlink", &res);
        Ok(())
    }

    /// Le même verbe, en disant ce qui doit être prêt quand il rend.
    pub fn unlink_jusqu_a(
        &mut self,
        rel_name: &str,
        from_uuid: &str,
        to_uuid: &str,
        exige: crate::disponibilite::Disponibilites,
    ) -> Result<FlushResult, CatalogError> {
        self.check_initialized()?;
        self.verifier_ecriture_de_reference(rel_name)?;
        self.check_ecriture("unlink")?;
        let rel_def = self
            .config
            .relations
            .get(rel_name)
            .ok_or_else(|| CatalogError::UnknownRelation(rel_name.to_string()))?;
        let (from_entity, to_entity) = (rel_def.from.clone(), rel_def.to.clone());
        // Un lien encore en file vers cette paire tombe ; une déliaison déjà en
        // file aussi (la nouvelle la remplace).
        self.annuler_en_file(rel_name, false, |a, b| a == from_uuid && b == to_uuid);
        self.annuler_en_file(rel_name, true, |a, b| a == from_uuid && b == to_uuid);
        let (relation_ref, resolver) = RelationRef::new(rel_name);
        let mut retrait = RelationRecord::new(
            rel_name.to_string(),
            RefOrUuid::Uuid(from_uuid.to_string()),
            RefOrUuid::Uuid(to_uuid.to_string()),
            BTreeMap::new(),
            resolver,
            relation_ref,
        );
        retrait.retirer = true;
        self.pending.relations.push(retrait);
        self.deliaisons_en_file.insert((rel_name.to_string(), from_uuid.to_string(), to_uuid.to_string()));
        self.devoir(&from_entity, crate::disponibilite::Disponibilites::TOUT);
        self.devoir(&to_entity, crate::disponibilite::Disponibilites::TOUT);
        self.drain_counters.total_queued += 1;
        let derivations = self.derivations_pour_lien(rel_name, Some(from_uuid), Some(to_uuid));
        self.mettre_en_file_les_derivations_avec_dette(derivations);
        Ok(self.tenir_l_exigence_d_ecriture(&from_entity, exige))
    }

    /// Les demandes en file de `rel_name` (déliaisons si `retraits`, liens
    /// sinon) dont la paire résolue répond à `meme`, retirées de la file. Leur
    /// référence se résout : la demande a été prise, puis remplacée.
    fn annuler_en_file(&mut self, rel_name: &str, retraits: bool, meme: impl Fn(&str, &str) -> bool) {
        let (annulees, gardees): (Vec<RelationRecord>, Vec<RelationRecord>) =
            std::mem::take(&mut self.pending.relations).into_iter().partition(|r| {
                r.retirer == retraits
                    && r.rel_name == rel_name
                    && matches!(
                        (r.from.try_resolve(), r.to.try_resolve()),
                        (Ok(de), Ok(vers)) if meme(&de, &vers)
                    )
            });
        self.pending.relations = gardees;
        self.deliaisons_en_file = self
            .pending
            .relations
            .iter()
            .filter(|r| r.retirer)
            .filter_map(|r| Some((r.rel_name.clone(), r.from.try_resolve().ok()?, r.to.try_resolve().ok()?)))
            .collect();
        for mut r in annulees {
            if let (Ok(de), Ok(vers), Some(res)) = (r.from.try_resolve(), r.to.try_resolve(), r.take_resolver()) {
                res.resolve(de, vers);
            }
        }
    }

    // ── Direct DB reads ────────────────────────────────────────────────

    /// La ligne `uuid` de `entity_name`, **à plat** : les champs déclarés,
    /// `_uuid` et `_label` au premier niveau, sans enveloppe. La forme est la
    /// même sur les deux dialectes (`row_to_map` déplie le nœud de
    /// `RETURN n` côté rag3db) ; `get_many` rend la même, une par ligne.
    pub fn get(
        &self,
        entity_name: &str,
        uuid: &str,
    ) -> Result<Option<BTreeMap<String, CypherValue>>, CatalogError> {
        self.check_initialized()?;
        self.check_entity(entity_name)?;

        let cypher = self.dialect.select_entity_all_by_uuids(entity_name);
        let result = self
            .conn
            .execute_with_params(&cypher, &[QueryParam::new("uuids", CypherValue::List(vec![CypherValue::String(uuid.to_string())]))])
            .map_err(|e| CatalogError::DbError(e.to_string()))?;

        if result.is_empty() {
            return Ok(None);
        }
        let ligne = self.row_to_map(&result.columns, &result.rows[0]);
        // Une ligne d'une autre génération n'est pas rendue (2a′).
        Ok(self.generations.as_ref().is_none_or(|v| v.admet(&ligne)).then_some(ligne))
    }

    /// Les lignes de `entity_name` dont `field` vaut `value`, avec `fields`.
    /// Point d'accès sans recherche — ce dont `read` / `grep` ont besoin pour
    /// retrouver les scopes d'un fichier (`Scope.file_path = …`).
    pub fn find_by_field(
        &self,
        entity_name: &str,
        field: &str,
        value: CypherValue,
        fields: &[&str],
    ) -> Result<Vec<BTreeMap<String, CypherValue>>, CatalogError> {
        self.check_initialized()?;
        self.check_entity(entity_name)?;
        // La visibilité des générations (2a′) : ce lecteur écrit sa requête sans IR, la ligne est
        // donc lue avec ses trois colonnes et gardée si elle est visible.
        let (fields, ajoutes) = crate::generations::champs_et_visibilite(self.generations.as_ref(), entity_name, fields);
        let cypher = self.dialect.select_by_field(entity_name, field, &fields);
        let result = self
            .conn
            .execute_with_params(&cypher, &[QueryParam::new("value", value)])
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        let lignes = result.rows.iter().map(|row| self.row_to_map(&result.columns, row)).collect();
        Ok(crate::generations::garder_les_visibles(self.generations.as_ref(), entity_name, lignes, &ajoutes))
    }

    /// **The rows of `entity_name` that `condition` admits, with `fields`**, in one read (the declared schedules per
    /// account read their accounts so, once per tick). The condition is the filter form of the declared reads, compiled
    /// on the row itself (`n`); `None` reads every row. A dialect without Cypher is refused, by name.
    pub fn rows_where(
        &self,
        entity_name: &str,
        condition: Option<&FilterCondition>,
        fields: &[&str],
    ) -> Result<Vec<BTreeMap<String, CypherValue>>, CatalogError> {
        self.check_initialized()?;
        self.check_entity(entity_name)?;
        if !self.dialect.capabilities().cypher {
            return Err(CatalogError::FilterError("rows_where : ce dialecte ne lit pas en Cypher".into()));
        }
        let (fields, ajoutes) = crate::generations::champs_et_visibilite(self.generations.as_ref(), entity_name, fields);
        let (conditions, params, jointures) = match condition {
            Some(c) => {
                let mut parser = crate::filter::FilterParser::new(&self.config.relations, self.dialect.as_ref());
                let parsed = parser.parse_condition(c, entity_name, "n").map_err(|e| CatalogError::FilterError(e.to_string()))?;
                let w = (!parsed.where_clauses.is_empty()).then(|| format!(" WHERE {}", parsed.combine_where()));
                (w.unwrap_or_default(), parsed.params, parsed.match_clauses.join(" "))
            }
            None => (String::new(), Vec::new(), String::new()),
        };
        // Each field returned under its own name: the rows are read by field, not by `n.<field>`.
        let returns = fields.iter().map(|f| format!("n.{q} AS {q}", q = self.dialect.quote(f))).collect::<Vec<_>>().join(", ");
        let cypher = format!("MATCH (n:{}) {jointures}{conditions} RETURN {returns}", self.dialect.quote(entity_name));
        let result = self.conn.execute_with_params(&cypher, &params).map_err(|e| CatalogError::DbError(e.to_string()))?;
        let lignes = result.rows.iter().map(|row| self.row_to_map(&result.columns, row)).collect();
        Ok(crate::generations::garder_les_visibles(self.generations.as_ref(), entity_name, lignes, &ajoutes))
    }

    pub fn get_many(
        &self,
        entity_name: &str,
        uuids: &[String],
    ) -> Result<Vec<BTreeMap<String, CypherValue>>, CatalogError> {
        self.check_initialized()?;
        self.check_entity(entity_name)?;

        if uuids.is_empty() {
            return Ok(vec![]);
        }

        let uuid_list = CypherValue::List(
            uuids
                .iter()
                .map(|u| CypherValue::String(u.clone()))
                .collect(),
        );
        let cypher = self.dialect.select_entity_all_by_uuids(entity_name);
        let result = self
            .conn
            .execute_with_params(
                &cypher,
                &[QueryParam {
                    name: "uuids".to_string(),
                    value: uuid_list,
                }],
            )
            .map_err(|e| CatalogError::DbError(e.to_string()))?;

        Ok(result
            .rows
            .iter()
            .map(|row| self.row_to_map(&result.columns, row))
            .collect())
    }

    pub fn exists(
        &self,
        entity_name: &str,
        uuid: &str,
    ) -> Result<bool, CatalogError> {
        self.check_initialized()?;
        self.check_entity(entity_name)?;

        let cypher = self.dialect.exists_by_uuid(entity_name);
        let result = self
            .conn
            .execute_with_params(&cypher, &[QueryParam::new("uuid", uuid)])
            .map_err(|e| CatalogError::DbError(e.to_string()))?;

        let count = result
            .rows
            .get(0)
            .and_then(|r| r.get(0))
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        Ok(count > 0)
    }

    /// **Links records by a relation's matching key** (brick 7f, 1 December 2026): each record of `records` is linked
    /// to the records of the other entity whose `other_field` holds its key — `ingested_is_from` says which end the
    /// records are. Never a link invented: a key with nothing in front links nothing; in the relation's own direction,
    /// those are counted, with a few of their keys.
    #[allow(clippy::too_many_arguments)]
    pub fn link_by_match(
        &mut self,
        relation: &str,
        from_entity: &str,
        to_entity: &str,
        from_field: &str,
        to_field: &str,
        records: &[BTreeMap<String, CypherValue>],
        ingested_is_from: bool,
    ) -> Result<serde_json::Value, CatalogError> {
        let (this_entity, key_field, other_entity, other_field) =
            if ingested_is_from { (from_entity, from_field, to_entity, to_field) } else { (to_entity, to_field, from_entity, from_field) };
        let (mut created, mut unmatched, mut examples) = (0usize, 0usize, Vec::new());
        for record in records {
            let Some(key) = record.get(key_field).filter(|v| !v.is_null()).cloned() else { continue };
            let this_uuid = self.entity_uuid(this_entity, record)?;
            let others = self.find_by_field(other_entity, other_field, key.clone(), &["_uuid"])?;
            // The column comes back as the query names it (`n._uuid`), not bare.
            let others: Vec<String> = others
                .iter()
                .filter_map(|o| o.iter().find(|(k, _)| k.as_str() == "_uuid" || k.ends_with("._uuid") || k.ends_with("`_uuid`")).map(|(_, v)| v))
                .filter_map(|v| match v {
                    CypherValue::String(u) => Some(u.clone()),
                    _ => None,
                })
                .collect();
            if others.is_empty() {
                if ingested_is_from {
                    unmatched += 1;
                    if examples.len() < 5 {
                        examples.push(identity_text(&key));
                    }
                }
                continue;
            }
            for other in others {
                let (from, to) = if ingested_is_from { (this_uuid.clone(), other) } else { (other, this_uuid.clone()) };
                self.link(relation, RefOrUuid::Uuid(from), RefOrUuid::Uuid(to), BTreeMap::new())?;
                created += 1;
            }
        }
        Ok(serde_json::json!({ "created": created, "unmatched": unmatched, "examples": examples }))
    }

    /// **How many links a relation holds** (brick 7e, 1 December 2026), for the evolution of a declared relation.
    pub fn count_links(&self, relation: &str) -> Result<usize, CatalogError> {
        self.check_initialized()?;
        let cypher = format!("MATCH ()-[r:{}]->() RETURN count(r)", self.dialect.quote(relation));
        let result = self.conn.execute(&cypher).map_err(|e| CatalogError::DbError(e.to_string()))?;
        Ok(result.rows.first().and_then(|r| r.first()).and_then(|v| v.as_i64()).unwrap_or(0) as usize)
    }

    /// Whether the catalog declares this relation.
    pub fn has_relation(&self, relation: &str) -> bool {
        self.config.relations.contains_key(relation)
    }

    pub fn count(&self, entity_name: &str) -> Result<usize, CatalogError> {
        self.check_initialized()?;
        self.check_entity(entity_name)?;

        let cypher = self.dialect.count_rows(entity_name);
        let result = self
            .conn
            .execute(&cypher)
            .map_err(|e| CatalogError::DbError(e.to_string()))?;

        let count = result
            .rows
            .get(0)
            .and_then(|r| r.get(0))
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        Ok(count as usize)
    }

    // ── Update / Delete ────────────────────────────────────────────────

    /// **Met à jour des champs, et pose la mise à jour avant de rendre** —
    /// même contrat que [`Catalog::create`]. Une mise à jour emmène ses
    /// conséquences sur les chunks (redécoupage, index plein texte) même au
    /// niveau donnée, sans GPU ; voir `tenir_l_exigence_d_ecriture`.
    ///
    /// `UpdateRecordNode` relit l'ancien hash en base, détecte le changement,
    /// pose les champs par lot et émet les redécoupages des entités simples
    /// changées.
    pub fn update(
        &mut self,
        entity_name: &str,
        uuid: &str,
        data: BTreeMap<String, CypherValue>,
    ) -> Result<(), CatalogError> {
        let exige = self.exigence_d_ecriture_par_defaut();
        let res = self.update_jusqu_a(entity_name, uuid, data, exige)?;
        self.dire_les_avertissements("update", &res);
        Ok(())
    }

    /// Le même verbe, en disant ce qui doit être prêt quand il rend.
    pub fn update_jusqu_a(
        &mut self,
        entity_name: &str,
        uuid: &str,
        data: BTreeMap<String, CypherValue>,
        exige: crate::disponibilite::Disponibilites,
    ) -> Result<FlushResult, CatalogError> {
        self.mettre_en_file_la_mise_a_jour(entity_name, uuid, data)?;
        Ok(self.tenir_l_exigence_d_ecriture(entity_name, exige))
    }

    /// **Mettre à jour plusieurs lignes d'une entité en un drain** : chacune
    /// passe en file, puis l'exigence d'écriture est tenue **une** fois. Le
    /// drain les écrit par `UpdateRecordNode` — une lecture groupée, un `SET`
    /// par forme de mise à jour — au lieu d'un drain par ligne. Le
    /// `FlushResult` dit chaque ligne (`update_results`), refus compris.
    pub fn update_many(
        &mut self,
        entity_name: &str,
        rows: Vec<(String, BTreeMap<String, CypherValue>)>,
    ) -> Result<FlushResult, CatalogError> {
        let exige = self.exigence_d_ecriture_par_defaut();
        let res = self.update_many_jusqu_a(entity_name, rows, exige)?;
        self.dire_les_avertissements("update", &res);
        Ok(res)
    }

    /// Le même verbe, en disant ce qui doit être prêt quand il rend.
    pub fn update_many_jusqu_a(
        &mut self,
        entity_name: &str,
        rows: Vec<(String, BTreeMap<String, CypherValue>)>,
        exige: crate::disponibilite::Disponibilites,
    ) -> Result<FlushResult, CatalogError> {
        for (_, data) in &rows { self.validate_money_record(entity_name, data)?; }
        for (uuid, data) in rows {
            self.mettre_en_file_la_mise_a_jour(entity_name, &uuid, data)?;
        }
        Ok(self.tenir_l_exigence_d_ecriture(entity_name, exige))
    }

    fn mettre_en_file_la_mise_a_jour(
        &mut self,
        entity_name: &str,
        uuid: &str,
        data: BTreeMap<String, CypherValue>,
    ) -> Result<(), CatalogError> {
        self.check_initialized()?;
        self.verifier_ecriture_de_version(entity_name)?;
        self.check_ecriture("update")?;
        self.check_entity(entity_name)?;
        self.validate_money_record(entity_name, &data)?;
        let new_content = self.build_content_text(entity_name, &data);
        let new_content_hash = content_hash(&new_content);
        let uuids = vec![uuid.to_string()];
        let mut derivations = self.derivations_pour_racine(entity_name, &uuids);
        derivations.extend(self.derivations_pour_voisine(entity_name, &uuids));
        self.mettre_en_file_les_derivations_avec_dette(derivations);
        self.pending.updates.push(crate::records::UpdateRecord {
            entity_name: entity_name.to_string(),
            uuid: uuid.to_string(),
            data,
            new_content_hash,
        });
        self.devoir(entity_name, crate::disponibilite::Disponibilites::TOUT);
        Ok(())
    }

    fn validate_money_record(&self, entity: &str, data: &BTreeMap<String, CypherValue>) -> Result<(), CatalogError> {
        Self::validate_money_fields(entity, self.config.entities.get(entity).map(|d| &d.fields), data)
    }

    fn validate_money_fields(label: &str, fields: Option<&HashMap<String, crate::config::FieldDef>>, data: &BTreeMap<String, CypherValue>) -> Result<(), CatalogError> {
        if let Some(fields) = fields {
            for (name, field) in fields {
                if field.field_type == FieldType::Money {
                    if let Some(value) = data.get(name) {
                        let json = serde_json::to_value(value).map_err(|e| CatalogError::SchemaError(e.to_string()))?;
                        field.normalize(&json).map_err(|e| CatalogError::SchemaError(format!("{label}.{name}: {e}")))?;
                    }
                }
            }
        }
        Ok(())
    }

    /// **Supprime une entité, et pose la suppression avant de rendre** — même
    /// contrat que [`Catalog::create`]. `DeleteRecordNode` supprime en cascade
    /// chunks, lignes d'index et l'entité, puis demande les agrégats touchés.
    pub fn delete(
        &mut self,
        entity_name: &str,
        uuid: &str,
    ) -> Result<(), CatalogError> {
        let exige = self.exigence_d_ecriture_par_defaut();
        let res = self.delete_jusqu_a(entity_name, uuid, exige)?;
        self.dire_les_avertissements("delete", &res);
        Ok(())
    }

    /// Le même verbe, en disant ce qui doit être prêt quand il rend.
    pub fn delete_jusqu_a(
        &mut self,
        entity_name: &str,
        uuid: &str,
        exige: crate::disponibilite::Disponibilites,
    ) -> Result<FlushResult, CatalogError> {
        self.mettre_en_file_la_suppression(entity_name, uuid)?;
        Ok(self.tenir_l_exigence_d_ecriture(entity_name, exige))
    }

    fn mettre_en_file_la_suppression(
        &mut self,
        entity_name: &str,
        uuid: &str,
    ) -> Result<(), CatalogError> {
        self.check_initialized()?;
        self.verifier_ecriture_de_version(entity_name)?;
        self.check_ecriture("delete")?;
        self.check_entity(entity_name)?;
        // Les dérivées : celles dont c'est la racine partent avec elle ; celles
        // qui la rassemblent sont à re-rendre (lu maintenant, le lien existe
        // encore).
        let uuids = vec![uuid.to_string()];
        let voisines = self.derivations_pour_voisine(entity_name, &uuids);
        let racines: Vec<(String, String)> = self
            .derivations_pour_racine(entity_name, &uuids)
            .into_iter()
            // Une version partagée survit à la suppression d'une origine.
            // DETACH DELETE retire son lien ; la rétention des orphelins est séparée.
            .filter(|d| !self.entity_configs.get(&d.entity).and_then(|c| c.derived.as_ref()).is_some_and(|cfg| matches!(cfg.identity, crate::config::DerivedIdentity::Content { .. })))
            .map(|d| (d.entity.clone(), crate::dataflow::derive_nodes::derived_uuid(&d.entity, &d.root_uuid)))
            .collect();
        for (derivee, uuid_derive) in racines {
            self.pending.deletes.push(crate::records::DeleteRecord { entity_name: derivee.clone(), uuid: uuid_derive });
            self.devoir(&derivee, crate::disponibilite::Disponibilites::TOUT);
        }
        self.mettre_en_file_les_derivations_avec_dette(voisines);
        self.pending.deletes.push(crate::records::DeleteRecord {
            entity_name: entity_name.to_string(),
            uuid: uuid.to_string(),
        });
        self.devoir(entity_name, crate::disponibilite::Disponibilites::TOUT);
        Ok(())
    }

    // ── Queue control ──────────────────────────────────────────────────

    /// Build a dataflow graph from all pending records.
    ///
    /// Consumes `self.pending` (PendingWork) and builds a record-based graph:
    ///
    /// ```text
    /// entities → InsertRecordNode("inserts")
    ///                 └── done → LinkRecordNode("links") ← relations
    ///                               └── done → DeriveNode("derive") ← derivations
    ///                                             └── … insertion, lien, découpe, embarquement des dérivées
    /// ```
    /// Ouvre les index FTS des tables concernées, avant construction du graphe.
    ///
    /// À appeler depuis **chaque** point d'entrée d'ingestion : sans handle
    /// ouvert, `InsertRecordNode` saute l'indexation en silence, et la
    /// recherche rend 0 sans que rien ne le signale.
    /// **Poser d'avance le schéma qu'une ingestion crée à la volée**, pour
    /// que chaque paquet puisse ensuite tourner dans une transaction : le
    /// stockage du modèle d'embarquement courant (colonnes et index sur les
    /// tables de morceaux), les index plein texte de chaque entité déclarée,
    /// et la colonne de marquage du magasin de blobs, que leur ouverture
    /// pose. Tiré des seules déclarations ; à appeler hors transaction.
    pub fn prepare_schema_for_ingest(&mut self) -> Result<(), CatalogError> {
        self.check_initialized()?;
        self.ensure_embedding_model()?;
        let mut names: Vec<String> = self.entity_configs.keys().cloned().collect();
        names.sort();
        self.open_fts_handles_for(&names);
        self.flush_blob_store("préparation du schéma")
    }

    /// **Les uuids posés font preuve d'existence**, jusqu'à
    /// [`end_proving_presence`](Self::end_proving_presence). Chaque ligne
    /// qu'un `InsertRecordNode` pose vraiment (un COPY réussi, ou une ligne
    /// que le MERGE a rendue) entre dans l'ensemble de sa table ; chaque
    /// suppression d'un drain l'en retire. Le COPY des liens ne vérifie plus
    /// l'existence d'un bout prouvé : il ne demande au moteur que les autres,
    /// et compte toujours les paires sans bout. Une transaction annulée doit
    /// appeler `end_proving_presence` : ses lignes n'existent plus.
    pub fn begin_proving_presence(&mut self) {
        self.proven_present = Some(Default::default());
    }

    /// La preuve se ferme : hors de ce temps, rien n'est supposé.
    pub fn end_proving_presence(&mut self) {
        self.proven_present = None;
    }

    /// **Une première indexation commence.** Pour chaque entité de
    /// `entities` dont la table (et ses morceaux) est vide maintenant, et que
    /// le moteur sait charger en masse, toute ligne que cette indexation n'a
    /// pas encore écrite est une naissance prouvée : elle part par COPY à
    /// chaque paquet, sans relire l'existant ni compter la table. Une ligne
    /// déjà écrite par cette indexation (un symbole, une bibliothèque revus
    /// d'un paquet à l'autre) n'est pas réécrite : la première valeur reste.
    /// `marks` : la session de synchronisation de chaque entité, posée dans
    /// la ligne (`_snapshot`) au lieu d'un marquage après coup — la fin de
    /// session voit les mêmes marques. Rend les entités retenues.
    pub fn begin_fresh_ingest(&mut self, entities: &[&str], marks: &[(&str, &str)]) -> Vec<String> {
        let mut fresh = FreshIngest::default();
        for name in entities {
            let Some(config) = self.entity_configs.get(*name).cloned() else { continue };
            if self.premiere_ingestion_possible(name, &config) {
                fresh.written.insert(name.to_string(), HashSet::new());
            }
        }
        for (name, mark) in marks {
            if fresh.written.contains_key(*name) {
                fresh.marks.insert(name.to_string(), mark.to_string());
            }
        }
        let mut retenues: Vec<String> = fresh.written.keys().cloned().collect();
        retenues.sort();
        self.fresh_ingest = Some(fresh);
        retenues
    }

    /// **La première indexation est finie** : l'ingestion reprend ses règles
    /// ordinaires (compter, relire, marquer).
    pub fn end_fresh_ingest(&mut self) {
        self.fresh_ingest = None;
    }

    /// Cette entité est-elle écrite par une première indexation en cours ?
    pub fn fresh_ingest_covers(&self, entity_name: &str) -> bool {
        self.fresh_ingest.as_ref().is_some_and(|f| f.written.contains_key(entity_name))
    }

    /// **Hold the derivations back** for the batches of a first index (the reference tools before the index,
    /// decision C of Lucie, 18 November 2026): the relations of the code do not read the derived entities, and
    /// draining them per batch kept the relations waiting (15 s of 42 on rag3weaver/src, 96 s of 196 on the whole
    /// repository). Turned off by [`release_deferred_derivations`](Self::release_deferred_derivations).
    pub fn defer_derivations(&mut self, on: bool) {
        self.defer_derivations = on;
    }

    /// **The derivations held back, drained now**, after the relations: turns the hold off and drains them like a
    /// batch would have. A no-op when nothing was held.
    /// Whether a first index left derivations held and not yet rendered ([`DERIVATIONS_HELD_KEY`]).
    pub fn derivations_held(&self) -> bool {
        self.read_meta_key(DERIVATIONS_HELD_KEY).ok().flatten().is_some_and(|v| !v.is_empty())
    }

    /// Set or clear the mark of held derivations.
    pub fn mark_derivations_held(&self, on: bool) -> Result<(), CatalogError> {
        self.persist_meta_key(DERIVATIONS_HELD_KEY, if on { "1" } else { "" })
    }

    /// **Render what a dead pass held back**: while the mark is there, the render catch-up runs to the end (the roots
    /// without their derived row, by the base, nothing kept in memory), then the mark is cleared. A no-op without the
    /// mark, or read-only. Gives back the roots rendered.
    pub fn repair_held_derivations(&mut self, embed: bool) -> Result<usize, CatalogError> {
        if self.lecture_seule || !self.derivations_held() {
            return Ok(0);
        }
        let mut total = 0usize;
        // Bounded: a root that keeps failing must not hold the catalogue for ever.
        for _ in 0..10_000 {
            let n = self.rendre_le_retard(None, RATTRAPAGE_PAR_PASSE, embed)?;
            total += n;
            if n < RATTRAPAGE_PAR_PASSE {
                break;
            }
        }
        self.mark_derivations_held(false)?;
        Ok(total)
    }

    pub fn release_deferred_derivations(&mut self, exige: crate::disponibilite::Disponibilites) -> FlushResult {
        self.defer_derivations = false;
        let held = std::mem::take(&mut self.deferred_derivations);
        if held.is_empty() {
            return FlushResult::default();
        }
        self.mettre_en_file_les_derivations(held);
        self.drainer(exige.dense() || exige.sparse(), Self::decoupage_pour(exige), None)
    }

    /// **Retenir la poussée des blobs du plein texte**, le temps d'une
    /// première indexation : chaque poussée faisait réécrire toute la table
    /// `_index_blobs` au point de reprise suivant (≈ 4 s chacun, mesuré par
    /// la session cœur C++ le 4 octobre 2026). À n'allumer qu'avec la marque
    /// durable posée ([`mark_fts_pending`](Self::mark_fts_pending)) : un arrêt
    /// brutal laisse alors des lignes sans leur plein texte, et la marque le
    /// dit.
    pub fn defer_blob_push(&mut self, on: bool) {
        self.defer_blob_push = on;
    }

    /// **La marque durable « plein texte à pousser »** de chaque entité,
    /// posée avant le premier paquet d'une première indexation qui retient
    /// ses blobs. Tant qu'elle est là, l'état d'index dit « mots : en cours »,
    /// et la synchronisation suivante rebâtit ce plein texte depuis les
    /// lignes ([`rebuild_pending_fts`](Self::rebuild_pending_fts)).
    pub fn mark_fts_pending(&self, entities: &[&str]) -> Result<(), CatalogError> {
        for e in entities {
            self.persist_meta_key(&format!("{FTS_PENDING}{e}"), "1")?;
        }
        Ok(())
    }

    /// Les entités dont le plein texte attend sa poussée (ou sa
    /// reconstruction après un arrêt).
    pub fn fts_pending_entities(&self) -> Result<Vec<String>, CatalogError> {
        let stmt = self.dialect.load_meta_by_prefix("prefix");
        let result = self
            .conn
            .execute_with_params(&stmt, &[QueryParam::new("prefix", CypherValue::String(FTS_PENDING.into()))])
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        let mut out: Vec<String> = result
            .rows
            .iter()
            .filter_map(|row| match (row.first(), row.get(1)) {
                (Some(CypherValue::String(k)), Some(CypherValue::String(v))) if !v.trim().is_empty() => {
                    k.strip_prefix(FTS_PENDING).map(str::to_string)
                }
                _ => None,
            })
            .collect();
        out.sort();
        Ok(out)
    }

    /// **La poussée finale** : les blobs retenus partent en une fois, puis
    /// les marques des `entities` sont levées.
    pub fn push_deferred_blobs(&mut self, entities: &[&str]) -> Result<(), CatalogError> {
        self.defer_blob_push = false;
        self.flush_blob_store("poussée différée du plein texte")?;
        for e in entities {
            self.persist_meta_key(&format!("{FTS_PENDING}{e}"), "")?;
        }
        Ok(())
    }

    /// Reconstruct lexical materialization from persisted values only. No
    /// rechunking, derivation or model call: a committed initial batch can have
    /// lost its in-memory FTS tampon with the process. Every failure propagates.
    #[cfg(feature = "rag3db-native")]
    pub(crate) fn rebuild_lexical_cell_from_rows(&mut self, scope: &crate::scope::Scope) -> Result<(), CatalogError> {
        self.check_initialized()?;
        self.set_scope(scope.clone())?;
        let mut targets = BTreeMap::new();
        for entity in self.entity_configs.keys() {
            let target = self.forme().resolve_storage_target(entity, true)?;
            if target.default_signals.bm25() {
                targets.insert(target.parent_table.clone(), target.bm25_fields.clone());
            }
        }
        for (table, text_fields) in targets {
            let config = self.entity_configs.get(&table).ok_or_else(|| CatalogError::UnknownEntity(table.clone()))?;
            let mut fields: Vec<String> = config.fields.keys().cloned().collect();
            fields.extend([crate::scope::ORG_COLUMN.into(), crate::scope::PROJECT_COLUMN.into()]);
            fields.sort();fields.dedup();
            let returns = fields.iter().map(|field| format!("n.{field}")).collect::<Vec<_>>().join(", ");
            let offset = self.dialect.node_offset_expr("n");
            let query = format!("MATCH (n:{table}) WHERE n._org = $owned_org AND n._project = $owned_project RETURN {offset}, {returns}");
            let rows = self.conn.execute_with_params(&query, &[
                QueryParam::new("owned_org", CypherValue::String(scope.org.clone())),
                QueryParam::new("owned_project", CypherValue::String(scope.project.clone())),
            ]).map_err(|e| CatalogError::DbError(e.to_string()))?;
            let handle = self.ensure_fts_handle(&table, &text_fields, &crate::scope::fts_filter_fields())
                .ok_or_else(|| CatalogError::IndexPersistence(format!("no lexical handle for {table}")))?;
            let mut candidates = 0u64;
            for row in &rows.rows {
                if row.len() != fields.len()+1 {return Err(CatalogError::IndexPersistence("malformed persisted lexical row".into()))}
                let offset = row[0].as_i64().and_then(|n| u64::try_from(n).ok())
                    .ok_or_else(|| CatalogError::IndexPersistence("invalid lexical row offset".into()))?;
                let values = fields.iter().zip(&row[1..]).filter_map(|(field,value)| value.as_str().map(|value|(field.clone(),value.to_owned()))).collect::<Vec<_>>();
                // A row that is not a search candidate (2.12) has no document.
                if self.hors_candidats(&table, &values) {continue}
                candidates += 1;
                crate::fts_handle::upsert_document(&handle, &values, offset).map_err(CatalogError::IndexPersistence)?;
            }
            handle.commit_keeping_generation().map_err(CatalogError::IndexPersistence)?;
            if handle.num_docs()!=candidates {return Err(CatalogError::IndexPersistence(format!("lexical multiplicity mismatch for {table}")))}
        }
        self.flush_blob_store("owned lexical reconstruction")
    }

    /// **Le plein texte d'une table, refait depuis ses seules lignes** : l'index est retiré, puis
    /// chaque ligne (toutes cellules) y redevient un document, à son décalage, sans mise à jour,
    /// découpage ni modèle. Pour une table de versions de contenu, qui ne se met pas à jour.
    fn rebatir_le_plein_texte_d_une_table(&mut self, table: &str, champs_texte: &[String]) -> Result<(), CatalogError> {
        self.drop_fts_index(table);
        let config = self.entity_configs.get(table).ok_or_else(|| CatalogError::UnknownEntity(table.to_string()))?;
        let mut champs: Vec<String> = config.fields.keys().cloned().collect();
        champs.extend([crate::scope::ORG_COLUMN.into(), crate::scope::PROJECT_COLUMN.into()]);
        champs.sort();
        champs.dedup();
        let rendus = champs.iter().map(|c| format!("n.{c}")).collect::<Vec<_>>().join(", ");
        let decalage = self.dialect.node_offset_expr("n");
        let lignes = self
            .conn
            .execute(&format!("MATCH (n:{table}) RETURN {decalage}, {rendus}"))
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        let handle = self
            .ensure_fts_handle(table, champs_texte, &crate::scope::fts_filter_fields())
            .ok_or_else(|| CatalogError::IndexPersistence(format!("plein texte de {table} : index introuvable")))?;
        for ligne in &lignes.rows {
            let Some(decalage) = ligne.first().and_then(|v| v.as_i64()).and_then(|n| u64::try_from(n).ok()) else { continue };
            let valeurs: Vec<(String, String)> = champs
                .iter()
                .zip(&ligne[1..])
                .filter_map(|(c, v)| v.as_str().map(|v| (c.clone(), v.to_owned())))
                .collect();
            if self.hors_candidats(table, &valeurs) {
                continue;
            }
            crate::fts_handle::upsert_document(&handle, &valeurs, decalage).map_err(CatalogError::IndexPersistence)?;
        }
        handle.commit_keeping_generation().map_err(CatalogError::IndexPersistence)?;
        self.flush_blob_store("rebâti du plein texte d'une table de versions")
    }

    /// **Rebâtir depuis les lignes le plein texte resté sans blobs** après
    /// un arrêt pendant une première indexation : pour chaque entité
    /// marquée, l'index est refait par [`reindex`](Self::reindex), puis la
    /// marque levée. Rend les entités rebâties.
    pub fn rebuild_pending_fts(&mut self) -> Result<Vec<String>, CatalogError> {
        let pending = self.fts_pending_entities()?;
        for e in &pending {
            eprintln!("[rag3weaver] plein texte de « {e} » laissé sans blobs par un arrêt : reconstruction depuis les lignes");
            // **La table qui porte l'index** : sous un `searchIndex` à contenu partagé, les
            // documents de `Scope` sont ceux de `ScopeContent` (13 novembre 2026). Une version de
            // contenu ne se met pas à jour ; son plein texte se refait depuis ses lignes.
            match self.resolve_search_target(e) {
                Ok(t) if t.parent_table != *e => self.rebatir_le_plein_texte_d_une_table(&t.parent_table, &t.bm25_fields)?,
                _ => {
                    self.reindex(e)?;
                }
            }
            self.persist_meta_key(&format!("{FTS_PENDING}{e}"), "")?;
        }
        Ok(pending)
    }

    /// **Une transaction de l'appelant s'ouvre ou se ferme.** Tant qu'elle
    /// est ouverte, le catalogue n'émet aucun DDL (voir `in_transaction`).
    /// **Ouvrir un lot en transaction** (L3, page
    /// 12-octobre-2026-arbre-principal/02) : le DDL d'abord, hors de la
    /// transaction, puis BEGIN, et le plein texte en tampon. Rend `false`
    /// sans rien ouvrir pour un dialecte sans Cypher ou une transaction déjà
    /// ouverte : le lot se fait alors comme avant, instruction par
    /// instruction.
    pub fn begin_lot(&mut self) -> Result<bool, CatalogError> {
        if !self.dialect.capabilities().cypher || self.in_transaction {
            return Ok(false);
        }
        self.commencer_lot_atomique()?;
        Ok(true)
    }

    /// Le mécanisme L3, également utilisable par un graphe dont le contrat
    /// impose l'atomicité (les références vers des versions immuables).
    fn commencer_lot_atomique(&mut self) -> Result<(), CatalogError> {
        self.prepare_schema_for_ingest()?;
        self.conn.begin().map_err(|e| CatalogError::DbError(format!("BEGIN du lot : {e}")))?;
        self.set_in_transaction(true);
        self.fts_tampon = Some(Arc::new(crate::fts_tampon::TamponPleinTexte::default()));
        Ok(())
    }

    /// Une écriture logique, sa fermeture et son verdict : même L3 pour
    /// l'ingestion directe et le drain. Les autres ressources restent en file.
    fn ecrire_un_lot_atomique(
        &mut self,
        tables: Option<&HashSet<String>>,
        execute: impl FnOnce(&mut Self) -> Result<FlushResult, CatalogError>,
    ) -> Result<FlushResult, CatalogError> {
        let lot = match tables {
            Some(tables) => self.pending.extraire_les_tables(tables, &Self::bouts_des_relations(&self.config)),
            None => std::mem::take(&mut self.pending),
        };
        let mut hors_lot = std::mem::replace(&mut self.pending, lot);
        let outcome = match self.commencer_lot_atomique() {
            Err(error) => Err(error),
            Ok(()) => match execute(self) {
                Err(error) => { self.rollback_lot(); Err(error) }
                Ok(mut result) => {
                    if result.failed > 0 {
                        self.rollback_lot();
                        result.failed += result.processed;
                        result.processed = 0;
                        result.unchanged = 0;
                        result.rendu_pret = Some(crate::disponibilite::Disponibilites::AUCUNE);
                        for update in &mut result.update_results {
                            update.status = crate::records::UpdateStatus::Failed("lot de références annulé".into());
                            update.reembedded = false;
                            update.chunks_created = 0;
                            update.chunks_deleted = 0;
                        }
                        for delete in &mut result.delete_results {
                            delete.echec = Some("lot de références annulé".into());
                            delete.chunks_deleted = 0;
                            delete.relations_deleted = 0;
                        }
                        result.warnings.push("lot de références annulé ; versions et rattachements antérieurs conservés".into());
                    } else if let Err(error) = self.commit_lot() {
                        result.failed += 1;
                        result.rendu_pret = Some(crate::disponibilite::Disponibilites::AUCUNE);
                        result.warnings.push(error.to_string());
                    }
                    Ok(result)
                }
            }
        };
        self.pending.entities.append(&mut hors_lot.entities);
        self.pending.relations.append(&mut hors_lot.relations);
        self.pending.updates.append(&mut hors_lot.updates);
        self.pending.deletes.append(&mut hors_lot.deletes);
        self.pending.derivations.append(&mut hors_lot.derivations);
        // Le lot a pu annuler une marque écrite dans sa transaction. Le
        // bilan n'est complet qu'après remise des ressources hors lot.
        self.annoncer_travail_en_attente();
        outcome
    }

    /// Valider les lignes, rendre le plein texte durable, puis annoncer le lot.
    /// Une erreur après l'envoi du COMMIT ne prouve jamais une annulation :
    /// le catalogue est empoisonné et doit être rouvert avant toute reprise.
    pub fn commit_lot(&mut self) -> Result<(), CatalogError> {
        self.commit_lot_after_native(|| Ok(()))
    }

    pub(crate) fn commit_lot_after_native(
        &mut self,
        after_native: impl FnOnce() -> Result<(), CatalogError>,
    ) -> Result<(), CatalogError> {
        self.check_initialized()?;
        let tampon = self.fts_tampon.take();
        if let Err(error) = self.conn.commit() {
            self.invalidate_publication("COMMIT du lot : issue inconnue, réouverture requise");
            let rollback = self.conn.rollback();
            self.set_in_transaction(false);
            self.vider_les_caches_du_lot();
            let detail = match rollback {
                Ok(()) => error.to_string(),
                Err(rollback) => format!("{error}; ROLLBACK également en erreur : {rollback}"),
            };
            return Err(CatalogError::MustReopen(format!("COMMIT du lot : issue inconnue ; {detail}")));
        }
        self.set_in_transaction(false);
        let materialized = (|| {
            after_native()?;
            if let Some(t) = tampon {
                self.appliquer_le_tampon(t.prendre())?;
            }
            self.flush_blob_store("lot")
        })();
        if let Err(error) = materialized {
            self.jeter_les_evenements_retenus();
            self.invalidate_publication("lignes validées, plein texte non qualifié : réouverture requise");
            return Err(CatalogError::MustReopen(format!(
                "lignes validées, plein texte non qualifié : {error}"
            )));
        }
        self.publier_les_evenements_retenus();
        Ok(())
    }

    /// **Défaire un lot, sans empoisonner** : ROLLBACK, le tampon jeté (rien
    /// n'a touché lucivy), et les caches qui divergeraient de la base
    /// vidés. Le catalogue sert ensuite comme avant le lot.
    pub fn rollback_lot(&mut self) {
        let _ = self.conn.rollback();
        self.fts_tampon = None;
        self.set_in_transaction(false);
        self.vider_les_caches_du_lot();
    }

    /// Ce qui, en mémoire, a suivi les écritures d'un lot défait : un cache
    /// qui pointerait sur des décalages provisoires (ils resservent après le
    /// ROLLBACK), une session ou une file que la base n'a plus, une marque
    /// que le ROLLBACK a retirée.
    fn vider_les_caches_du_lot(&mut self) {
        if let Ok(mut c) = self.node_id_cache.write() {
            c.clear();
        }
        self.sessions_ouvertes.clear();
        self.pending = Default::default();
        self.proven_present = None;
        self.merge_in_transaction.clear();
        self.fresh_ingest = None;
        self.marque_posee = false;
        self.dette_publiee.clear();
        self.jeter_les_evenements_retenus();
    }

    /// Le plein texte d'un lot validé : les retraits d'abord, puis chaque
    /// ligne présente à son décalage final, relu par `_uuid`.
    fn appliquer_le_tampon(&self, a: crate::fts_tampon::Application) -> Result<(), CatalogError> {
        let err = |e: String| CatalogError::DbError(format!("plein texte du lot : {e}"));
        let mut touchees: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for (entity, offsets) in &a.retraits {
            let Some(h) = self.fts_handles.get(entity) else { continue };
            for o in offsets {
                h.delete_by_node_id(*o).map_err(|e| err(e.to_string()))?;
            }
            touchees.insert(entity.clone());
        }
        for (entity, lignes) in &a.presentes {
            let Some(h) = self.fts_handles.get(entity) else { continue };
            let uuids = CypherValue::List(lignes.iter().map(|(u, _)| CypherValue::String(u.clone())).collect());
            let q = self.dialect.select_node_ids(entity);
            let rows = self.conn.execute_with_params(&q, &[QueryParam::new("uuids", uuids)]).map_err(|e| err(e.to_string()))?;
            let decalages: HashMap<String, u64> = rows
                .rows
                .iter()
                .map(|r| {
                    let uuid = r.first().and_then(|v| v.as_str()).ok_or_else(|| err(format!("{entity} : UUID physique illisible")))?;
                    let id = r.get(1).ok_or_else(|| err(format!("{entity} : identifiant physique absent pour {uuid}")))?;
                    // select_node_ids rend table:offset en natif et row_id en SQL.
                    let offset = id.as_i64().and_then(|n| u64::try_from(n).ok())
                        .or_else(|| id.as_str().and_then(crate::node_id_cache::InternalNodeId::parse).map(|id| id.offset))
                        .ok_or_else(|| err(format!("{entity} : identifiant physique illisible pour {uuid}")))?;
                    Ok((uuid.to_string(), offset))
                })
                .collect::<Result<_, CatalogError>>()?;
            for (uuid, fields) in lignes {
                let Some(&offset) = decalages.get(uuid) else { continue };
                crate::fts_handle::reindex_document(h, fields, offset).map_err(|e| err(e.to_string()))?;
                if let Ok(mut c) = self.node_id_cache.write() {
                    if let Some(mut id) = c.get(uuid) {
                        id.offset = offset;
                        c.insert(uuid, id);
                    }
                }
            }
            touchees.insert(entity.clone());
        }
        for entity in &touchees {
            if let Some(h) = self.fts_handles.get(entity) {
                h.commit_keeping_generation().map_err(|e| err(e.to_string()))?;
            }
        }
        Ok(())
    }

    /// Une synchronisation par paquet en transaction commence ou finit (voir `packet_sync`).
    pub fn set_packet_sync(&mut self, actif: bool) {
        self.packet_sync = actif;
        // Une promesse déjà posée (par l'ouverture, le schéma, les métas d'avant la synchronisation : rien qui ait un
        // plein texte) prend le mode qui commence ; à la fin, elle redevient une promesse ordinaire.
        if self.fts_promise.load(std::sync::atomic::Ordering::SeqCst) && !self.lecture_seule {
            let promesse = if actif { format!("{}{PROMISE_IN_TRANSACTION}", self.fts_promise_token) } else { self.fts_promise_token.clone() };
            if let Err(e) = self.persist_meta_key(FTS_PROMISE, &promesse) {
                eprintln!("[rag3weaver] plein texte : la promesse ne se réécrit pas ({e}) ; une reprise la croira hors transaction");
            }
        }
    }

    pub fn set_in_transaction(&mut self, open: bool) {
        self.in_transaction = open;
        self.merge_in_transaction.clear();
    }

    /// **Les points de reprise du dataflow, dans une transaction** : coupés
    /// par défaut (levier 3 du chargement final, 5 octobre 2026). Une
    /// exécution dans la transaction d'un paquet n'a rien à reprendre — le
    /// paquet échoué est défait (ROLLBACK) et refait en entier —, et ses
    /// lignes d'état (`_DataflowNodeState`, `_DataflowExecution`, deux
    /// écritures par nœud) partiraient avec lui. `true` les garde, pour
    /// comparer. Hors transaction, rien ne change.
    pub fn set_checkpoints_in_transaction(&mut self, keep: bool) {
        self.checkpoints_in_transaction = keep;
    }

    /// Le magasin de points de reprise d'une exécution qui commence : aucun
    /// dans une transaction, sauf si on les y garde.
    fn checkpoint_store_for_execution(&self) -> Option<&Arc<dyn CheckpointStore>> {
        self.checkpoint_store.as_ref().filter(|_| !self.in_transaction || self.checkpoints_in_transaction)
    }

    /// **Rendre ce catalogue inutilisable**, comme après un point de reprise
    /// échoué : toutes les connexions de la base refusent ensuite tout, et
    /// [`must_reopen`](Self::must_reopen) donne `reason`. Après l'annulation
    /// d'une transaction, les caches en mémoire (modèles enregistrés, index
    /// plein texte ouverts, magasin de blobs préparé) gardent des écritures
    /// défaites : seule une réouverture les remet d'accord avec la base.
    pub fn poison(&self, reason: &str) {
        self.conn.poison(reason);
        if let Some(c) = &self.sync_conn {
            c.poison(reason);
        }
    }

    /// **La base se fermera sans point de reprise** (toutes ses connexions
    /// la partagent) : après l'annulation d'un paquet, un point de reprise
    /// sur l'état d'après un COPY annulé est ce que le banc voit ne pas finir
    /// (5 octobre 2026). Rien de validé ne l'attend que le journal ne porte
    /// déjà ; la réouverture repart du disque et du journal.
    pub fn close_without_checkpoint(&self) {
        self.conn.close_without_checkpoint();
    }

    fn open_fts_handles_for(&mut self, entity_names: &[String]) {
        let names: std::collections::HashSet<String> =
            entity_names.iter().cloned().collect();
        for name in names {
            // L'ingestion entretient la représentation physique de chaque
            // entité, y compris une version interne. L'association publique
            // ne doit ni détourner cet entretien ni cacher l'index source.
            if let Ok(target) = self.forme().resolve_storage_target(&name, true) {
                if target.default_signals.bm25() {
                    let table = target.parent_table.clone();
                    let fields = target.bm25_fields.clone();
                    if self.plein_texte_natif() {
                        // L'index vit avec les données : rien à ouvrir, rien à
                        // tenir à jour à côté, rien à écrire sur disque en
                        // double. On pose seulement l'index une fois.
                        //
                        // Et sur la table de **chunks**, pas sur l'entité : le
                        // trigramme ne rend pas de spans, donc l'unité indexée
                        // doit être celle qu'on veut montrer. C'est aussi celle
                        // que le vecteur classe, ce qui rend la fusion honnête.
                        let chunks = target.chunk_table.clone();
                        self.poser_index(
                            self.dialect.text_search_indexes(&chunks, &["_text".to_string()]),
                        );
                        let _ = &fields;
                    } else {
                        self.ensure_fts_handle(&table, &fields, &crate::scope::fts_filter_fields());
                    }
                }
            }
        }
    }

    /// `avec_embarquement` : inclure l'étage GPU, ou s'arrêter juste après que
    /// les chunks sont posés **et indexés en plein texte**.
    ///
    /// C'est la coupe des disponibilités. Ce qu'elle rend sans l'étage GPU :
    /// `data` et `textsearch`. Ce qu'elle laisse dû : `dense` et `sparse`, et
    /// cette dette n'est pas gardée en mémoire — elle est dans la base, sous la
    /// forme de chunks dont `_embed_hash` ou `_sparse_hash` est vide. Elle
    /// survit donc à un processus qui meurt, et elle s'interroge
    /// (`count_marqueur_manquant`).
    fn build_ingestion_graph(
        &mut self,
        lot: PendingWork,
        avec_embarquement: bool,
        avec_decoupage: bool,
    ) -> (
        DataflowGraph, ServiceRegistry, usize,
        Arc<Mutex<Vec<UpdateResult>>>, Arc<Mutex<Vec<DeleteResult>>>,
        // (chunks supprimés, chunks créés) par uuid, mesurés en aval
        Arc<Mutex<HashMap<String, (usize, usize)>>>,
        // les groupes qui n'ont pas abouti
        Arc<Mutex<Vec<crate::records::EchecDeGroupe>>>,
    ) {
        let avec_embarquement = self.peut_embarquer(avec_embarquement);
        // Le lot est choisi par l'appelant — la file entière, ou la fermeture
        // d'une cible. Ce graphe ne touche plus à `self.pending`.
        let mut pending = lot;
        let empty_results = || (
            DataflowGraph::new(), ServiceRegistry::new(), 0,
            Arc::new(Mutex::new(Vec::new())), Arc::new(Mutex::new(Vec::new())),
            Arc::new(Mutex::new(HashMap::new())),
            Arc::new(Mutex::new(Vec::new())),
        );
        if pending.is_empty() {
            return empty_results();
        }

        // Ouverture des index FTS des tables touchées par ce drain.
        {
            let names: Vec<String> =
                pending.entities.iter().map(|r| r.entity_name.clone()).collect();
            self.open_fts_handles_for(&names);
        }

        // ─── Conflict resolution: delete wins over update for same UUID ───
        if !pending.deletes.is_empty() && !pending.updates.is_empty() {
            let delete_set: std::collections::HashSet<(&str, &str)> = pending.deletes.iter()
                .map(|d| (d.entity_name.as_str(), d.uuid.as_str()))
                .collect();
            let before = pending.updates.len();
            pending.updates.retain(|u| !delete_set.contains(&(u.entity_name.as_str(), u.uuid.as_str())));
            let dropped = before - pending.updates.len();
            if dropped > 0 {
                eprintln!("[conflict-resolution] dropped {dropped} update(s) superseded by delete");
            }
        }

        let op_count = pending.total_count();
        let has_entities = !pending.entities.is_empty();
        let has_relations = !pending.relations.is_empty();
        let derivations = std::mem::take(&mut pending.derivations);
        let has_derivations = !derivations.is_empty();
        if has_derivations {
            // Les lignes dérivées naissent dans le graphe : leur index plein
            // texte doit être ouvert avant, comme pour les entités en file.
            let mut noms: Vec<String> = derivations.iter().map(|d| d.entity.clone()).collect();
            noms.sort();
            noms.dedup();
            self.open_fts_handles_for(&noms);
        }
        let has_deletes = !pending.deletes.is_empty();
        let has_updates = !pending.updates.is_empty();

        // Shared result containers — cloned Arcs returned to drain() for extraction
        let update_results: Arc<Mutex<Vec<UpdateResult>>> = Arc::new(Mutex::new(Vec::new()));
        // **Ce que le rechunkage a réellement fait**, par uuid : (supprimés, créés).
        // `UpdateRecordNode` ne peut pas le savoir — le rechunkage a lieu en aval —
        // et rendait donc deux zéros écrits en dur. Ils sont recollés ici.
        let chunk_counts: Arc<Mutex<HashMap<String, (usize, usize)>>> =
            Arc::new(Mutex::new(HashMap::new()));
        let delete_results: Arc<Mutex<Vec<DeleteResult>>> = Arc::new(Mutex::new(Vec::new()));

        // Collect updated entity names before pending.updates is moved
        let update_entity_tables: Vec<String> = if has_updates {
            pending.updates.iter()
                .map(|u| u.entity_name.clone())
                .collect::<std::collections::HashSet<_>>()
                .into_iter()
                .collect()
        } else {
            vec![]
        };

        // Le cache de découpe, s'il y a rechunkage ou dérivées à découper.
        if has_updates || has_derivations {
            self.warm_chunker_cache();
        }

        let mut graph = DataflowGraph::new();

        // ─── 0. DeleteRecordNode ────────────────────────────────────
        if has_deletes {
            // **Les suppressions validées au plein texte** : `delete_by_node_id`
            // n'est vu des lecteurs qu'au commit de la poignée, et aucun autre
            // nœud ne valide une table qui ne fait que perdre des lignes. Une
            // fin d'instantané qui ne retire que des scopes laissait leurs
            // documents vivants, puis perdus à la fermeture : des orphelins
            // (ticket recherche du 14 novembre 2026). Dans un lot, le nœud ne
            // fait rien, le tampon attend le COMMIT.
            let mut tables_effacees: Vec<String> = pending.deletes.iter().map(|d| d.entity_name.clone()).collect();
            tables_effacees.sort();
            tables_effacees.dedup();
            graph.add_node(Box::new(DeleteRecordNode::new("deletes"))).unwrap();
            graph.set_initial_input("deletes", "deletes",
                PortValue::new(BatchPayload::new(PortType::Deletes, pending.deletes)));
            graph.add_node(Box::new(FlushNode::new("deletes_flush", tables_effacees))).unwrap();
            graph.connect("deletes", "done", "deletes_flush", "trigger").unwrap();
        }

        // ─── 1. UpdateRecordNode ────────────────────────────────────
        if has_updates {
            graph.add_node(Box::new(UpdateRecordNode::new("updates"))).unwrap();
            graph.set_initial_input("updates", "updates",
                PortValue::new(BatchPayload::new(PortType::Updates, pending.updates)));
            if has_deletes {
                graph.connect("deletes", "done", "updates", "trigger").unwrap();
            }
        }

        // ─── 2. InsertRecordNode("inserts") — raw entities ─────────
        if has_entities {
            graph.add_node(Box::new(InsertRecordNode::new("inserts"))).unwrap();
            graph.set_initial_input("inserts", "entities",
                PortValue::new(BatchPayload::new(PortType::Entities, pending.entities)));
            // Ordering: deletes → updates → inserts
            if has_updates {
                graph.connect("updates", "done", "inserts", "trigger").unwrap();
            } else if has_deletes {
                graph.connect("deletes", "done", "inserts", "trigger").unwrap();
            }
        }

        // ─── 3. LinkRecordNode("links") — raw relations ────────────
        if has_relations {
            graph.add_node(Box::new(LinkRecordNode::new("links"))).unwrap();
            graph.set_initial_input("links", "relations",
                PortValue::new(BatchPayload::new(PortType::Relations, pending.relations)));
            if has_entities {
                graph.connect("inserts", "done", "links", "trigger").unwrap();
            }
        }

        // ─── 4. Rechunk pipeline (updated simple entities) ─────────
        //
        // **La coupe du découpage** (réconciliation, C5). Sans lui, la mise à
        // jour pose ses champs et son `_content_hash` neuf, et les chunks
        // restent ceux de l'ancien contenu : `_chunked_hash` le dit, et
        // `rattraper_le_decoupage` les retrouve. L'index plein texte de
        // l'entité, lui, est déjà réindexé par `UpdateRecordNode` — il ne
        // reste qu'à le committer.
        if has_updates && !avec_decoupage {
            self.peut_devoir_un_redecoupage = true;
            graph.add_node(Box::new(FlushNode::new("rechunk_flush", update_entity_tables.clone()))).unwrap();
            graph.connect("updates", "done", "rechunk_flush", "trigger").unwrap();
        }
        if has_updates && avec_decoupage {
            graph.add_node(Box::new(RechunkDeleteNode::new("rechunk_delete"))).unwrap();
            graph.connect("updates", "rechunk_entities", "rechunk_delete", "entities").unwrap();

            graph.add_node(Box::new(ChunkRecordNode::new("rechunk_chunk"))).unwrap();
            graph.connect("rechunk_delete", "entities", "rechunk_chunk", "entities").unwrap();

            graph.add_node(Box::new(InsertRecordNode::new("rechunk_insert"))).unwrap();
            graph.connect("rechunk_chunk", "chunks", "rechunk_insert", "entities").unwrap();

            graph.add_node(Box::new(LinkRecordNode::new("rechunk_link"))).unwrap();
            graph.connect("rechunk_chunk", "chunk_links", "rechunk_link", "relations").unwrap();
            graph.connect("rechunk_insert", "done", "rechunk_link", "trigger").unwrap();

            // Le marqueur de découpage, après les liens.
            graph.add_node(Box::new(MarquerDecoupeNode::new("rechunk_marquer"))).unwrap();
            graph.connect("rechunk_chunk", "parents", "rechunk_marquer", "entities").unwrap();
            graph.connect("rechunk_link", "done", "rechunk_marquer", "trigger").unwrap();

            // Signals resolved per-entity inside EmbedNode via entity_configs service.
            // The fallback signal here is unused when entity_configs is registered.
            //
            // **Le seul nœud d'embarquement qui n'est pas une feuille** : le
            // flush FTS attend sa fin. Quand on coupe avant l'embarquement, le
            // flush prend donc son déclencheur en amont — sinon il ne partirait
            // jamais et l'index plein texte resterait dans le tampon, ce qui
            // est précisément la disponibilité qu'on cherche à rendre.
            graph.add_node(Box::new(FlushNode::new("rechunk_flush", update_entity_tables))).unwrap();
            if avec_embarquement {
                graph.add_node(Box::new(EmbedNode::new("rechunk_embed", search::SearchSignals::BM25, 32))).unwrap();
                graph.connect("rechunk_insert", "inserted", "rechunk_embed", "entities").unwrap();
                graph.connect("rechunk_link", "done", "rechunk_embed", "trigger").unwrap();
                graph.connect("rechunk_embed", "done", "rechunk_flush", "trigger").unwrap();
            } else {
                graph.connect("rechunk_link", "done", "rechunk_flush", "trigger").unwrap();
            }
        }

        // ─── Services ──────────────────────────────────────────────
        // **Les entités dérivées** (doc du 7 septembre 2026) : rendues après
        // que tout ce dont elles dépendent est posé, puis la chaîne de
        // n'importe quelle entité — insertion, lien vers la racine, découpe,
        // embarquement, plein texte.
        if has_derivations {
            let tables_derivees: Vec<String> = {
                let mut t: Vec<String> = derivations.iter().map(|d| d.entity.clone()).collect();
                t.sort();
                t.dedup();
                t
            };
            graph.add_node(Box::new(crate::dataflow::derive_nodes::DeriveNode::new("derive"))).unwrap();
            graph.set_initial_input("derive", "derivations",
                PortValue::new(BatchPayload::new(PortType::Derivations, derivations)));
            for (amont, present) in [("links", has_relations), ("inserts", has_entities), ("updates", has_updates), ("deletes", has_deletes)] {
                if present {
                    graph.connect(amont, "done", "derive", "trigger").unwrap();
                    break;
                }
            }
            graph.add_node(Box::new(InsertRecordNode::new("derive_insert"))).unwrap();
            graph.connect("derive", "entities", "derive_insert", "entities").unwrap();
            graph.add_node(Box::new(LinkRecordNode::new("derive_link"))).unwrap();
            graph.connect("derive", "relations", "derive_link", "relations").unwrap();
            graph.connect("derive_insert", "done", "derive_link", "trigger").unwrap();

            graph.add_node(Box::new(ChunkRecordNode::new("derive_chunk"))).unwrap();
            graph.connect("derive_insert", "inserted", "derive_chunk", "entities").unwrap();
            graph.add_node(Box::new(InsertRecordNode::new("derive_chunk_insert"))).unwrap();
            graph.connect("derive_chunk", "chunks", "derive_chunk_insert", "entities").unwrap();
            graph.add_node(Box::new(LinkRecordNode::new("derive_chunk_link"))).unwrap();
            graph.connect("derive_chunk", "chunk_links", "derive_chunk_link", "relations").unwrap();
            graph.connect("derive_chunk_insert", "done", "derive_chunk_link", "trigger").unwrap();
            graph.add_node(Box::new(MarquerDecoupeNode::new("derive_marquer"))).unwrap();
            graph.connect("derive_chunk", "parents", "derive_marquer", "entities").unwrap();
            graph.connect("derive_chunk_link", "done", "derive_marquer", "trigger").unwrap();
            graph.add_node(Box::new(FlushNode::new("derive_flush", tables_derivees))).unwrap();
            if avec_embarquement {
                graph.add_node(Box::new(EmbedNode::new("derive_embed", search::SearchSignals::HYBRID, 32))).unwrap();
                graph.connect("derive_chunk_insert", "inserted", "derive_embed", "entities").unwrap();
                graph.connect("derive_chunk_link", "done", "derive_embed", "trigger").unwrap();
                graph.connect("derive_embed", "done", "derive_flush", "trigger").unwrap();
            } else {
                if self.embedder.is_some() {
                    self.peut_devoir_un_embarquement = true;
                }
                graph.connect("derive_chunk_link", "done", "derive_flush", "trigger").unwrap();
            }
        }

        let mut services = ServiceRegistry::new();
        let canal = self.enregistrer_les_services_d_ingestion(&mut services);

        // Ce que seul ce graphe partage entre ses nœuds : les résultats des
        // mises à jour et des suppressions, mesurés en aval.
        services.register("update_results", update_results.clone());
        services.register("chunk_counts", chunk_counts.clone());
        services.register("delete_results", delete_results.clone());

        // chunker_cache : ChunkRecordNode (rechunkage, dérivées)
        if has_updates || has_derivations {
            services.register("chunker_cache", Arc::new(std::mem::take(&mut self.chunker_cache)));
        }
        if let Some(ref fail_node) = self.fail_node {
            services.register("fail_node", fail_node.clone());
        }

        (graph, services, op_count, update_results, delete_results, chunk_counts, canal)
    }

    /// Drain all pending operations via the dataflow runtime with checkpoint persistence.
    /// Vide la file **jusqu'à** ce que les disponibilités demandées soient
    /// tenues, et pas au-delà.
    ///
    /// `dense` ou `sparse` demandés ⇒ l'étage GPU est du voyage. Sinon on
    /// s'arrête quand les chunks sont posés et indexés en plein texte, et le
    /// reste devient une dette interrogeable dans la base.
    pub fn drain_jusqu_a(&mut self, exige: crate::disponibilite::Disponibilites) -> FlushResult {
        self.drainer(exige.dense() || exige.sparse(), Self::decoupage_pour(exige), None)
    }

    /// Le découpage est du voyage dès que le plein texte ou un vecteur est
    /// exigé ; la donnée seule s'en passe et le laisse en dette.
    const fn decoupage_pour(exige: crate::disponibilite::Disponibilites) -> bool {
        exige.plein_texte() || exige.dense() || exige.sparse()
    }

    /// Le drain complet, étage GPU compris. C'est le contrat historique, et il
    /// ne bouge pas : tout appelant qui écrivait `drain()` obtient la même
    /// chose qu'avant.
    pub fn drain(&mut self) -> FlushResult {
        self.drainer(true, true, None)
    }

    /// **Les chargements en masse refusés depuis le dernier appel**, et leur
    /// cause : chacun a été repris par le chemin lent, ce qui est juste mais
    /// coûteux. Vide quand tout est passé par COPY ou n'en relevait pas.
    pub fn take_bulk_load_refusals(&mut self) -> Vec<String> {
        std::mem::take(&mut self.replis_en_masse)
    }

    /// **The links dropped for lack of an end** since the last call, and the count back to zero: a link whose start
    /// or end is in no table is not written. A report puts it beside its `failed`.
    pub fn take_dangling_links(&self) -> usize {
        self.dangling_links.swap(0, std::sync::atomic::Ordering::Relaxed)
    }

    /// Relevés au seul endroit où les avertissements des nœuds sont
    /// ramassés, pour qu'aucun chemin de drain n'y échappe.
    fn relever_les_replis(&mut self, avertissements: &[String]) {
        self.replis_en_masse.extend(
            avertissements.iter().filter(|w| w.contains(crate::dataflow::record_nodes::REPLI_EN_MASSE)).cloned(),
        );
    }

    /// **Draine la fermeture d'une cible**, jusqu'aux disponibilités demandées,
    /// et laisse en file ce qui n'est pas en lien avec elle.
    ///
    /// C'est le drain d'un lecteur : ce dont sa lecture dépend, et rien
    /// d'autre. Voir [`Catalog::fermeture`] pour ce que « en lien » veut dire.
    pub fn drain_de(
        &mut self,
        cible: &str,
        exige: crate::disponibilite::Disponibilites,
    ) -> FlushResult {
        self.drainer(exige.dense() || exige.sparse(), Self::decoupage_pour(exige), Some((cible, false)))
    }

    /// `cible` : `None` draine la file entière ; `Some((graine, pour_ecrire))`
    /// n'emporte que sa fermeture et **remet le reste en file**.
    fn drainer(
        &mut self,
        avec_embarquement: bool,
        avec_decoupage: bool,
        cible: Option<(&str, bool)>,
    ) -> FlushResult {
        // Une nouvelle version et son rattachement font une seule écriture
        // logique. Composer L3 conserve aussi le suivi de rendu et le tampon
        // plein texte si un nœud échoue ; jamais un lien neuf à moitié posé.
        let fermeture = cible.map(|(graine, ecriture)| self.fermeture(graine, ecriture));
        let references_immuables = self.pending.derivations.iter().any(|d| {
            fermeture.as_ref().is_none_or(|tables| tables.contains(&d.entity)) &&
            self.entity_configs.get(&d.entity).and_then(|c| c.derived.as_ref())
                .is_some_and(|cfg| matches!(cfg.identity, crate::config::DerivedIdentity::Content { .. }))
        });
        if references_immuables && !self.in_transaction {
            return self.ecrire_un_lot_atomique(fermeture.as_ref(), |catalog| {
                Ok(catalog.drainer(avec_embarquement, avec_decoupage, None))
            }).unwrap_or_else(|error| FlushResult {
                failed: 1, warnings: vec![error.to_string()],
                rendu_pret: Some(crate::disponibilite::Disponibilites::AUCUNE), ..Default::default()
            });
        }

        // Le journal de ce drain seulement.
        self.journal_des_ecritures.prendre();
        let avec_embarquement = self.peut_embarquer(avec_embarquement);
        if !avec_embarquement && self.embedder.is_some() && self.has_pending() {
            // On s'apprête à poser des chunks sans les embarquer : la dette
            // naît ici, et l'indice la note.
            self.peut_devoir_un_embarquement = true;
        }
        // **Le filet.** La marque se pose aux points d'entrée qui mettent en
        // file ; si un chemin l'a oubliée, on la pose ici et on le **dit** —
        // un oubli doit se voir, pas produire un lecteur qui croit la base à
        // jour. `build_ingestion_graph` a déjà pris la file, donc on regarde
        // avant.
        let avait_du_travail = !self.pending.is_empty();
        if avait_du_travail && !self.marque_posee {
            self.emit_event(CatalogEvent::Warning {
                context: "marque_ingestion".into(),
                message: "du travail était en file sans marque publiée — un chemin de \
                          mise en file ne l'annonce pas ; posée ici par sécurité"
                    .into(),
            });
            self.annoncer_travail_en_attente();
        }

        // Le même profil que les nœuds, par phase du drain lui-même : sur le
        // cœur C++ (6 septembre 2026), trois secondes d'un drain de liens
        // n'étaient dans aucun nœud.
        let profil_phases = crate::ingest_profile::enabled();
        let mut horloge = std::time::Instant::now();
        // Chaque phase s'enregistre (la ligne [montre] la nomme) ; elle ne
        // s'imprime que sous la variable.
        let phase = |nom: &'static str, horloge: &mut std::time::Instant| {
            crate::ingest_profile::add(nom, *horloge);
            if profil_phases {
                eprintln!("[drain-profile] {:>6} ms  {nom}", horloge.elapsed().as_millis());
            }
            *horloge = std::time::Instant::now();
        };

        // Ce que ce drain emporte : tout, ou la fermeture d'une cible.
        let lot = match cible {
            None => std::mem::take(&mut self.pending),
            Some((graine, pour_ecrire)) => {
                let tables = self.fermeture(graine, pour_ecrire);
                let bouts = Self::bouts_des_relations(&self.config);
                self.pending.extraire_les_tables(&tables, &bouts)
            }
        };
        phase("drain · extraction du lot", &mut horloge);
        // Ce que ce lot écrit (créations et mises à jour), pour la marque à
        // l'écriture une fois le drain réussi.
        let mut ecrites: HashMap<String, Vec<String>> = HashMap::new();
        for rec in &lot.entities {
            if let Some(uuid) = rec.data.get("_uuid").and_then(|v| v.as_str()) {
                ecrites.entry(rec.entity_name.clone()).or_default().push(uuid.to_string());
            }
        }
        for upd in &lot.updates {
            ecrites.entry(upd.entity_name.clone()).or_default().push(upd.uuid.clone());
        }
        let (mut graph, services, op_count, update_results, delete_results, chunk_counts, canal) =
            self.build_ingestion_graph(lot, avec_embarquement, avec_decoupage);
        phase("drain · construction du graphe", &mut horloge);
        if graph.nodes.is_empty() {
            // La marque dit ce qui reste — rien, ou ce que d'autres cibles
            // doivent encore.
            self.annoncer_travail_en_attente();
            return FlushResult::default();
        }

        let node_count = graph.nodes.len();
        let runtime = DataflowRuntime::with_services(node_count + 20, services);
        // S'abonner **avant** d'exécuter, sinon on ne voit rien.
        let mut ecoute = runtime.subscribe();
        // Le même profil par nœud que l'ingestion, sous la même variable :
        // un drain de liens qui prend 1,6 s sans ventilation n'a pas de suite.
        // Sous la variable, ou pendant un `ingest_profile::record` sur ce fil :
        // la ligne [montre] veut la suppression et la résolution des liens.
        let mut profil = (crate::ingest_profile::enabled() || crate::ingest_profile::recording()).then(|| runtime.subscribe());

        // Generate deterministic execution_id from graph hash + timestamp
        let graph_def = graph.to_definition();
        let execution_id = crate::dataflow::checkpoint::execution_id("drain", &graph_def.hash());
        phase("drain · runtime et abonnements", &mut horloge);

        let mode = self.config.checkpoint_mode;
        let result = match (self.checkpoint_store_for_execution(), mode) {
            (Some(store), crate::config::CheckpointMode::Full | crate::config::CheckpointMode::Operations) => runtime
                .execute_with_checkpoint_mode(&mut graph, store.as_ref(), &execution_id, mode),
            _ => runtime.execute(&mut graph),
        };
        phase("drain · exécution", &mut horloge);

        if let Some(rx) = profil.as_mut() {
            let mut par_noeud: Vec<(String, u64)> = Vec::new();
            while let Ok(event) = rx.try_recv() {
                if let crate::dataflow::DataflowEvent::NodeCompleted { node, duration_ms, metrics, .. } = event {
                    let extra: Vec<String> = metrics.iter().map(|(k, v)| format!("{k}={v}")).collect();
                    par_noeud.push((format!("{node} {}", extra.join(" ")), duration_ms));
                }
            }
            par_noeud.sort_by(|a, b| b.1.cmp(&a.1));
            for (noeud, ms) in &par_noeud {
                let nom = noeud.split(' ').next().unwrap_or(noeud);
                crate::ingest_profile::add_duration(crate::ingest_profile::drain_stage(nom), std::time::Duration::from_millis(*ms));
            }
            if crate::ingest_profile::enabled() {
                for (noeud, ms) in par_noeud {
                    eprintln!("[drain-profile] {ms:>6} ms  {noeud}");
                }
            }
        }

        // Dans les deux branches : un drain qui échoue a d'autant plus de
        // raisons d'avoir prévenu avant de mourir.
        let avertissements = ramasser_les_avertissements(&mut ecoute);
        self.relever_les_replis(&avertissements);
        let echecs = Self::relever_les_echecs(&canal);

        let reussi = result.is_ok();
        let mut outcome = match result {
            Ok(_output) => {
                self.drain_counters.total_processed += op_count;
                self.drain_counters.flush_count += 1;
                // Extract results from shared services
                let mut updates = std::mem::take(
                    &mut *update_results.lock().unwrap_or_else(|e| e.into_inner()),
                );
                // **Les comptes de chunks, recollés.** Ils sont mesurés en aval
                // du nœud qui construit `UpdateResult` ; sans cette couture, les
                // deux champs valaient toujours zéro — un nombre présenté comme
                // une mesure et qui n'en était pas une. C'est aussi ici que
                // l'événement part, pour qu'il ne porte pas les mêmes zéros.
                // Plus rien n'attend chez nous — si c'est vrai de **toute** la
                // file, pas seulement du lot de ce drain. Effacé **avant** de
                // rendre, pour qu'un lecteur qui regarde juste après voie la
                // base à jour.
                // Un drain borné laisse le reste : la marque le dit table
                // par table, et son horodatage se rafraîchit au passage.
                self.annoncer_travail_en_attente();
                phase("drain · marque et avertissements", &mut horloge);
                let comptes = std::mem::take(
                    &mut *chunk_counts.lock().unwrap_or_else(|e| e.into_inner()),
                );
                for u in &mut updates {
                    if let Some((supprimes, crees)) = comptes.get(&u.uuid) {
                        u.chunks_deleted = *supprimes;
                        u.chunks_created = *crees;
                    }
                }
                for u in &updates {
                    if matches!(u.status, crate::records::UpdateStatus::Updated) && u.found {
                        self.publier(CatalogEvent::EntityUpdated {
                            entity: u.entity.clone(),
                            uuid: u.uuid.clone(),
                            reembedded: u.reembedded,
                            chunks_created: u.chunks_created,
                            chunks_deleted: u.chunks_deleted,
                        });
                    }
                }
                let deletes = std::mem::take(
                    &mut *delete_results.lock().unwrap_or_else(|e| e.into_inner()),
                );
                let journal = self.journal_des_ecritures.prendre();
                self.publier_le_journal(journal, &updates, &deletes);
                let inchanges = updates
                    .iter()
                    .filter(|u| u.status == crate::records::UpdateStatus::Unchanged)
                    .count();
                let mut res = FlushResult {
                    processed: op_count,
                    failed: 0,
                    unchanged: inchanges,
                    warnings: avertissements,
                    // Ce que ce drain a rendu prêt, et pas plus. Sans l'étage
                    // GPU, les chunks sont posés et trouvables en plein texte ;
                    // leur embarquement reste dû, dans la base.
                    rendu_pret: Some(if avec_embarquement {
                        crate::disponibilite::Disponibilites::TOUT
                    } else if avec_decoupage {
                        crate::disponibilite::Disponibilites::RECHERCHE_TEXTE
                    } else {
                        crate::disponibilite::Disponibilites::DONNEE
                    }),
                    update_results: updates,
                    // La file ne consulte pas la mise de côté : seule
                    // `ingest_entities` rend une ligne depuis sa copie.
                    restored: Vec::new(),
                    delete_results: deletes,
                };
                // **Les comptes cessent de mentir** : ce que les nœuds ont
                // consigné en échec quitte `processed`, retire sa
                // disponibilité de `rendu_pret`, et se dit.
                res.absorber_les_echecs(&echecs);
                self.drain_counters.total_failed += res.failed;
                res
            }
            Err(e) => {
                // **Un graphe tombé a pu écrire** : rien ne défait les nœuds
                // terminés, que le point de reprise garde pour la reprise. Ce
                // qu'ils ont écrit s'annonce — retenu sous une transaction, que
                // son rollback jette ; la reprise n'annoncera que les siens.
                let updates = std::mem::take(&mut *update_results.lock().unwrap_or_else(|e| e.into_inner()));
                let deletes = std::mem::take(&mut *delete_results.lock().unwrap_or_else(|e| e.into_inner()));
                let journal = self.journal_des_ecritures.prendre();
                self.publier_le_journal(journal, &updates, &deletes);
                eprintln!("[rag3weaver] drain FAILED: {e}");
                self.emit_event(CatalogEvent::Error {
                    context: "drain".to_string(),
                    message: format!("ingestion dataflow failed: {e}"),
                });
                self.drain_counters.total_failed += op_count;
                self.drain_counters.flush_count += 1;
                let mut res = FlushResult {
                    processed: 0,
                    failed: op_count,
                    warnings: avertissements,
                    ..Default::default()
                };
                // Le graphe est tombé ; ce que les nœuds avaient consigné avant
                // se dit quand même — sans recompter : tout est déjà en échec.
                for e in &echecs {
                    res.warnings.push(format!("{} : « {} » — {}", e.noeud, e.table, e.cause));
                }
                res
            }
        };

        // Both branches: on failure the graph may still have committed some
        // index files before dying, and pushing them is what the write-through
        // store did anyway. What's not flushed here is retried at the next
        // boundary, never dropped.
        if reussi {
            for (entite, uuids) in &ecrites {
                if let Err(e) = self.marquer_les_ecritures(entite, uuids) {
                    outcome.warnings.push(format!("marque à l'écriture ({entite}) : {e}"));
                }
            }
        }
        if let Err(e) = self.flush_blob_store("drain") {
            // The records may already be written; persistence is a separate failed
            // operation. Never advertise ready indexes after an unsuccessful flush.
            outcome.failed += 1;
            outcome.rendu_pret = Some(crate::disponibilite::Disponibilites::AUCUNE);
            outcome.warnings.push(e.to_string());
        }
        self.signaler_les_troncatures("drain");

        // **Le rattrapage opportuniste** (réconciliation, A4). Qui paie déjà
        // une passe GPU solde aussi la dette d'hier — celle que des coupes ont
        // laissée dans la base, sur **toutes** les tables, bornée par passe.
        // C'est ce qui tient lieu de tick tant qu'aucun processus ne garde un
        // catalogue en vie : l'embarquement se groupe là où le GPU tourne
        // déjà, et un lecteur qui n'exige pas le dense ne le paie jamais.
        //
        // **Seulement sur le drain complet** (`drain()`, sans cible) : c'est le
        // point de regroupement que Lucie décrit, « un plus gros tick qui
        // regroupe en un checkpoint ». Un drain borné à une fermeture ne paie
        // que sa fermeture — un écrivain qui exige le GPU pour son entité ne
        // règle pas la dette d'un autre, ce serait le couplage que
        // l'invariant interdit.
        if cible.is_none() && avec_embarquement && outcome.failed == 0 && self.peut_devoir_un_embarquement && !self.in_transaction {
            // Le compte d'un rattrapage réussi n'est pas un avertissement :
            // c'est du travail normal, et la dette restante s'interroge
            // (`count_marqueur_manquant`). Seul l'échec se dit.
            if let Err(e) = self.embarquer_le_retard(
                crate::disponibilite::Disponibilites::TOUT,
                RATTRAPAGE_PAR_PASSE,
                None,
            ) {
                self.emit_event(CatalogEvent::Warning {
                    context: "rattrapage".to_string(),
                    message: format!(
                        "le rattrapage d'embarquement a échoué ({e}) : des chunks restent \
                         sans vecteur ; le prochain drain ou une recherche exigeant « dense » \
                         le retentera"
                    ),
                });
            }
        }
        outcome
    }

    /// Dit ce que le modèle d'embarquement a **coupé** depuis le dernier
    /// compte rendu.
    ///
    /// Une troncature n'échoue pas : le texte amputé est embarqué et indexé
    /// sous le nom du texte entier, et une recherche sur la part coupée rend
    /// « ça n'existe pas » pour un contenu qui existe. Rien ne casse, et c'est
    /// pour ça que ça coûte cher.
    ///
    /// Le chiffre est parlant : le MiniLM multilingue tronque à **128 jetons**
    /// par défaut, quand la taille de chunk vaut 1 500 caractères — soit à peu
    /// près le tiers gardé sur de la prose, moins sur du code.
    ///
    /// **Ce n'est pas la correction**, c'est le refus de se taire. La
    /// correction est de dériver la taille de chunk de la limite du modèle
    /// (idée de février, jamais tenue) ; elle change une surface de
    /// configuration, donc elle ne se décide pas ici.
    fn signaler_les_troncatures(&mut self, contexte: &str) {
        let Some(embedder) = &self.embedder else { return };
        // **Texts cut in characters by a service client** (banc ticket, 16 November
        // 2026) : what was past the cap was not embedded either, and the journal says so.
        if let Some((total, cap)) = embedder.char_truncations() {
            if total > self.char_truncations_reported {
                let fresh = total - self.char_truncations_reported;
                self.char_truncations_reported = total;
                let nom = embedder.name().to_string();
                self.emit_event(CatalogEvent::Warning {
                    context: contexte.to_string(),
                    message: format!(
                        "{fresh} texte(s) coupé(s) à {cap} caractères avant l'envoi au service « {nom} » \
                         (son max_chars_per_text) : ce qui dépassait n'a pas été embarqué, et n'est donc pas \
                         trouvable par le vecteur ; la ligne, elle, est complète en base."
                    ),
                });
            }
        }
        let Some(embedder) = &self.embedder else { return };
        let Some((total, limite)) = embedder.troncatures() else {
            return;
        };
        if total <= self.troncatures_signalees {
            return;
        }
        let neuves = total - self.troncatures_signalees;
        self.troncatures_signalees = total;
        let nom = embedder.name().to_string();
        self.emit_event(CatalogEvent::Warning {
            context: contexte.to_string(),
            message: format!(
                "{neuves} texte(s) tronqué(s) à {limite} jetons par « {nom} » : ce qui \
                 dépassait n'a pas été embarqué, et n'est donc pas trouvable par le \
                 vecteur — alors que la ligne, elle, est complète en base. Réduisez la \
                 taille de chunk de l'entité, ou prenez un modèle à fenêtre plus large."
            ),
        });
    }

    /// L'index plein texte ouvert dont le dossier porte ce nom (la clé de sa marque en base).
    fn handle_of_folder(&self, key: &str) -> Option<Arc<lucivy_core::sharded_handle::ShardedHandle>> {
        self.fts_handles
            .iter()
            .find(|(table, _)| self.scope.index_name(&crate::fts_handle::fts_index_name(table)) == key)
            .map(|(_, h)| h.clone())
    }

    /// Relâche, dans l'index de ce dossier, les générations sous `g`, que la base a validée (lucivy 4.4). Leurs
    /// fichiers partent au ramasse-miettes suivant. Un échec se dit, et ne défait rien : la place revient au suivant.
    fn release_below_in(&self, key: &str, g: u64) {
        if let Some(h) = self.handle_of_folder(key) {
            if h.is_tagged() {
                if let Err(e) = h.release_below(g) {
                    eprintln!("[rag3weaver] plein texte {key} : relâcher sous la génération {g} : {e}");
                }
            }
        }
    }

    /// **Back to the generation the base validated, after a failed `commit_tagged`** (ticket of 30 November 2026).
    /// The generation is read where the opening guard reads it (`fts_generation:<folder>`). Says what happened, for
    /// the error the caller returns. When the revert fails, or when the base validated no generation the index keeps,
    /// the entity is marked to rebuild: the next opening throws the folder away and rebuilds it from the rows, instead
    /// of serving what the failed commit left.
    fn revert_after_failed_tagged_commit(
        &self,
        storage: &crate::fts_directory::FtsShardStorage,
        handle: &lucivy_core::sharded_handle::ShardedHandle,
    ) -> String {
        let key = storage.key();
        let validated = self.read_meta_key(&format!("fts_generation:{key}"));
        let reverted = match &validated {
            Ok(Some(v)) => match v.parse::<u64>() {
                Ok(g) => match handle.revert_to(g) {
                    Ok(()) => return format!("index revenu à la génération {g}, celle que la base a validée"),
                    Err(e) => format!("retour à la génération {g} validée par la base impossible ({e})"),
                },
                Err(e) => format!("génération validée par la base illisible ({v:?} : {e}), pas de retour"),
            },
            Ok(None) => "la base n'a validé aucune génération de cet index, pas de retour".to_string(),
            Err(e) => format!("génération validée par la base illisible ({e}), pas de retour"),
        };
        let entity = self
            .fts_handles
            .keys()
            .find(|table| self.scope.index_name(&crate::fts_handle::fts_index_name(table)) == key)
            .and_then(|table| self.entity_of_fts_table(table));
        match entity {
            Some(e) => match self.mark_fts_pending(&[e.as_str()]) {
                Ok(()) => format!("{reverted} — {e} marqué à rebâtir"),
                Err(err) => format!("{reverted} — et la marque « à rebâtir » de {e} a échoué ({err})"),
            },
            None => format!("{reverted} — entité de l'index {key} introuvable, rien de marqué"),
        }
    }

    /// **Après le COMMIT durable d'un paquet** (lucivy 4.4, (A)) : dans chaque index en fichiers, les générations sous
    /// celle que la base vient de valider partent. Ne pas l'appeler avant que le COMMIT soit durable : une mort
    /// laisserait la base nommer une génération effacée.
    pub fn release_validated_generations(&self) {
        for storage in &self.fts_files {
            let key = storage.key();
            if let Some(g) = self.read_meta_key(&format!("fts_generation:{key}")).ok().flatten().and_then(|v| v.parse::<u64>().ok()) {
                self.release_below_in(&key, g);
            }
        }
    }

    /// Push buffered index blobs to the database, at a commit boundary.
    ///
    /// Return failures to the caller as well as emitting an event. Retaining
    /// pending blobs permits retry but does not mean the index is durable.
    fn flush_blob_store(&self, context: &str) -> Result<(), CatalogError> {
        // Dans un lot en transaction : rien à synchroniser, le plein texte
        // attend le COMMIT (`commit_lot`).
        if self.fts_tampon.is_some() {
            return Ok(());
        }
        // Le mode fichiers : la génération du plein texte rendue durable ici,
        // là où les blobs seraient poussés — une fois, pas un `fsync` par
        // fichier.
        // Un lecteur ne marque rien : la génération est l'affaire de
        // l'écrivain, et une marque posée par un lecteur ferait croire juste
        // un dossier qu'il n'a pas rebâti.
        if !self.fts_files.is_empty() && !self.lecture_seule {
            tuer_avant_la_synchronisation_du_plein_texte();
            let t = std::time::Instant::now();
            // **Trois phases pour toutes les entités ensemble** (30 novembre 2026 : une écriture qui touchait quatre ou
            // cinq entités les synchronisait l'une après l'autre). Pour chaque index, l'ordre reste celui du 21 novembre :
            // son commit étiqueté, puis la synchronisation, puis sa marque.
            //
            // (a) **L'index étiqueté de la génération à venir** (lucivy 4.4, décision (A) du 21 novembre 2026) : ses
            // fichiers de génération s'écrivent avant la synchronisation, et partent avec elle. lucivy garde alors
            // toute génération au-dessus de celle que la base a validée : un arrêt ou un ROLLBACK avant la validation
            // revient à elle à l'ouverture, sans rebâti.
            for storage in &self.fts_files {
                if storage.pending_writes() > 0 {
                    if let Some(h) = self.handle_of_folder(&storage.key()) {
                        let g = storage.next_generation();
                        // A failed tagged commit may have committed the fragments: the index goes back to the
                        // generation the base validated before the error is returned. Otherwise lucivy's `close()`
                        // commits them under the current generation, and the next opening serves their documents.
                        if let Err(e) = h.commit_tagged(g).and_then(|()| fail_after_tagged_commit(storage.path())) {
                            let back = self.revert_after_failed_tagged_commit(storage, &h);
                            return Err(CatalogError::IndexPersistence(format!("plein texte ({context}) : génération {g} : {e} ; {back}")));
                        }
                    }
                }
            }
            // (b) Une seule synchronisation : les fichiers de tous les index ensemble, puis leurs dossiers.
            let storages: Vec<&crate::fts_directory::FtsShardStorage> = self.fts_files.iter().map(|s| s.as_ref()).collect();
            let ecrits = crate::fts_directory::sync_generations(&storages)
                .map_err(|e| CatalogError::IndexPersistence(format!("plein texte ({context}) : {e}")))?;
            if ecrits.iter().any(|n| *n > 0) {
                tuer_apres_la_synchronisation_avant_les_marques();
            }
            // (c) Les marques des index qui ont écrit : le dossier d'abord, durable ; la base ensuite, sur la même
            // connexion que les lignes (validée avec elles sous la transaction par paquet).
            for (storage, n) in self.fts_files.iter().zip(ecrits) {
                if n == 0 {
                    continue;
                }
                let g = storage
                    .mark_next_generation()
                    .map_err(|e| CatalogError::IndexPersistence(format!("plein texte ({context}) : marque : {e}")))?;
                self.persist_meta_key(&format!("fts_generation:{}", storage.key()), &g.to_string())?;
                // Hors transaction, la marque est validée tout de suite : ce qui est en dessous part. Sous la
                // transaction d'un paquet, après son COMMIT (`release_validated_generations`).
                if !self.in_transaction {
                    self.release_below_in(&storage.key(), g);
                }
            }
            // La promesse est tenue : fichiers synchronisés, génération
            // marquée des deux côtés.
            if self.fts_promise.swap(false, std::sync::atomic::Ordering::SeqCst) {
                self.persist_meta_key(FTS_PROMISE, "")?;
            }
            crate::ingest_profile::add("entités · rendre durable le plein texte (fichiers)", t);
        }
        let Some(ref buffer) = self.blob_buffer else { return Ok(()) };
        if self.defer_blob_push {
            return Ok(());
        }
        let t0 = std::time::Instant::now();
        match buffer.flush() {
            Ok(stats) => {
                if stats.saves_pushed > 0 && std::env::var_os("RAG3W_BLOB_TRACE").is_some() {
                    eprintln!(
                        "[rag3weaver] blob flush ({context}): {} save(s) received → {} pushed, \
                         {} round-trip(s) saved, {} bytes, {:.1} ms",
                        stats.saves_received,
                        stats.saves_pushed,
                        stats.round_trips_saved(),
                        stats.bytes_pushed,
                        t0.elapsed().as_secs_f64() * 1000.0,
                    );
                }
            }
            Err(e) => {
                eprintln!("[rag3weaver] blob flush ({context}) FAILED: {e} — retained for retry");
                self.emit_event(CatalogEvent::Error {
                    context: format!("blob_flush:{context}"),
                    message: format!("index blobs not persisted: {e}"),
                });
                return Err(CatalogError::IndexPersistence(format!("{context}: {e}")));
            }
        }
        Ok(())
    }

    /// Ne vide que les insertions d'entités, par un graphe minimal. Relations
    /// et agrégats restent dans `pending` pour un `drain()` ultérieur.
    ///
    /// **C'est le chemin par défaut de la lecture** : une recherche en
    /// `Consistency::Eventual` — la valeur par défaut — passe par ici dès qu'il
    /// y a du travail en file.
    ///
    /// # Le défaut annoncé qui s'était réalisé ici
    ///
    /// `open_fts_handles_for` porte cette phrase : *« À appeler depuis **chaque**
    /// point d'entrée d'ingestion : sans handle ouvert, `InsertRecordNode`
    /// saute l'indexation en silence, et la recherche rend 0 sans que rien ne
    /// le signale. »* Trois points d'entrée l'appelaient — `ingest_entities`,
    /// `build_ingestion_graph`, `drain_resume` — et **celui-ci, non**.
    ///
    /// Son registre de services minimal ne portait pas non plus `fts_handles`.
    /// Les entités qui passaient par là étaient donc **consommées**
    /// (`mem::take`, elles ne repassent pas au drain) et jamais indexées en
    /// plein texte. Sur le chemin par défaut de la lecture. Sans une erreur.
    ///
    /// « Minimal » désignait le graphe — un seul nœud — et s'était étendu au
    /// registre, où il ne voulait plus rien dire : un nœud a besoin de ce dont
    /// il a besoin. Le registre porte maintenant ce que lit `InsertRecordNode`,
    /// ni plus ni moins.
    pub fn flush_insertions(&mut self) -> FlushResult {
        let entities = std::mem::take(&mut self.pending.entities);
        let relations = std::mem::take(&mut self.pending.relations);
        self.poser_la_donnee(entities, relations)
    }

    /// **La donnée d'une cible, et rien d'autre** : les entités et relations
    /// de sa fermeture. Le dérivé de cette fermeture (agrégats, mises à jour,
    /// suppressions) reste en file, comme tout ce qui n'est pas en lien.
    pub fn flush_insertions_de(&mut self, cible: &str) -> FlushResult {
        self.poser_la_donnee_de(cible, false)
    }

    /// La donnée d'une fermeture — de lecteur, ou d'écrivain (voir
    /// [`Catalog::fermeture`]).
    fn poser_la_donnee_de(&mut self, cible: &str, pour_ecrire: bool) -> FlushResult {
        let tables = self.fermeture(cible, pour_ecrire);
        let mut lot = {
            let bouts = Self::bouts_des_relations(&self.config);
            self.pending.extraire_les_tables(&tables, &bouts)
        };
        self.pending.derivations.append(&mut lot.derivations);
        self.pending.updates.append(&mut lot.updates);
        self.pending.deletes.append(&mut lot.deletes);
        self.poser_la_donnee(lot.entities, lot.relations)
    }

    fn poser_la_donnee(
        &mut self,
        entities: Vec<EntityRecord>,
        relations: Vec<RelationRecord>,
    ) -> FlushResult {
        // **Les relations dont les deux bouts seront posés partent avec la
        // donnée** — c'est ce qui rend `Donnee` exact, et non « les entités,
        // sans les liens ». Un bout est posable s'il est déjà un uuid, déjà
        // résolu, ou le ref d'une entité de ce lot — reconnu par sa clé de
        // corrélation, qui existe précisément pour ça. Une relation vers une
        // entité qui reste en file attendrait un ref que rien ne résoudra dans
        // ce graphe : elle reste en file avec lui, et le compte le dit.
        let cles: HashSet<&str> = entities
            .iter()
            .map(|r| r.entity_ref.cle_de_correlation())
            .collect();
        let posable = |bout: &RefOrUuid| match bout {
            RefOrUuid::Uuid(_) => true,
            RefOrUuid::Ref(r) => r.uuid().is_ok() || cles.contains(r.cle_de_correlation()),
        };
        let (relations, mut restent): (Vec<RelationRecord>, Vec<RelationRecord>) =
            relations
                .into_iter()
                .partition(|rel| posable(&rel.from) && posable(&rel.to));
        drop(cles);
        self.pending.relations.append(&mut restent);
        if entities.is_empty() && relations.is_empty() {
            return FlushResult::default();
        }

        // Le quatrième point d'entrée, enfin.
        let noms: Vec<String> = {
            let mut n: Vec<String> = entities.iter().map(|r| r.entity_name.clone()).collect();
            n.sort();
            n.dedup();
            n
        };
        self.open_fts_handles_for(&noms);

        let op_count = entities.len() + relations.len();
        let avec_entites = !entities.is_empty();
        let mut graph = DataflowGraph::new();
        if avec_entites {
            graph.add_node(Box::new(InsertRecordNode::new("inserts"))).unwrap();
            graph.set_initial_input("inserts", "entities",
                PortValue::new(BatchPayload::new(PortType::Entities, entities)));
        }
        if !relations.is_empty() {
            // Même câblage que le drain : les liens partent quand les lignes
            // sont posées, et pas avant. Des liens entre lignes déjà posées
            // (deux uuids) partent seuls.
            graph.add_node(Box::new(LinkRecordNode::new("links"))).unwrap();
            graph.set_initial_input("links", "relations",
                PortValue::new(BatchPayload::new(PortType::Relations, relations)));
            if avec_entites {
                graph.connect("inserts", "done", "links", "trigger").unwrap();
            }
        }

        let mut services = ServiceRegistry::new();
        services.register("conn", self.conn.clone());
        services.register("dialect", self.dialect.clone());
        services.register(crate::fautes_de_test::SERVICE, self.fautes_de_test.clone());
        if let Some(seuil) = self.link_copy_threshold {
            services.register(crate::dataflow::record_nodes::LINK_COPY_THRESHOLD_SERVICE, seuil);
        }
        services.register(crate::dataflow::record_nodes::DANGLING_LINKS_SERVICE, self.dangling_links.clone());
        services.register("scope", self.scope.clone());
        services.register("node_id_cache", self.node_id_cache.clone());
        if let Some(ref prouves) = self.proven_present {
            services.register(crate::dataflow::record_nodes::PROVEN_PRESENT, prouves.clone());
        }
        // Ce que lit `InsertRecordNode` et qui manquait ici.
        services.register("fts_handles", self.fts_handles.clone());
        if let Some(t) = &self.fts_tampon {
            services.register(crate::fts_tampon::FTS_TAMPON_SERVICE, t.clone());
        }
        services.register("entity_configs", self.entity_configs.clone());
        // Les bouts déclarés des relations, que `LinkRecordNode` lit : sans eux
        // son MATCH n'était pas étiqueté, et il ne pouvait ni dire ce qu'il a
        // créé ni défaire une déliaison (19 octobre 2026).
        services.register("config", self.config.clone());
        services.register("plein_texte_natif", self.plein_texte_natif());
        services.register(crate::ecritures::SERVICE, self.journal_des_ecritures.clone());
        let canal = Self::ouvrir_le_canal_d_echecs(&mut services);

        let runtime = DataflowRuntime::with_services(5, services);
        let mut ecoute = runtime.subscribe();
        let resultat = runtime.execute(&mut graph);
        let avertissements = ramasser_les_avertissements(&mut ecoute);
        self.relever_les_replis(&avertissements);
        let echecs = Self::relever_les_echecs(&canal);

        // Ce qui reste en file a changé : la marque le redit.
        self.annoncer_travail_en_attente();

        match resultat {
            Ok(_) => {
                let journal = self.journal_des_ecritures.prendre();
                self.publier_le_journal(journal, &[], &[]);
                self.drain_counters.total_processed += op_count;
                self.drain_counters.flush_count += 1;
                self.signaler_les_troncatures("flush_insertions");
                let mut res = FlushResult {
                    processed: op_count,
                    failed: 0,
                    warnings: avertissements,
                    // La donnée, liens compris. Le plein texte des entités
                    // simples arrive avec elle par construction, mais celui
                    // des lignes d'index KB attend l'agrégat : on ne l'annonce
                    // pas — conservateur, jamais menteur.
                    rendu_pret: Some(crate::disponibilite::Disponibilites::DONNEE),
                    ..Default::default()
                };
                res.absorber_les_echecs(&echecs);
                self.drain_counters.total_failed += res.failed;
                res
            }
            Err(e) => {
                // Ce que les nœuds terminés ont posé s'annonce (voir `drainer`).
                let journal = self.journal_des_ecritures.prendre();
                self.publier_le_journal(journal, &[], &[]);
                self.emit_event(CatalogEvent::Error {
                    context: "flush_insertions".to_string(),
                    message: format!("insert-only dataflow failed: {e}"),
                });
                self.drain_counters.total_failed += op_count;
                self.drain_counters.flush_count += 1;
                FlushResult {
                    processed: 0,
                    failed: op_count,
                    warnings: avertissements,
                    ..Default::default()
                }
            }
        }
    }

    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Les cellules que portent des lignes à écrire, autres que celle du
    /// catalogue : la base devient à plusieurs cellules, et chacune a ses
    /// nœuds `_Org` / `_Project`.
    fn reconnaitre_les_cellules_ecrites(&mut self, records: &[EntityRecord]) -> Result<(), CatalogError> {
        let mut autres: Vec<crate::scope::Scope> = Vec::new();
        for r in records {
            let lire = |c: &str| r.data.get(c).and_then(|v| v.as_str()).map(str::to_string);
            if let (Some(org), Some(project)) = (lire(crate::scope::ORG_COLUMN), lire(crate::scope::PROJECT_COLUMN)) {
                let cell = crate::scope::Scope::new(org, project);
                if cell != self.scope && !autres.contains(&cell) {
                    autres.push(cell);
                }
            }
        }
        for cell in &autres {
            self.ensure_scope_nodes_for(cell)?;
            self.multi_cell = true;
        }
        Ok(())
    }

    /// Refuse un lot dont une ligne existe déjà, par son `_uuid`, dans une
    /// autre cellule que celle où le lot l'écrit. Une lecture par tranche de
    /// 512 uuids, par l'IR.
    fn refuser_une_identite_d_une_autre_cellule(&self, entity: &str, records: &[EntityRecord]) -> Result<(), CatalogError> {
        let cellule_de = |data: &BTreeMap<String, CypherValue>| -> (String, String) {
            let lire = |c: &str| data.get(c).and_then(|v| v.as_str()).unwrap_or_default().to_string();
            (lire(crate::scope::ORG_COLUMN), lire(crate::scope::PROJECT_COLUMN))
        };
        let ecrites: HashMap<String, (String, String)> = records
            .iter()
            .filter_map(|r| r.data.get("_uuid").and_then(|v| v.as_str()).map(|u| (u.to_string(), cellule_de(&r.data))))
            .collect();
        if ecrites.is_empty() {
            return Ok(());
        }
        let requete = self
            .dialect_arc()
            .select(&rag3weaver_ir::Select::by_uuids(
                entity,
                vec![
                    rag3weaver_ir::Column::Node("_uuid".into()),
                    rag3weaver_ir::Column::Node(crate::scope::ORG_COLUMN.into()),
                    rag3weaver_ir::Column::Node(crate::scope::PROJECT_COLUMN.into()),
                ],
            ))
            .map_err(|e| CatalogError::SchemaError(format!("vérifier la cellule des lignes de « {entity} » : {e}")))?;
        let uuids: Vec<&String> = ecrites.keys().collect();
        for tranche in uuids.chunks(512) {
            let liste = CypherValue::List(tranche.iter().map(|u| CypherValue::String((*u).clone())).collect());
            let lignes = self.execute_raw_with_params(&requete, &[QueryParam::new("uuids", liste)])?;
            for ligne in &lignes.rows {
                // Les trois dernières colonnes : l'uuid, l'organisation, le
                // projet (rag3db rend l'uuid demandé en tête).
                let n = ligne.len();
                if n < 3 {
                    continue;
                }
                let texte = |v: &CypherValue| v.as_str().unwrap_or_default().to_string();
                let (uuid, org, project) = (texte(&ligne[n - 3]), texte(&ligne[n - 2]), texte(&ligne[n - 1]));
                if let Some((org_ecrit, projet_ecrit)) = ecrites.get(&uuid) {
                    if (&org, &project) != (org_ecrit, projet_ecrit) {
                        return Err(CatalogError::IdentityInAnotherCell {
                            entity: entity.to_string(),
                            uuid,
                            lives_in: format!("{org}/{project}"),
                            written_in: format!("{org_ecrit}/{projet_ecrit}"),
                        });
                    }
                }
            }
        }
        Ok(())
    }

    /// Access the PendingWork queue.
    pub fn pending_work(&self) -> &PendingWork {
        &self.pending
    }

    /// **Oublier les liens en file de ces relations**, ceux d'une
    /// synchronisation qui s'arrête avant de les poser : la reprise les
    /// refait de ses fichiers. Sans cela, une reprise dans le même processus
    /// les poserait deux fois (ce qu'une mort, qui vide la mémoire, ne fait
    /// pas). Les liens des autres relations restent : un autre écrivain du
    /// catalogue peut en avoir en file. Rend le nombre de liens oubliés.
    pub fn forget_pending_relations_named(&mut self, names: &[&str]) -> usize {
        let avant = self.pending.relations.len();
        self.pending.relations.retain(|r| !names.contains(&r.rel_name.as_str()));
        avant - self.pending.relations.len()
    }

    pub fn drain_stats(&self) -> DrainStats {
        DrainStats {
            pending: self.pending.total_count(),
            failed: self.drain_counters.total_failed,
            total_queued: self.drain_counters.total_queued,
            total_processed: self.drain_counters.total_processed,
            total_failed: self.drain_counters.total_failed,
            flush_count: self.drain_counters.flush_count,
        }
    }

    /// Resume a previously failed drain execution from its checkpoint.
    ///
    /// Reconstructs the graph from the checkpointed `GraphDefinition`
    /// (nodes + edges), then calls `execute_with_checkpoint()` which skips
    /// already-completed nodes and resumes from the failure point.
    pub fn drain_resume(&mut self, execution_id: &str) -> Result<FlushResult, CatalogError> {
        // Reprise après crash : le graphe est reconstruit, donc les handles FTS
        // doivent l'être aussi. On ne connaît pas ici les entités concernées,
        // on ouvre donc tout ce qui est enregistré et porte le signal BM25.
        let known: Vec<String> = self.entity_configs.keys().cloned().collect();
        self.open_fts_handles_for(&known);

        let store = self
            .checkpoint_store
            .clone()
            .ok_or(CatalogError::NotInitialized)?;

        // Load the checkpoint to get the graph definition
        let checkpoint = store
            .load_execution(execution_id)
            .map_err(|e| CatalogError::DbError(e))?
            .ok_or_else(|| {
                CatalogError::DbError(format!("checkpoint not found: {execution_id}"))
            })?;

        // Reconstruct the graph from the checkpointed definition
        let mut registry = NodeRegistry::new();
        register_builtins(&mut registry);

        let mut graph = DataflowGraph::new();
        for node_def in &checkpoint.graph_def.nodes {
            let node = registry
                .create(&node_def.node_type, &node_def.name, &node_def.config)
                .map_err(|e| CatalogError::DbError(e))?;
            graph.add_node(node).map_err(|e| CatalogError::DbError(e))?;
        }
        for edge_def in &checkpoint.graph_def.edges {
            graph
                .connect(
                    &edge_def.from_node,
                    &edge_def.from_port,
                    &edge_def.to_node,
                    &edge_def.to_port,
                )
                .map_err(|e| CatalogError::DbError(e))?;
        }

        // Rebuild the ServiceRegistry (same as build_ingestion_graph)
        let mut services = ServiceRegistry::new();
        let canal = self.enregistrer_les_services_d_ingestion(&mut services);
        // Les résultats partagés que les nœuds d'écriture exigent — une reprise
        // sans eux tombait sur `ok_or` dès le premier nœud de mise à jour.
        let update_results = Arc::new(Mutex::new(Vec::<UpdateResult>::new()));
        let delete_results = Arc::new(Mutex::new(Vec::<DeleteResult>::new()));
        services.register("update_results", update_results.clone());
        services.register("delete_results", delete_results.clone());
        services.register("chunk_counts", Arc::new(Mutex::new(HashMap::<String, (usize, usize)>::new())));
        // Le journal de la reprise seulement : ce que le drain tombé avait
        // écrit s'est annoncé à sa chute.
        self.journal_des_ecritures.prendre();

        // Le cache de découpe, pour ce que la reprise redécoupe.
        self.warm_chunker_cache();
        services.register("chunker_cache", Arc::new(std::mem::take(&mut self.chunker_cache)));
        if let Some(ref fail_node) = self.fail_node {
            services.register("fail_node", fail_node.clone());
        }

        let node_count = graph.nodes.len();
        let runtime = DataflowRuntime::with_services(node_count + 20, services);

        let resultat = runtime.execute_with_checkpoint(&mut graph, store.as_ref(), execution_id);
        // Réussie ou non, la reprise annonce ce qu'elle a écrit (« le
        // catalogue dit tout », ticket du 19 octobre 2026).
        let updates = std::mem::take(&mut *update_results.lock().unwrap_or_else(|e| e.into_inner()));
        let deletes = std::mem::take(&mut *delete_results.lock().unwrap_or_else(|e| e.into_inner()));
        let journal = self.journal_des_ecritures.prendre();
        self.publier_le_journal(journal, &updates, &deletes);
        match resultat {
            Ok(_) => {
                self.drain_counters.flush_count += 1;
                let mut res = FlushResult {
                    processed: node_count,
                    failed: 0,
                    ..Default::default()
                };
                res.absorber_les_echecs(&Self::relever_les_echecs(&canal));
                Ok(res)
            }
            Err(e) => {
                self.emit_event(CatalogEvent::Error {
                    context: "drain_resume".to_string(),
                    message: format!("resume failed: {e}"),
                });
                self.drain_counters.flush_count += 1;
                Ok(FlushResult {
                    processed: 0,
                    failed: node_count,
                    ..Default::default()
                })
            }
        }
    }

    /// Check for incomplete checkpoint executions (status=Running).
    ///
    /// Returns execution IDs that can be passed to `drain_resume()`.
    pub fn check_pending_checkpoints(&self) -> Result<Vec<String>, CatalogError> {
        let store = self
            .checkpoint_store
            .as_ref()
            .ok_or(CatalogError::NotInitialized)?;
        store
            .find_incomplete()
            .map_err(|e| CatalogError::DbError(e))
    }

    /// Direct access to the underlying connection (useful for debugging/tests).
    pub fn conn(&self) -> &dyn DbConnection {
        self.conn.as_ref()
    }

    /// Get a cloned Arc to the connection (for recording, observability).
    /// **Le registre de services d'une recherche, monté par le catalogue
    /// lui-même.**
    ///
    /// Dix montages à la main, dans sept fichiers de tests, reconstruisaient ce
    /// registre pièce par pièce — et aucun n'avait le dialecte, ce qui a cassé
    /// trois suites le jour où `BM25SearchNode` s'est mis à en avoir besoin. Ils
    /// ne l'avaient pas oublié par négligence : rien ne disait quelle était la
    /// liste, donc chacun avait la sienne, et elles divergeaient.
    ///
    /// La liste vit ici désormais. Un nœud qui réclamera un service de plus
    /// n'aura qu'un endroit à faire changer, et tous les appelants le suivront.
    ///
    /// N'enregistre que ce qui se déduit du catalogue. Le service `catalog`
    /// lui-même reste à l'appelant : il demande un `Arc<Mutex<Catalog>>`, donc
    /// de posséder le catalogue, pas de l'emprunter.
    /// **Arme une faute d'insertion pour un témoin** : le `groupe`-ième groupe
    /// d'insertion de `table` échoue, sur ce catalogue seulement, jusqu'à
    /// [`Self::retirer_les_fautes_de_test`]. Réservé aux témoins
    /// ([`crate::fautes_de_test`]).
    pub fn injecter_faute_d_insertion(&mut self, table: &str, groupe: usize) {
        self.fautes_de_test.insertion = Some((table.to_string(), groupe));
    }

    /// **Arme une faute de lien pour un témoin** : le `groupe`-ième groupe de
    /// liens de `relation` échoue, sur ce catalogue seulement.
    pub fn injecter_faute_de_lien(&mut self, relation: &str, groupe: usize) {
        self.fautes_de_test.lien = Some((relation.to_string(), groupe));
    }

    /// **Arrête la synchronisation d'une source après le paquet `rang`**
    /// (à partir de 0), sur ce catalogue seulement : le crochet des témoins de
    /// l'arrêt, qui lisaient `RAG3WEAVER_TEST_STOP_AFTER_BATCH` pour tout le
    /// processus. `None` le retire.
    /// **Arms a release fault for a witness**: the release of this writer's claims fails on every vector
    /// table of this catalog.
    pub fn inject_release_fault(&mut self) {
        self.fautes_de_test.release = true;
    }

    /// **Arms a debt-read fault for a witness**: the debt read at the end of an index
    /// ([`Self::end_of_index_progress`]) fails on this catalog.
    pub fn inject_debt_read_fault(&mut self) {
        self.fautes_de_test.debt_read = true;
    }

    /// **The debt read at the end of an index**: [`Self::index_progress`], or the fault a witness armed.
    pub fn end_of_index_progress(&self) -> Result<crate::catalog::IndexProgress, CatalogError> {
        if self.fautes_de_test.debt_read {
            return Err(CatalogError::DbError("échec simulé de la lecture de la dette".into()));
        }
        self.index_progress()
    }

    pub fn stop_after_batch(&mut self, rang: Option<usize>) {
        self.fautes_de_test.stop_after_batch = rang;
    }

    /// **Arms an ALTER after the BEGIN of a batch, for a witness**: at batch `rank` of a sync, once, `ddl` runs on
    /// another connection of the same base right after the batch's transaction opened.
    pub fn inject_alter_after_begin(&mut self, rank: usize, ddl: &str) {
        self.fautes_de_test.alter_after_begin = Some((rank, ddl.to_string()));
    }

    /// The ALTER armed for this batch, taken once.
    #[cfg_attr(not(feature = "code"), allow(dead_code))]
    pub(crate) fn take_alter_after_begin(&mut self, rank: usize) -> Option<String> {
        match &self.fautes_de_test.alter_after_begin {
            Some((r, _)) if *r == rank => self.fautes_de_test.alter_after_begin.take().map(|(_, ddl)| ddl),
            _ => None,
        }
    }

    #[cfg_attr(not(feature = "code"), allow(dead_code))]
    pub(crate) fn test_stop_after_batch(&self) -> Option<usize> {
        self.fautes_de_test.stop_after_batch
    }

    /// **Le seuil du COPY des liens de ce catalogue** : au-delà de ce nombre
    /// de paires d'une relation dans un drain, les liens partent en masse.
    /// `None` : `RAG3WEAVER_LINK_COPY_THRESHOLD`, sinon 200. Un témoin qui
    /// compare les deux chemins règle **son** catalogue ; la variable posée
    /// par un test valait pour tout le processus et faisait passer par lots
    /// les témoins voisins (19 octobre 2026).
    pub fn set_link_copy_threshold(&mut self, seuil: Option<usize>) {
        self.link_copy_threshold = seuil;
    }

    /// **Le nombre de fichiers par paquet d'une synchronisation** sur ce
    /// catalogue : l'emporte sur l'option et sur `RAG3WEAVER_BATCH_FILES`.
    /// `None` : l'option.
    pub fn set_file_batch_size(&mut self, n: Option<usize>) {
        self.file_batch_size = n;
    }

    #[cfg_attr(not(feature = "code"), allow(dead_code))]
    pub(crate) fn file_batch_size(&self) -> Option<usize> {
        self.file_batch_size
    }

    /// Désarme les fautes des témoins sur ce catalogue.
    pub fn retirer_les_fautes_de_test(&mut self) {
        self.fautes_de_test = Default::default();
    }

    pub fn register_search_services(
        &self,
        services: &mut crate::dataflow::services::ServiceRegistry,
    ) {
        services.register(
            "conn",
            crate::dataflow::services::ConnService(self.conn_arc()),
        );
        services.register("dialect", self.dialect_arc());
        services.register(crate::fautes_de_test::SERVICE, self.fautes_de_test.clone());
        services.register("scope", self.scope.clone());
        // Les nœuds BM25 et sparse cherchent dans les index Rust ouverts par le
        // catalogue — pas dans la base.
        services.register("fts_handles", self.fts_handles.clone());
        if let Some(t) = &self.fts_tampon {
            services.register(crate::fts_tampon::FTS_TAMPON_SERVICE, t.clone());
        }
        // Un nœud ne peut pas savoir seul si l'absence de handle est normale :
        // sur le chemin natif l'index vit avec les données et il n'y a rien à
        // ouvrir, sur le chemin lucivy c'est une indexation perdue. Même forme
        // que `has_sparse` et `has_dual` juste au-dessus.
        services.register("plein_texte_natif", self.plein_texte_natif());
        // Pas de journal des écritures ici : ces services servent aussi la vue
        // de lecture, dont les graphes ne sont pas des drains — un nœud qui y
        // noterait partagerait le journal de l'écrivain (73, 19 oct.).
        services.register("sparse_handles", self.sparse_handles.clone());
        if let Some(embedder) = &self.embedder {
            services.register::<Arc<dyn Embedder>>("embedder", embedder.clone());
        }
        services.register::<usize>(crate::search::QUERY_MAX_CHARS_SERVICE, self.query_max_chars());
        services.register("embedding_models", self.registered_embedding_models().unwrap_or_default());
        if let Some(slug) = self.current_embedding_slug() {
            services.register("embedding_slug", slug);
        }
        services.register(crate::shared_text::SERVICE_SHARED_TEXT_TABLES, crate::shared_text::SharedTextTables::new(self.shared_text_tables()));
        if let Some(ref sparse) = self.sparse_embedder {
            services.register::<Arc<dyn crate::embedder::SparseEmbedder>>(
                "sparse_embedder",
                sparse.clone(),
            );
        }
        // Le budget du surlignage creux (`highlights.sparse_timeout_ms`) : la recherche passe par ces services-ci.
        if let Some(budget) = self.highlight_sparse_timeout {
            services.register::<std::time::Duration>("highlight_sparse_timeout", budget);
        }
        if let Some(ref dual) = self.dual_embedder {
            services.register::<Arc<dyn crate::embedder::DualEmbedder>>(
                "dual_embedder",
                dual.clone(),
            );
        }
        // Ce que le chemin composable attendait sans que personne ne le monte
        // (cartographie du 6 septembre 2026, §2 bis) : le cross-encoder du
        // catalogue, le plein texte natif et sa cellule.
        if let Some(ref rk) = self.reranker {
            services.register::<Arc<dyn crate::reranker::Reranker>>("reranker", rk.clone());
        }
        if self.plein_texte_natif() {
            if let Some(b) = self.search_backend.clone() {
                services.register("texte_natif", b);
            }
            if self.multi_cell {
                services.register("cellule", self.scope.clone());
            }
        }
    }

    /// Le cross-encoder du catalogue, s'il y en a un.
    pub fn reranker(&self) -> Option<Arc<dyn crate::reranker::Reranker>> {
        self.reranker.clone()
    }

    /// **La recherche du produit : le graphe `search_base`, lancé sur le
    /// catalogue.** C'est B13 de la réconciliation du 6 septembre 2026 — la
    /// fin des deux chemins. Ce que `Catalog::search` faisait en 416 lignes,
    /// cette fonction le fait désormais seule, en montant les services, en instanciant le
    /// gabarit que les agents empruntent déjà, en l'exécutant, et en relisant
    /// ses ports : mêmes nœuds, mêmes corrections, un seul endroit.
    ///
    /// Sur l'`Arc<Mutex<Catalog>>` et non sur `&mut self`, parce que les
    /// nœuds prennent le catalogue par le service `catalog` et le
    /// verrouillent le temps d'un appel — un `&mut self` ne peut pas se
    /// donner lui-même. C'est la forme que le produit tient déjà.
    ///
    /// **Les cellules passent par la requête** (marche 1 bis, pas b) : le
    /// fan-out (`options.scopes`) et la cellule demandée (`options.scope`) ne
    /// changent plus la cellule du catalogue autour du graphe. Chaque recherche
    /// reçoit les index et le filtre de sa cellule dans ses services, pris sous
    /// le verrou ; deux recherches concurrentes sur deux cellules ne se voient
    /// pas.
    pub fn rechercher(
        catalogue: &Arc<Mutex<Catalog>>,
        cible: &str,
        requete: &str,
        options: search::SearchOptions,
    ) -> Result<search::SearchResponse, CatalogError> {
        // ── Plusieurs cellules : une recherche par cellule, fondues par rang ──
        if !options.scopes.is_empty() {
            let mut cells: Vec<crate::scope::Scope> = Vec::new();
            for c in &options.scopes {
                if !cells.contains(c) {
                    cells.push(c.clone());
                }
            }
            let mut base = options.clone();
            base.scopes.clear();
            base.scope = None;
            base.limit = options.limit + options.offset;
            base.offset = 0;
            let mut per_cell: Vec<search::SearchResponse> = Vec::new();
            for cell in &cells {
                per_cell.push(Self::rechercher_dans(catalogue, cible, requete, base.clone(), Some(cell.clone()))?);
            }
            return fusionner_par_cellule(per_cell, cells.len(), options.offset, options.limit);
        }
        // ── Une autre cellule que celle du catalogue ───────────────────────
        if let Some(wanted) = options.scope.clone() {
            let mut inner = options.clone();
            inner.scope = None;
            return Self::rechercher_dans(catalogue, cible, requete, inner, Some(wanted));
        }
        Self::rechercher_dans(catalogue, cible, requete, options, None)
    }

    /// Une recherche dans une cellule (`None` : celle du catalogue).
    fn rechercher_dans(
        catalogue: &Arc<Mutex<Catalog>>,
        cible: &str,
        requete: &str,
        options: search::SearchOptions,
        cellule: Option<crate::scope::Scope>,
    ) -> Result<search::SearchResponse, CatalogError> {
        use crate::dataflow::graph_tool::{build_definition, GraphTool, NodeTypePolicy, SEARCH_BASE_MERMAID};
        use crate::dataflow::{DataflowRuntime, NodeRegistry, ServiceRegistry};

        let debut = Instant::now();

        // ── Les services : ce que le catalogue sait offrir, et lui-même ────
        let mut services = ServiceRegistry::new();
        // La cible se résout AVANT de monter le graphe : une cible inconnue
        // rend l'erreur typée du monolithe (`UnknownKB`/`UnknownEntity`), pas
        // un échec de nœud habillé en `DbError`. Et ses signaux déclarés
        // servent plus bas à rapporter `meta.signals` comme le monolithe :
        // les signaux **demandés**, pas ceux qui ont parlé.
        let (declared_signals, chunk_table) = {
            let mut cat = catalogue.lock().unwrap();
            cat.check_initialized()?;
            let resolved = cat.resolve_search_target(cible)?;
            match &cellule {
                // Les index et la cellule de la requête, sous ce verrou.
                Some(cell) => cat.register_search_services_in(cell, &mut services)?,
                None => cat.register_search_services(&mut services),
            }
            (resolved.default_signals, resolved.chunk_table.clone())
        };
        services.register("catalog", catalogue.clone());

        // ── Le gabarit, avec toutes les options — pas seulement sa fiche ───
        let mut registry = NodeRegistry::new();
        crate::dataflow::node_factories::register_builtins(&mut registry);
        let outil = GraphTool::from_mermaid(SEARCH_BASE_MERMAID)
            .and_then(|t| t.bind(&registry))
            .map_err(|e| CatalogError::SchemaError(format!("gabarit search_base : {e}")))?;
        let candidats = options.rerank.as_ref().map(|r| r.candidates).unwrap_or(0);
        let args = serde_json::json!({
            "target": cible,
            "query": requete,
            "limit": options.limit,
            "rerank": candidats,
            "consistency": serde_json::to_value(options.consistency)
                .map_err(|e| CatalogError::SchemaError(e.to_string()))?,
        });
        let mut def = outil
            .instantiate(&args)
            .map_err(|e| CatalogError::SchemaError(format!("search_base : {e}")))?;
        // La fiche ne porte que cinq paramètres ; la requête en porte bien
        // plus (signaux, filtres, mode de résultat, fusion, page, cellule,
        // diagnostics, exigence). Ils entrent par `options` de la source,
        // que sa fabrique lit avant ses paramètres nommés.
        if let Some(source) = def.nodes.iter_mut().find(|n| n.name == "source") {
            if let serde_json::Value::Object(ref mut cfg) = source.config {
                cfg.insert(
                    "options".to_string(),
                    serde_json::to_value(&options)
                        .map_err(|e| CatalogError::SchemaError(e.to_string()))?,
                );
            }
        }
        // **Sans le rendu.** Le gabarit finit par `RenderResultsNode`, qui
        // consomme les résultats et les métas pour en faire du markdown : un
        // port consommé n'est plus lisible après coup. Ici on veut les
        // structures, pas le texte — on retire le rendu, et `resolve.results`
        // comme les métas des nœuds deviennent des feuilles qu'on relit.
        def.nodes.retain(|n| n.name != "render");
        def.edges.retain(|e| e.to_node != "render" && e.from_node != "render");
        let mut graph = build_definition(&def, &registry, &NodeTypePolicy::All)
            .map_err(|e| CatalogError::SchemaError(format!("search_base : {e}")))?;

        // ── L'exécution, en écoutant ce que chaque nœud a coûté ────────────
        let runtime = DataflowRuntime::with_services(graph.nodes.len() + 8, services);
        let mut ecoute = runtime.subscribe();
        let sortie = runtime.execute(&mut graph).map_err(|e| {
            // Un échec de nœud est une chaîne ; le refus le plus courant — le
            // modèle courant absent de cet index — redevient son erreur typée,
            // comme par le monolithe. La vérification est sans effet quand le
            // stockage se résout : on retombe alors sur l'habillage générique.
            if let Ok(cat) = catalogue.lock() {
                if let Err(typed @ CatalogError::EmbeddingModelUnavailable(_)) =
                    cat.vector_storage(&chunk_table)
                {
                    return typed;
                }
            }
            CatalogError::DbError(format!("recherche « {cible} » : {e}"))
        })?;
        let mut durees: HashMap<String, u64> = HashMap::new();
        let mut avant_la_page: usize = 0;
        while let Ok(ev) = ecoute.try_recv() {
            if let crate::dataflow::DataflowEvent::NodeCompleted { node, duration_ms, metrics, .. } = ev {
                if node == "paginate" {
                    avant_la_page = metrics
                        .get("avant")
                        .and_then(|v| v.as_f64())
                        .unwrap_or(0.0) as usize;
                }
                durees.insert(node, duration_ms);
            }
        }

        // ── Les résultats, et les métas fondues ────────────────────────────
        let resultats: Vec<search::SearchResult> = sortie
            .get("resolve", "results")
            .and_then(|v| v.downcast::<Vec<crate::search_strategy::UnifiedResult>>())
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(search::SearchResult::from)
            .collect();
        let mut meta: Option<search::SearchMeta> = None;
        for n in ["source", "bm25", "vector", "sparse", "rerank"] {
            if let Some(m) = sortie.get(n, "meta").and_then(|v| v.downcast::<search::SearchMeta>()).cloned() {
                meta = Some(match meta {
                    None => m,
                    Some(a) => fondre_les_metas(a, m),
                });
            }
        }
        let mut meta = meta.unwrap_or_else(|| search::SearchMeta {
            query: requete.to_string(),
            target: cible.to_string(),
            signals: search::SearchSignals::NONE,
            consistency: options.consistency,
            partial: false,
            pending_count: 0,
            vector_count: 0,
            bm25_count: 0,
            sparse_count: 0,
            fused_count: 0,
            reranked_count: 0,
            warnings: Vec::new(),
            search_time_ms: 0,
            diagnostics: None,
        });
        meta.query = requete.to_string();
        meta.target = cible.to_string();
        meta.signals = options.signals.unwrap_or(declared_signals);
        meta.fused_count = avant_la_page;
        let total_ms = debut.elapsed().as_millis() as u64;
        meta.search_time_ms = total_ms;
        if options.diagnostics {
            let d = |n: &str| durees.get(n).copied().unwrap_or(0);
            let mut diag = meta.diagnostics.take().unwrap_or_default();
            diag.bm25_ms = d("bm25");
            diag.vector_ms = d("vector");
            diag.sparse_ms = d("sparse");
            diag.fuse_ms = d("fuse");
            diag.rerank_ms = d("rerank");
            diag.resolve_ms = d("resolve");
            diag.embed_ms = d("source");
            diag.total_ms = total_ms;
            meta.diagnostics = Some(diag);
        }

        catalogue.lock().unwrap().emit_event(CatalogEvent::SearchCompleted {
            kb: cible.to_string(),
            results: resultats.len(),
            duration_ms: total_ms,
        });
        Ok(search::SearchResponse { results: resultats, meta })
    }

    pub fn conn_arc(&self) -> Arc<dyn DbConnection> {
        self.conn.clone()
    }

    /// Le dialecte de schéma courant, partagé (pour lier un nœud frais, cf.
    /// `DeleteRecordNode::bind_services`).
    pub fn dialect_arc(&self) -> Arc<dyn crate::dialect::SchemaDialect> {
        self.dialect.clone()
    }

    /// **Exécuter un graphe de formes** sur cette base, par son dialecte
    /// ([`crate::plan::run_plan`]).
    pub fn run_plan(&self, plan: &rag3weaver_ir::Plan, mut options: crate::plan::PlanOptions) -> Result<crate::plan::PlanReport, crate::plan::PlanError> {
        if options.fanout.is_none() {
            options.fanout = self.fanout;
        }
        crate::plan::run_plan(self.dialect.as_ref(), self.conn.as_ref(), plan, options)
    }

    /// [`Self::run_plan`] pour une lecture d'outil : sur la connexion de
    /// lecture, sans transaction (elle voit l'état validé, jamais celui d'une
    /// transaction ouverte par l'écrivain).
    pub fn run_read_plan(&self, plan: &rag3weaver_ir::Plan, mut options: crate::plan::PlanOptions) -> Result<crate::plan::PlanReport, crate::plan::PlanError> {
        if options.fanout.is_none() {
            options.fanout = self.fanout;
        }
        options.no_transaction = true;
        let conn = self.read_conn_arc();
        // Les lectures d'une base à générations ne voient que les lignes visibles (2a′).
        let borne = self.generations.as_ref().map(|v| v.borner_plan(plan));
        crate::plan::run_plan(self.dialect.as_ref(), conn.as_ref(), borne.as_ref().unwrap_or(plan), options)
    }

    /// **Poser les générations** (2a′) sur des tables de cette base : `_couche`, `_depuis` et
    /// `_jusqu_a`, avec pour défauts la couche `couche`, le rang 0 et « vivante » — toute ligne
    /// écrite sans en parler est dans cette couche, au rang 0. Les lectures s'y bornent ensuite.
    /// Une colonne déjà là n'est pas reposée.
    pub fn poser_les_generations(&mut self, tables: &[&str], couche: &str) -> Result<(), CatalogError> {
        use crate::dialect::{ColumnDef, ColumnType};
        let litteral = format!("'{}'", couche.replace('\'', "''"));
        for table in tables {
            for (nom, type_, defaut) in [
                (crate::generations::COUCHE, ColumnType::Text, litteral.as_str()),
                (crate::generations::DEPUIS, ColumnType::Int64, "0"),
                (crate::generations::JUSQU_A, ColumnType::Int64, "NULL"),
            ] {
                let colonne = ColumnDef { name: nom.into(), col_type: type_ };
                self.alter_absorbing(table, &self.dialect.alter_add_column_default(table, &colonne, defaut))?;
            }
            // The visibility read by an index where the dialect has them (2.11: postgres).
            self.poser_index(self.dialect.generation_indexes(table));
        }
        // **L'entité `Generation`** : la génération 0 de la couche, posée par l'estampille du format
        // (page 03, § 2). Son commit, sa base et sa recette viennent avec l'écrivain (2a′-2).
        let rang = match (
            self.dialect.create_generation_table(),
            self.dialect.merge_generation(),
            self.dialect.latest_generation_rank(),
        ) {
            (Some(table), Some(poser), Some(dernier)) => {
                self.alter_absorbing(crate::generations::TABLE, &table)?;
                let texte = |nom: &str, v: &str| QueryParam::new(nom, CypherValue::String(v.to_string()));
                let lu = self
                    .conn
                    .execute_with_params(&dernier, &[texte("couche", couche)])
                    .map_err(|e| CatalogError::DbError(e.to_string()))?;
                match lu.rows.first().and_then(|r| r.first()).and_then(|v| v.as_i64()) {
                    Some(rang) => rang,
                    // Rien n'écrit à l'ouverture d'une base qui a déjà sa génération 0.
                    None => {
                        let maintenant = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map_or(0, |d| d.as_millis() as i64);
                        self.conn
                            .execute_with_params(
                                &poser,
                                &[
                                    texte("key", &format!("{couche}:0")),
                                    texte("couche", couche),
                                    QueryParam::new("rang", CypherValue::Int(0)),
                                    texte("commit", ""),
                                    texte("base", ""),
                                    texte("recette", ""),
                                    // La génération 0 d'une couche est sa racine : aucune parente (2b′).
                                    texte("parente_couche", ""),
                                    QueryParam::new("parente_rang", CypherValue::Int(-1)),
                                    texte("tombstones", "[]"),
                                    QueryParam::new("publiee_le", CypherValue::Int(maintenant)),
                                ],
                            )
                            .map_err(|e| CatalogError::DbError(e.to_string()))?;
                        0
                    }
                }
            }
            _ => 0,
        };
        // Le nombre de chemins sales d'une génération publiée (page 06, § 3) : `arbre_propre` en découle.
        if self.dialect.create_generation_table().is_some() {
            let colonne = ColumnDef { name: "chemins_sales".into(), col_type: ColumnType::Int64 };
            self.alter_absorbing(crate::generations::TABLE, &self.dialect.alter_add_column_default(crate::generations::TABLE, &colonne, "0"))?;
            // Les arêtes entrantes recopiées vers des lignes neuves pendant la génération (page 06, § 9).
            let colonne = ColumnDef { name: "aretes_recopiees".into(), col_type: ColumnType::Int64 };
            self.alter_absorbing(crate::generations::TABLE, &self.dialect.alter_add_column_default(crate::generations::TABLE, &colonne, "0"))?;
        }
        // **« Tout visible » se lit sur la base** (témoin 21) : une base qui a déjà une histoire — une ligne
        // retirée, d'une autre couche, ou posée après le rang lu — n'est pas « tout visible ». Posé vrai à
        // toute ouverture, il laissait un lecteur sans filtre d'une base rouverte (la recherche sans masque,
        // la copie du lot de banc le 16 novembre) lire les lignes fermées.
        let mut tout_visible = true;
        for table in tables {
            let Some(requete) = self.hidden_row_read(table, couche, rang + 1)? else { continue };
            let lu = self
                .conn
                .execute(&requete)
                .map_err(|e| CatalogError::DbError(format!("la visibilité de {table} à l'ouverture : {e}")))?;
            if !lu.rows.is_empty() {
                tout_visible = false;
                break;
            }
        }
        // Le rang lu sans vue est le rang en attente, au-dessus du dernier publié (page 06, § 1).
        self.generations = Some(crate::generations::Visibilite {
            tables: tables.iter().map(|t| t.to_string()).collect(),
            couche: couche.to_string(),
            rang: rang + 1,
            rang_publie: rang,
            tout_visible,
            ensembles: std::sync::Arc::new(crate::generations::EnsemblesPoses::default()),
            parents: Vec::new(),
            file_columns: Default::default(),
        });
        self.publish_read_view();
        Ok(())
    }

    /// **Les colonnes de fichier** des tables à générations (2b′) : où un tombstone de fichier
    /// se lit. Sans elles, une pile ne masque que par uuid.
    pub fn set_file_columns(&mut self, colonnes: &[(&str, &str)]) {
        if let Some(v) = self.generations.as_mut() {
            v.file_columns = colonnes.iter().map(|(t, c)| (t.to_string(), c.to_string())).collect();
        }
        self.publish_read_view();
    }

    /// **Une ligne invisible existe désormais** (d'une autre couche, retirée ou à venir) : les
    /// lecteurs sans filtre bornent à leur tour (`Visibilite::tout_visible`). L'écrivain d'une
    /// seconde génération l'appelle (2a′-2) ; le témoin de la non-fuite aussi.
    /// Publique pour la sonde de la clause sans filtre (2a′-2), qui mesure l'état d'après sur une copie.
    pub fn resolutions_du_masque(&self) -> Option<usize> {
        self.generations.as_ref().map(|v| v.ensembles.resolutions())
    }

    /// **Lire à un rang** (2a′-2) : le temps de `f`, les lectures du catalogue voient la couche au rang
    /// `rang`, puis la visibilité d'avant revient. Sans générations, `f` lit comme d'habitude.
    pub fn au_rang<T>(&mut self, rang: i64, f: impl FnOnce(&mut Self) -> T) -> T {
        let avant = self.generations.as_ref().map(|v| v.rang);
        if let Some(v) = self.generations.as_mut() {
            v.rang = rang;
        }
        let rendu = f(self);
        if let (Some(v), Some(r)) = (self.generations.as_mut(), avant) {
            v.rang = r;
        }
        rendu
    }

    /// **Write in another layer than the backend's** (2a′-3, lot 1): while `f` runs, the writer, the births and
    /// the publication work in `layer.layer`, on its parent pinned at `layer.parent`; the backend's visibility
    /// comes back after, and the published read view stays the backend's meanwhile.
    pub fn write_in_layer<R>(&mut self, layer: &LayerWrite, f: impl FnOnce(&mut Self) -> R) -> Result<R, CatalogError> {
        self.write_in_layer_at(layer, None, f)
    }

    /// [`Self::write_in_layer`] **at a given rank** (2a′-3, lot 8): the generation is written at `rank` instead of the
    /// pending rank — a history layer's rank is its commit's position on the ref's first parent, and a catch-up falls
    /// in a gap under ranks already written. The rank published of reference, for the tombstones and the writer's
    /// reads, is the highest generation written under `rank`. `None`: the pending rank, as before.
    pub fn write_in_layer_at<R>(&mut self, layer: &LayerWrite, rank: Option<i64>, f: impl FnOnce(&mut Self) -> R) -> Result<R, CatalogError> {
        if self.layer_write.is_some() {
            return Err(CatalogError::DbError(format!("écrire dans la couche {} : une écriture dans une autre couche est en cours", layer.layer)));
        }
        if layer.layer == crate::generations::COUCHE_DU_BACKEND {
            return Err(CatalogError::DbError("écrire dans une couche : la couche du backend s'écrit sans write_in_layer".into()));
        }
        let visibility = self.layer_visibility(&layer.layer, rank)?;
        self.layer_write = Some(LayerWriteState {
            backend: self.generations.replace(visibility),
            parent: layer.parent.clone(),
            files: Default::default(),
            backend_births: std::mem::take(&mut self.naissances),
            backend_copied_edges: std::mem::take(&mut self.recopies_en_attente),
            tombstones: None,
        });
        let rendu = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(self)));
        if let Some(state) = self.layer_write.take() {
            self.generations = state.backend;
            // The base now has rows of another layer: a reader without filter no longer reads « everything ».
            if let Some(v) = self.generations.as_mut() {
                v.tout_visible = false;
            }
            self.naissances = state.backend_births;
            self.recopies_en_attente = state.backend_copied_edges;
        }
        self.publish_read_view();
        match rendu {
            Ok(r) => Ok(r),
            Err(panique) => std::panic::resume_unwind(panique),
        }
    }

    /// **The tombstones of the generation being written in a layer**, set by the caller instead of the union of the
    /// files it rewrote with those of its earlier generations (a work layer: exactly its dirty files). Outside a
    /// write in a layer, a refusal.
    pub fn set_layer_tombstones(&mut self, files: std::collections::BTreeSet<String>) -> Result<(), CatalogError> {
        let state = self.layer_write.as_mut().ok_or_else(|| CatalogError::DbError("les tombstones d'une couche : aucune écriture dans une couche en cours".into()))?;
        state.tombstones = Some(files);
        Ok(())
    }

    /// **The visibility of a layer to write in**: the backend's tables and sets, the layer's last published rank
    /// read in `_generation` (0 for a layer without generation), and the pending rank above it.
    fn layer_visibility(&self, layer: &str, rank: Option<i64>) -> Result<crate::generations::Visibilite, CatalogError> {
        let backend = self.generations.as_ref().ok_or_else(|| CatalogError::DbError(format!("écrire dans la couche {layer} : cette base n'a pas de générations")))?;
        // The highest rank published under `rank` (every rank without one): the reference of the write.
        let mut params = vec![QueryParam::new("couche", CypherValue::String(layer.to_string()))];
        let sous = match rank {
            Some(r) => {
                params.push(QueryParam::new("sous", CypherValue::Int(r)));
                " AND g.rang < $sous"
            }
            None => "",
        };
        let lu = self
            .conn
            .execute_with_params(&format!("MATCH (g:{}) WHERE g.couche = $couche{sous} RETURN max(g.rang)", crate::generations::TABLE), &params)
            .map_err(|e| CatalogError::DbError(format!("le dernier rang de la couche {layer} : {e}")))?;
        let published = match lu.rows.first().and_then(|r| r.first()) {
            Some(CypherValue::Int(r)) => *r,
            _ => 0,
        };
        Ok(crate::generations::Visibilite {
            couche: layer.to_string(),
            rang: rank.unwrap_or(published + 1),
            rang_publie: published,
            tout_visible: false,
            parents: Vec::new(),
            ..backend.clone()
        })
    }

    /// **Le dernier rang publié de la couche** (2a′-2, page 06, § 1).
    pub fn rang_publie(&self) -> Option<i64> {
        self.generations.as_ref().map(|v| v.rang_publie)
    }

    /// **Le rang en attente de la couche**, la couche de travail, lu sans vue (2a′-2, page 06, § 1).
    pub fn rang_en_attente(&self) -> Option<i64> {
        self.generations.as_ref().map(|v| v.rang)
    }

    /// **The tombstones of a generation of another layer** (2a′-3): every file the layer has rewritten, those of
    /// its last published generation and those of this write, so that its pinned parent's rows of these files are
    /// masked. A generation's parent is pinned below the layer's earlier ranks, which the stack does not read.
    fn layer_tombstones(&self, layer: &str, published: i64, written: &std::collections::BTreeSet<String>) -> Result<String, CatalogError> {
        let mut files = written.clone();
        if let Some(lire) = self.dialect.read_generation() {
            let lu = self
                .conn
                .execute_with_params(&lire, &[QueryParam::new("couche", CypherValue::String(layer.to_string())), QueryParam::new("rang", CypherValue::Int(published))])
                .map_err(|e| CatalogError::DbError(format!("les tombstones de {layer}:{published} : {e}")))?;
            if let Some(CypherValue::String(t)) = lu.rows.first().and_then(|r| r.get(2)) {
                let (_, avant) = crate::views::read_tombstones(layer, published, t).map_err(CatalogError::DbError)?;
                files.extend(avant);
            }
        }
        Ok(serde_json::json!({ "keys": [], "files": files }).to_string())
    }

    /// The witnesses' rule of non-candidates of `entity` (2.12): a base indexed before the rule, then under it.
    #[cfg(all(test, feature = "code"))]
    pub(crate) fn poser_la_regle_des_non_candidats(&mut self, entity: &str, regle: Option<crate::config::NotCandidate>) {
        if let Some(c) = self.entity_configs.get_mut(entity) {
            c.chunking.not_candidate = regle.into_iter().collect();
        }
    }

    /// The witnesses' fresh process (2.12): the full-text handles closed, as a host that has just opened the base.
    #[cfg(all(test, feature = "code"))]
    pub(crate) fn fermer_les_poignees_du_plein_texte(&mut self) {
        let _ = self.close_fts_handles();
    }

    /// Whether a full-text write of these values on `table` is set aside by a rule of non-candidates that takes the
    /// full text out (2.12; a short `variable` keeps its document).
    fn hors_candidats(&self, table: &str, values: &[(String, String)]) -> bool {
        self.entity_configs.get(table).is_some_and(|c| c.chunking.excludes_full_text_values(values))
    }

    /// **The rows of `entity` its rule of non-candidates sets aside** (2.12): the rows of the declared types, read
    /// with every field the rule judges (its text fields, its type, its structure and language fields), judged by
    /// the rule itself. Shared by the gesture, which takes their documents and chunks out, and by the count guard,
    /// which compares the documents with the rows that are candidates (G's repetition, 20 November 2026).
    fn non_candidate_uuids(&self, entity: &str, regle: &crate::config::NotCandidate) -> Result<Vec<String>, CatalogError> {
        let mut champs = vec!["_uuid".to_string()];
        for f in regle.fields_read() {
            if !champs.iter().any(|c| c == f) {
                champs.push(f.to_string());
            }
        }
        // The rows of its types, when it names some; its leaves, when it holds for leaves (a leaf folds no child).
        let mut conditions = Vec::new();
        let mut params = Vec::new();
        if !regle.types.is_empty() {
            conditions.push(rag3weaver_ir::Predicate::In { field: regle.type_field.clone(), param: "types".into() });
            params.push(QueryParam::new("types", CypherValue::List(regle.types.iter().map(|t| CypherValue::String(t.clone())).collect())));
        }
        if let Some(f) = regle.leaf_field.as_ref().filter(|_| !regle.fold_mark.is_empty()) {
            // A leaf folds no child: its content holds no fold mark.
            conditions.push(rag3weaver_ir::Predicate::Not(Box::new(rag3weaver_ir::Predicate::Contains { field: f.clone(), param: "marque_de_pli".into() })));
            params.push(QueryParam::new("marque_de_pli", CypherValue::String(regle.fold_mark.clone())));
        }
        let filter = match conditions.len() {
            0 => None,
            1 => conditions.pop(),
            _ => Some(rag3weaver_ir::Predicate::AllOf(conditions)),
        };
        let select = rag3weaver_ir::Select {
            table: entity.to_string(),
            by_uuids: false,
            filter,
            returns: champs.iter().map(|f| rag3weaver_ir::Column::Node(f.clone())).collect(),
            order_by: Vec::new(),
            limit: None,
            offset: None,
        };
        let requete = self.dialect.select(&select).map_err(|e| CatalogError::DbError(e.to_string()))?;
        let lu = self.conn.execute_with_params(&requete, &params).map_err(|e| CatalogError::DbError(e.to_string()))?;
        Ok(lu
            .rows
            .iter()
            .filter_map(|l| {
                let data: std::collections::BTreeMap<String, CypherValue> = champs.iter().cloned().zip(l.iter().cloned()).collect();
                if regle.excludes(&data) { data.get("_uuid").and_then(|v| v.as_str()).map(str::to_string) } else { None }
            })
            .collect())
    }

    /// **The rows of a full-text table that carry a document**: all of them, but those its rule of non-candidates
    /// sets aside (2.12), which have none by design. What the count guard, the reader's guard and the rebuild's
    /// progress compare the documents with.
    pub fn candidate_rows_of(&self, table: &str) -> u64 {
        let toutes = self.count_rows_of(table) as u64;
        // The rows a rule that takes the full text out sets aside; a row two rules set aside counts once.
        let regles = self.entity_config(table).map(|c| c.chunking.full_text_rules()).unwrap_or_default();
        let sans_document: std::collections::BTreeSet<String> =
            regles.iter().filter_map(|r| self.non_candidate_uuids(table, r).ok()).flatten().collect();
        toutes.saturating_sub(sans_document.len() as u64)
    }

    /// **The gesture of a base indexed before the rule** (2.12, c7's decision of 19 November 2026): a row that is not a
    /// search candidate (`ChunkingConfig::not_candidate` of `entity`) loses its chunks, hence its vectors, and its
    /// full-text document; the row itself, and its edges, stay. A version is never rewritten for it: its render does
    /// not change, so the writer would find it unchanged. Replayable: a second pass removes nothing. Returns how many
    /// rows lost something. **The threshold is the base's**: it is noted at the first gesture, and a gesture with
    /// another threshold is refused, naming both.
    pub fn set_aside_non_candidates(&mut self, entity: &str) -> Result<usize, CatalogError> {
        let regles = self.entity_config(entity).map(|c| c.chunking.not_candidate.clone()).unwrap_or_default();
        let mut total = 0;
        for regle in &regles {
            total += self.set_aside_by_rule(entity, regle)?;
        }
        Ok(total)
    }

    /// The gesture of one rule: its threshold checked against the base's, its rows' chunks taken out, and their
    /// full-text documents too when the rule takes the full text out.
    fn set_aside_by_rule(&mut self, entity: &str, regle: &crate::config::NotCandidate) -> Result<usize, CatalogError> {
        let cle = regle.threshold_key(entity);
        match self.read_meta_key(&cle)?.and_then(|v| v.parse::<usize>().ok()) {
            Some(note) if note != regle.min_chars => {
                return Err(CatalogError::DbError(format!(
                    "{entity} : le seuil des non-candidats « {} » de cette base est {note}, ce geste porte {} ; un seuil est une propriété de la base (workspace.container_min_chars, workspace.variable_min_chars)",
                    if regle.name.is_empty() { "conteneurs" } else { regle.name.as_str() },
                    regle.min_chars
                )))
            }
            Some(_) => {}
            None => self.persist_meta_key(&cle, &regle.min_chars.to_string())?,
        }
        // **Once per rule and threshold**: a row inserted after the gesture is judged at its insertion, so a base that
        // played the gesture never reads all its leaves again at each sync.
        let fait = format!("{cle}:geste");
        if self.read_meta_key(&fait)?.as_deref() == Some(regle.min_chars.to_string().as_str()) {
            return Ok(0);
        }
        let exclues = self.non_candidate_uuids(entity, regle)?;
        if exclues.is_empty() {
            self.persist_meta_key(&fait, &regle.min_chars.to_string())?;
            return Ok(0);
        }
        let uuids = CypherValue::List(exclues.iter().cloned().map(CypherValue::String).collect());
        let mut touchees: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        // Their chunks, and the vectors on them.
        let chunk_table = format!("{entity}_Chunk");
        let shared_hashes = self.shared_text_hashes_of_parents(&chunk_table, &exclues.iter().cloned().collect::<Vec<String>>())?;
        let effacer = rag3weaver_ir::Write::Delete { table: chunk_table.clone(), by: "_parent_uuid".into(), cascade: true, count: true };
        let q = self.dialect.write(&effacer).map_err(|e| CatalogError::DbError(e.to_string()))?;
        let r = self.conn.execute_with_params(&q, &[QueryParam::new("uuids", uuids.clone())]).map_err(|e| CatalogError::DbError(e.to_string()))?;
        self.remove_orphan_texts_of(&chunk_table, &shared_hashes)?;
        for l in &r.rows {
            if l.get(1).and_then(|v| v.as_i64()).unwrap_or(0) > 0 {
                if let Some(u) = l.first().and_then(|v| v.as_str()) {
                    touchees.insert(u.to_string());
                }
            }
        }
        // Their full-text documents, at the offsets the router knows (an unknown offset would be broadcast to every
        // shard): the retirements of a batch's buffer, applied the same way. **The handle is opened here**: handles
        // open at their first use, and a host that has just opened the base has none at the start of its sync (the
        // bench, 19 November 2026: the gesture took nothing out of the full text). Its fields are those of the search
        // target that reads this table.
        let champs_texte = self
            .entity_configs
            .keys()
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .find_map(|nom| self.resolve_search_target(&nom).ok().filter(|t| t.parent_table == entity).map(|t| t.bm25_fields));
        if let Some(champs) = champs_texte.filter(|_| regle.takes_full_text()) {
            let _ = self.ensure_fts_handle(entity, &champs, &crate::scope::fts_filter_fields());
        }
        if let Some(h) = self.fts_handles.get(entity).filter(|_| regle.takes_full_text()) {
            let q = self.dialect.select_node_ids(entity);
            let rows = self.conn.execute_with_params(&q, &[QueryParam::new("uuids", uuids)]).map_err(|e| CatalogError::DbError(e.to_string()))?;
            let mut a = crate::fts_tampon::Application::default();
            for r in &rows.rows {
                let (Some(uuid), Some(id)) = (r.first().and_then(|v| v.as_str()), r.get(1)) else { continue };
                let offset = id.as_i64().and_then(|n| u64::try_from(n).ok()).or_else(|| id.as_str().and_then(crate::node_id_cache::InternalNodeId::parse).map(|id| id.offset));
                if let Some(o) = offset.filter(|o| h.shard_for_node_id(*o).is_some()) {
                    a.retraits.entry(entity.to_string()).or_default().insert(o);
                    touchees.insert(uuid.to_string());
                }
            }
            if !a.retraits.is_empty() {
                self.appliquer_le_tampon(a)?;
            }
        }
        self.persist_meta_key(&fait, &regle.min_chars.to_string())?;
        Ok(touchees.len())
    }

    /// **One row of `table` that is not visible at `rank` of `layer`**, if any (`LIMIT 1`): what tells a base
    /// with a history from one that is « all visible ». `None` for a dialect without generations.
    pub(crate) fn hidden_row_read(&self, table: &str, layer: &str, rank: i64) -> Result<Option<String>, CatalogError> {
        if !self.dialect.sait_les_generations() {
            return Ok(None);
        }
        let visible = rag3weaver_ir::Predicate::Visible { couche: layer.to_string(), rang: rank, mask: Default::default() };
        let select = rag3weaver_ir::Select {
            table: table.to_string(),
            by_uuids: false,
            filter: Some(rag3weaver_ir::Predicate::Not(Box::new(visible))),
            returns: vec![rag3weaver_ir::Column::Node("_uuid".into())],
            order_by: Vec::new(),
            limit: Some(rag3weaver_ir::Limit::Literal(1)),
            offset: None,
        };
        self.dialect.select(&select).map(Some).map_err(|e| CatalogError::DbError(e.to_string()))
    }

    /// **Publier la génération en attente** au commit de la source suivie (2a′-2, page 06, § 3) : la
    /// ligne `_generation` au rang en attente w, avec son commit et le nombre de chemins sales (un arbre
    /// propre en a 0), puis w devient le rang publié et w + 1 le rang en attente. Aucune ligne de
    /// `Scope` ni de `File` n'est réécrite : les lignes nées à w deviennent publiées par le seul rang.
    pub fn publier_la_generation(&mut self, commit: &str, chemins_sales: usize) -> Result<i64, CatalogError> {
        let Some(v) = self.generations.as_ref() else {
            return Err(CatalogError::DbError("publier une génération : cette base n'a pas de générations".into()));
        };
        let (couche, w, publie) = (v.couche.clone(), v.rang, v.rang_publie);
        let (parente, tombstones) = match &self.layer_write {
            None => (None, "[]".to_string()),
            Some(state) => match &state.tombstones {
                Some(files) => (state.parent.clone(), serde_json::json!({ "keys": [], "files": files }).to_string()),
                None => (state.parent.clone(), self.layer_tombstones(&couche, publie, &state.files)?),
            },
        };
        let poser = self
            .dialect
            .merge_generation()
            .ok_or_else(|| CatalogError::DbError("publier une génération : ce dialecte ne les sait pas".into()))?;
        let texte = |nom: &str, val: &str| QueryParam::new(nom, CypherValue::String(val.to_string()));
        let cle = format!("{couche}:{w}");
        let maintenant = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        self.conn
            .execute_with_params(
                &poser,
                &[
                    texte("key", &cle),
                    texte("couche", &couche),
                    QueryParam::new("rang", CypherValue::Int(w)),
                    texte("commit", commit),
                    texte("base", ""),
                    texte("recette", ""),
                    // Une génération de la couche du backend n'a pas de parente : ses rangs se lisent par
                    // `_depuis` et `_jusqu_a` dans la couche même (2b′, une racine s'écrit '' et -1). Une
                    // génération d'une autre couche (2a′-3) porte sa parente épinglée, ou '' et -1 pour une racine.
                    texte("parente_couche", parente.as_ref().map_or("", |(c, _)| c.as_str())),
                    QueryParam::new("parente_rang", CypherValue::Int(parente.as_ref().map_or(-1, |(_, r)| *r))),
                    texte("tombstones", &tombstones),
                    QueryParam::new("publiee_le", CypherValue::Int(maintenant)),
                ],
            )
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        let compter = self
            .dialect
            .set_generation_counts()
            .ok_or_else(|| CatalogError::DbError("publier une génération : ce dialecte ne dit pas ses compteurs".into()))?;
        self.conn
            .execute_with_params(
                &compter,
                &[
                    texte("key", &cle),
                    QueryParam::new("sales", CypherValue::Int(chemins_sales as i64)),
                    QueryParam::new("recopiees", CypherValue::Int(self.recopies_en_attente as i64)),
                ],
            )
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        // Le compte est celui de la génération publiée ; il repart de zéro. Il vit en mémoire : un
        // processus qui redémarre avant la publication dit les recopies faites depuis son ouverture.
        self.recopies_en_attente = 0;
        if let Some(v) = self.generations.as_mut() {
            v.rang_publie = w;
            v.rang = w + 1;
        }
        self.publish_read_view();
        Ok(w)
    }

    /// **La condition de visibilité d'une lecture sans vue** sur l'alias `alias` (le rang en attente de la
    /// couche), pour une requête écrite à la main sur une table à générations : `None` sans générations.
    /// Une lecture brute sans elle voit aussi l'histoire, lignes retirées et leurs arêtes comprises.
    pub fn condition_visible(&self, alias: &str) -> Option<String> {
        let v = self.generations.as_ref()?;
        self.dialect.condition_visible_sur(alias, &v.couche, v.rang)
    }

    pub fn marquer_des_lignes_invisibles(&mut self) {
        if let Some(v) = self.generations.as_mut() {
            v.tout_visible = false;
            self.publish_read_view();
        }
    }

    /// **Lever (ou baisser) la fusion des éventails pour ce montage**, quoi
    /// que déclare le dialecte : un PostgreSQL distant, où chaque
    /// aller-retour coûte cher, la lève ; `None` rend la main au dialecte.
    pub fn set_fanout(&mut self, fanout: Option<bool>) {
        self.fanout = fanout;
        self.publish_read_view();
    }

    /// **Lever ou baisser le saut en deux temps pour ce montage**
    /// (`dataflow::graph_walk::run_hop`), quoi que déclare le dialecte ; `None`
    /// rend la main au dialecte. Sert à comparer les deux formes sur une même
    /// base.
    pub fn set_two_step_hops(&mut self, deux_temps: Option<bool>) {
        self.two_step_hops = deux_temps;
        self.publish_read_view();
    }

    /// Le saut en deux temps vaut-il pour ce montage.
    pub fn two_step_hops(&self) -> bool {
        self.two_step_hops.unwrap_or_else(|| self.dialect.capabilities().two_step_hops)
    }

    /// Execute raw Cypher (useful for debugging/tests).
    /// **Une lecture courte, sur la connexion de lecture** : elle voit l'état
    /// validé, sans attendre ni rejoindre une transaction ouverte par
    /// l'écrivain. Pour les lectures d'outil ; une lecture de l'écrivain qui
    /// doit voir ses propres écritures non validées passe par
    /// [`Self::execute_raw`].
    pub fn execute_read_with_params(
        &self,
        cypher: &str,
        params: &[crate::connection::QueryParam],
    ) -> Result<crate::connection::QueryResult, CatalogError> {
        self.read_conn
            .as_deref()
            .unwrap_or(self.conn.as_ref())
            .execute_with_params(cypher, params)
            .map_err(|e| CatalogError::DbError(e.to_string()))
    }

    /// La connexion des lectures d'outil : celle de lecture si le moteur en
    /// donne une, sinon la principale.
    /// La cellule de la vue de lecture, à partager avec les lecteurs.
    pub fn read_view_cell(&self) -> Arc<crate::read_view::ReadViewCell> {
        self.read_view.clone()
    }

    /// **Publier la vue de lecture** : une copie de la forme et des services
    /// de recherche de la cellule du catalogue. Rien pendant un emprunt de
    /// cellule.
    pub(crate) fn publish_read_view(&self) {
        if self.cellule_empruntee {
            return;
        }
        let mut search = crate::dataflow::ServiceRegistry::new();
        self.register_search_services(&mut search);
        // **La vue lit par la connexion de lecture**, et non par celle de
        // l'écrivain : sur la connexion principale, une recherche par la vue
        // entrait dans la transaction ouverte de l'écrivain et voyait ses
        // lignes non validées (relevé à l'inventaire de L4, 18 octobre 2026).
        let lecture = self.read_conn_arc();
        search.register("conn", crate::dataflow::services::ConnService(lecture.clone()));
        let texte_natif = self.plein_texte_natif() && self.search_backend_par_defaut;
        if texte_natif {
            let natif: Arc<dyn crate::search_backend::SearchBackend> =
                Arc::new(crate::rag3db_search_backend::Rag3dbSearchBackend::new(lecture));
            search.register("texte_natif", natif);
        }
        self.read_view.set(Arc::new(crate::read_view::ReadView {
            dialect: self.dialect.clone(),
            conn: self.read_conn_arc(),
            entity_configs: self.entity_configs.clone(),
            entity_defs: self.config.entities.clone(),
            relations: self.config.relations.clone(),
            scope: self.scope.clone(),
            fanout: self.fanout,
            two_step_hops: self.two_step_hops(),
            multi_cell: self.multi_cell,
            // During a write in another layer, readers keep reading the backend's layer.
            generations: match &self.layer_write {
                Some(state) => state.backend.clone(),
                None => self.generations.clone(),
            },
            search_backend_externe: if self.search_backend_par_defaut { None } else { self.search_backend.clone() },
            event_bus: self.event_bus.clone(),
            search_services: Arc::new(search),
            pool: self.read_pool.clone(),
            sans_instantane: false,
            texte_natif,
            file_lag: self.file_lag(),
        }));
    }

    /// La forme du catalogue, sur sa connexion principale (voir [`crate::read_view::Forme`]).
    pub(crate) fn forme(&self) -> crate::read_view::Forme<'_> {
        crate::read_view::Forme {
            entity_configs: &self.entity_configs,
            relations: &self.config.relations,
            dialect: &self.dialect,
            conn: &self.conn,
            multi_cell: self.multi_cell,
            generations: self.generations.clone(),
        }
    }

    pub fn read_conn_arc(&self) -> Arc<dyn DbConnection> {
        self.read_conn.clone().unwrap_or_else(|| self.conn.clone())
    }

    pub fn execute_raw(&self, cypher: &str) -> Result<crate::connection::QueryResult, CatalogError> {
        self.check_reopen()?;
        self.conn.execute(cypher).map_err(|e| CatalogError::DbError(e.to_string()))
    }

    /// La même chose, **paramétrée**.
    ///
    /// À préférer dès qu'une valeur ne vient pas du code : une adresse de run
    /// arrive par un message, donc potentiellement d'un modèle, et l'interpoler
    /// dans une chaîne Cypher est la façon habituelle de s'ouvrir une porte.
    /// Tout le reste de ce fichier passe déjà par des paramètres ; ceci ne fait
    /// que rendre la même prudence disponible au-dehors.
    pub fn execute_raw_with_params(
        &self,
        cypher: &str,
        params: &[crate::connection::QueryParam],
    ) -> Result<crate::connection::QueryResult, CatalogError> {
        self.check_reopen()?;
        self.conn
            .execute_with_params(cypher, params)
            .map_err(|e| CatalogError::DbError(e.to_string()))
    }

    // ── Event bus ──────────────────────────────────────────────────────

    /// Le bus, partagé : à donner à un `Agent` (`with_events`) ou à un
    /// `ServiceRegistry` (`"event_bus"`, en `Arc`) pour que ses événements
    /// rejoignent ceux de l'ingestion.
    pub fn event_bus(&self) -> EventBus {
        self.event_bus.in_scope(&self.scope)
    }

    /// Le bus d'une cellule donnée (marche 1 bis : le réacteur d'une cellule).
    pub fn event_bus_in(&self, cell: &crate::scope::Scope) -> EventBus {
        self.event_bus.in_scope(cell)
    }

    /// Publie dans la cellule **courante** — `set_scope` déplace donc aussi
    /// les événements, ce qui est la seule lecture cohérente.
    /// **Publie un événement d'écriture** : tout de suite hors transaction et
    /// hors fenêtre ; retenu sous une transaction ouverte, jusqu'à
    /// [`Self::publier_les_evenements_retenus`] (au commit) ou
    /// [`Self::jeter_les_evenements_retenus`] (au rollback) ; retenu dans une
    /// fenêtre ([`Self::avec_retenue`]) jusqu'à sa fermeture. Les deux files
    /// sont distinctes : un rollback ne jette que ce que sa transaction a
    /// retenu, jamais ce qu'une fenêtre ouverte avant elle a écrit hors d'elle.
    ///
    /// L'événement porte le run du nœud qui écrit ([`crate::events::run_du_fil`])
    /// s'il n'en dit pas. Retenus, deux `RelationsChanged` d'une même relation
    /// se fondent en état net : une paire déliée puis reposée n'y paraît pas.
    /// La fusion garde la place de la **première** annonce de la relation :
    /// l'ordre relatif des annonces retenues peut donc changer (sans effet pour
    /// les réactions d'aujourd'hui, qui ne lisent pas cet ordre).
    pub(crate) fn publier(&mut self, mut event: CatalogEvent) {
        event.poser_le_run_s_il_manque(crate::events::run_du_fil());
        if self.in_transaction {
            Self::retenir_dans(&mut self.evenements_retenus, event, self.journal_des_ecritures.plafond());
        } else if self.fenetres_de_retenue > 0 {
            Self::retenir_dans(&mut self.evenements_de_la_fenetre, event, self.journal_des_ecritures.plafond());
        } else {
            self.emit_event(event);
        }
    }

    /// Un événement ajouté à une file retenue, fondu avec l'annonce de la même
    /// relation s'il y en a une.
    fn retenir_dans(file: &mut Vec<CatalogEvent>, event: CatalogEvent, plafond: usize) {
        if let CatalogEvent::RelationsChanged { relation, .. } = &event {
            let relation = relation.clone();
            if let Some(i) = file
                .iter()
                .position(|e| matches!(e, CatalogEvent::RelationsChanged { relation: r, .. } if *r == relation))
            {
                match file[i].fondre_relations(event, plafond) {
                    Ok(true) => {}
                    Ok(false) => {
                        file.remove(i);
                    }
                    Err(e) => file.push(e),
                }
                return;
            }
        }
        file.push(event);
    }

    /// **Une fenêtre de retenue** hors transaction, le temps de `f` : ce que `f`
    /// écrit s'annonce à la fin, en état net, réussi ou non (sans transaction,
    /// rien ne le défait). Pour une écriture en plusieurs instructions qui n'a
    /// pas de transaction : la ré-indexation d'un fichier délie, puis repose.
    /// La fenêtre se ferme même si `f` panique : rien ne reste retenu en
    /// silence. Les fenêtres s'emboîtent ; la dernière fermée publie.
    pub fn avec_retenue<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        self.fenetres_de_retenue += 1;
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&mut *self)));
        self.fenetres_de_retenue = self.fenetres_de_retenue.saturating_sub(1);
        if self.fenetres_de_retenue == 0 {
            for e in std::mem::take(&mut self.evenements_de_la_fenetre) {
                self.emit_event(e);
            }
        }
        match r {
            Ok(r) => r,
            Err(panique) => std::panic::resume_unwind(panique),
        }
    }

    /// Le plafond de paires par liste d'un `RelationsChanged` de ce catalogue
    /// (1 000 par défaut, ou `RAG3WEAVER_PAIRES_PAR_EVENEMENT`) : au-delà, le
    /// compte exact et `truncated`.
    pub fn paires_par_evenement(&self) -> usize {
        self.journal_des_ecritures.plafond()
    }

    /// Le régler (au moins 1).
    pub fn set_paires_par_evenement(&mut self, n: usize) {
        self.journal_des_ecritures.poser_le_plafond(n);
    }

    /// **Des paires déliées hors drain** (le `Detach` de la synchronisation du
    /// code), annoncées comme celles d'un drain : relation et bouts déclarés
    /// seulement.
    #[cfg_attr(not(feature = "code"), allow(dead_code))]
    pub(crate) fn publier_les_deliaisons(&mut self, relation: &str, paires: std::collections::BTreeSet<(String, String)>, total: usize) {
        let Some(def) = self.get_relation_def(relation).cloned() else { return };
        if !self.entity_configs.contains_key(&def.from) || !self.entity_configs.contains_key(&def.to) {
            return;
        }
        let tronquees = total > paires.len();
        if let Some(e) = CatalogEvent::relations_changees(relation, &def.from, &def.to, Default::default(), 0, paires, total, tronquees, self.paires_par_evenement()) {
            self.publier(e);
        }
    }

    /// Les événements retenus sous une transaction, publiés : à appeler après
    /// un COMMIT réussi (le lot du catalogue le fait ; une transaction de
    /// l'appelant aussi).
    ///
    /// Une fenêtre ouverte autour de la transaction les reçoit à son tour :
    /// elle publie le tout, en état net, à sa fermeture.
    pub fn publier_les_evenements_retenus(&mut self) {
        for e in std::mem::take(&mut self.evenements_retenus) {
            if self.fenetres_de_retenue > 0 {
                Self::retenir_dans(&mut self.evenements_de_la_fenetre, e, self.journal_des_ecritures.plafond());
            } else {
                self.emit_event(e);
            }
        }
    }

    /// Les événements retenus sous une transaction, jetés : à appeler au
    /// ROLLBACK — une écriture défaite ne s'annonce pas.
    pub fn jeter_les_evenements_retenus(&mut self) {
        self.evenements_retenus.clear();
    }

    /// **Le journal d'un drain réussi, publié** (« le catalogue dit tout ») :
    /// les lignes posées (`created`), mises à jour (`updated`, la ligne existait
    /// et son contenu a changé), transitionnées (`transitioned`, l'état a
    /// changé ; une écriture qui change les deux émet les deux), supprimées (`removed`, et un `EntityDeleted` par ligne), et les
    /// paires liées (`RelationsChanged`). Seules les entités et relations
    /// déclarées sortent : ni les tables de morceaux ni leurs liens.
    fn publier_le_journal(
        &mut self,
        journal: crate::ecritures::Journal,
        updates: &[crate::records::UpdateResult],
        deletes: &[crate::records::DeleteResult],
    ) {
        let declaree = |cat: &Self, e: &str| cat.entity_configs.contains_key(e);
        let mut evenements = Vec::new();
        for (entite, uuids) in &journal.posees {
            if declaree(self, entite) {
                evenements.push(CatalogEvent::entites_changees(entite, uuids.iter().cloned().collect(), "created"));
            }
        }
        // Les mises à jour, par entité : le contenu changé, puis les
        // transitions groupées par (avant, après).
        let mut maj: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut transitions: BTreeMap<(String, String, String), Vec<String>> = BTreeMap::new();
        for u in updates.iter().filter(|u| u.found && declaree(self, &u.entity)) {
            // Deux faits, deux annonces : le contenu changé (`updated`), l'état
            // changé (`transitioned`). Une réécriture qui passe aussi la fiche
            // à `a_revoir` émet les deux — une réaction qui suit les
            // transitions ne la manque pas (73, 19 oct.).
            if matches!(u.status, crate::records::UpdateStatus::Updated) {
                maj.entry(u.entity.clone()).or_default().push(u.uuid.clone());
            }
            if let Some((de, vers)) = &u.transition {
                transitions.entry((u.entity.clone(), de.clone(), vers.clone())).or_default().push(u.uuid.clone());
            }
        }
        for (entite, uuids) in maj {
            evenements.push(CatalogEvent::entites_changees(&entite, uuids, "updated"));
        }
        for ((entite, de, vers), uuids) in transitions {
            let mut e = CatalogEvent::entites_changees(&entite, uuids, "transitioned");
            if let CatalogEvent::EntitiesChanged { from_state, to_state, .. } = &mut e {
                *from_state = Some(de);
                *to_state = Some(vers);
            }
            evenements.push(e);
        }
        for (entite, uuids) in &journal.supprimees {
            if !declaree(self, entite) {
                continue;
            }
            evenements.push(CatalogEvent::entites_changees(entite, uuids.iter().cloned().collect(), "removed"));
            for u in uuids {
                let chunks_deleted = deletes.iter().find(|d| &d.uuid == u).map(|d| d.chunks_deleted).unwrap_or(0);
                evenements.push(CatalogEvent::EntityDeleted { entity: entite.clone(), uuid: u.clone(), chunks_deleted });
            }
        }
        // Les relations : posées et retirées, en état net.
        let crate::ecritures::Journal { mut liees, liees_total, mut deliees, deliees_total, .. } = journal;
        let relations: std::collections::BTreeSet<String> = liees.keys().chain(deliees.keys()).cloned().collect();
        for relation in relations {
            let Some(def) = self.get_relation_def(&relation).cloned() else { continue };
            if !declaree(self, &def.from) || !declaree(self, &def.to) {
                continue;
            }
            let posees = liees.remove(&relation).unwrap_or_default();
            let retirees = deliees.remove(&relation).unwrap_or_default();
            let total_posees = liees_total.get(&relation).copied().unwrap_or(0).max(posees.len());
            let total_retirees = deliees_total.get(&relation).copied().unwrap_or(0).max(retirees.len());
            let tronquees = total_posees > posees.len() || total_retirees > retirees.len();
            if let Some(e) = CatalogEvent::relations_changees(&relation, &def.from, &def.to, posees, total_posees, retirees, total_retirees, tronquees, self.paires_par_evenement()) {
                evenements.push(e);
            }
        }
        for e in evenements {
            self.publier(e);
        }
    }

    pub(crate) fn emit_event(&self, event: CatalogEvent) {
        self.event_bus.in_scope(&self.scope).emit(event);
    }

    /// Le sujet `catalog` : ingestion, drain, cycle de vie, erreurs.
    pub fn subscribe(&self) -> async_broadcast::Receiver<CatalogEvent> {
        self.event_bus.in_scope(&self.scope).subscribe(crate::events::topic::CATALOG)
    }

    // ── Node ID cache ─────────────────────────────────────────────────

    /// Access the shared node ID cache (uuid → internal rag3db node ID).
    /// Populated automatically by InsertRecordNode on each INSERT.
    pub fn node_id_cache(&self) -> &Arc<RwLock<NodeIdCache>> {
        &self.node_id_cache
    }

    /// Les index FTS ouverts, par entité (pour lier un nœud frais avant un
    /// `undo`, cf. `UpdateRecordNode::bind_fts`).
    pub fn fts_handles(&self) -> &HashMap<String, Arc<lucivy_core::sharded_handle::ShardedHandle>> {
        &self.fts_handles
    }

    /// Les index sparse ouverts, par entité (même usage : services d'un graphe
    /// générique construit hors du `Catalog`).
    pub fn sparse_handles(&self) -> &HashMap<String, Arc<sparse_vector::handle::SparseHandle>> {
        &self.sparse_handles
    }

    /// Les configurations d'entités simples enregistrées.
    pub fn entity_configs(&self) -> &HashMap<String, crate::config::EntityConfig> {
        &self.entity_configs
    }

    /// Déclare les fonctions de verrou applicatives de ce dépôt (le
    /// gestionnaire de verrous d'une transaction : `acquireLock`…) ; les
    /// ingestions suivantes posent LOCKS de chaque appelant vers le symbole
    /// de la fonction. Une déclaration, jamais une règle câblée.
    pub fn declare_lock_calls(&mut self, names: Vec<String>) {
        self.declared_lock_calls = names;
    }

    pub fn declared_lock_calls(&self) -> &[String] {
        &self.declared_lock_calls
    }

    /// Déclarer les tests par requêtes de ce dépôt (`workspace.queries_via`) :
    /// les ingestions suivantes marquent les fichiers de test et posent
    /// REGISTERS et QUERIES.
    #[cfg(feature = "code")]
    pub fn declare_queries(&mut self, declaration: Option<crate::queries_via::CompiledQueriesVia>) {
        self.declared_queries = declaration.map(Arc::new);
    }

    /// Les tests par requêtes déclarés, s'il y en a.
    #[cfg(feature = "code")]
    pub fn declared_queries(&self) -> Option<&crate::queries_via::CompiledQueriesVia> {
        self.declared_queries.as_deref()
    }

    // ── Schema queries ─────────────────────────────────────────────────

    pub fn get_entity_def(&self, name: &str) -> Option<&EntityDef> {
        self.config.entities.get(name)
    }

    pub fn get_relation_def(&self, name: &str) -> Option<&RelationDef> {
        self.config.relations.get(name)
    }

    /// Les relations que ce catalogue déclare, triées.
    pub fn relation_names(&self) -> Vec<String> {
        let mut v: Vec<String> = self.config.relations.keys().cloned().collect();
        v.sort();
        v
    }

    /// Les cibles qu'accepte [`Self::resolve_search_target`], triées : les
    /// entités qui ont leur propre pipeline, dérivées (anciennes bases de
    /// connaissances) comprises. C'est la liste qu'une fiche d'outil
    /// (`@targets`) propose au modèle.
    pub fn search_target_names(&self) -> Vec<String> {
        self.forme().search_target_names()
    }

    /// Les relations déclarées du schéma, triées par nom : `(nom, de, vers)`.
    /// Les relations internes (chunks, index de KB) n'y sont pas — elles ne
    /// sont pas enregistrées par `register_relation`.
    pub fn relation_summaries(&self) -> Vec<(String, String, String)> {
        self.forme().relation_summaries()
    }

    // ── Search ─────────────────────────────────────────────────────────

    // Parti le 18 septembre 2026 : `Catalog::search` (le monolithe de 400
    // lignes), `search_fan_out` et leur post-filtre vectoriel vivaient ici.
    // `Catalog::rechercher` fait le même travail par le graphe `search_base`,
    // seul chemin restant ; le fan-out de cellules vit dans
    // `fusionner_par_cellule`, le post-filtre dans `compile_filter_for_vector`.
}

/// **Fond les réponses de plusieurs cellules par rang (RRF)**, et pagine.
/// Les scores ne sont pas comparables entre cellules, et la réponse le dit.
/// Hier partagé avec le monolithe ; seul `Catalog::rechercher` l'appelle
/// depuis son retrait.
fn fusionner_par_cellule(
    per_cell: Vec<search::SearchResponse>,
    nombre_de_cellules: usize,
    offset: usize,
    limit: usize,
) -> Result<search::SearchResponse, CatalogError> {
    {
        let Some(mut first) = per_cell.first().cloned() else {
            return Err(CatalogError::ValidationFailed("scopes: aucune cellule".into()));
        };
        const K: f64 = search::DEFAULT_RRF_K;
        let mut fused: Vec<(f64, search::SearchResult)> = Vec::new();
        let mut index: HashMap<String, usize> = HashMap::new();
        let (mut meta_vector, mut meta_bm25, mut meta_sparse, mut time_ms) = (0usize, 0usize, 0usize, 0u64);
        for resp in &per_cell {
            meta_vector += resp.meta.vector_count;
            meta_bm25 += resp.meta.bm25_count;
            meta_sparse += resp.meta.sparse_count;
            time_ms += resp.meta.search_time_ms;
            for (rank, r) in resp.results.iter().enumerate() {
                let contribution = 1.0 / (K + rank as f64 + 1.0);
                match index.get(&r.uuid) {
                    Some(&i) => fused[i].0 += contribution,
                    None => {
                        index.insert(r.uuid.clone(), fused.len());
                        fused.push((contribution, r.clone()));
                    }
                }
            }
        }
        fused.sort_by(|a, b| {
            b.0.partial_cmp(&a.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.1.uuid.cmp(&b.1.uuid))
        });
        let results: Vec<search::SearchResult> = fused
            .into_iter()
            .skip(offset)
            .take(limit)
            .map(|(score, mut r)| {
                r.score = score;
                r
            })
            .collect();
        first.meta.vector_count = meta_vector;
        first.meta.bm25_count = meta_bm25;
        first.meta.sparse_count = meta_sparse;
        first.meta.fused_count = results.len();
        first.meta.search_time_ms = time_ms;
        first.meta.warnings.push(format!(
            "fan-out sur {nombre_de_cellules} cellule(s) : fusion par rang (RRF), les scores ne sont pas comparables entre cellules"
        ));
        first.results = results;
        Ok(first)
    }
}

/// Fond deux métas de nœuds, comme `merge_port_values` le fait sur un port :
/// avertissements concaténés sans doublon, comptes de signaux additionnés,
/// `partial` par `|=`, le reste au plus grand.
fn fondre_les_metas(mut a: search::SearchMeta, b: search::SearchMeta) -> search::SearchMeta {
    for w in b.warnings {
        if !a.warnings.contains(&w) {
            a.warnings.push(w);
        }
    }
    a.signals |= b.signals;
    a.partial |= b.partial;
    a.pending_count = a.pending_count.max(b.pending_count);
    a.vector_count += b.vector_count;
    a.bm25_count += b.bm25_count;
    a.sparse_count += b.sparse_count;
    a.fused_count = a.fused_count.max(b.fused_count);
    a.reranked_count = a.reranked_count.max(b.reranked_count);
    a.search_time_ms = a.search_time_ms.max(b.search_time_ms);
    if a.diagnostics.is_none() {
        a.diagnostics = b.diagnostics;
    }
    a
}

impl Catalog {

    /// Le plafond d'une requête embarquée : déclaré, sinon le défaut.
    pub fn query_max_chars(&self) -> usize {
        self.config.query_max_chars.filter(|n| *n > 0).unwrap_or(search::DEFAULT_QUERY_MAX_CHARS)
    }

    /// **Embarque une requête, une seule fois**, selon les signaux demandés :
    /// une passe avant sur l'embarqueur dual quand dense et sparse sont
    /// voulus ensemble, le cache d'embarquement sinon. Extrait du monolithe le
    /// 6 septembre 2026 pour que `SearchSourceNode` fasse la même chose — les
    /// nœuds vecteur et sparse embarquaient chacun de leur côté, deux passes
    /// avant pour une requête, et sans le cache (B6 de la réconciliation).
    pub fn embarquer_la_requete(
        &mut self,
        query: &str,
        need_dense: bool,
        need_sparse: bool,
        avertissements: &mut Vec<String>,
    ) -> Result<(Vec<f32>, Option<crate::sparse_index::SparseVector>), CatalogError> {
        self.check_model_capabilities()?;
        // **Bornée avant les trois chemins** (dense, dual, creux) : une requête
        // de 8 000 jetons demande 4 Go d'attention à la carte (le 7879, 15
        // novembre 2026). Seul l'embarquement la voit coupée.
        let (requete, coupe) = if need_dense || need_sparse {
            search::query_for_embedding(query, self.query_max_chars())
        } else {
            (std::borrow::Cow::Borrowed(query), None)
        };
        avertissements.extend(coupe);
        let query: &str = &requete;
        if (need_dense || need_sparse) && self.embedder.is_none() {
            return Err(CatalogError::EmbeddingModelUnavailable("catalogue lexical : dense/sparse non configuré".into()));
        }
        self.check_embedding_model()?;
        // Absent, pas de vecteur de requête : la branche dense le dira
        // « not available » par son repli, sans erreur ici.
        let need_dense = need_dense && self.embedder.as_ref().is_some_and(|e| !e.is_absent());
        let vecteurs = if need_dense && need_sparse {
            if let Some(ref dual_emb) = self.dual_embedder {
                // Single forward pass → dense + sparse
                let (dense_vecs, sparse_vecs) = dual_emb
                    .embed_dual(&[query.to_string()])
                    .map_err(|e| CatalogError::EmbedError(e.to_string()))?;
                (
                    dense_vecs.into_iter().next().unwrap_or_default(),
                    sparse_vecs.into_iter().next(),
                )
            } else {
                // Fallback: separate embedders
                let dense = search::embed_query(self.embedder.as_ref().expect("dense capability checked").as_ref(), query, &mut self.embedding_cache)?;
                let sparse = if let Some(ref sparse_emb) = self.sparse_embedder {
                    sparse_emb.embed_sparse(&[query.to_string()])
                        .map_err(|e| CatalogError::EmbedError(e.to_string()))?
                        .into_iter().next()
                } else { None };
                (dense, sparse)
            }
        } else if need_dense {
            let dense = if let Some(ref dual_emb) = self.dual_embedder {
                let (dense_vecs, _) = dual_emb.embed_dual(&[query.to_string()])
                    .map_err(|e| CatalogError::EmbedError(e.to_string()))?;
                dense_vecs.into_iter().next().unwrap_or_default()
            } else {
                search::embed_query(self.embedder.as_ref().expect("dense capability checked").as_ref(), query, &mut self.embedding_cache)?
            };
            (dense, None)
        } else if need_sparse {
            let sparse = if let Some(ref dual_emb) = self.dual_embedder {
                let (_, sparse_vecs) = dual_emb.embed_dual(&[query.to_string()])
                    .map_err(|e| CatalogError::EmbedError(e.to_string()))?;
                sparse_vecs.into_iter().next()
            } else if let Some(ref sparse_emb) = self.sparse_embedder {
                sparse_emb.embed_sparse(&[query.to_string()])
                    .map_err(|e| CatalogError::EmbedError(e.to_string()))?
                    .into_iter().next()
            } else { None };
            (vec![], sparse)
        } else {
            (vec![], None)
        };

        Ok(vecteurs)
    }

    /// Resolve index entry results to their source entities.
    ///
    /// Reads `_source_entity` and `_source_uuid` from each result's data,
    /// batch-fetches the source entities, and replaces uuid/entity/data.
    /// Deduplicates by source UUID, keeping the highest score.
    pub(crate) fn resolve_to_source_entities(
        &self,
        results: &mut Vec<search::SearchResult>,
    ) -> Result<(), CatalogError> {
        self.forme().resolve_to_source_entities(results)
    }

    // ── Private helpers ────────────────────────────────────────────────

    pub(crate) fn check_reopen(&self) -> Result<(), CatalogError> {
        match self.must_reopen() {
            Some(reason) => Err(CatalogError::MustReopen(reason)),
            None => Ok(()),
        }
    }

    fn check_initialized(&self) -> Result<(), CatalogError> {
        self.check_reopen()?;
        self.check_model_capabilities()?;
        if !self.initialized {
            Err(CatalogError::NotInitialized)
        } else {
            Ok(())
        }
    }

    pub(crate) fn invalidate_publication(&mut self, reason: &str) {
        self.publication_failure.invalidate(reason);
        if let Some(buffer) = &self.blob_buffer { buffer.invalidate_persistence(reason); }
        self.jeter_les_evenements_retenus();
        self.conn.poison(reason);
        self.conn.close_without_checkpoint();
    }

    /// **Ce catalogue doit-il être lâché, et sa base rouverte ?** `Some` dès
    /// qu'un point de reprise de la base a échoué (`DbConnection::must_reopen`) :
    /// le message du moteur, et ce que la file en mémoire perd — les
    /// opérations mises en file et pas encore drainées ne sont pas dans la
    /// base, comme après un arrêt brutal ; leurs appelants les reposeront.
    ///
    /// C'est la question qu'un hôte pose après toute erreur : la réponse ne
    /// dépend pas du chemin par lequel l'erreur est remontée.
    pub fn must_reopen(&self) -> Option<String> {
        let reason = self.publication_failure.reason()
            .or_else(|| self.conn.must_reopen())
            .or_else(|| self.sync_conn.as_ref().and_then(|c| c.must_reopen()))?;
        let pending = self.pending.total_count() + self.parked_pending.values().map(PendingWork::total_count).sum::<usize>();
        Some(if pending == 0 {
            reason
        } else {
            format!("{reason} — {pending} opération(s) en file, non drainée(s), perdue(s) avec ce catalogue : à reposer après réouverture")
        })
    }

    fn check_entity(&self, name: &str) -> Result<&EntityDef, CatalogError> {
        self.config
            .entities
            .get(name)
            .ok_or_else(|| CatalogError::UnknownEntity(name.to_string()))
    }

    fn build_content_text(
        &self,
        entity_name: &str,
        data: &BTreeMap<String, CypherValue>,
    ) -> String {
        if let Some(config) = self.entity_configs.get(entity_name) {
            let simple_fields = config.content_fields();
            if !simple_fields.is_empty() {
                // Simple pipeline: use is_content fields
                return simple_fields
                    .iter()
                    .filter_map(|f| data.get(*f).and_then(|v| v.as_str()))
                    .collect::<Vec<_>>()
                    .join("\n\n");
            }
            // KB-only entity registered via register_entity:
            // use all text/string fields with content_for or title_for
            let mut parts = Vec::new();
            let mut field_names: Vec<&String> = config.fields.keys().collect();
            field_names.sort();
            for fname in field_names {
                let f = &config.fields[fname];
                if f.title_for.is_some() || f.content_for.is_some() {
                    if let Some(val) = data.get(fname.as_str()) {
                        if let Some(s) = val.as_str() {
                            parts.push(s.to_string());
                        }
                    }
                }
            }
            return parts.join("\n\n");
        }
        // KB entity path (CatalogConfig): all Text/String fields, "|" separator
        let entity_def = match self.config.entities.get(entity_name) {
            Some(def) => def,
            None => return String::new(),
        };
        let mut parts = Vec::new();
        let mut sorted_fields: Vec<&String> = entity_def.fields.keys().collect();
        sorted_fields.sort();
        for field_name in sorted_fields {
            let field_def = &entity_def.fields[field_name];
            if matches!(field_def.field_type, FieldType::Text | FieldType::String) {
                if let Some(val) = data.get(field_name) {
                    if let Some(s) = val.as_str() {
                        parts.push(s.to_string());
                    }
                }
            }
        }
        parts.join("|")
    }

    /// Pre-warm the chunker cache for all entity chunking configs.
    fn warm_chunker_cache(&mut self) {
        for ec in self.entity_configs.values() {
            let key = ChunkerConfig::from(&ec.chunking);
            // A chunking bounded in tokens without its tokenizer is left out of the cache: the writers of chunks
            // refuse it, naming the feature (`ChunkRecordNode`, the ingestion), never chunking by the bytes alone.
            if !self.chunker_cache.contains_key(&key) {
                if let Ok(chunker) = Chunker::try_new(key.clone()) {
                    self.chunker_cache.insert(key, chunker);
                }
            }
        }
    }

    fn row_to_map(
        &self,
        columns: &[String],
        row: &[CypherValue],
    ) -> BTreeMap<String, CypherValue> {
        crate::read_view::ligne_en_dictionnaire(columns, row)
    }

    // ── Strategy Search ──────────────────────────────────────────────

    /// Monte le graphe stratégie **depuis le gabarit**
    /// `templates/search_expansion.mmd` — la forme n'est écrite qu'une fois.
    /// Jusqu'au 18 septembre 2026 au soir, ce corps redisait les quatre nœuds
    /// à la main (70 lignes), enregistrait ses services un à un et portait un
    /// service `reranker` qu'aucun nœud de ce graphe ne lit. Les valeurs
    /// vivantes (`kb_name`, `query`, `options`, les règles d'expansion)
    /// entrent par la config JSON des nœuds après le parse, pas par la
    /// substitution textuelle : une requête a le droit de contenir une
    /// apostrophe.
    ///
    /// Garde « max iterations » : les expansions sont déroulées dans le graphe
    /// (une règle = une passe), `max_rounds` borne ce déroulement — `0`, ou
    /// plus de règles que de passes permises, est refusé. Elle vivait dans
    /// `search_with_strategy`, retiré le 2 octobre 2026 (aucun appelant de
    /// production) ; on exécute le graphe rendu avec `DataflowRuntime`.
    pub fn build_dataflow_graph(
        catalog: Arc<Mutex<Catalog>>,
        kb_name: &str,
        query: &str,
        strategy: crate::search_strategy::SearchStrategy,
    ) -> Result<(crate::dataflow::DataflowGraph, crate::dataflow::ServiceRegistry), CatalogError> {
        use crate::dataflow::*;

        if strategy.max_rounds == 0 {
            return Err(CatalogError::DbError(
                "build_dataflow_graph: max_rounds = 0 (max iterations guard) — must be ≥ 1".into(),
            ));
        }
        if strategy.expansions.len() > strategy.max_rounds {
            return Err(CatalogError::DbError(format!(
                "build_dataflow_graph: {} expansions exceed max_rounds = {} (max iterations guard)",
                strategy.expansions.len(),
                strategy.max_rounds
            )));
        }

        // Les services : le même montage que `rechercher`, une seule source.
        let mut services = ServiceRegistry::new();
        catalog.lock().unwrap().register_search_services(&mut services);
        services.register("catalog", catalog.clone());

        // La forme, depuis le gabarit — placeholders neutres, les vraies
        // valeurs suivent en config.
        let vars: std::collections::HashMap<String, String> = [
            ("kb_name", "__kb__"),
            ("query", "__q__"),
            ("relation", "__rel__"),
            ("direction", "Outgoing"),
            ("limit", "10"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        let mut def = parse_mermaid_template(
            include_str!("../templates/search_expansion.mmd"),
            &vars,
        )
        .expect("gabarit search_expansion");

        let config_de_regle = |rule: &crate::search_strategy::ExpansionRule| {
            let mut cfg = serde_json::json!({
                "relation": rule.relation,
                "direction": format!("{:?}", rule.direction),
                "limit": rule.limit,
            });
            if let Some(ref se) = rule.source_entity {
                cfg["source_entity"] = serde_json::Value::String(se.clone());
            }
            cfg
        };

        if let Some(qs) = def.nodes.iter_mut().find(|n| n.name == "query_source") {
            if let serde_json::Value::Object(ref mut cfg) = qs.config {
                cfg.insert("kb_name".into(), serde_json::Value::String(kb_name.to_string()));
                cfg.insert("query".into(), serde_json::Value::String(query.to_string()));
                cfg.insert(
                    "options".into(),
                    serde_json::to_value(&strategy.search).expect("options sérialisables"),
                );
            }
        }

        if let Some(ps) = def.nodes.iter_mut().find(|n| n.name == "primary_search") {
            if let serde_json::Value::Object(ref mut cfg) = ps.config {
                // La fiche du composite exige `target` et `query` ; le payload
                // du port `source.query` les écrase à l'exécution — cette
                // config n'est que le défaut mort du graphe nu.
                cfg.insert("target".into(), serde_json::Value::String(kb_name.to_string()));
                cfg.insert("query".into(), serde_json::Value::String(query.to_string()));
            }
        }

        match strategy.expansions.split_first() {
            None => {
                // Pas d'expansion : le tronçon fetch/compose du gabarit tombe,
                // comme `rechercher` retire `render`.
                def.nodes.retain(|n| n.name != "fetch_related_0" && n.name != "compose");
                def.edges.retain(|e| {
                    e.to_node != "fetch_related_0"
                        && e.to_node != "compose"
                        && e.from_node != "fetch_related_0"
                });
            }
            Some((premiere, reste)) => {
                if let Some(f0) = def.nodes.iter_mut().find(|n| n.name == "fetch_related_0") {
                    f0.config = config_de_regle(premiere);
                }
                // Les règles suivantes : le nœud du gabarit, cloné par règle.
                let arrivee_modele = def
                    .edges
                    .iter()
                    .find(|e| e.to_node == "fetch_related_0")
                    .expect("arête vers fetch_related_0")
                    .clone();
                let depart_modele = def
                    .edges
                    .iter()
                    .find(|e| e.from_node == "fetch_related_0")
                    .expect("arête depuis fetch_related_0")
                    .clone();
                for (i, rule) in reste.iter().enumerate() {
                    let nom = format!("fetch_related_{}", i + 1);
                    def.nodes.push(crate::dataflow::checkpoint::NodeDef {
                        name: nom.clone(),
                        node_type: "FetchRelatedNode".to_string(),
                        config: config_de_regle(rule),
                    });
                    let mut arrivee = arrivee_modele.clone();
                    arrivee.to_node = nom.clone();
                    def.edges.push(arrivee);
                    let mut depart = depart_modele.clone();
                    depart.from_node = nom;
                    def.edges.push(depart);
                }
            }
        }

        // Le registre des fournis **plus** le type `SearchTool` : le
        // sous-graphe search_base promu nœud, que `primary_search` incarne.
        let (registry, _outils) = builtin_graph_tools().expect("registres fournis");
        let graph = DataflowGraph::from_definition(&def, &registry)
            .expect("search_expansion : graphe");
        Ok((graph, services))
    }
}

// ─── Migration support ──────────────────────────────────────────────────────
//
// Internal methods used by MigrationRunner. All DB logic for migrations lives
// here so the runner remains a pure orchestrator (filesystem + ordering).

use crate::dataflow::migrations::{AppliedMigration, MigrationError, MigrationFile};
use crate::dataflow::checkpoint::{ExecutionCheckpoint, timestamp_ms};

impl Catalog {
    /// Ensure migration schema tables exist.
    pub(crate) fn migration_initialize(&self) -> Result<(), MigrationError> {
        use crate::dialect::{ColumnDef, ColumnType};

        let migration_cols = vec![
            ColumnDef { name: "_uuid".into(), col_type: ColumnType::Text },
            ColumnDef { name: "version".into(), col_type: ColumnType::Int64 },
            ColumnDef { name: "name".into(), col_type: ColumnType::Text },
            ColumnDef { name: "status".into(), col_type: ColumnType::Text },
            ColumnDef { name: "direction".into(), col_type: ColumnType::Text },
            ColumnDef { name: "checksum".into(), col_type: ColumnType::Text },
            ColumnDef { name: "execution_id".into(), col_type: ColumnType::Text },
            ColumnDef { name: "applied_at".into(), col_type: ColumnType::Int64 },
            ColumnDef { name: "duration_ms".into(), col_type: ColumnType::Int64 },
            ColumnDef { name: "error".into(), col_type: ColumnType::Text },
        ];
        let ddl = self.dialect.create_table("_DataflowMigration", &migration_cols);
        self.conn.execute(&ddl)
            .map_err(|e| MigrationError::DbError(e.to_string()))?;

        let lock_cols = vec![
            ColumnDef { name: "_uuid".into(), col_type: ColumnType::Text },
            ColumnDef { name: "locked_by".into(), col_type: ColumnType::Text },
            ColumnDef { name: "locked_at".into(), col_type: ColumnType::Int64 },
            ColumnDef { name: "expires_at".into(), col_type: ColumnType::Int64 },
        ];
        let ddl = self.dialect.create_table("_DataflowMigrationLock", &lock_cols);
        self.conn.execute(&ddl)
            .map_err(|e| MigrationError::DbError(e.to_string()))?;

        Ok(())
    }

    /// Load applied migrations from the database.
    pub(crate) fn migration_load_applied(
        &self,
    ) -> Result<HashMap<u64, AppliedMigration>, MigrationError> {
        crate::dataflow::migrations::read_history_on(self.conn.as_ref(), self.dialect.as_ref())
    }

    /// Acquire migration lock (TTL-based).
    pub(crate) fn migration_acquire_lock(
        &self,
        lock_id: &str,
    ) -> Result<(), MigrationError> {
        const LOCK_TTL_MS: u64 = 10 * 60 * 1000;
        const LOCK_UUID: &str = "_migration_lock";
        let now = timestamp_ms();

        // Check existing lock
        let query = self.dialect.select_by_uuids(
            "_DataflowMigrationLock",
            &["locked_by", "locked_at", "expires_at"],
        );
        let result = self.conn
            .execute_with_params(
                &query,
                &[QueryParam::new(
                    "uuids",
                    CypherValue::List(vec![CypherValue::String(LOCK_UUID.to_string())]),
                )],
            )
            .map_err(|e| MigrationError::DbError(e.to_string()))?;

        if let Some(row) = result.rows.first() {
            let locked_by = row[0].as_str().unwrap_or("unknown").to_string();
            let locked_at = row[1].as_i64().unwrap_or(0) as u64;
            let expires_at = row[2].as_i64().unwrap_or(0) as u64;

            if now < expires_at {
                return Err(MigrationError::Locked {
                    by: locked_by,
                    since: locked_at,
                });
            }
            // Delete expired lock
            let del_query = self.dialect.batch_delete("_DataflowMigrationLock");
            self.conn
                .execute_with_params(
                    &del_query,
                    &[QueryParam::new(
                        "uuids",
                        CypherValue::List(vec![CypherValue::String(LOCK_UUID.to_string())]),
                    )],
                )
                .map_err(|e| MigrationError::DbError(e.to_string()))?;
        }

        // Create new lock
        let insert_query = self.dialect.batch_upsert(
            "_DataflowMigrationLock",
            &["_uuid", "locked_by", "locked_at", "expires_at"],
        );
        let mut item = std::collections::BTreeMap::new();
        item.insert("_uuid".to_string(), CypherValue::String(LOCK_UUID.to_string()));
        item.insert("locked_by".to_string(), CypherValue::String(lock_id.to_string()));
        item.insert("locked_at".to_string(), CypherValue::Int(now as i64));
        item.insert("expires_at".to_string(), CypherValue::Int((now + LOCK_TTL_MS) as i64));
        self.conn
            .execute_with_params(
                &insert_query,
                &[QueryParam::new(
                    "items",
                    CypherValue::List(vec![CypherValue::Map(item)]),
                )],
            )
            .map_err(|e| MigrationError::DbError(e.to_string()))?;

        Ok(())
    }

    /// Release migration lock.
    pub(crate) fn migration_release_lock(&self) -> Result<(), MigrationError> {
        const LOCK_UUID: &str = "_migration_lock";
        let query = self.dialect.batch_delete("_DataflowMigrationLock");
        self.conn
            .execute_with_params(
                &query,
                &[QueryParam::new(
                    "uuids",
                    CypherValue::List(vec![CypherValue::String(LOCK_UUID.to_string())]),
                )],
            )
            .map_err(|e| MigrationError::DbError(e.to_string()))?;
        Ok(())
    }

    /// Record a migration apply/rollback result.
    pub(crate) fn migration_record(
        &self,
        file: &MigrationFile,
        status: &str,
        direction: &str,
        execution_id: &str,
        duration_ms: u64,
        error: &str,
    ) -> Result<(), MigrationError> {
        let uuid = format!("migration-{:03}", file.version);
        let now = timestamp_ms();

        let query = self.dialect.batch_upsert(
            "_DataflowMigration",
            &["_uuid", "version", "name", "status", "direction", "checksum",
              "execution_id", "applied_at", "duration_ms", "error"],
        );
        let mut item = std::collections::BTreeMap::new();
        item.insert("_uuid".to_string(), CypherValue::String(uuid));
        item.insert("version".to_string(), CypherValue::Int(file.version as i64));
        item.insert("name".to_string(), CypherValue::String(file.name.clone()));
        item.insert("status".to_string(), CypherValue::String(status.to_string()));
        item.insert("direction".to_string(), CypherValue::String(direction.to_string()));
        item.insert("checksum".to_string(), CypherValue::String(file.checksum.clone()));
        item.insert("execution_id".to_string(), CypherValue::String(execution_id.to_string()));
        item.insert("applied_at".to_string(), CypherValue::Int(now as i64));
        item.insert("duration_ms".to_string(), CypherValue::Int(duration_ms as i64));
        item.insert("error".to_string(), CypherValue::String(error.to_string()));

        self.conn
            .execute_with_params(
                &query,
                &[QueryParam::new(
                    "items",
                    CypherValue::List(vec![CypherValue::Map(item)]),
                )],
            )
            .map_err(|e| MigrationError::DbError(e.to_string()))?;

        Ok(())
    }

    /// Update migration status only (used when file is missing on rollback).
    pub(crate) fn migration_update_status(
        &self,
        version: u64,
        status: &str,
    ) -> Result<(), MigrationError> {
        let uuid = format!("migration-{:03}", version);
        let query = self.dialect.batch_update_fields("_DataflowMigration", &["status"]);
        let mut item = std::collections::BTreeMap::new();
        item.insert("_uuid".to_string(), CypherValue::String(uuid));
        item.insert("status".to_string(), CypherValue::String(status.to_string()));

        self.conn
            .execute_with_params(
                &query,
                &[QueryParam::new(
                    "items",
                    CypherValue::List(vec![CypherValue::Map(item)]),
                )],
            )
            .map_err(|e| MigrationError::DbError(e.to_string()))?;
        Ok(())
    }

    /// Execute a migration graph with checkpoint support.
    pub(crate) fn migration_execute_graph(
        &self,
        graph: &mut DataflowGraph,
        execution_id: &str,
    ) -> Result<(), MigrationError> {
        let mut services = ServiceRegistry::new();
        let failures = self.migration_ingestion_services(&mut services)
            .map_err(|e| MigrationError::DbError(e.to_string()))?;

        let checkpoint_store = CypherCheckpointStore::new(self.conn.clone());
        checkpoint_store
            .initialize()
            .map_err(|e| MigrationError::DbError(e))?;

        let runtime = DataflowRuntime::with_services(100, services);
        runtime
            .execute_with_checkpoint(graph, &checkpoint_store, execution_id)
            .map_err(|e| MigrationError::ExecutionError {
                version: 0,
                name: String::new(),
                detail: e,
            })?;
        let failures = failures.lock().map_err(|e| MigrationError::DbError(e.to_string()))?;
        if !failures.is_empty() {
            return Err(MigrationError::ExecutionError {
                version: 0, name: String::new(), detail: format!("ingestion groups failed: {failures:?}"),
            });
        }
        Ok(())
    }

    /// Rollback a migration: undo nodes in reverse topological order,
    /// then re-enqueue restored entities and auto-drain.
    pub(crate) fn migration_rollback_graph(
        &mut self,
        graph: &mut DataflowGraph,
        checkpoint: &ExecutionCheckpoint,
    ) -> Result<(), MigrationError> {
        let order = graph
            .topological_sort()
            .map_err(|e| MigrationError::GraphError {
                version: 0,
                name: String::new(),
                detail: e,
            })?;
        let reversed: Vec<String> = order.into_iter().rev().collect();

        let mut services = ServiceRegistry::new();
        services.register("conn", self.conn.clone());
        let _services = Arc::new(services);

        for node_name in &reversed {
            let node_idx = graph
                .nodes
                .iter()
                .position(|n| n.name() == node_name)
                .ok_or_else(|| MigrationError::GraphError {
                    version: 0,
                    name: String::new(),
                    detail: format!("node '{}' not found in graph", node_name),
                })?;
            let node = &mut graph.nodes[node_idx];

            let undo_ctx = checkpoint
                .nodes
                .get(node_name.as_str())
                .and_then(|nc| nc.undo_context.clone());

            if let Some(ref ctx_val) = undo_ctx {
                let boxed_ctx: Box<dyn std::any::Any + Send> = Box::new(ctx_val.clone());
                node.undo(boxed_ctx)
                    .map_err(|e| MigrationError::ExecutionError {
                        version: 0,
                        name: String::new(),
                        detail: format!("undo of node '{}' failed: {e}", node_name),
                    })?;

                // After DeleteRecordNode undo, re-enqueue restored entities for re-ingestion
                if node.node_type() == "DeleteRecordNode" {
                    self.enqueue_restored_entities(ctx_val);
                }
            }
        }

        // Auto-drain: rebuild chunks, embeddings, FTS for restored entities
        if self.has_pending() {
            let _ = self.drain();
        }

        Ok(())
    }

    /// Extract restored entities from DeleteRecordNode undo context and enqueue
    /// them as creates so drain() will rebuild chunks/embeddings/FTS.
    ///
    /// The undo context is `{ "EntityName": [{ _uuid, field1, ... }, ...] }`.
    /// Entities are already restored in DB by undo() — we just need to re-run
    /// the ingestion pipeline (chunk, embed, FTS index).
    fn enqueue_restored_entities(&mut self, undo_ctx: &serde_json::Value) {
        let groups = match undo_ctx.as_object() {
            Some(g) => g,
            None => return,
        };
        for (entity_name, items) in groups {
            let arr = match items.as_array() {
                Some(a) => a,
                None => continue,
            };
            for item in arr {
                let props = match item.as_object() {
                    Some(p) => p,
                    None => continue,
                };
                let mut data = BTreeMap::new();
                for (k, v) in props {
                    data.insert(k.clone(), json_to_cypher_value(v));
                }
                // Build EntityRecord with the existing _uuid (entity already in DB).
                // Resolve the ref immediately — no downstream node needs to wait.
                let (entity_ref, resolver) = crate::refs::EntityRef::new(entity_name);
                if let Some(uuid) = data.get("_uuid").and_then(|v| v.as_str()) {
                    resolver.resolve(uuid.to_string());
                }
                self.pending.entities.push(EntityRecord {
                    entity_name: entity_name.clone(),
                    data,
                    entity_ref,
                    resolver: None, // already resolved above
                    vectors: None,
                });
                self.devoir(&entity_name, crate::disponibilite::Disponibilites::TOUT);
            }
        }
    }
}

/// Convert serde_json::Value to CypherValue (for re-enqueuing restored entities).
fn json_to_cypher_value(v: &serde_json::Value) -> CypherValue {
    match v {
        serde_json::Value::String(s) => CypherValue::String(s.clone()),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                CypherValue::Int(i)
            } else if let Some(f) = n.as_f64() {
                CypherValue::Float(f)
            } else {
                CypherValue::Null
            }
        }
        serde_json::Value::Bool(b) => CypherValue::Bool(*b),
        serde_json::Value::Null => CypherValue::Null,
        serde_json::Value::Array(arr) => {
            CypherValue::List(arr.iter().map(json_to_cypher_value).collect())
        }
        serde_json::Value::Object(obj) => {
            let map = obj
                .iter()
                .map(|(k, v)| (k.clone(), json_to_cypher_value(v)))
                .collect();
            CypherValue::Map(map)
        }
    }
}

// ─── Tests ─────────────────────────────────────────────────────────────────


/// **A value as a row's identity reads it** (30 November 2026): a text as it is, an absent or null one as an empty text
/// (as before), any other value — a number, a boolean, a list, a map — by its canonical JSON text. Before, every value
/// that was not a text was hashed as an empty one: rows with an integer identity overwrote each other.
fn identity_text(v: &CypherValue) -> String {
    match v {
        CypherValue::String(s) => s.clone(),
        CypherValue::Null | CypherValue::Blob(_) => String::new(),
        CypherValue::Typed { value, .. } => identity_text(value),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

/// **The refusal of a batch with identities that come twice** (30 November 2026), said for its caller: each identity
/// and its positions, and how to let the last one win.
pub fn duplicates_refusal(entity: &str, twice: &[DuplicateIdentity]) -> String {
    let said: Vec<String> = twice
        .iter()
        .map(|d| format!("{} aux positions {}", d.identity, d.positions.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", ")))
        .collect();
    format!(
        "{} identité(s) de {entity} en double dans le lot, rien n'est écrit : {} — corrigez la source, ou déclarez on_duplicate: \"last\" pour garder la dernière",
        twice.len(),
        said.join(" ; ")
    )
}

/// The refusal of a batch with values outside a closed vocabulary: each value, its field, its positions and the
/// vocabulary, and the ways out.
pub fn vocabulary_refusal(entity: &str, outside: &[OutsideValue]) -> String {
    let said: Vec<String> = outside
        .iter()
        .map(|o| {
            let positions = o.positions.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", ");
            format!("{} « {} » aux positions {positions} (vocabulaire : {})", o.field, o.value, o.vocabulary.join(", "))
        })
        .collect();
    format!(
        "{} valeur(s) hors du vocabulaire de {entity}, rien n'est écrit : {} — corrigez la source, ajoutez la valeur au vocabulaire du champ, ou déclarez on_unknown_value: \"keep\" pour les écrire telles quelles",
        outside.len(),
        said.join(" ; ")
    )
}

/// A value outside a field's closed vocabulary in a batch: the field, the value, the vocabulary (sorted) and where.
#[derive(Debug, Clone, PartialEq)]
pub struct OutsideValue {
    pub field: String,
    pub value: String,
    pub vocabulary: Vec<String>,
    pub positions: Vec<usize>,
}

/// An identity that comes twice in a batch: what it is (the declared identity's values, else its uuid) and where.
#[derive(Debug, Clone, PartialEq)]
pub struct DuplicateIdentity {
    pub identity: String,
    pub positions: Vec<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Les caches d'index ne vivent plus dans /tmp, et ceux des morts
    /// s'effacent** (8 novembre 2026, ticket des dossiers temporaires) : le
    /// dossier par défaut est hors de `temp_dir()` dès qu'il y a un dossier de
    /// cache ; sous une base donnée, le dossier `<pid>` d'un processus mort part,
    /// le sien et ce qui n'est pas un pid restent.
    #[test]
    fn index_caches_leave_tmp_and_dead_processes_are_swept() {
        if std::env::var_os("RAG3WEAVER_CACHE_DIR").is_none() && crate::commande::dossier_de_cache().is_some() {
            assert!(!index_cache_dir().starts_with(std::env::temp_dir()), "le cache d'index par défaut est dans /tmp : {}", index_cache_dir().display());
        }
        let d = tempfile::tempdir().unwrap();
        let mut fils = std::process::Command::new("true").spawn().unwrap();
        let mort = fils.id();
        fils.wait().unwrap();
        let moi = std::process::id();
        for nom in [mort.to_string(), moi.to_string(), "pas-un-pid".to_string()] {
            std::fs::create_dir_all(d.path().join(&nom).join("idx_0")).unwrap();
        }
        std::fs::write(d.path().join("4242"), b"un fichier, pas un dossier").unwrap();
        let effaces = sweep_dead_index_caches(d.path());
        if cfg!(all(feature = "daemon", feature = "rag3db-native")) {
            assert_eq!(effaces, 1, "le cache du mort part");
            assert!(!d.path().join(mort.to_string()).exists());
        }
        assert!(d.path().join(moi.to_string()).join("idx_0").exists(), "le sien reste");
        assert!(d.path().join("pas-un-pid").exists() && d.path().join("4242").exists(), "ce qui n'est pas un dossier de pid reste");
    }
    use crate::config::*;
    use crate::connection::MockConnection;
    use crate::embedder::MockEmbedder;

    // ── test config ────────────────────────────────────────────────────

    fn make_test_config() -> CatalogConfig {
        let mut fields = HashMap::new();
        fields.insert(
            "title".to_string(),
            FieldDef { currency: None, scale: None,
                field_type: FieldType::Text,
                title_for: Some("main".to_string()),
                content_for: None,

                boost: Some(2.0),
                default_value: None,
            },
        );
        fields.insert(
            "body".to_string(),
            FieldDef { currency: None, scale: None,
                field_type: FieldType::Text,
                title_for: None,
                content_for: Some(vec!["main".to_string()]),

                boost: None,
                default_value: None,
            },
        );
        fields.insert(
            "page_count".to_string(),
            FieldDef { currency: None, scale: None,
                field_type: FieldType::Int64,
                title_for: None,
                content_for: None,

                boost: None,
                default_value: None,
            },
        );

        let mut entities = HashMap::new();
        entities.insert(
            "Document".to_string(),
            EntityDef {
                fields,
                hashsafe: Some(vec!["title".to_string()]),
                derived_from: None,
            },
        );

        let mut relations = HashMap::new();
        relations.insert(
            "REFERENCES".to_string(),
            RelationDef {
                from: "Document".to_string(),
                to: "Document".to_string(),
                properties: None,
                key: Vec::new(),
            },
        );

        let mut knowledge_bases = HashMap::new();
        knowledge_bases.insert("main".to_string(), KBConfig::default());

        CatalogConfig {
            name: Some("test-catalog".to_string()),
            entities,
            relations,
            knowledge_bases,
            embedding_dim: 384,
            ..Default::default()
        }
    }

    /// **Par lot** : ces tests éprouvent la file — ce qu'un `create` met en
    /// attente, ce qu'un drain en fait. Le régime au tick, lui, a ses propres
    /// tests plus bas.
    fn make_catalog() -> Catalog {
        Catalog::new(
            Box::new(MockConnection::new()),
            Box::new(MockEmbedder::new(384)),
            make_test_config(),
        )
        .avec_regime(crate::disponibilite::RegimeEcriture::ParLot)
    }

    #[test]
    fn lexical_catalog_has_no_dense_services_signature_or_debt() {
        let mut catalog = Catalog::without_embedding_model(
            Box::new(MockConnection::new()), CatalogConfig::default(),
        );
        catalog.initialized = true;
        catalog.ensure_embedding_model().unwrap();
        assert_eq!(catalog.current_embedding_slug(), None);
        assert!(!catalog.embedder_is_remote());
        assert!(catalog.known_embedding_rate().unwrap().is_none());
        assert!(catalog.probe_embedding_rate(&["lexical only".into()]).unwrap().is_none());
        assert!(catalog.note_measured_embedding_rate(crate::estimate::Rate { chars_per_second: 10.0 }).is_err());
        let progress = catalog.index_progress().unwrap();
        assert!(progress.model.is_none());
        assert!(serde_json::to_value(&progress).unwrap()["model"].is_null());
        assert!(progress.line(None, 500).contains("sans vecteurs (non déclarés)"));
        assert!(catalog.registered_embedding_models().unwrap().is_empty());
        let mut services = ServiceRegistry::new();
        let _failures = catalog.enregistrer_les_services_d_ingestion(&mut services);
        for key in ["embedder", "embedding_dim", "embedding_slug"] {
            assert!(!services.has(key), "invented capability: {key}");
        }
        let mut search_services = ServiceRegistry::new();
        catalog.register_search_services(&mut search_services);
        assert!(!search_services.has("embedder"));
        assert!(!search_services.has("embedding_slug"));
        catalog.noter_la_dette_du_modele_courant();
        assert!(!catalog.peut_devoir_un_embarquement);
        assert!(catalog.vector_storage("Document_Chunk").is_err());
        assert!(catalog.embarquer_la_requete("dense", true, false, &mut Vec::new()).is_err());
        assert!(catalog.embarquer_la_requete("sparse", false, true, &mut Vec::new()).is_err());
        assert_eq!(catalog.embarquer_la_requete("lexical", false, false, &mut Vec::new()).unwrap(), (vec![], None));
    }

    #[test]
    fn lexical_catalog_refuses_dense_declarations_before_registration() {
        let mut catalog = Catalog::without_embedding_model(
            Box::new(MockConnection::new()), CatalogConfig::default(),
        );
        catalog.initialized = true;
        let mut fields = HashMap::new();
        fields.insert("body".into(), SimpleFieldDef {
            field_type: FieldType::Text, is_content: true, ..Default::default()
        });
        let result = catalog.register_entity("Dense", EntityConfig {
            fields, signals: search::SearchSignals::VECTOR, ..Default::default()
        });
        assert!(matches!(result, Err(CatalogError::EmbeddingModelUnavailable(_))));
        assert!(catalog.entity_configs.is_empty());
        assert!(catalog.config.entities.is_empty());
    }

    #[test]
    fn commit_unknown_invalidates_catalog_even_if_backend_poison_is_noop() {
        use crate::connection::{CallbackConnection, DbError, QueryResult};
        let calls = Arc::new(Mutex::new(Vec::new()));
        let observed = calls.clone();
        let conn = CallbackConnection::new(move |query, _| {
            observed.lock().unwrap().push(query.to_owned());
            match query {
                "COMMIT" => Err(DbError::QueryError("lost commit acknowledgement".into())),
                "ROLLBACK" => Err(DbError::QueryError("rollback connection lost".into())),
                _ => Ok(QueryResult::default()),
            }
        });
        assert!(conn.must_reopen().is_none(), "counterexample backend has no poison support");
        let mut catalog = Catalog::without_embedding_model(Box::new(conn), CatalogConfig::default());
        let escaped = catalog.conn_arc();
        catalog.initialized = true;
        catalog.set_in_transaction(true);
        let mut events = catalog.subscribe();
        catalog.publier(CatalogEvent::entites_changees("Document", vec!["one".into()], "ingested"));
        let error = catalog.commit_lot().unwrap_err().to_string();
        assert!(error.contains("lost commit acknowledgement") && error.contains("rollback connection lost"), "{error}");
        assert!(catalog.conn.must_reopen().is_some(), "the catalog family owns revocation");
        assert!(catalog.must_reopen().is_some());
        assert!(catalog.check_initialized().is_err());
        let before = calls.lock().unwrap().len();
        assert!(catalog.execute_raw("RETURN 1").is_err());
        assert!(escaped.execute("RETURN 1").is_err());
        assert!(catalog.set_scope(crate::scope::Scope::new("other", "cell")).is_err());
        assert!(catalog.persist_meta_key("foreign", "must not write").is_err());
        assert!(catalog.initialize().is_err());
        assert!(catalog.shutdown().is_err());
        assert_eq!(calls.lock().unwrap().len(), before);
        assert!(events.try_recv().is_err(), "an unqualified lot must not announce readiness");
    }

    #[test]
    fn committed_rows_with_failed_fts_never_announce_readiness_or_reuse_handle() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let mut catalog = Catalog::without_embedding_model(Box::new(MockConnection::new()), CatalogConfig::default());
        catalog.initialized = true;
        let calls=Arc::new(AtomicUsize::new(0));let observed=calls.clone();
        let store=CypherBlobStore::new(Arc::new(move |query, _| {
            if query==crate::cypher_blob_store::upsert_blobs_query() && observed.fetch_add(1,Ordering::SeqCst)==0 {
                return Err("first blob persistence failed".into());
            }
            Ok(crate::connection::QueryResult::default())
        }));
        let buffer=Arc::new(BufferedBlobStore::new(store));
        buffer.save("test-index","segment",b"retained after failed persistence").unwrap();
        catalog.blob_buffer=Some(buffer.clone());
        catalog.set_in_transaction(true);
        let mut events = catalog.subscribe();
        catalog.publier(CatalogEvent::entites_changees("Document", vec!["one".into()], "ingested"));
        let error = catalog.commit_lot().unwrap_err();
        assert!(matches!(error, CatalogError::MustReopen(_)));
        assert!(catalog.must_reopen().is_some());
        assert!(catalog.execute_raw("RETURN 1").is_err());
        match events.try_recv().expect("the persistence error must remain observable") {
            CatalogEvent::Error { context, message } => {
                assert_eq!(context, "blob_flush:lot");
                assert_eq!(message, "index blobs not persisted: first blob persistence failed");
            }
            event => panic!("unqualified rows announced an unexpected event: {event:?}"),
        }
        assert!(events.try_recv().is_err(), "no readiness event may follow the persistence error");
        assert_eq!(buffer.pending_len(), 1, "failed persistence retains its bytes");
        assert_eq!(calls.load(Ordering::SeqCst),1);
        drop(catalog);
        assert!(buffer.flush().is_err(), "last external clone must share the persistence fence");
        drop(buffer);
        assert_eq!(calls.load(Ordering::SeqCst),1,"shutdown and final buffer Drop must not retry");
    }

    // ─── Le plafond de la requête embarquée (query_max_chars, 15 novembre 2026) ───
    /// **An entity that declares `ftsPositions` keeps its positions, the others go without** (19 November
    /// 2026, the light profile, decided by c7 on the measure of the code base): the catalog creates every
    /// full text without positions unless told otherwise, and the declaration of one entity, in its own
    /// config (`ftsPositions: true`, the camelCase of a manifest), is the declared exception.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn an_entity_that_declares_fts_positions_keeps_them_and_the_others_go_without() {
        let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
        let config = CatalogConfig { name: Some("positions".into()), embedding_dim: 4, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(crate::embedder::AbsentEmbedder::new("absent", 4)), config);
        catalog.initialize().unwrap();
        let plain = crate::config::EntityConfig { signals: crate::search::SearchSignals::BM25, ..make_product_entity_config() };
        let mut declared = serde_json::to_value(&plain).unwrap();
        declared["ftsPositions"] = serde_json::json!(true);
        let declared: crate::config::EntityConfig = serde_json::from_value(declared).expect("ftsPositions is a field of an entity");
        catalog.register_entity("Product", declared).unwrap();
        catalog.register_entity("Plain", plain).unwrap();
        let positions = |catalog: &mut Catalog, entity: &str| {
            let table = catalog.resolve_search_target(entity).unwrap().parent_table;
            catalog.fts_handle_nomme(&table).unwrap_or_else(|e| panic!("the full text of {entity}: {e}")).config.positions
        };
        assert_eq!(positions(&mut catalog, "Plain"), Some(false), "no declaration: the light profile");
        assert_eq!(positions(&mut catalog, "Product"), Some(true), "ftsPositions: true keeps the positions");
    }

    // Conception relue par c7 : un défaut fixe de 6 000 caractères, une seule
    // fonction avant les trois chemins (dense, dual, creux), coupée sur un mot,
    // dite ; le plein texte garde la requête entière.

    #[cfg(feature = "rag3db-native")]
    fn catalogue_qui_note(regler: impl FnOnce(&mut Catalog)) -> (Catalog, Arc<std::sync::Mutex<Vec<usize>>>) {
        let (dense, tailles) = crate::embedder::embarqueur_qui_note(4);
        let conn = crate::Rag3dbConnection::in_memory().expect("base en mémoire");
        let ext = crate::backend::vector_extension_of_this_process().unwrap_or_else(|e| panic!("{e}"));
        crate::connection::DbConnection::execute(&conn, &format!("LOAD EXTENSION {}", crate::connection::cypher_path_literal(&ext))).expect("extension vecteur");
        let mut catalog = Catalog::new(Box::new(conn), Box::new(dense), CatalogConfig { name: Some("plafond".into()), embedding_dim: 4, ..Default::default() });
        regler(&mut catalog);
        catalog.initialize().unwrap();
        (catalog, tailles)
    }

    /// 40 000 caractères, des mots de sept lettres.
    #[cfg(feature = "rag3db-native")]
    fn longue_requete() -> String {
        "requête ".repeat(5_000)
    }

    #[cfg(feature = "rag3db-native")]
    fn coupe_dite(w: &[String]) -> bool {
        w.iter().any(|a| a.contains("requête coupée de 40000 à") && a.contains("le plein texte garde la requête entière"))
    }

    /// **1. Une requête longue arrive bornée au dense**, coupée sur un mot, et
    /// la recherche le dit.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn plafond_une_requete_longue_arrive_bornee_au_dense_et_c_est_dit() {
        let (mut catalog, tailles) = catalogue_qui_note(|_| {});
        let mut w = Vec::new();
        catalog.embarquer_la_requete(&longue_requete(), true, false, &mut w).unwrap();
        let t = tailles.lock().unwrap().clone();
        assert_eq!(t.len(), 1, "un seul texte embarqué : {t:?}");
        assert!(t[0] <= crate::search::DEFAULT_QUERY_MAX_CHARS && t[0] > 5_900, "bornée au défaut, sur un mot : {t:?}");
        assert!(coupe_dite(&w), "la coupe se dit : {w:?}");
        let (coupee, dit) = crate::search::query_for_embedding("alpha beta gamma", 12);
        assert_eq!(coupee, "alpha beta", "coupée sur la dernière frontière de mot");
        assert!(dit.is_some_and(|d| d.contains("requête coupée de 16 à 10 caractères")));
    }

    /// **2. Par le dual** (dense et creux en un appel, le chemin du 7879).
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn plafond_une_requete_longue_arrive_bornee_au_dual() {
        let (dual, tailles_dual) = crate::embedder::dual_qui_note(4);
        let (creux, tailles_creux) = crate::embedder::creux_qui_note();
        let (mut catalog, tailles_dense) = catalogue_qui_note(|c| {
            c.set_sparse_embedder(Arc::new(creux));
            c.set_dual_embedder(Arc::new(dual));
        });
        let mut w = Vec::new();
        catalog.embarquer_la_requete(&longue_requete(), true, true, &mut w).unwrap();
        let t = tailles_dual.lock().unwrap().clone();
        assert_eq!(t.len(), 1, "le dual embarque la requête : {t:?}");
        assert!(t[0] <= crate::search::DEFAULT_QUERY_MAX_CHARS, "bornée : {t:?}");
        assert!(tailles_dense.lock().unwrap().is_empty() && tailles_creux.lock().unwrap().is_empty(), "une seule passe, par le dual");
        assert!(coupe_dite(&w), "{w:?}");
    }

    /// **3. Par le creux seul.**
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn plafond_une_requete_longue_arrive_bornee_au_creux() {
        let (creux, tailles) = crate::embedder::creux_qui_note();
        let (mut catalog, _) = catalogue_qui_note(|c| c.set_sparse_embedder(Arc::new(creux)));
        let mut w = Vec::new();
        catalog.embarquer_la_requete(&longue_requete(), false, true, &mut w).unwrap();
        let t = tailles.lock().unwrap().clone();
        assert_eq!(t.len(), 1, "{t:?}");
        assert!(t[0] <= crate::search::DEFAULT_QUERY_MAX_CHARS, "bornée : {t:?}");
        assert!(coupe_dite(&w), "{w:?}");
    }

    /// **4. Une requête courte passe intacte**, sans avertissement ; un plafond
    /// déclaré au catalogue vaut à la place du défaut.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn plafond_une_requete_courte_passe_intacte_et_le_plafond_declare_vaut() {
        let (mut catalog, tailles) = catalogue_qui_note(|_| {});
        let mut w = Vec::new();
        catalog.embarquer_la_requete("fonction courte", true, false, &mut w).unwrap();
        assert_eq!(*tailles.lock().unwrap(), vec![15]);
        assert!(w.is_empty(), "rien à dire : {w:?}");
        let (mut declare, tailles) = catalogue_qui_note(|c| c.config.query_max_chars = Some(100));
        declare.embarquer_la_requete(&longue_requete(), true, false, &mut w).unwrap();
        let t = tailles.lock().unwrap().clone();
        assert!(t[0] <= 100 && t[0] > 90, "le plafond déclaré : {t:?}");
    }

    // ─── The rate key by called address and host (16 November 2026) ───
    // Agreed with the banc (docs/banc/16-11-2026/03-le-banc-d-etalonnage.md, § 7) :
    // `embedding_rate:{model}:{address}@{host}`, the old `{model}:service|local`
    // read as a fallback and no longer written.

    /// A service-like embedder : distant, with the address it calls.
    #[cfg(feature = "rag3db-native")]
    struct CallingEmbedder(Option<String>);

    #[cfg(feature = "rag3db-native")]
    impl Embedder for CallingEmbedder {
        fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, crate::embedder::EmbedError> {
            Ok(texts.iter().map(|_| vec![0.5; 4]).collect())
        }
        fn dim(&self) -> usize { 4 }
        fn name(&self) -> &str { "rate-model" }
        fn distant(&self) -> bool { self.0.is_some() }
        fn called_address(&self) -> Option<String> { self.0.clone() }
    }

    #[cfg(feature = "rag3db-native")]
    fn catalog_calling(address: Option<&str>) -> Catalog {
        let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
        let ext = crate::backend::vector_extension_of_this_process().unwrap_or_else(|e| panic!("{e}"));
        crate::connection::DbConnection::execute(&conn, &format!("LOAD EXTENSION {}", crate::connection::cypher_path_literal(&ext))).expect("vector extension");
        let mut catalog = Catalog::new(Box::new(conn), Box::new(CallingEmbedder(address.map(String::from))), CatalogConfig { name: Some("rates".into()), embedding_dim: 4, ..Default::default() });
        catalog.initialize().unwrap();
        catalog
    }

    /// **The measured rate is noted under the called address and the host**, and
    /// the old key is no longer written.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn the_measured_rate_is_noted_under_the_called_address_and_host() {
        let catalog = catalog_calling(Some("127.0.0.1:7999"));
        catalog.note_measured_embedding_rate(crate::estimate::Rate { chars_per_second: 1234.0 }).unwrap();
        let place = format!("127.0.0.1:7999@{}", crate::catalog::progress::this_host());
        assert_eq!(catalog.embedding_rate_at("rate-model", &place).unwrap().map(|r| r.chars_per_second.round()), Some(1234.0), "noted under {place}");
        assert_eq!(catalog.embedding_rate("rate-model", "service").unwrap(), None, "the old key is no longer written");
        assert_ne!(crate::catalog::progress::this_host(), "unknown-host", "the host is this machine's name");
    }

    /// **An in-process embedder is noted as `local@<host>`.**
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn an_in_process_embedder_is_noted_as_local_at_its_host() {
        let catalog = catalog_calling(None);
        catalog.note_measured_embedding_rate(crate::estimate::Rate { chars_per_second: 77.0 }).unwrap();
        let place = format!("local@{}", crate::catalog::progress::this_host());
        assert_eq!(catalog.embedding_rate_at("rate-model", &place).unwrap().map(|r| r.chars_per_second.round()), Some(77.0));
        assert_eq!(catalog.embedding_rate("rate-model", "local").unwrap(), None);
    }

    /// **The known rate reads the new key first, then falls back to the old one.**
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn the_known_rate_falls_back_to_the_old_key_then_prefers_the_new_one() {
        let catalog = catalog_calling(Some("127.0.0.1:7999"));
        catalog.note_embedding_rate("rate-model", "service", crate::estimate::Rate { chars_per_second: 500.0 }).unwrap();
        assert_eq!(catalog.known_embedding_rate().unwrap().map(|r| r.chars_per_second.round()), Some(500.0), "the old key, as a fallback");
        let place = format!("127.0.0.1:7999@{}", crate::catalog::progress::this_host());
        catalog.note_embedding_rate_at("rate-model", &place, crate::estimate::Rate { chars_per_second: 900.0 }).unwrap();
        assert_eq!(catalog.known_embedding_rate().unwrap().map(|r| r.chars_per_second.round()), Some(900.0), "the new key wins");
        let other = format!("127.0.0.1:7888@{}", crate::catalog::progress::this_host());
        assert_eq!(catalog.embedding_rate_at("rate-model", &other).unwrap(), None, "another address has its own rate");
    }

    #[cfg(feature = "rag3db-native")]
    struct MutableCallingEmbedder {
        address: Arc<Mutex<Option<String>>>,
        calls: Arc<std::sync::atomic::AtomicUsize>,
    }

    #[cfg(feature = "rag3db-native")]
    impl Embedder for MutableCallingEmbedder {
        fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, crate::embedder::EmbedError> {
            self.calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Ok(texts.iter().map(|_| vec![0.5; 4]).collect())
        }
        fn dim(&self) -> usize { 4 }
        fn name(&self) -> &str { "rate-model" }
        fn distant(&self) -> bool { true }
        fn called_address(&self) -> Option<String> { self.address.lock().unwrap().clone() }
    }

    #[cfg(feature = "rag3db-native")]
    fn set_mutable_rate_provider(catalog: &mut Catalog, address: Option<&str>)
        -> (Arc<Mutex<Option<String>>>, Arc<std::sync::atomic::AtomicUsize>)
    {
        let address = Arc::new(Mutex::new(address.map(String::from)));
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        catalog.set_embedder(Arc::new(MutableCallingEmbedder { address: address.clone(), calls: calls.clone() }));
        (address, calls)
    }

    #[cfg(feature = "rag3db-native")]
    #[test]
    fn an_unknown_remote_rate_address_never_becomes_local_or_calls_the_provider() {
        let mut catalog = catalog_calling(Some("127.0.0.1:7999"));
        let (_address, calls) = set_mutable_rate_provider(&mut catalog, None);
        let local = format!("local@{}", crate::catalog::progress::this_host());
        catalog.note_embedding_rate("rate-model", "service", crate::estimate::Rate { chars_per_second: 500.0 }).unwrap();
        catalog.note_embedding_rate_at("rate-model", &local, crate::estimate::Rate { chars_per_second: 900.0 }).unwrap();
        assert_eq!(catalog.known_embedding_rate().unwrap().unwrap().chars_per_second, 500.0);
        let error = catalog.note_measured_embedding_rate(crate::estimate::Rate { chars_per_second: 700.0 }).unwrap_err();
        assert!(error.to_string().contains("provenance"), "{error}");
        assert_eq!(catalog.embedding_rate("rate-model", "service").unwrap().unwrap().chars_per_second, 500.0);
        assert_eq!(catalog.embedding_rate_at("rate-model", &local).unwrap().unwrap().chars_per_second, 900.0);
        assert_eq!(calls.load(std::sync::atomic::Ordering::Relaxed), 0);
    }

    /// **A probe without a known provenance measures, and notes nothing** (18
    /// November 2026) : the estimate of a backend whose embedder is remote
    /// without an address failed on « embedding rate provenance is unknown ».
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_probe_without_a_known_provenance_measures_and_notes_nothing() {
        let mut catalog = catalog_calling(Some("127.0.0.1:7999"));
        let (_address, calls) = set_mutable_rate_provider(&mut catalog, None);
        catalog.probe_embedding_rate(&["pub fn a() {}\n".repeat(50)]).expect("the estimate goes on without a known provenance");
        assert!(calls.load(std::sync::atomic::Ordering::Relaxed) > 0, "the probe still measures");
        assert_eq!(catalog.embedding_rate("rate-model", "service").unwrap(), None, "nothing under the old key");
        assert_eq!(catalog.embedding_rate("rate-model", "local").unwrap(), None, "nothing under a local key");
        assert_eq!(catalog.known_embedding_rate().unwrap(), None, "nothing noted at all");
    }

    /// **A new base reads the host's declared rate, times 0.5, and says so** (19
    /// November 2026, point 7 of the vision : the search waits for the index if it
    /// is short). The catalog's key wins ; another address or host, or no
    /// declaration, is unknown ; an unreadable declaration is unknown, with its reason.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_new_base_reads_the_declared_rate_and_says_its_source() {
        use crate::catalog::progress::RateSource;
        let place = tempfile::tempdir().unwrap();
        let host = crate::catalog::progress::this_host();
        let write = |name: &str, body: String| { let p = place.path().join(name); std::fs::write(&p, body).unwrap(); p };
        let declared = |address: &str, host: &str| format!(
            r#"{{"version": 1, "rates": {{"rate-model:{address}@{host}": {{"chars_per_second": 1000, "measured_at": "2026-11-18", "source": "banc"}}}}}}"#);
        let ours = write("ours.json", declared("127.0.0.1:7999", &host));
        let catalog = catalog_calling(Some("127.0.0.1:7999"));
        let (rate, source) = catalog.embedding_rate_for_wait_from(Some(&ours)).unwrap();
        assert_eq!(rate.map(|r| r.chars_per_second), Some(500.0), "the banc's rate, times 0.5");
        assert_eq!(source, RateSource::Bench { measured_at: "2026-11-18".into(), factor: 0.5 });
        assert_eq!(source.key(), "bench");
        for other in [write("address.json", declared("127.0.0.1:7888", &host)), write("host.json", declared("127.0.0.1:7999", "another-host"))] {
            assert_eq!(catalog.embedding_rate_for_wait_from(Some(&other)).unwrap(), (None, RateSource::Unknown { reason: None }), "another address or host");
        }
        assert_eq!(catalog.embedding_rate_for_wait_from(None).unwrap(), (None, RateSource::Unknown { reason: None }), "no declaration");
        assert_eq!(catalog.embedding_rate_for_wait_from(Some(&place.path().join("absent.json"))).unwrap(), (None, RateSource::Unknown { reason: None }), "an absent file");
        for (name, body) in [("broken.json", "{".to_string()), ("version.json", r#"{"version": 2, "rates": {}}"#.to_string()),
                             ("zero.json", declared("127.0.0.1:7999", &host).replace("1000", "0"))] {
            let (rate, source) = catalog.embedding_rate_for_wait_from(Some(&write(name, body))).unwrap();
            assert_eq!(rate, None, "{name}");
            assert!(matches!(&source, RateSource::Unknown { reason: Some(r) } if r.contains("déclaration illisible")), "{name} : {source:?}");
        }
        catalog.note_measured_embedding_rate(crate::estimate::Rate { chars_per_second: 900.0 }).unwrap();
        assert_eq!(catalog.embedding_rate_for_wait_from(Some(&ours)).unwrap(), (Some(crate::estimate::Rate { chars_per_second: 900.0 }), RateSource::Index), "the catalog's key wins");
    }

    #[cfg(feature = "rag3db-native")]
    #[test]
    fn rate_keys_keep_addresses_and_client_hosts_isolated() {
        let catalog = catalog_calling(Some("127.0.0.1:7999"));
        let places = [("127.0.0.1:7999@client-one", 100.0), ("127.0.0.1:7888@client-one", 200.0), ("127.0.0.1:7999@client-two", 300.0)];
        for (place, chars_per_second) in places {
            catalog.note_embedding_rate_at("rate-model", place, crate::estimate::Rate { chars_per_second }).unwrap();
        }
        for (place, expected) in places {
            assert_eq!(catalog.embedding_rate_at("rate-model", place).unwrap().unwrap().chars_per_second, expected);
        }
        assert_eq!(catalog.embedding_rate_at("rate-model", "127.0.0.1:7888@client-two").unwrap(), None);
        assert_eq!(catalog.embedding_rate("rate-model", "service").unwrap(), None);
    }

    #[cfg(feature = "rag3db-native")]
    #[test]
    fn the_known_rate_tracks_the_taken_address_without_provider_calls() {
        let mut catalog = catalog_calling(Some("127.0.0.1:7999"));
        let (address, calls) = set_mutable_rate_provider(&mut catalog, Some("127.0.0.1:7999"));
        catalog.note_measured_embedding_rate(crate::estimate::Rate { chars_per_second: 100.0 }).unwrap();
        *address.lock().unwrap() = Some("127.0.0.1:7888".into());
        assert_eq!(catalog.known_embedding_rate().unwrap(), None, "a new take cannot borrow the previous take's rate");
        catalog.note_measured_embedding_rate(crate::estimate::Rate { chars_per_second: 200.0 }).unwrap();
        assert_eq!(catalog.known_embedding_rate().unwrap().unwrap().chars_per_second, 200.0);
        let previous = format!("127.0.0.1:7999@{}", crate::catalog::progress::this_host());
        assert_eq!(catalog.embedding_rate_at("rate-model", &previous).unwrap().unwrap().chars_per_second, 100.0);
        *address.lock().unwrap() = None;
        assert_eq!(catalog.known_embedding_rate().unwrap(), None);
        assert_eq!(calls.load(std::sync::atomic::Ordering::Relaxed), 0);
    }

    #[cfg(feature = "rag3db-native")]
    #[test]
    fn rate_place_access_requires_an_address_and_host_without_legacy_writes() {
        let catalog = catalog_calling(Some("127.0.0.1:7999"));
        for place in ["service", "local", "@host", "127.0.0.1:7999@"] {
            assert!(catalog.embedding_rate_at("rate-model", place).is_err());
            assert!(catalog.note_embedding_rate_at("rate-model", place, crate::estimate::Rate { chars_per_second: 100.0 }).is_err());
        }
        assert_eq!(catalog.embedding_rate("rate-model", "service").unwrap(), None);
        assert_eq!(catalog.embedding_rate("rate-model", "local").unwrap(), None);
    }

    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_shared_embedder_forwards_its_called_address() {
        let embedder: Arc<dyn Embedder> = Arc::new(CallingEmbedder(Some("127.0.0.1:7999".into())));
        assert_eq!(Embedder::called_address(&embedder), Some("127.0.0.1:7999".into()));
    }

    #[test]
    fn lexical_catalog_refuses_sparse_provider_before_initialization_effects() {
        let mut catalog = Catalog::without_embedding_model(Box::new(MockConnection::new()), CatalogConfig::default());
        catalog.set_sparse_embedder(Arc::new(crate::embedder::MockSparseEmbedder::new()));
        assert!(matches!(catalog.initialize(), Err(CatalogError::EmbeddingModelUnavailable(_))));
        assert!(!catalog.initialized);
        assert!(catalog.embarquer_la_requete("sparse", false, true, &mut Vec::new()).is_err());
    }

    fn inject_blob_failure(cat: &mut Catalog) -> Arc<BufferedBlobStore<CypherBlobStore>> {
        let store = CypherBlobStore::new(Arc::new(|_, _| Err("injected buffer pool full".into())));
        let buffer = Arc::new(BufferedBlobStore::new(store));
        buffer.save("test-index", "segment", b"must survive retry").unwrap();
        cat.blob_buffer = Some(buffer.clone());
        buffer
    }

    #[test]
    fn index_flush_failure_is_returned_and_pending_bytes_survive() {
        let mut cat = make_catalog();
        let buffer = inject_blob_failure(&mut cat);
        assert!(matches!(cat.flush_blob_store("test"), Err(CatalogError::IndexPersistence(_))));
        assert_eq!(buffer.pending_len(), 1);
        assert_eq!(buffer.load("test-index", "segment").unwrap(), b"must survive retry");
        assert!(matches!(cat.shutdown(), Err(CatalogError::IndexPersistence(_))));
        assert_eq!(buffer.pending_len(), 1);
    }

    #[test]
    fn ingestion_does_not_acknowledge_unpersisted_index_blobs() {
        let mut cat = make_catalog();
        cat.initialize().unwrap();
        let buffer = inject_blob_failure(&mut cat);
        let result = cat.ingest_entities("Document", vec![make_doc_data("hello", "text")]);
        assert!(matches!(result, Err(CatalogError::IndexPersistence(_))), "{result:?}");
        assert_eq!(buffer.pending_len(), 1);
    }

    #[test]
    fn drain_does_not_advertise_ready_after_blob_failure() {
        let mut cat = make_catalog();
        cat.initialize().unwrap();
        inject_blob_failure(&mut cat);
        cat.create("Document", make_doc_data("hello", "text")).unwrap();
        let result = cat.drain();
        assert!(result.failed > 0);
        assert_eq!(result.rendu_pret, Some(crate::disponibilite::Disponibilites::AUCUNE));
        assert!(result.warnings.iter().any(|w| w.contains("index persistence failed")));
    }

    fn make_doc_data(title: &str, body: &str) -> BTreeMap<String, CypherValue> {
        let mut data = BTreeMap::new();
        data.insert("title".to_string(), CypherValue::String(title.to_string()));
        data.insert("body".to_string(), CypherValue::String(body.to_string()));
        data.insert("page_count".to_string(), CypherValue::Int(42));
        data
    }

    /// **Two records of one identity in a batch are named, not merged** (30 November 2026): the catalogue says the
    /// identity and its positions; the ingestion node refuses the batch, saying them and `on_duplicate`, and with
    /// `on_duplicate: "last"` the last one wins, as before.
    #[test]
    fn two_records_of_one_identity_in_a_batch_are_named_not_merged() {
        let mut cat = make_catalog();
        cat.initialize().unwrap();
        let records = vec![make_doc_data("Same Title", "a"), make_doc_data("Other", "b"), make_doc_data("Same Title", "c")];
        let twice = cat.duplicate_identities("Document", &records).unwrap();
        assert_eq!(twice.len(), 1, "{twice:?}");
        assert_eq!(twice[0].positions, vec![0, 2]);
        assert!(twice[0].identity.contains("Same Title"), "{twice:?}");
        let cat = Arc::new(Mutex::new(cat));
        let json = serde_json::to_value(&records).unwrap().to_string();
        let run = |config: serde_json::Value| -> Result<(), String> {
            use crate::dataflow::node_registry::NodeFactory;
            let mut node = crate::dataflow::ingest_node::IngestEntitiesNodeFactory.create("i", &config)?;
            let mut services = crate::dataflow::ServiceRegistry::new();
            services.register("catalog", cat.clone());
            let mut ctx = crate::dataflow::node::NodeContext::with_services(Arc::new(services));
            node.execute(&mut ctx)
        };
        let e = run(serde_json::json!({ "entity": "Document", "records_json": json })).expect_err("refused");
        assert!(e.contains("Same Title") && e.contains("0, 2") && e.contains("on_duplicate"), "{e}");
        let last = run(serde_json::json!({ "entity": "Document", "records_json": json, "on_duplicate": "last" }));
        assert!(last.as_ref().map_or_else(|e| !e.contains("on_duplicate"), |_| true), "the last wins when asked: {last:?}");
    }

    /// **A value outside a closed vocabulary is named at ingestion** (the catalogue's brick 8c, 30 November 2026). A
    /// field that declares its `values` takes no other: `Gazole` where the vocabulary says `Diesel, Essence` is refused
    /// with its field, its positions and the vocabulary, nothing written, an element of a list as well as a value; an
    /// absent value is not outside. `on_unknown_value: "keep"` writes them as they are.
    #[test]
    fn a_value_outside_a_closed_vocabulary_is_named_at_ingestion() {
        let mut cat = make_catalog();
        cat.initialize().unwrap();
        let vocabulary = |v: &[&str]| Some(v.iter().map(|s| s.to_string()).collect());
        let fields: HashMap<String, SimpleFieldDef> = [
            ("key", SimpleFieldDef { field_type: FieldType::String, is_content: true, ..Default::default() }),
            ("fuel", SimpleFieldDef { field_type: FieldType::String, values: vocabulary(&["Diesel", "Essence"]), ..Default::default() }),
            ("options", SimpleFieldDef { field_type: FieldType::List(Box::new(FieldType::String)), values: vocabulary(&["GPS", "Clim"]), ..Default::default() }),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        cat.register_entity("Car", EntityConfig { fields, signals: crate::search::SearchSignals::NONE, hashsafe: Some(vec!["key".into()]), ..Default::default() }).unwrap();
        let record = |key: &str, fuel: Option<&str>, options: Option<&[&str]>| -> BTreeMap<String, CypherValue> {
            let mut r = BTreeMap::new();
            r.insert("key".into(), CypherValue::String(key.into()));
            r.insert("fuel".into(), fuel.map_or(CypherValue::Null, |f| CypherValue::String(f.into())));
            r.insert("options".into(), options.map_or(CypherValue::Null, |o| CypherValue::List(o.iter().map(|s| CypherValue::String(s.to_string())).collect())));
            r
        };
        let records = vec![
            record("a", Some("Diesel"), Some(&["GPS"])),
            record("b", Some("Gazole"), Some(&["Clim"])),
            record("c", Some("Essence"), Some(&["GPS", "Toit"])),
            record("d", Some("Gazole"), None),
            record("e", None, Some(&[])),
        ];
        let cat = Arc::new(Mutex::new(cat));
        let json = serde_json::to_value(&records).unwrap().to_string();
        let run = |config: serde_json::Value| -> Result<(), String> {
            use crate::dataflow::node_registry::NodeFactory;
            let mut node = crate::dataflow::ingest_node::IngestEntitiesNodeFactory.create("i", &config)?;
            let mut services = crate::dataflow::ServiceRegistry::new();
            services.register("catalog", cat.clone());
            let mut ctx = crate::dataflow::node::NodeContext::with_services(Arc::new(services));
            node.execute(&mut ctx)
        };
        let e = run(serde_json::json!({ "entity": "Car", "records_json": json })).expect_err("refused");
        for said in ["fuel « Gazole » aux positions 1, 3", "Diesel, Essence", "options « Toit » aux positions 2", "Clim, GPS", "on_unknown_value"] {
            assert!(e.contains(said), "« {said} » is said: {e}");
        }
        assert!(!e.contains("Diesel »") && !e.contains("« GPS"), "a value of the vocabulary is not named: {e}");
        let keep = run(serde_json::json!({ "entity": "Car", "records_json": json, "on_unknown_value": "keep" }));
        assert!(keep.as_ref().map_or_else(|e| !e.contains("on_unknown_value"), |_| true), "kept when asked: {keep:?}");
        let typo = run(serde_json::json!({ "entity": "Car", "records_json": json, "on_unknown_value": "garder" }));
        assert!(typo.is_err_and(|e| e.contains("refuse or keep")), "an unknown choice is refused");
    }

    /// **A link and an original value are declared, always returned, never indexed** (the catalogue's bricks 8d and
    /// 8e, 30 November 2026). A photo's address is declared `kind: "link"`, the price as written next to the normalized
    /// one `rawOf: "price"`: both come back with every found record without `returnFields`, the schema map says what
    /// they are, and neither is ever a title or a content. A link is a text; an original names another field.
    #[test]
    fn a_link_and_an_original_value_are_declared_returned_and_never_indexed() {
        let mut cat = make_catalog();
        cat.initialize().unwrap();
        let entity = |extra: serde_json::Value| -> EntityConfig {
            let mut fields = serde_json::json!({
                "key": {"type": "string"}, "name": {"type": "string", "isTitle": true}, "body": {"type": "string", "isContent": true},
                "photo": {"type": "string", "kind": "link"}, "price": {"type": "double"}, "price_raw": {"type": "string", "rawOf": "price"}
            });
            for (k, v) in extra.as_object().unwrap() {
                fields[k] = v.clone();
            }
            EntityConfig { fields: serde_json::from_value(fields).unwrap(), signals: crate::search::SearchSignals::BM25, hashsafe: Some(vec!["key".into()]), ..Default::default() }
        };
        cat.register_entity("Car", entity(serde_json::json!({}))).unwrap();
        let returned = cat.resolve_search_target("Car").unwrap().enrich_fields;
        assert!(returned.iter().any(|f| f == "photo") && returned.iter().any(|f| f == "price_raw"), "returned without returnFields: {returned:?}");
        let champs = crate::dataflow::schema_nodes::construire(&cat, "Car").targets[0].champs.clone();
        assert!(champs.iter().any(|c| c == "photo (lien)") && champs.iter().any(|c| c == "price_raw (valeur d'origine de price)"), "{champs:?}");
        for (name, extra, said) in [
            ("IndexedLink", serde_json::json!({"photo": {"type": "string", "kind": "link", "isContent": true}}), "photo"),
            ("NumberLink", serde_json::json!({"photo": {"type": "double", "kind": "link"}}), "photo"),
            ("IndexedRaw", serde_json::json!({"price_raw": {"type": "string", "rawOf": "price", "isTitle": true}, "name": {"type": "string"}}), "price_raw"),
            ("UnknownRaw", serde_json::json!({"price_raw": {"type": "string", "rawOf": "prix"}}), "prix"),
            ("SelfRaw", serde_json::json!({"price_raw": {"type": "string", "rawOf": "price_raw"}}), "price_raw"),
        ] {
            let e = cat.register_entity(name, entity(extra)).expect_err(name).to_string();
            assert!(e.contains(said), "{name}: {e}");
        }
    }

    /// **An ingestion takes its records by a port** (the catalogue's lot 10b′, 30 November 2026): a graph reads,
    /// classes, normalizes, then ingests in one run, the records coming from the node before. Wired, the `records`
    /// input stands for `records_json`, under the same checks: two records of one identity, a value outside a closed
    /// vocabulary are refused, nothing written.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn an_ingestion_takes_its_records_by_a_port() {
        use crate::dataflow::graph_tool::{execute_definition, GraphTool, NodeTypePolicy};
        let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
        let mut cat = Catalog::new(Box::new(conn), Box::new(crate::embedder::AbsentEmbedder::new("absent", 4)), CatalogConfig { name: Some("by-port".into()), embedding_dim: 4, ..Default::default() });
        cat.initialize().unwrap();
        let fields: HashMap<String, SimpleFieldDef> = [
            ("key", SimpleFieldDef { field_type: FieldType::String, is_content: true, ..Default::default() }),
            ("fuel", SimpleFieldDef { field_type: FieldType::String, values: Some(vec!["Diesel".into(), "Essence".into()]), ..Default::default() }),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        cat.register_entity("Car", EntityConfig { fields, signals: crate::search::SearchSignals::NONE, hashsafe: Some(vec!["key".into()]), ..Default::default() }).unwrap();
        let cat = Arc::new(Mutex::new(cat));
        let mut registry = crate::dataflow::NodeRegistry::new();
        crate::dataflow::node_factories::register_builtins(&mut registry);
        let mmd = "%% tool: t\n%% description: records by a port\n%% param: rows json! -- Rows\n%% result: i.done\ngraph LR\n    v[\"ValueNode(type='Any', value=$rows)\"]\n    i[\"IngestEntitiesNode(entity='Car')\"]\n    v -->|value:records| i\n";
        let run = |rows: serde_json::Value| -> Result<String, String> {
            let tool = GraphTool::from_mermaid(mmd).and_then(|t| t.bind(&registry)).map_err(|e| e.to_string())?;
            let def = tool.instantiate(&serde_json::json!({ "rows": rows })).map_err(|e| e.to_string())?;
            let mut services = crate::dataflow::ServiceRegistry::new();
            services.register("catalog", cat.clone());
            execute_definition(&def, &registry, Arc::new(services), &NodeTypePolicy::All, tool.result()).map_err(|e| e.to_string())
        };
        run(serde_json::json!([{"key": "a", "fuel": "Diesel"}, {"key": "b", "fuel": "Essence"}])).unwrap_or_else(|e| panic!("records wired by a port are ingested: {e}"));
        let row = |k: &str, f: &str| BTreeMap::from([("key".to_string(), CypherValue::String(k.into())), ("fuel".to_string(), CypherValue::String(f.into()))]);
        {
            let c = cat.lock().unwrap();
            let uuid = c.entity_uuid("Car", &row("a", "Diesel")).unwrap();
            assert!(c.get("Car", &uuid).unwrap().is_some(), "the record given by the port is written");
        }
        let e = run(serde_json::json!([{"key": "c", "fuel": "Gazole"}])).expect_err("a value outside the vocabulary");
        assert!(e.contains("Gazole") && e.contains("on_unknown_value"), "{e}");
        let e = run(serde_json::json!([{"key": "d", "fuel": "Diesel"}, {"key": "d", "fuel": "Diesel"}])).expect_err("twice one identity");
        assert!(e.contains("on_duplicate"), "{e}");
        let c = cat.lock().unwrap();
        let uuid = c.entity_uuid("Car", &row("c", "Gazole")).unwrap();
        assert!(c.get("Car", &uuid).unwrap().is_none(), "nothing written by a refused batch");
    }

    /// Number of chunks produced by the Chunker for a given body text.
    #[allow(dead_code)] // conservé : utilitaire de test/diagnostic
    fn count_chunks(body: &str) -> usize {
        let chunker = Chunker::new(ChunkerConfig::default());
        chunker.chunk(body).len()
    }

    /// Records enqueued at create() time:
    /// 1 EntityRecord(entity) + 1 Derivation (la base « main », dérivée).
    fn ops_enqueued_per_create(_body: &str) -> usize {
        2
    }

    /// Total records processed after drain():
    /// 1 insert (entity) + 1 dérivation rendue.
    fn ops_per_create(_body: &str) -> usize {
        2
    }

    // ── lifecycle ──────────────────────────────────────────────────────

    #[test]
    fn borrowed_cell_restores_accepted_work_after_error_and_refuses_transaction_switch() {
        let cache = tempfile::tempdir().unwrap();
        let mut cat = make_catalog();
        cat.set_cache_base(cache.path().join("indexes"));
        cat.initialize().unwrap();
        let alpha = crate::scope::Scope::new("acme", "alpha");
        let beta = crate::scope::Scope::new("acme", "beta");
        cat.set_scope(alpha.clone()).unwrap();
        cat.create("Document", make_doc_data("A", "alpha queued")).unwrap();
        let alpha_count = cat.pending.total_count();
        let result: Result<(), CatalogError> = cat.dans_la_cellule(&beta, |cat| {
            assert!(cat.pending.is_empty());
            cat.create("Document", make_doc_data("B", "beta queued"))?;
            Err(CatalogError::DbError("borrowed-cell failure".into()))
        });
        assert!(result.unwrap_err().to_string().contains("borrowed-cell failure"));
        assert_eq!(cat.scope(), &alpha);
        assert_eq!(cat.pending.total_count(), alpha_count);
        assert_eq!(cat.parked_pending[&beta].entities[0].data["title"], CypherValue::String("B".into()));
        cat.set_in_transaction(true);
        assert!(cat.set_scope(beta.clone()).is_err());
        assert!(cat.dans_la_cellule(&beta, |_| Ok(())).is_err());
        assert_eq!(cat.scope(), &alpha);
        assert_eq!(cat.pending.total_count(), alpha_count);
        cat.set_in_transaction(false);
        cat.set_scope(beta).unwrap();
        assert_eq!(cat.pending.entities[0].data["title"], CypherValue::String("B".into()));
        assert_eq!(cat.parked_pending[&alpha].total_count(), alpha_count);
        // Un drain de l'autre cellule ne doit jamais effacer cette dette.
        cat.pending = PendingWork::new();
        cat.effacer_la_marque();
        assert!(cat.marque_posee);
        assert!(cat.dette_publiee.contains_key("Document"));
        assert_eq!(cat.index_progress().unwrap().writes_pending, alpha_count);
    }

    #[test]
    fn new_catalog() {
        let catalog = make_catalog();
        assert!(!catalog.initialized);
        assert!(catalog.entity_configs.is_empty());
    }

    #[test]
    fn initialize_success() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();
        assert!(catalog.initialized);
        // La base « main » du schéma est une entité dérivée de Document.
        let main = catalog.entity_configs.get("main").expect("la base traduite");
        assert_eq!(main.derived.as_ref().map(|d| d.from.as_str()), Some("Document"));
        assert!(catalog.entity_configs.get("Document").is_some_and(|c| !c.has_simple_pipeline()));
    }

    #[test]
    fn initialize_validates_schema() {
        // Config with contentFor but no titleFor → invalid
        let mut fields = HashMap::new();
        fields.insert(
            "body".to_string(),
            FieldDef { currency: None, scale: None,
                field_type: FieldType::Text,
                title_for: None,
                content_for: Some(vec!["orphan_kb".to_string()]),

                boost: None,
                default_value: None,
            },
        );
        let config = CatalogConfig {
            entities: [(
                "Doc".to_string(),
                EntityDef {
                    fields,
                    hashsafe: None,
                    derived_from: None,
                },
            )]
            .into(),
            ..Default::default()
        };

        let mut catalog = Catalog::new(
            Box::new(MockConnection::new()),
            Box::new(MockEmbedder::new(384)),
            config,
        );
        let err = catalog.initialize().unwrap_err();
        assert!(
            matches!(err, CatalogError::ValidationFailed(_)),
            "expected ValidationFailed, got {err:?}"
        );
    }

    // ── not initialized ────────────────────────────────────────────────

    #[test]
    fn create_before_init_errors() {
        let mut catalog = make_catalog();
        let err = catalog.create("Document", BTreeMap::new()).unwrap_err();
        assert!(matches!(err, CatalogError::NotInitialized));
    }

    #[test]
    fn link_before_init_errors() {
        let mut catalog = make_catalog();
        let err = catalog
            .link("REFERENCES", "a", "b", BTreeMap::new())
            .unwrap_err();
        assert!(matches!(err, CatalogError::NotInitialized));
    }

    #[test]
    fn get_before_init_errors() {
        let catalog = make_catalog();
        let err = catalog.get("Document", "uuid").unwrap_err();
        assert!(matches!(err, CatalogError::NotInitialized));
    }

    // ── create ─────────────────────────────────────────────────────────

    #[test]
    fn create_returns_pending_ref() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let data = make_doc_data("Hello", "World");
        let entity_ref = catalog.create("Document", data).unwrap();

        assert_eq!(entity_ref.entity(), "Document");
        assert!(!entity_ref.is_ready()); // pending until drain
    }

    #[test]
    fn create_unknown_entity_errors() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let err = catalog.create("Ghost", BTreeMap::new()).unwrap_err();
        assert!(matches!(err, CatalogError::UnknownEntity(ref s) if s == "Ghost"));
    }

    #[test]
    fn create_enqueues_insert_and_embed() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let body = "Body text";
        let data = make_doc_data("Title", body);
        catalog.create("Document", data).unwrap();

        let stats = catalog.drain_stats();
        let expected = ops_enqueued_per_create(body);
        assert_eq!(stats.total_queued, expected);
        assert_eq!(stats.pending, expected);
    }

    #[test]
    fn create_hashsafe_deterministic() {
        let mut c1 = make_catalog();
        let mut c2 = make_catalog();
        c1.initialize().unwrap();
        c2.initialize().unwrap();

        let data1 = make_doc_data("Same Title", "Different body 1");
        let data2 = make_doc_data("Same Title", "Different body 2");

        let ref1 = c1.create("Document", data1).unwrap();
        let ref2 = c2.create("Document", data2).unwrap();

        // Drain both to resolve refs
        c1.drain();
        c2.drain();

        // Same hashsafe field (title) → same UUID
        assert_eq!(ref1.uuid().unwrap(), ref2.uuid().unwrap());
    }

    /// **A row's identity reads every value, not only the texts** (30 November 2026): a declared identity on an
    /// integer (`vin`) hashed every row as `""`, each one overwriting the last, without a word; and in the identity of
    /// every field, two rows that differ by a numeric price alone were one. A text keeps its identity, and so do the
    /// system columns (`_…`), so that no existing base of texts changes identity.
    #[test]
    fn a_rows_identity_reads_every_value_not_only_the_texts() {
        use crate::connection::CypherValue as V;
        let declared = crate::config::EntityDef { fields: HashMap::new(), hashsafe: Some(vec!["vin".into()]), derived_from: None };
        let row = |pairs: &[(&str, V)]| -> BTreeMap<String, V> { pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect() };
        let one = Catalog::uuid_for("Vehicle", &declared, &row(&[("vin", V::Int(1))]));
        let two = Catalog::uuid_for("Vehicle", &declared, &row(&[("vin", V::Int(2))]));
        assert_ne!(one, two, "two integer identities, two rows");
        let text = Catalog::uuid_for("Vehicle", &declared, &row(&[("vin", V::String("VF1".into()))]));
        assert_eq!(text, crate::uuid::hashsafe_uuid("Vehicle", &["VF1"]), "a text keeps its identity");
        let every = crate::config::EntityDef { fields: HashMap::new(), hashsafe: None, derived_from: None };
        let clio = Catalog::uuid_for("Vehicle", &every, &row(&[("name", V::String("Clio".into())), ("price", V::Float(12500.5))]));
        let cheaper = Catalog::uuid_for("Vehicle", &every, &row(&[("name", V::String("Clio".into())), ("price", V::Float(9990.0))]));
        assert_ne!(clio, cheaper, "two prices, two rows");
        let texts = Catalog::uuid_for("Vehicle", &every, &row(&[("name", V::String("Clio".into())), ("_depuis", V::Int(0))]));
        assert_eq!(texts, crate::uuid::hashsafe_uuid("Vehicle", &["_depuis=", "name=Clio"]), "texts and system columns keep their identity");
    }

    // ── link ───────────────────────────────────────────────────────────

    #[test]
    fn link_returns_pending_ref() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let rel_ref = catalog
            .link("REFERENCES", "uuid-a", "uuid-b", BTreeMap::new())
            .unwrap();

        assert_eq!(rel_ref.relation(), "REFERENCES");
        assert!(!rel_ref.is_ready());
    }

    /// **Un lien différé ne vérifie pas ses bouts** (marche 1 bis du lien
    /// générique, 11 octobre 2026). C'est la forme que prend l'indexation du
    /// code : `link_jusqu_a(…, AUCUNE)` dans sa boucle de mentions, et
    /// `mettre_en_file_les_liens` pour la masse — leurs paires sans bout se
    /// comptent au drain. Sous une exigence vide, un bout peut arriver plus tard
    /// dans le même lot, et le refuser à la mise en file serait faux. **Ce
    /// témoin tient la borne** : si quelqu'un fait vérifier les liens différés,
    /// il rougit, et le coût de l'indexation n'est plus nul par construction.
    #[test]
    fn un_lien_differe_ne_verifie_pas_ses_bouts() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();
        catalog
            .link_jusqu_a(
                "REFERENCES",
                RefOrUuid::Uuid("fantome-a".into()),
                RefOrUuid::Uuid("fantome-b".into()),
                BTreeMap::new(),
                crate::disponibilite::Disponibilites::AUCUNE,
            )
            .expect("un lien différé se met en file sans lecture");
        assert_eq!(catalog.pending_work().relations.len(), 1, "il attend le drain");
    }

    /// **Un lien posé maintenant refuse un bout absent, en le nommant** : la
    /// relation et le bout, et rien en file. Le verbe rendait `Ok` pour un lien
    /// que `MATCH … MERGE` ne posait pas.
    #[test]
    fn un_lien_pose_maintenant_refuse_un_bout_absent() {
        let mut catalog = au_tick(make_catalog());
        catalog.initialize().unwrap();
        let e = catalog
            .link("REFERENCES", "fantome-a", "fantome-b", BTreeMap::new())
            .expect_err("ni en base ni en file");
        let texte = e.to_string();
        assert!(
            matches!(e, CatalogError::ValidationFailed(_))
                && texte.contains("« REFERENCES »")
                && texte.contains("fantome-a"),
            "le refus nomme la relation et le bout : {texte}"
        );
        assert!(catalog.pending_work().relations.is_empty(), "rien en file");
    }

    #[test]
    fn link_unknown_relation_errors() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let err = catalog
            .link("GHOST_REL", "a", "b", BTreeMap::new())
            .unwrap_err();
        assert!(matches!(err, CatalogError::UnknownRelation(ref s) if s == "GHOST_REL"));
    }

    // ── drain ──────────────────────────────────────────────────────────

    #[test]
    fn drain_resolves_inserts() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let body = "Content here";
        let data = make_doc_data("Test Doc", body);
        let entity_ref = catalog.create("Document", data).unwrap();

        assert!(!entity_ref.is_ready());

        let result = catalog.drain();
        assert_eq!(result.processed, ops_per_create(body));
        assert_eq!(result.failed, 0);

        assert!(entity_ref.is_ready());
        // UUID should be a hashsafe UUID (deterministic from title)
        let uuid = entity_ref.uuid().unwrap();
        assert_eq!(uuid.len(), 36); // UUID format
    }

    #[test]
    fn drain_resolves_links() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let body_a = "Body A";
        let body_b = "Body B";
        let data1 = make_doc_data("Doc A", body_a);
        let data2 = make_doc_data("Doc B", body_b);
        let ref1 = catalog.create("Document", data1).unwrap();
        let ref2 = catalog.create("Document", data2).unwrap();

        let rel_ref = catalog
            .link(
                "REFERENCES",
                ref1.clone(),
                ref2.clone(),
                BTreeMap::new(),
            )
            .unwrap();

        let result = catalog.drain();
        let expected = ops_per_create(body_a) + ops_per_create(body_b) + 1; // +1 user link
        assert_eq!(result.processed, expected);
        assert_eq!(result.failed, 0);

        assert!(ref1.is_ready());
        assert!(ref2.is_ready());
        assert!(rel_ref.is_ready());

        let resolved = rel_ref.resolved().unwrap();
        assert_eq!(resolved.from_uuid, ref1.uuid().unwrap());
        assert_eq!(resolved.to_uuid, ref2.uuid().unwrap());
    }

    #[test]
    fn drain_empty_queue() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let result = catalog.drain();
        assert_eq!(result.processed, 0);
        assert_eq!(result.failed, 0);
    }

    // ── read operations (with mock) ────────────────────────────────────

    #[test]
    fn get_returns_none_empty_mock() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let result = catalog.get("Document", "nonexistent").unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn exists_false_empty_mock() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let result = catalog.exists("Document", "nonexistent").unwrap();
        assert!(!result);
    }

    #[test]
    fn count_zero_empty_mock() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let result = catalog.count("Document").unwrap();
        assert_eq!(result, 0);
    }

    #[test]
    fn get_many_empty_uuids() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let result = catalog.get_many("Document", &[]).unwrap();
        assert!(result.is_empty());
    }

    // ── update / delete (with mock) ────────────────────────────────────

    #[test]
    fn update_enqueues_sync() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        // update() is sync — just enqueues, no error for nonexistent uuid
        let data = make_doc_data("New Title", "New Body");
        catalog.update("Document", "nonexistent", data).unwrap();
        // Verify it was enqueued
        assert!(!catalog.pending.updates.is_empty());
    }

    #[test]
    fn delete_enqueues_sync() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        // delete() is sync — just enqueues : la racine, et la ligne de la
        // dérivée « main » qui en dépend.
        catalog.delete("Document", "some-uuid").unwrap();
        assert_eq!(catalog.pending.deletes.len(), 2);
        assert!(catalog.pending.deletes.iter().any(|d| d.entity_name == "Document" && d.uuid == "some-uuid"));
        assert!(catalog.pending.deletes.iter().any(|d| d.entity_name == "main"));
    }

    // ── schema queries ─────────────────────────────────────────────────

    #[test]
    fn la_base_du_schema_est_une_derivee_apres_init() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let kb = catalog.entity_configs.get("main").unwrap();
        let d = kb.derived.as_ref().unwrap();
        assert_eq!(d.from, "Document");
        assert!(d.render["title"].starts_with("{{ root.title"), "{}", d.render["title"]);
        assert!(d.render["content"].contains("root.body"), "{}", d.render["content"]);
        assert_eq!(kb.signals, search::SearchSignals::HYBRID);
        assert!(catalog.search_target_names().contains(&"main".to_string()));
        assert!(catalog.entity_configs.get("nonexistent").is_none());
    }

    #[test]
    fn get_entity_def_and_relation_def() {
        let catalog = make_catalog();

        assert!(catalog.get_entity_def("Document").is_some());
        assert!(catalog.get_entity_def("Ghost").is_none());
        assert!(catalog.get_relation_def("REFERENCES").is_some());
        assert!(catalog.get_relation_def("GHOST").is_none());
    }

    // ── drain stats ────────────────────────────────────────────────────

    #[test]
    fn has_pending_and_stats() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        assert!(!catalog.has_pending());
        assert_eq!(catalog.drain_stats().total_queued, 0);

        let body = "B";
        catalog
            .create("Document", make_doc_data("A", body))
            .unwrap();

        let enqueued = ops_enqueued_per_create(body);
        assert!(catalog.has_pending());
        let stats = catalog.drain_stats();
        assert_eq!(stats.total_queued, enqueued);
        assert_eq!(stats.pending, enqueued);

        catalog.drain();

        assert!(!catalog.has_pending());
        let stats = catalog.drain_stats();
        assert_eq!(stats.total_processed, ops_per_create(body));
    }

    // ── flush_insertions ───────────────────────────────────────────────

    #[test]
    fn flush_insertions_only() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let body = "Flush test";
        let data = make_doc_data("Partial", body);
        let entity_ref = catalog.create("Document", data).unwrap();

        // La donnée : l'entité. La dérivée « main » est du dérivé.
        let result = catalog.flush_insertions();
        assert_eq!(result.processed, 1);
        assert!(entity_ref.is_ready());

        // Reste la dérivation : du dérivé.
        assert!(catalog.has_pending());

        let result = catalog.drain();
        assert_eq!(result.processed, 1);
        assert!(!catalog.has_pending());
    }

    /// Le pendant du test ci-dessus, côté lecture : puisque `flush_insertions`
    /// laisse le lien et l'agrégat en file, une recherche `Eventual` rend un
    /// résultat qui peut manquer une ligne d'index KB. Elle l'annonçait
    /// pourtant comme complet — `partial` ne regardait que `Immediate`, et
    /// `pending_count` était pris **avant** la consigne de cohérence.
    #[test]
    fn recherche_eventual_avoue_le_travail_restant() {
        use crate::search::{Consistency, SearchOptions};

        let mut catalog = make_catalog();
        catalog.initialize().unwrap();
        catalog
            .create("Document", make_doc_data("Partiel", "corps"))
            .unwrap();

        let catalog = Arc::new(Mutex::new(catalog));
        let reponse = Catalog::rechercher(&catalog, "main", "test", SearchOptions::default())
            .unwrap();

        assert_eq!(reponse.meta.consistency, Consistency::Eventual, "le défaut");
        assert!(
            catalog.lock().unwrap().has_pending(),
            "le lien et l'agrégat restent en file après flush_insertions"
        );
        assert!(
            reponse.meta.pending_count > 0,
            "le compte doit être celui d'après la consigne, pas d'avant"
        );
        assert!(
            reponse.meta.partial,
            "du travail reste en file : le résultat est partiel, et doit le dire"
        );
    }

    // ── Les cadrans débranchés se signalent ───────────────────────────

    /// Ramasse les avertissements du catalogue, sans bloquer.
    fn avertissements_du_catalogue(
        rx: &mut async_broadcast::Receiver<crate::events::CatalogEvent>,
    ) -> Vec<String> {
        let mut vus = Vec::new();
        while let Ok(ev) = rx.try_recv() {
            if let crate::events::CatalogEvent::Warning { message, .. } = ev {
                vus.push(message);
            }
        }
        vus
    }

    /// **Un catalogue qui ne peut rien rendre durable ne s'ouvre pas**
    /// (4 octobre 2026). Sous un dialecte qui ne parle pas Cypher, sans
    /// magasin de blobs, `initialize()` avertissait et continuait — et personne
    /// ne lisait l'avertissement : les index plein texte disparaissaient à la
    /// fermeture. C'est un refus nommé, qui dit quoi fournir ; avec le magasin
    /// fourni, la même ouverture passe.
    #[test]
    fn sans_magasin_de_blobs_un_catalogue_postgres_ne_s_ouvre_pas() {
        let ouvrir = |avec_magasin: bool| {
            // La relation de make_test_config porte un mot réservé de
            // PostgreSQL (REFERENCES), refusé à la création du schéma ; ce
            // test éprouve le magasin de blobs, pas les relations.
            let mut config = make_test_config();
            config.relations.clear();
            let mut catalog = Catalog::new(
                Box::new(MockConnection::new()),
                Box::new(MockEmbedder::new(384)),
                config,
            );
            catalog.set_dialect(Arc::new(crate::dialect::PostgresDialect));
            if avec_magasin {
                let conn: Arc<dyn crate::connection::DbConnection> = Arc::new(MockConnection::new());
                catalog.set_blob_store(Arc::new(crate::cypher_blob_store::CypherBlobStore::from_sync_connection(conn)));
            }
            catalog.initialize()
        };
        match ouvrir(false) {
            Err(CatalogError::DurableStoreMissing(m)) => {
                assert!(m.contains("set_blob_store") && m.contains("postgres"), "{m}")
            }
            autre => panic!("un refus nommé est attendu : {autre:?}"),
        }
        assert!(ouvrir(true).is_ok(), "avec le magasin fourni, l'ouverture passe");
    }

    /// `boost` est désérialisé et aucun chemin de recherche ne le lit. Le taire,
    /// c'est laisser quelqu'un régler un cadran débranché et conclure que le
    /// moteur ne fait pas la différence entre un titre et un corps.
    ///
    /// Notre propre configuration de test en pose un sur `title` — l'alarme ne
    /// vise donc pas un cas de laboratoire.
    #[test]
    fn un_boost_pose_est_annonce_comme_inerte() {
        let config = make_test_config();
        assert!(
            config.entities["Document"].fields["title"].boost.is_some(),
            "la fiche de test pose bien un boost"
        );

        let mut catalog = Catalog::new(
            Box::new(MockConnection::new()),
            Box::new(MockEmbedder::new(384)),
            config,
        );
        let mut rx = catalog.subscribe();
        catalog.initialize().unwrap();

        let vus = avertissements_du_catalogue(&mut rx);
        assert!(
            vus.iter().any(|m| m.contains("boost") && m.contains("title")),
            "le boost posé doit être annoncé inerte : {vus:?}"
        );
    }

    /// Et sans boost posé, pas un mot : un avertissement qui se déclenche sur
    /// toutes les configurations cesse d'être lu.
    #[test]
    fn sans_boost_pose_le_montage_se_tait() {
        let mut config = make_test_config();
        for def in config.entities.values_mut() {
            for f in def.fields.values_mut() {
                f.boost = None;
            }
        }
        let mut catalog = Catalog::new(
            Box::new(MockConnection::new()),
            Box::new(MockEmbedder::new(384)),
            config,
        );
        let mut rx = catalog.subscribe();
        catalog.initialize().unwrap();

        let vus = avertissements_du_catalogue(&mut rx);
        assert!(
            !vus.iter().any(|m| m.contains("boost")),
            "rien à dire sur le boost ici : {vus:?}"
        );
    }

    // ── Ce que les nœuds disent, et qui remonte ───────────────────────

    fn journal(node: &str, level: crate::dataflow::NodeLogLevel, text: &str)
        -> crate::dataflow::DataflowEvent
    {
        crate::dataflow::DataflowEvent::NodeLog {
            node: node.to_string(),
            node_type: "T".to_string(),
            level,
            text: text.to_string(),
        }
    }

    /// Le ramassage garde les avertissements et les erreurs, et jette le reste.
    /// C'est ce qui fait qu'un drain cesse de rendre un compte plein et un
    /// silence complet.
    #[test]
    fn le_ramassage_garde_ce_qui_alerte_et_jette_le_bavardage() {
        use crate::dataflow::NodeLogLevel;

        let (tx, rx) = async_broadcast::broadcast(64);
        let mut rx = rx;
        tx.try_broadcast(journal("insert", NodeLogLevel::Info, "42 lignes"))
            .expect("info");
        tx.try_broadcast(journal("insert", NodeLogLevel::Warn, "aucun index ouvert"))
            .expect("warn");
        tx.try_broadcast(journal("kb", NodeLogLevel::Error, "service absent"))
            .expect("error");
        drop(tx);

        let vus = ramasser_les_avertissements(&mut rx);
        assert_eq!(vus.len(), 2, "l'info n'a rien à faire là : {vus:?}");
        assert!(vus[0].starts_with("insert : "), "le nœud est nommé : {vus:?}");
        assert!(vus[0].contains("aucun index ouvert"));
        assert!(vus[1].starts_with("kb : "));
    }

    /// Et quand le canal déborde, il le **dit** : un avertissement perdu en
    /// silence serait exactement le défaut qu'on répare.
    #[test]
    fn le_ramassage_avoue_ce_que_le_canal_a_perdu() {
        use crate::dataflow::NodeLogLevel;

        let (mut tx, rx) = async_broadcast::broadcast(2);
        tx.set_overflow(true);
        let mut rx = rx;
        for i in 0..5 {
            tx.try_broadcast(journal("n", NodeLogLevel::Warn, &format!("ligne {i}")))
                .expect("débordement, pas refus");
        }
        drop(tx);

        let vus = ramasser_les_avertissements(&mut rx);
        assert!(
            vus.iter().any(|v| v.contains("débordé")),
            "le débordement doit se dire : {vus:?}"
        );
        assert!(
            vus.iter().any(|v| v.contains("ligne 4")),
            "et ce qui reste doit sortir quand même : {vus:?}"
        );
    }

    /// L'unique écrivain de la consigne, pris directement : ce que les deux
    /// chemins de recherche partagent désormais. L'avertissement compte autant
    /// que le verdict — `partial` ne s'affiche nulle part dans la fiche rendue
    /// à un agent, les avertissements si.
    #[test]
    fn la_consigne_dit_ce_qui_reste_et_comment_l_attendre() {
        use crate::search::Consistency;

        let mut catalog = make_catalog();
        catalog.initialize().unwrap();
        catalog
            .create("Document", make_doc_data("Reste", "corps"))
            .unwrap();

        // Par le raccourci nommé, comme le fait le chemin de `rechercher`
        // (`SearchSourceNode`) : c'est lui qu'on veut éprouver, la traduction
        // comprise.
        let (exige, attendre_ailleurs) = Consistency::Eventual.en_disponibilites();
        assert_eq!(exige, crate::disponibilite::Disponibilites::DONNEE);
        assert!(!attendre_ailleurs, "Eventual n'attend pas les autres processus");

        let mut avertissements: Vec<String> = Vec::new();
        let (reste, partiel) = catalog.appliquer_la_consigne(
            exige,
            attendre_ailleurs,
            5_000,
            &mut avertissements,
        );

        assert!(reste > 0, "relations et agrégats restent après flush_insertions");
        assert!(partiel);
        assert_eq!(avertissements.len(), 1);
        assert!(
            avertissements[0].contains("exigez « tout »"),
            "l'avertissement doit dire comment attendre, pas seulement qu'il reste \
             du travail : {avertissements:?}"
        );
    }

    /// **Ce que l'ensemble change vraiment**, et pas seulement dans les types.
    ///
    /// `data` seul pose les entités et laisse le reste ; dès qu'un dérivé est
    /// exigé — ici le plein texte — le graphe entier est drainé. C'est
    /// l'approximation conservatrice décrite en tête de `disponibilite` : on
    /// attend plus que demandé, jamais moins.
    #[test]
    fn exiger_un_derive_draine_la_ou_la_donnee_seule_ne_le_fait_pas() {
        use crate::disponibilite::Disponibilites as D;

        // 1 · `data` seul : les entités sont posées, le reste attend.
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();
        catalog.create("Document", make_doc_data("A", "corps")).unwrap();
        let mut w = Vec::new();
        let (reste, partiel) = catalog.appliquer_la_consigne(D::DONNEE, false, 5_000, &mut w);
        assert!(reste > 0, "le lien et l'agrégat restent : {reste}");
        assert!(partiel);
        assert!(catalog.pending_work().entities.is_empty(), "les entités, elles, sont posées");

        // 2 · le plein texte exigé : tout est drainé.
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();
        catalog.create("Document", make_doc_data("B", "corps")).unwrap();
        let mut w = Vec::new();
        let (reste, partiel) =
            catalog.appliquer_la_consigne(D::RECHERCHE_TEXTE, false, 5_000, &mut w);
        assert_eq!(reste, 0, "un dérivé exigé draine tout : {w:?}");
        assert!(!partiel);
        assert!(w.is_empty(), "rien à signaler quand rien ne reste : {w:?}");

        // 3 · rien exigé : rien fait, et la file est intacte.
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();
        catalog.create("Document", make_doc_data("C", "corps")).unwrap();
        let avant = catalog.pending_work().total_count();
        let mut w = Vec::new();
        let (reste, _) = catalog.appliquer_la_consigne(D::AUCUNE, false, 5_000, &mut w);
        assert_eq!(reste, avant, "AUCUNE ne touche à rien");
    }

    /// L'avertissement nomme ce qui a été exigé — sinon il dit « c'est
    /// incomplet » sans dire par rapport à quoi.
    #[test]
    fn l_avertissement_nomme_ce_qui_etait_exige() {
        use crate::disponibilite::Disponibilites as D;

        let mut catalog = make_catalog();
        catalog.initialize().unwrap();
        catalog.create("Document", make_doc_data("D", "corps")).unwrap();
        let mut w = Vec::new();
        catalog.appliquer_la_consigne(D::DONNEE, false, 5_000, &mut w);
        assert_eq!(w.len(), 1);
        assert!(w[0].contains("data"), "l'exigence doit être nommée : {w:?}");
        assert!(w[0].contains("exigez « tout »"), "et la sortie aussi : {w:?}");
    }

    /// **`Donnee` est exact depuis le 6 septembre après-midi** : les relations
    /// dont les deux bouts sont dans le lot partent avec la donnée. Ici,
    /// `create` sur un `Document` enfile l'entité, sa ligne d'index KB, le lien
    /// entre les deux et l'agrégat ; `flush_insertions` pose les trois premiers
    /// et laisse le quatrième — un agrégat *est* du dérivé.
    #[test]
    fn flush_insertions_pose_les_relations_entre_ce_qu_il_pose() {
        use crate::disponibilite::Disponibilites as D;

        let mut catalog = make_catalog();
        catalog.initialize().unwrap();
        catalog.create("Document", make_doc_data("Lié", "corps")).unwrap();
        let avant = catalog.pending_work();
        assert_eq!(avant.entities.len(), 1, "l'entité");
        assert!(avant.relations.is_empty());
        assert_eq!(avant.derivations.len(), 1, "et la dérivation de la base « main »");

        let res = catalog.flush_insertions();
        assert_eq!(res.processed, 1, "une entité : {res:?}");
        assert_eq!(res.rendu_pret, Some(D::DONNEE));
        let apres = catalog.pending_work();
        assert!(apres.entities.is_empty());
        assert!(apres.relations.is_empty());
        assert_eq!(apres.derivations.len(), 1, "la dérivation reste : c'est du dérivé");
    }

    /// **Une relation vers une entité encore en file reste en file avec elle.**
    /// Sans ce tri, `LinkRecordNode` attendrait un ref que rien ne résout
    /// dans son graphe — trente secondes puis une erreur.
    #[test]
    fn flush_insertions_laisse_le_lien_dont_un_bout_n_est_pas_pose() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();
        let a = catalog.create("Document", make_doc_data("A", "corps")).unwrap();
        // Un ref d'entité qui n'est dans aucune file : jamais résolu.
        let (fantome, _resolveur) = crate::refs::EntityRef::new("Document");
        catalog
            .link("REFERENCES", a, fantome, BTreeMap::new())
            .unwrap();

        let relations_avant = catalog.pending_work().relations.len();
        let res = catalog.flush_insertions();
        assert!(res.failed == 0, "{res:?}");
        let apres = catalog.pending_work();
        assert!(apres.entities.is_empty());
        assert_eq!(
            apres.relations.len(),
            relations_avant,
            "le lien vers le fantôme reste : {:?}",
            apres.relations.iter().map(|r| r.rel_name.as_str()).collect::<Vec<_>>()
        );
    }

    /// **L'identité est une propriété de l'entité, pas du verbe.** Sans clé
    /// déclarée, `create` dérive l'`_uuid` du contenu, comme `ingest_entities`.
    /// Avant, il prenait la clé de corrélation du ref — blake3 d'un compteur
    /// qui repart de zéro à chaque processus : deux runs se donnaient les mêmes
    /// `_uuid` dans le même ordre.
    #[test]
    fn create_derive_l_identite_du_contenu_comme_le_lot() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();
        // La fiche de test déclare une clé ; c'est le cas **sans** clé qu'on
        // éprouve, celui où le compteur servait d'identité.
        catalog.config.entities.get_mut("Document").unwrap().hashsafe = None;
        let def = catalog.config.entities["Document"].clone();

        let data = make_doc_data("Même", "contenu");
        catalog.create("Document", data.clone()).unwrap();
        let pose = catalog.pending_work().entities[0].data["_uuid"].as_str().unwrap().to_string();
        assert_eq!(pose, Catalog::uuid_for("Document", &def, &data));

        // Et la clé de corrélation, elle, n'est plus l'identité : deux refs
        // pour un même contenu ont deux clés, un seul uuid.
        let (r1, _) = crate::refs::EntityRef::new("Document");
        let (r2, _) = crate::refs::EntityRef::new("Document");
        assert_ne!(r1.cle_de_correlation(), r2.cle_de_correlation());
        assert_ne!(r1.cle_de_correlation(), pose);
    }

    // ── La fermeture de ressource ─────────────────────────────────────

    /// La fiche de test, plus une entité **sans lien** avec la base de
    /// connaissances : `Note`, et une relation déclarée `CITES` de `Note` vers
    /// `Document`. C'est le minimum pour éprouver l'invariant — il faut deux
    /// ressources qui ne se touchent pas, et une façon de les faire se toucher.
    fn make_catalog_a_deux_entites() -> Catalog {
        make_catalog_a_deux_entites_sur(MockConnection::new())
    }

    fn make_catalog_a_deux_entites_sur(conn: MockConnection) -> Catalog {
        let mut config = make_test_config();
        let mut fields = HashMap::new();
        fields.insert(
            "title".to_string(),
            FieldDef { currency: None, scale: None,
                field_type: FieldType::Text,
                title_for: None,
                content_for: None,
                boost: None,
                default_value: None,
            },
        );
        config.entities.insert(
            "Note".to_string(),
            EntityDef { fields, hashsafe: Some(vec!["title".to_string()]), derived_from: None },
        );
        config.relations.insert(
            "CITES".to_string(),
            RelationDef {
                from: "Note".to_string(),
                to: "Document".to_string(),
                properties: None,
                key: Vec::new(),
            },
        );
        Catalog::new(
            Box::new(conn),
            Box::new(MockEmbedder::new(384)),
            config,
        )
        .avec_regime(crate::disponibilite::RegimeEcriture::ParLot)
    }

    fn note(title: &str) -> BTreeMap<String, CypherValue> {
        let mut d = BTreeMap::new();
        d.insert("title".to_string(), CypherValue::String(title.to_string()));
        d
    }

    fn tables(noms: &[&str]) -> HashSet<String> {
        noms.iter().map(|n| (*n).to_string()).collect()
    }

    /// **La fermeture suit les liens, et pas plus.** Un lecteur d'une base de
    /// connaissances emporte ses sources ; un lecteur d'une entité n'emporte
    /// pas la base qu'elle alimente ; un écrivain, si. Un lien déclaré en file
    /// amène l'autre bout ; un lien implicite vers une ligne d'index n'amène
    /// que l'écrivain.
    #[test]
    fn la_fermeture_suit_les_liens_et_pas_plus() {
        let mut catalog = make_catalog_a_deux_entites();
        catalog.initialize().unwrap();
        let d = catalog.create("Document", make_doc_data("D", "corps")).unwrap();
        let n = catalog.create("Note", note("N")).unwrap();

        // Sans lien déclaré en file : chacun chez soi.
        assert_eq!(catalog.fermeture("Note", false), tables(&["Note"]));
        assert_eq!(catalog.fermeture("Document", false), tables(&["Document"]),
            "la dérivée ne tire pas un lecteur de sa racine");
        assert_eq!(catalog.fermeture("main", false), tables(&["main", "Document"]),
            "une dérivée emporte sa racine");
        assert_eq!(catalog.fermeture("Document", true), tables(&["Document", "main"]),
            "l'écrivain solde ce qu'il a causé");

        // Un lien déclaré en file amène l'autre bout, dans les deux sens.
        catalog.link("CITES", n, d, BTreeMap::new()).unwrap();
        assert_eq!(catalog.fermeture("Note", false), tables(&["Note", "Document"]));
        assert_eq!(catalog.fermeture("Document", false), tables(&["Document", "Note"]));
        assert_eq!(
            catalog.fermeture("main", false),
            tables(&["main", "Document", "Note"]),
            "transitif : la dérivée → sa racine → ce qui la cite"
        );
    }

    /// **L'invariant, écrit** : une lecture sur `Note` ne pose, ne draine ni
    /// n'annonce ce que `Document` a en file. Et la marque d'ingestion reste
    /// posée tant qu'il reste quelque chose — pour qui que ce soit.
    #[test]
    fn une_lecture_sur_a_ne_paie_pas_les_ecritures_sur_b() {
        use crate::disponibilite::Disponibilites as D;

        let mut catalog = make_catalog_a_deux_entites();
        catalog.initialize().unwrap();
        catalog.create("Document", make_doc_data("D", "corps")).unwrap();
        catalog.create("Note", note("N")).unwrap();
        let en_file_pour_document = 2; // entité, dérivation de « main »
        assert_eq!(catalog.pending_work().total_count(), en_file_pour_document + 1);

        // Donnée pour Note : Note est posée, Document intact, rien de partiel.
        let mut w = Vec::new();
        let (reste, partiel) = catalog.appliquer_la_consigne_pour("Note", D::DONNEE, false, 5_000, &mut w);
        assert_eq!(reste, 0, "rien ne reste **pour Note** : {w:?}");
        assert!(!partiel, "ce que Document a en file ne rend pas Note partielle");
        assert!(w.is_empty(), "{w:?}");
        assert_eq!(catalog.pending_work().total_count(), en_file_pour_document);
        assert!(catalog.marque_posee, "il reste du travail : la marque reste");

        // Le dérivé pour Note, GPU compris : toujours rien chez Document.
        let res = catalog.drain_de("Note", D::TOUT);
        assert_eq!(res.processed, 0, "plus rien à faire pour Note");
        assert_eq!(catalog.pending_work().total_count(), en_file_pour_document);
        assert!(catalog.marque_posee);

        // Et la base de connaissances, elle, emporte tout ce qui lui reste.
        let mut w = Vec::new();
        let (reste, partiel) =
            catalog.appliquer_la_consigne_pour("main", D::RECHERCHE_TEXTE, false, 5_000, &mut w);
        assert_eq!(reste, 0, "{w:?}");
        assert!(!partiel);
        assert!(catalog.pending_work().is_empty());
        assert!(!catalog.marque_posee, "plus rien nulle part : la marque s'efface");
    }

    /// Un lecteur de `Document` au niveau donnée pose `Document`, et laisse à
    /// la base de connaissances sa ligne d'index, son lien et son agrégat —
    /// c'est le dérivé de la base, pas de l'entité. Son compte « en file » ne
    /// les voit pas : sa donnée à lui est complète.
    #[test]
    fn un_lecteur_d_entite_laisse_le_derive_de_la_base_a_la_base() {
        use crate::disponibilite::Disponibilites as D;

        let mut catalog = make_catalog_a_deux_entites();
        catalog.initialize().unwrap();
        catalog.create("Document", make_doc_data("D", "corps")).unwrap();

        let mut w = Vec::new();
        let (reste, partiel) =
            catalog.appliquer_la_consigne_pour("Document", D::DONNEE, false, 5_000, &mut w);
        assert_eq!(reste, 0, "{w:?}");
        assert!(!partiel);
        let p = catalog.pending_work();
        assert!(p.entities.is_empty(), "la donnée de Document est posée");
        assert!(p.relations.is_empty());
        assert_eq!(p.derivations.len(), 1, "seule la dérivation de « main » attend");

        // Le lecteur de la base, lui, voit ce reste et le solde.
        let mut w = Vec::new();
        let (reste, _) = catalog.appliquer_la_consigne_pour("main", D::DONNEE, false, 5_000, &mut w);
        assert_eq!(reste, 1, "l'agrégat, du dérivé : {w:?}");
        assert!(catalog.pending_work().entities.is_empty());
        assert!(catalog.pending_work().relations.is_empty());
    }

    // ── La lecture seule ──────────────────────────────────────────────

    /// Un lecteur ne migre pas : une base sans version de schéma — ou en
    /// retard — est refusée, en le disant.
    #[test]
    fn un_lecteur_refuse_une_base_sans_version() {
        let mut lecteur = Catalog::ouvrir_en_lecture(
            Box::new(MockConnection::new()),
            Box::new(MockEmbedder::new(384)),
            make_test_config(),
        );
        assert!(lecteur.en_lecture_seule());
        let err = lecteur.initialize().unwrap_err();
        assert!(
            matches!(&err, CatalogError::SchemaError(m) if m.contains("sans version") && m.contains("écrivain")),
            "{err}"
        );
    }

    // ── Le canal d'échecs par groupe ──────────────────────────────────

    /// **Un groupe qui rate se compte, et les autres passent.** L'insertion
    /// de `Note` échoue ; celle de `Document` aboutit ; le drain rend
    /// `failed = 1`, ne tombe pas, et le ref de la note dit son échec.
    #[test]
    fn un_groupe_d_insertion_rate_se_compte_et_les_autres_passent() {
        let mut catalog = make_catalog_a_deux_entites_sur(MockConnection::qui_echoue_sur("MERGE (n:`Note`"));
        catalog.initialize().unwrap();
        let d = catalog.create("Document", make_doc_data("D", "corps")).unwrap();
        let n = catalog.create("Note", note("N")).unwrap();
        let total = catalog.pending_work().total_count();

        let res = catalog.drain();
        assert_eq!(res.failed, 1, "{res:?}");
        assert_eq!(res.processed, total - 1);
        assert!(res.warnings.iter().any(|w| w.contains("Note") && w.contains("échec simulé")), "{:?}", res.warnings);
        assert!(d.uuid().is_ok(), "Document est posé");
        assert!(n.uuid().is_err(), "le ref de Note dit son échec");
        assert!(catalog.pending_work().is_empty(), "rien ne reste en file : l'échec est dit, pas gardé");
    }

    /// **Un lien vers une ligne ratée échoue tout de suite**, se compte, et
    /// n'attend pas trente secondes un ref que rien ne résoudra.
    #[test]
    fn un_lien_vers_une_ligne_ratee_echoue_tout_de_suite_et_se_compte() {
        let mut catalog = make_catalog_a_deux_entites_sur(MockConnection::qui_echoue_sur("MERGE (n:`Note`"));
        catalog.initialize().unwrap();
        let n = catalog.create("Note", note("N")).unwrap();
        let d = catalog.create("Document", make_doc_data("D", "corps")).unwrap();
        let lien = catalog.link("CITES", n.clone(), d.clone(), BTreeMap::new()).unwrap();

        let debut = std::time::Instant::now();
        let res = catalog.drain();
        assert!(debut.elapsed().as_secs() < 5, "pas d'attente d'un ref mort");
        assert_eq!(res.failed, 2, "la note et le lien qui en part : {res:?}");
        assert!(lien.resolved().is_err(), "le lien dit son échec");
        assert!(d.uuid().is_ok());
        assert!(res.warnings.iter().any(|w| w.contains("CITES")), "{:?}", res.warnings);
    }

    // ── La marque, par niveau et par table ────────────────────────────

    /// Le texte de la marque fait l'aller-retour, et les deux formes
    /// anciennes se lisent encore : un nombre seul veut dire « tout,
    /// partout », `"0"` veut dire « rien ».
    #[test]
    fn la_marque_se_lit_et_s_ecrit() {
        use crate::disponibilite::Disponibilites as D;
        let mut dette = BTreeMap::new();
        dette.insert("Document".to_string(), D::TOUT);
        dette.insert("main".to_string(), D::PLEIN_TEXTE | D::DENSE);
        let texte = Catalog::texte_de_la_marque(&dette);
        assert!(texte.contains("|Document:data,textsearch,sparse,dense|main:textsearch,dense"), "{texte}");
        let (ts, lue) = Catalog::lire_une_marque(&texte).expect("lisible");
        assert!(ts > 0);
        assert_eq!(lue, Some(dette));

        assert_eq!(Catalog::lire_une_marque("1234"), Some((1234, None)), "l'ancien format : tout, partout");
        assert_eq!(Catalog::lire_une_marque("0"), None, "effacée");
        assert_eq!(Catalog::lire_une_marque("n'importe quoi"), None);
        assert_eq!(Catalog::lire_une_marque("12|Document:inconnu"), None, "un nom inconnu rend la marque illisible");
    }

    /// Un écrivain ne nous concerne que s'il doit, sur une de **nos** tables,
    /// un niveau que **nous** exigeons.
    #[test]
    fn une_marque_ne_concerne_que_ses_tables_et_ses_niveaux() {
        use crate::disponibilite::Disponibilites as D;
        let mut dette = BTreeMap::new();
        dette.insert("Document".to_string(), D::DENSE | D::SPARSE);
        let mien = |noms: &[&str]| noms.iter().map(|n| (*n).to_string()).collect::<HashSet<String>>();

        // Même table, niveau exigé : concerne.
        assert!(Catalog::marque_nous_concerne(Some(&dette), Some(&mien(&["Document"])), D::DENSE));
        // Même table, mais je n'exige que la donnée : ne concerne pas.
        assert!(!Catalog::marque_nous_concerne(Some(&dette), Some(&mien(&["Document"])), D::DONNEE));
        // Autre table : ne concerne pas, quoi que j'exige.
        assert!(!Catalog::marque_nous_concerne(Some(&dette), Some(&mien(&["Note"])), D::TOUT));
        // Toutes les tables : concerne dès qu'un niveau exigé est dû.
        assert!(Catalog::marque_nous_concerne(Some(&dette), None, D::TOUT));
        // Une marque ancienne concerne tout le monde.
        assert!(Catalog::marque_nous_concerne(None, Some(&mien(&["Note"])), D::DONNEE));
    }

    /// **La dette publiée suit la file** : elle grandit à chaque table qui
    /// entre, se réduit après un drain borné, s'efface quand plus rien
    /// n'attend — et une écriture en base seulement quand elle change.
    #[test]
    fn la_dette_publiee_suit_la_file() {
        use crate::disponibilite::Disponibilites as D;
        let mut catalog = make_catalog_a_deux_entites();
        catalog.initialize().unwrap();

        catalog.create("Document", make_doc_data("D", "corps")).unwrap();
        assert!(catalog.marque_posee);
        assert_eq!(catalog.dette_publiee.get("Document"), Some(&D::TOUT));
        assert_eq!(catalog.dette_publiee.get("main"), Some(&D::TOUT));
        assert!(!catalog.dette_publiee.contains_key("Note"));

        catalog.create("Note", note("N")).unwrap();
        assert_eq!(catalog.dette_publiee.get("Note"), Some(&D::TOUT));

        // Le drain de Note ne touche pas à ce que Document doit.
        catalog.drain_de("Note", D::TOUT);
        assert!(!catalog.dette_publiee.contains_key("Note"), "{:?}", catalog.dette_publiee);
        assert_eq!(catalog.dette_publiee.get("Document"), Some(&D::TOUT));
        assert!(catalog.marque_posee);

        // La donnée de la racine posée : la dérivée doit encore tout, son
        // rendu n'est pas fait.
        catalog.flush_insertions_de("main");
        assert!(!catalog.dette_publiee.contains_key("Document"), "{:?}", catalog.dette_publiee);
        assert_eq!(catalog.dette_publiee.get("main"), Some(&D::TOUT), "{:?}", catalog.dette_publiee);

        catalog.drain();
        assert!(!catalog.marque_posee);
        assert!(catalog.dette_publiee.is_empty());
    }

    // ── Les verbes unitaires, au tick ─────────────────────────────────

    fn au_tick(catalog: Catalog) -> Catalog {
        catalog.avec_regime(crate::disponibilite::RegimeEcriture::AuTick)
    }

    /// **L'acquittement veut dire fait.** Au tick — le défaut — `create` pose
    /// sa ligne avant de rendre : le ref est résolu, `uuid()` répond, et il
    /// ne reste en file que le dérivé de la base de connaissances.
    #[test]
    fn au_tick_create_pose_la_donnee_avant_de_rendre() {
        let mut catalog = au_tick(make_catalog());
        catalog.initialize().unwrap();
        let r = catalog.create("Document", make_doc_data("Achat", "corps")).unwrap();
        assert!(r.is_ready(), "le ref rendu est résolu");
        assert!(r.uuid().is_ok());
        let p = catalog.pending_work();
        assert!(p.entities.is_empty(), "l'entité est posée");
        assert!(p.relations.is_empty());
        assert_eq!(p.derivations.len(), 1, "reste la dérivation : du dérivé, et il se dit");
        assert!(catalog.has_pending());
    }

    /// Le régime par défaut d'un catalogue neuf est **au tick** : c'est la
    /// décision du 5 septembre, pas un réglage.
    #[test]
    fn le_regime_par_defaut_est_au_tick() {
        let catalog = Catalog::new(
            Box::new(MockConnection::new()),
            Box::new(MockEmbedder::new(384)),
            make_test_config(),
        );
        assert_eq!(
            catalog.exigence_d_ecriture_par_defaut(),
            crate::disponibilite::Disponibilites::DONNEE
        );
    }

    /// **Le lot déclaré ne pose rien** — c'est l'ancien comportement, et il
    /// se demande. `make_catalog()` le déclare pour tous les tests de file.
    #[test]
    fn par_lot_create_met_en_file_et_rend_un_ref_en_attente() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();
        let r = catalog.create("Document", make_doc_data("Lot", "corps")).unwrap();
        assert!(!r.is_ready());
        assert_eq!(catalog.pending_work().entities.len(), 1);
        assert_eq!(catalog.pending_work().derivations.len(), 1);
    }

    /// **Un verbe qui rend moins le dit, un verbe qui rend plus aussi.**
    /// `create_jusqu_a` porte sa portée dans le `FlushResult` : `AUCUNE`
    /// n'a rien fait, `DONNEE` a posé trois choses, `TOUT` a tout drainé.
    #[test]
    fn create_jusqu_a_dit_sa_portee() {
        use crate::disponibilite::Disponibilites as D;
        let mut catalog = au_tick(make_catalog());
        catalog.initialize().unwrap();

        let (r, res) = catalog.create_jusqu_a("Document", make_doc_data("A", "corps"), D::AUCUNE).unwrap();
        assert!(!r.is_ready());
        assert_eq!(res.rendu_pret, Some(D::AUCUNE));
        assert_eq!(res.processed, 0);

        let (r, res) = catalog.create_jusqu_a("Document", make_doc_data("B", "corps"), D::DONNEE).unwrap();
        assert!(r.is_ready());
        assert_eq!(res.rendu_pret, Some(D::DONNEE));
        // B — et A, qui attendait dans la même table : la fermeture
        // d'écrivain de `Document` emporte ce qui attendait. Les dérivations
        // de « main » sont du dérivé, pas de la donnée.
        assert_eq!(res.processed, 2, "{res:?}");

        let (_, res) = catalog.create_jusqu_a("Document", make_doc_data("C", "corps"), D::TOUT).unwrap();
        assert_eq!(res.rendu_pret, Some(D::TOUT));
        assert!(catalog.pending_work().is_empty(), "TOUT solde aussi les agrégats");
    }

    /// **Un lien pose l'autre bout.** Deux entités en file, un lien déclaré
    /// entre elles posé au niveau donnée : les deux entités partent avec le
    /// lien, parce qu'elles sont en lien — c'est la définition.
    #[test]
    fn un_lien_pose_au_tick_emmene_les_deux_bouts() {
        use crate::disponibilite::Disponibilites as D;
        let mut catalog = make_catalog_a_deux_entites();
        catalog.initialize().unwrap();
        let (n, _) = catalog.create_jusqu_a("Note", note("N"), D::AUCUNE).unwrap();
        let (d, _) = catalog.create_jusqu_a("Document", make_doc_data("D", "corps"), D::AUCUNE).unwrap();
        assert!(!n.is_ready() && !d.is_ready());

        let (lien, res) = catalog
            .link_jusqu_a("CITES", n.clone(), d.clone(), BTreeMap::new(), D::DONNEE)
            .unwrap();
        assert!(lien.is_ready(), "le lien est posé");
        assert!(n.is_ready() && d.is_ready(), "et ses deux bouts avec lui");
        assert_eq!(res.rendu_pret, Some(D::DONNEE));
        let p = catalog.pending_work();
        assert!(p.entities.is_empty());
        assert!(p.relations.is_empty());
        assert_eq!(p.derivations.len(), 1, "la dérivation de Document reste : du dérivé");
    }

    /// **Une mise à jour se pose au niveau donnée sans redécouper** (C5) :
    /// ses champs sont posés, son `_content_hash` est neuf, et ses chunks —
    /// issus de l'ancien contenu — sont une dette **en base**
    /// (`_chunked_hash <> _content_hash`), que l'indice note et que
    /// `rattraper_le_decoupage` soldera. Le verbe dit exactement ce qu'il a
    /// rendu : la donnée, pas plus.
    #[test]
    fn au_tick_une_mise_a_jour_se_pose_sans_redecouper_et_le_dit() {
        use crate::disponibilite::Disponibilites as D;
        let mut catalog = au_tick(make_catalog());
        catalog.initialize().unwrap();
        let r = catalog.create("Document", make_doc_data("M", "corps")).unwrap();
        let uuid = r.uuid().unwrap();
        assert!(!catalog.peut_devoir_un_redecoupage);

        let mut maj = BTreeMap::new();
        maj.insert("body".to_string(), CypherValue::String("autre corps".to_string()));
        let res = catalog.update_jusqu_a("Document", &uuid, maj, D::DONNEE).unwrap();
        assert!(catalog.pending_work().updates.is_empty(), "la mise à jour est passée");
        assert_eq!(res.rendu_pret, Some(D::DONNEE), "la donnée, exactement : {res:?}");
        assert!(catalog.peut_devoir_un_redecoupage, "les chunks sont en dette, et l'indice le note");

        // Exiger le plein texte redécoupe, et l'indice retombe (le mock ne
        // rend aucune ligne en retard : la passe trouve zéro, sous la borne).
        let res = catalog.update_jusqu_a("Document", &uuid, BTreeMap::new(), D::RECHERCHE_TEXTE).unwrap();
        assert_eq!(res.rendu_pret, Some(D::RECHERCHE_TEXTE), "{res:?}");
    }

    /// Et `Immediate` ne perd rien au passage : il ne touche à aucune file, donc
    /// tout ce qui était en attente y est encore, et le résultat reste partiel.
    #[test]
    fn recherche_immediate_reste_partielle() {
        use crate::search::{Consistency, SearchOptions};

        let mut catalog = make_catalog();
        catalog.initialize().unwrap();
        catalog
            .create("Document", make_doc_data("Partiel", "corps"))
            .unwrap();

        let avant = catalog.pending.total_count();
        let opts = SearchOptions {
            consistency: Consistency::Immediate,
            ..Default::default()
        };
        let catalog = Arc::new(Mutex::new(catalog));
        let reponse = Catalog::rechercher(&catalog, "main", "test", opts).unwrap();

        assert_eq!(
            reponse.meta.pending_count, avant,
            "Immediate ne vide rien : le compte est inchangé"
        );
        assert!(reponse.meta.partial);
    }

    // ── filter_condition priority ─────────────────────────────────────

    #[test]
    fn search_filter_condition_takes_priority() {
        use crate::filter::{FilterCondition, FilterValue};
        use crate::search::SearchOptions;

        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        // Both filters and filter_condition set — filter_condition should win
        let mut opts = SearchOptions::default();
        opts.filters.insert(
            "page_count".to_string(),
            FilterValue::Direct(CypherValue::Int(10)),
        );
        opts.filter_condition = Some(FilterCondition::Field {
            key: "page_count".to_string(),
            value: FilterValue::Direct(CypherValue::Int(99)),
        });

        // With MockConnection, search returns empty but should not error
        let catalog = Arc::new(Mutex::new(catalog));
        let response = Catalog::rechercher(&catalog, "main", "test", opts).unwrap();
        assert!(response.results.is_empty());
    }

    // ── Phase A: Shadow records tests ─────────────────────────────────

    #[test]
    fn create_populates_pending_work() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let _ref = catalog.create("Document", make_doc_data("Hello", "World")).unwrap();

        let pw = catalog.pending_work();
        assert_eq!(pw.entities.len(), 1, "l'entité Document");
        assert_eq!(pw.entities[0].entity_name, "Document");
        assert!(pw.relations.is_empty(), "plus de lien implicite vers une ligne d'index");
        // Une dérivation : la base « main », dérivée de ce Document.
        assert_eq!(pw.derivations.len(), 1);
        assert_eq!(pw.derivations[0].entity, "main");
    }

    #[test]
    fn link_populates_pending_work() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let from_ref = catalog.create("Document", make_doc_data("A", "aaa")).unwrap();
        let to_ref = catalog.create("Document", make_doc_data("B", "bbb")).unwrap();

        let _rel = catalog.link("REFERENCES", from_ref, to_ref, BTreeMap::new()).unwrap();

        let pw = catalog.pending_work();
        assert_eq!(pw.entities.len(), 2);
        assert_eq!(pw.relations.len(), 1);
        assert_eq!(pw.relations[0].rel_name, "REFERENCES");
        assert_eq!(pw.derivations.len(), 2, "une dérivation de « main » par Document");
    }

    #[test]
    fn drain_clears_pending_work() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        catalog.create("Document", make_doc_data("Test", "body")).unwrap();
        assert!(!catalog.pending_work().is_empty());

        // drain() clears pending work
        let _ = catalog.drain();
        assert!(catalog.pending_work().is_empty(), "pending should be cleared after drain");
    }

    // ── checkpoint E2E ────────────────────────────────────────────────

    use crate::dataflow::checkpoint_store::MockCheckpointStore;
    use crate::dataflow::checkpoint::CheckpointExecutionStatus;

    fn make_catalog_with_mock_checkpoint() -> (Catalog, Arc<MockCheckpointStore>) {
        let mock_store = Arc::new(MockCheckpointStore::new());
        let mut catalog = make_catalog();
        catalog.set_checkpoint_store(mock_store.clone());
        (catalog, mock_store)
    }

    #[test]
    fn checkpoint_drain_marks_completed() {
        let (mut catalog, _store) = make_catalog_with_mock_checkpoint();
        catalog.initialize().unwrap();

        catalog.create("Document", make_doc_data("Test", "Body")).unwrap();
        let result = catalog.drain();
        assert_eq!(result.failed, 0);
        assert!(result.processed > 0);

        // Checkpoint should be marked completed (no pending checkpoints)
        let pending = catalog.check_pending_checkpoints().unwrap();
        assert!(pending.is_empty(), "checkpoint should be cleaned up after successful drain");
    }

    /// **Dans une transaction, pas de point de reprise du dataflow** (levier
    /// 3) ; hors transaction, comme avant ; gardés sur demande.
    #[test]
    fn checkpoints_are_cut_inside_a_transaction_and_kept_outside() {
        let (mut catalog, store) = make_catalog_with_mock_checkpoint();
        catalog.initialize().unwrap();
        let executions = || {
            let mut n = 0;
            store.mutate_all(|all| n = all.len());
            n
        };
        catalog.create("Document", make_doc_data("Dehors", "Corps")).unwrap();
        assert_eq!(catalog.drain().failed, 0);
        let hors = executions();
        assert!(hors > 0, "hors transaction, l'exécution a ses points de reprise");

        catalog.set_in_transaction(true);
        catalog.create("Document", make_doc_data("Dedans", "Corps")).unwrap();
        assert_eq!(catalog.drain().failed, 0);
        assert_eq!(executions(), hors, "dans la transaction, aucun point de reprise");

        catalog.set_checkpoints_in_transaction(true);
        catalog.create("Document", make_doc_data("Gardes", "Corps")).unwrap();
        assert_eq!(catalog.drain().failed, 0);
        assert!(executions() > hors, "gardés sur demande");
        catalog.set_in_transaction(false);
    }

    #[test]
    fn checkpoint_resume_nonexistent_returns_error() {
        let (mut catalog, _store) = make_catalog_with_mock_checkpoint();
        catalog.initialize().unwrap();

        let err = catalog.drain_resume("nonexistent-exec-id");
        assert!(err.is_err());
        let msg = format!("{}", err.unwrap_err());
        assert!(msg.contains("not found"), "expected 'not found' error, got: {msg}");
    }

    #[test]
    fn checkpoint_resume_already_completed_is_noop() {
        let (mut catalog, store) = make_catalog_with_mock_checkpoint();
        catalog.initialize().unwrap();

        // Do a normal drain to create a completed checkpoint
        catalog.create("Document", make_doc_data("Test", "Body")).unwrap();
        let result = catalog.drain();
        assert_eq!(result.failed, 0);

        // Find the completed execution_id
        // MockCheckpointStore keeps all executions; find the one with status Completed
        let exec_id = {
            let mut found = None;
            store.mutate_all(|execs| {
                for (id, cp) in execs.iter() {
                    if cp.status == CheckpointExecutionStatus::Completed {
                        found = Some(id.clone());
                    }
                }
            });
            found.expect("should have a completed execution")
        };

        // Resume on completed execution → should succeed as no-op
        let resume_result = catalog.drain_resume(&exec_id).unwrap();
        // execute_with_checkpoint returns Ok(DataflowOutput::empty()) for completed,
        // so drain_resume sees Ok → reports processed
        assert_eq!(resume_result.failed, 0);
    }

    #[test]
    fn checkpoint_check_pending_empty_initially() {
        let (mut catalog, _store) = make_catalog_with_mock_checkpoint();
        catalog.initialize().unwrap();

        let pending = catalog.check_pending_checkpoints().unwrap();
        assert!(pending.is_empty());
    }

    // ── register_entity ─────────────────────────────────────────────

    fn make_product_entity_config() -> crate::config::EntityConfig {
        let mut fields = HashMap::new();
        fields.insert("name".into(), crate::config::SimpleFieldDef {
            field_type: FieldType::String,
            is_title: true,
            is_content: false,
            ..Default::default()
        });
        fields.insert("description".into(), crate::config::SimpleFieldDef {
            field_type: FieldType::Text,
            is_title: false,
            is_content: true,
            ..Default::default()
        });
        fields.insert("details".into(), crate::config::SimpleFieldDef {
            field_type: FieldType::Text,
            is_title: false,
            is_content: true,
            ..Default::default()
        });
        fields.insert("price".into(), crate::config::SimpleFieldDef {
            field_type: FieldType::Double,
            is_title: false,
            is_content: false,
            ..Default::default()
        });
        crate::config::EntityConfig {
            fields,
            ..Default::default()
        }
    }

    #[test]
    fn register_entity_stores_config() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let config = make_product_entity_config();
        catalog.register_entity("Product", config).unwrap();

        assert!(catalog.is_simple_entity("Product"));
        assert!(!catalog.is_simple_entity("Unknown"));
    }

    #[test]
    fn register_entity_adds_to_catalog_entities() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let config = make_product_entity_config();
        catalog.register_entity("Product", config).unwrap();

        // Should be in config.entities too (for ChunkRecordNode compatibility)
        assert!(catalog.config.entities.contains_key("Product"));
        let entity_def = &catalog.config.entities["Product"];
        assert!(entity_def.fields.contains_key("name"));
        assert!(entity_def.fields.contains_key("description"));
        assert!(entity_def.fields.contains_key("price"));
    }

    #[test]
    fn register_entity_content_fields() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let config = make_product_entity_config();
        catalog.register_entity("Product", config).unwrap();

        let ec = catalog.entity_config("Product").unwrap();
        let content = ec.content_fields();
        assert_eq!(content, vec!["description", "details"]);
        assert_eq!(ec.title_field(), Some("name"));
    }

    #[test]
    fn register_entity_before_init_fails() {
        let mut catalog = make_catalog();
        let config = make_product_entity_config();
        let err = catalog.register_entity("Product", config).unwrap_err();
        assert!(matches!(err, CatalogError::NotInitialized));
    }

    #[test]
    fn ingest_entities_before_init_fails() {
        let mut catalog = make_catalog();
        let err = catalog.ingest_entities("Product", vec![]).unwrap_err();
        assert!(matches!(err, CatalogError::NotInitialized));
    }

    #[test]
    fn ingest_entities_unknown_entity_fails() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();
        let err = catalog.ingest_entities("Unknown", vec![BTreeMap::new()]).unwrap_err();
        assert!(matches!(err, CatalogError::UnknownEntity(_)));
    }

    #[test]
    fn ingest_entities_empty_records_ok() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let config = make_product_entity_config();
        catalog.register_entity("Product", config).unwrap();

        let result = catalog.ingest_entities("Product", vec![]).unwrap();
        assert_eq!(result.processed, 0);
    }

    #[test]
    fn ingest_entities_returns_processed_count() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let config = make_product_entity_config();
        catalog.register_entity("Product", config).unwrap();

        let mut data = BTreeMap::new();
        data.insert("name".into(), CypherValue::String("Red Shoes".into()));
        data.insert("description".into(), CypherValue::String("A nice pair of shoes.".into()));
        data.insert("details".into(), CypherValue::String("Made in Italy.".into()));
        data.insert("price".into(), CypherValue::Float(59.99));

        let result = catalog.ingest_entities("Product", vec![data]).unwrap();
        assert_eq!(result.processed, 1);
        assert_eq!(result.failed, 0);
    }

    // ── resolve_search_target ─────────────────────────────────────────

    #[test]
    fn resolve_search_target_kb() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let t = catalog.resolve_search_target("main").unwrap();
        assert_eq!(t.name, "main");
        assert_eq!(t.parent_table, "main");
        assert_eq!(t.chunk_table, "main_Chunk");
        assert_eq!(t.chunk_rel, "main_CHUNKED_FROM");
        assert!(!t.chunk_rel_fwd);
        // Le plein texte porte sur le contenu et sur le titre rendu, comme
        // l'ancienne ligne d'index (`_content` + `_title`).
        assert_eq!(t.bm25_fields, vec!["content", "title"]);
        assert!(t.enrich_fields.iter().any(|f| f == "title"));
        assert!(t.has_source_refs);
        let (racine, rel) = t.filter_indirection.expect("filtre par la racine");
        assert_eq!(racine, "Document");
        assert_eq!(rel, "main_DERIVED_FROM");
    }

    #[test]
    fn resolve_search_target_simple_entity() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let config = make_product_entity_config();
        catalog.register_entity("Product", config).unwrap();

        let t = catalog.resolve_search_target("Product").unwrap();
        assert_eq!(t.name, "Product");
        assert_eq!(t.parent_table, "Product");
        assert_eq!(t.chunk_table, "Product_Chunk");
        assert_eq!(t.chunk_rel, "Product_CHUNKED_FROM");
        assert!(!t.chunk_rel_fwd);
        // BM25 fields = contenus triés + le TITRE (indexé pour toute entité
        // depuis le 4 octobre — la définition porte son nom).
        assert_eq!(t.bm25_fields, vec!["description", "details", "name"]);
        assert_eq!(t.title_field.as_deref(), Some("name"));
        assert_eq!(t.title_boost, 1.0, "sans boost déclaré, le titre est neutre");
        assert!(!t.has_source_refs);
        assert!(t.filter_indirection.is_none());
        // Enrich fields contain content + title + _content_hash
        assert!(t.enrich_fields.contains(&"description".to_string()));
        assert!(t.enrich_fields.contains(&"details".to_string()));
        assert!(t.enrich_fields.contains(&"name".to_string()));
        assert!(t.enrich_fields.contains(&"_content_hash".to_string()));
    }

    #[test]
    fn resolve_search_target_unknown_fails() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let err = catalog.resolve_search_target("Unknown").unwrap_err();
        assert!(matches!(err, CatalogError::UnknownKB(_)));
    }

    #[test]
    fn search_target_parent_to_chunk_match_kb() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let t = catalog.resolve_search_target("main").unwrap();
        let pattern = t.parent_to_chunk_match("n", "c");
        assert_eq!(
            pattern,
            "MATCH (n:main)<-[:main_CHUNKED_FROM]-(c:main_Chunk)"
        );
    }

    #[test]
    fn search_target_parent_to_chunk_match_simple() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let config = make_product_entity_config();
        catalog.register_entity("Product", config).unwrap();

        let t = catalog.resolve_search_target("Product").unwrap();
        let pattern = t.parent_to_chunk_match("n", "c");
        // Simple: reversed direction
        assert_eq!(
            pattern,
            "MATCH (n:Product)<-[:Product_CHUNKED_FROM]-(c:Product_Chunk)"
        );
    }

    #[test]
    fn search_target_chunk_to_parent_match_kb() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let t = catalog.resolve_search_target("main").unwrap();
        let pattern = t.chunk_to_parent_match("p", "c");
        assert_eq!(
            pattern,
            "MATCH (c)-[:main_CHUNKED_FROM]->(p:main)"
        );
    }

    #[test]
    fn search_target_chunk_to_parent_match_simple() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let config = make_product_entity_config();
        catalog.register_entity("Product", config).unwrap();

        let t = catalog.resolve_search_target("Product").unwrap();
        let pattern = t.chunk_to_parent_match("p", "c");
        // Simple: chunk→parent direction
        assert_eq!(
            pattern,
            "MATCH (c)-[:Product_CHUNKED_FROM]->(p:Product)"
        );
    }

    #[test]
    fn search_target_signals_default() {
        let mut catalog = make_catalog();
        catalog.initialize().unwrap();

        let config = make_product_entity_config();
        catalog.register_entity("Product", config).unwrap();

        let t = catalog.resolve_search_target("Product").unwrap();
        // Default = HYBRID (BM25 + Vector)
        assert!(t.default_signals.bm25());
        assert!(t.default_signals.vector());
    }

    // ── La machine à états au chemin d'ingestion ────────────────────────

    fn config_ticket() -> EntityConfig {
        let mut fields = HashMap::new();
        fields.insert("title".to_string(), SimpleFieldDef {
            field_type: FieldType::String, is_title: true, ..Default::default()
        });
        fields.insert("status".to_string(), SimpleFieldDef {
            field_type: FieldType::String, ..Default::default()
        });
        let t = |name: &str, from: &str, to: &str| crate::config::Transition {
            name: name.into(), from: from.into(), to: to.into(),
        };
        EntityConfig {
            fields,
            signals: crate::search::SearchSignals::BM25,
            hashsafe: Some(vec!["title".into()]),
            lifecycle: Some(crate::config::Lifecycle {
                field: "status".into(),
                initial: "open".into(),
                transitions: vec![t("start", "open", "in_progress"), t("close", "in_progress", "closed")],
            }),
            ..Default::default()
        }
    }

    fn ligne(uuid: &str, etat: Option<&str>) -> EntityRecord {
        let mut data = BTreeMap::new();
        data.insert("_uuid".to_string(), CypherValue::String(uuid.into()));
        data.insert("title".to_string(), CypherValue::String("un sujet".into()));
        if let Some(e) = etat {
            data.insert("status".to_string(), CypherValue::String(e.into()));
        }
        let (entity_ref, resolver) = EntityRef::new("Ticket");
        EntityRecord {
            entity_name: "Ticket".to_string(),
            data,
            entity_ref,
            resolver: Some(resolver),
            vectors: None,
        }
    }

    fn etat(rec: &EntityRecord) -> Option<&str> {
        rec.data.get("status").and_then(|v| v.as_str())
    }

    /// La fonction seule, sans base : c'est elle qui décide, et une erreur
    /// ici se lit en millisecondes au lieu d'une suite e2e.
    #[test]
    fn la_machine_a_etats_tranche_les_trois_cas() {
        let config = config_ticket();
        let mut avant = HashMap::new();
        avant.insert("u-connu".to_string(), "in_progress".to_string());

        let (gardes, refus) = Catalog::apply_lifecycle(
            "Ticket",
            &config,
            vec![
                ligne("u-neuf", None),              // naissance sans état → initial
                ligne("u-neuf2", Some("closed")),   // naissance avec état déclaré → admise
                ligne("u-neuf3", Some("closd")),    // naissance avec état inconnu → refusée
                ligne("u-connu", Some("closed")),   // in_progress → closed, déclarée
                ligne("u-connu", Some("open")),     // in_progress → open, non déclarée
            ],
            &PreviousState::Read(avant),
        );

        assert_eq!(gardes.len(), 3, "trois passent : {refus:?}");
        assert_eq!(etat(&gardes[0]), Some("open"), "le champ absent prend l'état initial");
        assert_eq!(etat(&gardes[1]), Some("closed"), "un état déclaré est admis à la naissance");
        assert_eq!(etat(&gardes[2]), Some("closed"), "la transition déclarée passe");

        assert_eq!(refus.len(), 2, "{refus:?}");
        assert!(refus[0].contains("closd") && refus[0].contains("non déclaré"), "{}", refus[0]);
        // Un refus qui n'indique pas la sortie oblige à relire la déclaration.
        assert!(refus[1].contains("in_progress") && refus[1].contains("close"), "{}", refus[1]);
    }

    /// **Les trois états d'avant, et ce que chacun autorise.** Un test par cas,
    /// parce que c'est la confusion de deux d'entre eux qui a coûté la garde.
    ///
    /// Le défaut qu'il ferme : jusqu'au 4 octobre 2026, `split_unchanged`
    /// rendait une carte vide aussi bien pour « la table a répondu, rien » que
    /// pour « je n'ai pas pu regarder », et le second laissait passer
    /// **n'importe quelle transition déclarée** — jugée comme une naissance.
    #[test]
    fn un_etat_d_avant_inconnu_ne_passe_pas_pour_une_naissance() {
        let config = config_ticket();

        // 1. Relu, non vide : la règle habituelle. Reprise ici pour que les
        //    trois cas se lisent côte à côte.
        let mut carte = HashMap::new();
        carte.insert("u".to_string(), "in_progress".to_string());
        let (gardes, refus) = Catalog::apply_lifecycle(
            "Ticket",
            &config,
            vec![ligne("u", Some("open"))],
            &PreviousState::Read(carte),
        );
        assert!(gardes.is_empty(), "une transition non déclarée ne passe pas");
        assert_eq!(refus.len(), 1, "{refus:?}");
        assert!(refus[0].contains("non déclarée"), "{}", refus[0]);

        // 2. Relu, vide : des **naissances prouvées**. La table a été
        //    interrogée et n'a rien rendu, donc tout état déclaré est admis.
        //    Ce cas doit continuer de passer — le durcir casserait toute
        //    première ingestion.
        let (gardes, refus) = Catalog::apply_lifecycle(
            "Ticket",
            &config,
            vec![ligne("u", Some("closed"))],
            &PreviousState::Read(HashMap::new()),
        );
        assert_eq!(gardes.len(), 1, "une naissance prouvée passe : {refus:?}");
        assert!(refus.is_empty(), "{refus:?}");

        // 3. Inconnu : **refus**, et le refus dit pourquoi et quoi faire. C'est
        //    le cas qui passait en silence.
        let (gardes, refus) = Catalog::apply_lifecycle(
            "Ticket",
            &config,
            vec![ligne("u", Some("closed"))],
            &PreviousState::Unknown("relecture impossible : connexion perdue".into()),
        );
        assert!(gardes.is_empty(), "une garde qui ne sait pas dit non");
        assert_eq!(refus.len(), 1, "{refus:?}");
        assert!(
            refus[0].contains("inconnu") && refus[0].contains("connexion perdue"),
            "le refus doit nommer la cause de l'ignorance : {}",
            refus[0]
        );
        assert!(
            refus[0].contains("Rejouer le lot"),
            "un refus qui ne dit pas quoi faire envoie son appelant chercher ailleurs : {}",
            refus[0]
        );

        // 4. L'exception qui reste permise : **rien d'écrit**, donc aucune
        //    transition à vérifier. L'état initial s'applique même sans savoir
        //    l'état d'avant — refuser ici bloquerait une ingestion qui ne
        //    prétend rien du cycle de vie.
        let (gardes, refus) = Catalog::apply_lifecycle(
            "Ticket",
            &config,
            vec![ligne("u", None)],
            &PreviousState::Unknown("relecture impossible".into()),
        );
        assert_eq!(gardes.len(), 1, "{refus:?}");
        assert_eq!(etat(&gardes[0]), Some("open"), "l'état initial s'applique quand même");
        assert!(refus.is_empty(), "{refus:?}");
    }

    /// Sans machine déclarée, la fonction ne touche à rien — la promesse qui
    /// vient avant les autres.
    #[test]
    fn sans_machine_declaree_rien_ne_change() {
        let config = EntityConfig { lifecycle: None, ..config_ticket() };
        let (gardes, refus) = Catalog::apply_lifecycle(
            "Ticket",
            &config,
            vec![ligne("u", Some("n_importe_quoi")), ligne("v", None)],
            &PreviousState::Read(HashMap::new()),
        );
        assert!(refus.is_empty());
        assert_eq!(gardes.len(), 2);
        assert_eq!(etat(&gardes[1]), None, "aucun état n'est posé d'office");
    }

}


/// Ramasse ce que les **nœuds** ont dit pendant une exécution de graphe.
///
/// Ils le disaient déjà par `ctx.warn` — un lot sauté, un service absent, une
/// indexation impossible — et ça devenait un `DataflowEvent::NodeLog` que
/// personne n'écoutait côté ingestion. Un drain pouvait donc rendre un compte
/// plein et un silence complet, ce qui est exactement le défaut qu'on a réparé
/// côté recherche : ce qui n'est pas remontable n'est pas dit.
///
/// **Sans danger pour l'exécution** : l'émetteur fait `try_broadcast` sur un
/// canal en débordement (`set_overflow(true)`), il n'attend donc jamais un
/// receveur. En contrepartie le canal écarte le plus ancien quand il déborde,
/// et sur un très gros graphe des lignes peuvent manquer — le receveur le dit,
/// et on le répète plutôt que de le cacher.
fn ramasser_les_avertissements(
    ecoute: &mut async_broadcast::Receiver<crate::dataflow::DataflowEvent>,
) -> Vec<String> {
    let mut avertissements = Vec::new();
    loop {
        match ecoute.try_recv() {
            Ok(crate::dataflow::DataflowEvent::NodeLog { node, level, text, .. }) => {
                if matches!(
                    level,
                    crate::dataflow::NodeLogLevel::Warn | crate::dataflow::NodeLogLevel::Error
                ) {
                    avertissements.push(format!("{node} : {text}"));
                }
            }
            Ok(_) => {}
            Err(async_broadcast::TryRecvError::Overflowed(perdus)) => {
                avertissements.push(format!(
                    "{perdus} événement(s) perdus — le canal a débordé ; il peut manquer \
                     des avertissements de nœuds ici"
                ));
            }
            Err(_) => break,
        }
    }
    avertissements
}

impl Drop for Catalog {
    /// Filet de sécurité : un `Catalog` peut sortir de portée sans `shutdown()`.
    /// Sans drainage des merges FTS, un thread de fond peut écrire à travers une
    /// connexion déjà libérée — ce qui se manifeste par un SIGSEGV, pas par une
    /// erreur Rust.
    fn drop(&mut self) {
        // Un `Catalog` détruit avec du travail en file le perdait **sans un
        // mot** : `create`/`update`/`delete`/`link` avaient rendu `Ok`, et rien
        // n'a jamais été écrit. C'est le mensonge d'acquittement dans sa forme
        // la plus nette — on ne peut pas drainer ici (le drain peut échouer, et
        // un `Drop` n'a personne à qui rendre une erreur), mais on peut refuser
        // de se taire. La marque d'ingestion, elle, reste posée et périmera
        // toute seule : un lecteur d'un autre processus saura donc aussi.
        for p in std::iter::once(&self.pending).chain(self.parked_pending.values()).filter(|p| !p.is_empty()) {
            eprintln!(
                "[rag3weaver] drop: {} opérations en file perdues, jamais écrites \
                 ({} entités, {} relations, {} dérivations, {} mises à jour, {} suppressions) \
                 — il manque un drain() avant la destruction du catalogue",
                p.total_count(),
                p.entities.len(), p.relations.len(), p.derivations.len(),
                p.updates.len(), p.deletes.len(),
            );
        }
        // **La vue de lecture d'abord**, comme `shutdown()` : ses services tiennent
        // des clones des poignées du plein texte, qui sinon restent « encore
        // partagées » et se ferment plus tard, quand le dossier n'est peut-être
        // plus là (ticket du fil de fond après le Drop, 8 novembre 2026).
        self.read_view.clear();
        if !self.fts_handles.is_empty() || !self.parked_fts.is_empty() {
            let (_, failed) = self.close_fts_handles();
            for f in failed {
                eprintln!("[rag3weaver] drop: fermeture FTS incomplète — {f}");
            }
        }
        // `conn` is the last field to drop, so the backend is still reachable.
        if self.must_reopen().is_none() {
            let _ = self.flush_blob_store("drop"); // Explicit APIs propagate persistence errors.
        }
    }
}

/// Le préfixe de la marque durable « plein texte à pousser » d'une entité.
const FTS_PENDING: &str = "fts_pending:";

/// La génération promise du plein texte en fichiers (voir `fts_promise`).
const FTS_PROMISE: &str = "fts_promesse";
/// Le suffixe d'une promesse faite sous la transaction d'un paquet.
const PROMISE_IN_TRANSACTION: &str = "|tx";

/// Le jeton du processus qui a fait une promesse, sans son suffixe.
fn promise_token(promesse: &str) -> &str {
    promesse.strip_suffix(PROMISE_IN_TRANSACTION).unwrap_or(promesse)
}

/// **Crochet de test** (`RAG3WEAVER_TEST_KILL_BEFORE_FTS_SYNC=<n>`) : le
/// processus se tue par SIGKILL à la n-ième synchronisation du plein texte en
/// fichiers, avant elle — des lignes validées, leur plein texte pas encore
/// durable (`tests/e2e_tx_par_paquet_arret.rs`).
fn tuer_avant_la_synchronisation_du_plein_texte() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static APPELS: AtomicUsize = AtomicUsize::new(0);
    let Some(n) = std::env::var("RAG3WEAVER_TEST_KILL_BEFORE_FTS_SYNC").ok().and_then(|v| v.parse::<usize>().ok()) else {
        return;
    };
    if APPELS.fetch_add(1, Ordering::SeqCst) + 1 == n {
        eprintln!("[rag3weaver] crochet de test : SIGKILL avant la synchronisation {n} du plein texte");
        let _ = std::process::Command::new("kill").args(["-KILL", &std::process::id().to_string()]).status();
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }
}

/// **Crochet de test** (`RAG3WEAVER_TEST_KILL_AFTER_FTS_SYNC=<n>`) : le
/// processus se tue par SIGKILL au n-ième vidage du plein texte en fichiers qui
/// a synchronisé quelque chose, après la synchronisation et avant les marques
/// de génération — des fichiers durables, ni le dossier ni la base ne les
/// nomment encore (`tests/e2e_generations_kill_between_sync_and_marks.rs`).
fn tuer_apres_la_synchronisation_avant_les_marques() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static APPELS: AtomicUsize = AtomicUsize::new(0);
    let Some(n) = std::env::var("RAG3WEAVER_TEST_KILL_AFTER_FTS_SYNC").ok().and_then(|v| v.parse::<usize>().ok()) else {
        return;
    };
    if APPELS.fetch_add(1, Ordering::SeqCst) + 1 == n {
        eprintln!("[rag3weaver] crochet de test : SIGKILL après la synchronisation {n} du plein texte, avant ses marques");
        let _ = std::process::Command::new("kill").args(["-KILL", &std::process::id().to_string()]).status();
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }
}

/// **Test hook**: the folders whose next tagged commit fails after lucivy's `commit_tagged` succeeded, as a failure
/// to write the root after the fragments' commit would (disk full, rights, I/O). One failure per arming.
#[cfg(test)]
pub(crate) static FAIL_AFTER_TAGGED_COMMIT: std::sync::Mutex<Vec<std::path::PathBuf>> = std::sync::Mutex::new(Vec::new());

/// The failure armed for this folder by [`FAIL_AFTER_TAGGED_COMMIT`], taken.
#[cfg(test)]
fn fail_after_tagged_commit(dir: &std::path::Path) -> Result<(), String> {
    let mut armed = FAIL_AFTER_TAGGED_COMMIT.lock().unwrap_or_else(|p| p.into_inner());
    match armed.iter().position(|d| d == dir) {
        Some(i) => {
            armed.remove(i);
            Err("crochet de test : échec injecté après le commit étiqueté".into())
        }
        None => Ok(()),
    }
}

#[cfg(not(test))]
#[inline(always)]
fn fail_after_tagged_commit(_dir: &std::path::Path) -> Result<(), String> {
    Ok(())
}

/// Lignes par lot du rebâti du plein texte en fichiers : le catalogue n'est
/// tenu que le temps d'un lot, une recherche passe entre deux.
pub const FTS_REBUILD_BATCH: usize = 2_000;

/// **Rebâtir le plein texte en fichiers en fond**, un lot à la fois, le
/// catalogue rendu entre deux lots. Un seul fil par processus ; sans rien à
/// rebâtir (ou en lecture seule), ne lance rien. Le fil est inscrit au registre
/// des fils du catalogue ([`crate::catalog_threads`]) : un catalogue qui se
/// ferme l'arrête au lot suivant et l'attend ; le reste du rebâti reprend à la
/// prochaine ouverture (8 novembre 2026).
pub fn spawn_fts_rebuild(catalog: std::sync::Arc<std::sync::Mutex<Catalog>>) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static EN_COURS: AtomicBool = AtomicBool::new(false);
    let pending = catalog.try_lock().map(|c| c.fts_rebuild_pending()).unwrap_or(false);
    if !pending || EN_COURS.swap(true, Ordering::SeqCst) {
        return;
    }
    let stop = std::sync::Arc::new(AtomicBool::new(false));
    let (le_sien, son_arret) = (catalog.clone(), stop.clone());
    let handle = std::thread::spawn(move || {
        let catalog = le_sien;
        let t = std::time::Instant::now();
        loop {
            if son_arret.load(Ordering::SeqCst) {
                eprintln!("[rag3weaver] rebâti du plein texte en fond arrêté avec son catalogue ; il reprendra à la prochaine ouverture");
                break;
            }
            let reste = match catalog.lock() {
                Ok(mut c) if !c.in_transaction => c.rebuild_fts_step(FTS_REBUILD_BATCH),
                Ok(_) => Ok(true),
                Err(_) => break,
            };
            match reste {
                // Le verrou du catalogue n'est pas équitable : sans une pause,
                // ce fil le reprend aussitôt et une recherche qui l'attend
                // attend tout le rebâti (mesuré le 5 octobre : 47 s).
                Ok(true) => std::thread::sleep(std::time::Duration::from_millis(20)),
                Ok(false) => {
                    eprintln!("[rag3weaver] rebâti du plein texte en fond fini en {:.1} s", t.elapsed().as_secs_f64());
                    break;
                }
                Err(e) => {
                    eprintln!("[rag3weaver] rebâti du plein texte en fond arrêté : {e}");
                    break;
                }
            }
        }
        EN_COURS.store(false, Ordering::SeqCst);
    });
    crate::catalog_threads::register(&catalog, stop, crate::catalog_threads::ThreadKind::FtsRebuild, handle);
}

/// L'état d'une première indexation (`Catalog::begin_fresh_ingest`).
#[derive(Debug, Default)]
struct FreshIngest {
    /// Par entité retenue : les uuids déjà écrits par cette indexation.
    written: HashMap<String, HashSet<String>>,
    /// Par entité : la marque de session posée dans la ligne.
    marks: HashMap<String, String>,
}

/// Un lot de morceaux réclamés, prêt à être calculé hors du verrou
/// (`Catalog::preparer_l_embarquement`).
struct LotDEmbarquement {
    table: String,
    nombre: usize,
    graphe: DataflowGraph,
    services: ServiceRegistry,
    canal: Arc<Mutex<Vec<crate::records::EchecDeGroupe>>>,
}

/// Ce que le calcul d'un lot a rendu, à écrire sous le verrou.
struct EmbarquementCalcule {
    table: String,
    nombre: usize,
    issue: Result<Vec<EntityRecord>, String>,
    echecs: Vec<crate::records::EchecDeGroupe>,
    avertissements: Vec<String>,
}

/// The line « index : racine @ commit de branche, indexé il y a … » of a noted tree (see `Catalog::indexed_tree_line`).
pub fn indexed_tree_line_of(v: &serde_json::Value, now_ms: u64) -> Option<String> {
    let root = v.get("root")?.as_str()?;
    let commit = v.get("commit").and_then(|c| c.as_str()).filter(|c| !c.is_empty());
    let dirty = v.get("dirty").and_then(|d| d.as_bool()).unwrap_or(false);
    let at = v.get("at_ms").and_then(|a| a.as_u64()).unwrap_or(now_ms);
    let minutes = now_ms.saturating_sub(at) / 60_000;
    let quand = match minutes {
        0 => "à l'instant".to_string(),
        m if m < 120 => format!("il y a {m} min"),
        m if m < 48 * 60 => format!("il y a {} h", m / 60),
        m => format!("il y a {} j", m / (24 * 60)),
    };
    let branche = v.get("branch").and_then(|b| b.as_str()).map(|b| format!(" de {b}")).unwrap_or_default();
    let version = match (commit, dirty) {
        (Some(c), false) => format!(" @ {c}{branche}"),
        (Some(c), true) => format!(" @ {c}{branche} + modifications non commitées"),
        (None, _) => " (hors git)".to_string(),
    };
    Some(format!("index : {root}{version}, indexé {quand}"))
}
