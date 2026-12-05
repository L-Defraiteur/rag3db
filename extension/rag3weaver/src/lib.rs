//! rag3weaver: RAG pipeline orchestrator for rag3db.
//!
//! Provides typed events, config parsing, and the traits for embedding
//! and database access. Natif seulement : le wasm a été abandonné pour
//! cette crate le 26 août 2026 (lucivy garde le sien) — fils et async sont
//! libres ici.

#[cfg(feature = "bge-m3")]
pub mod bge_m3_embedder;
// Retiré le 24 août 2026 : `bm42_model` / `bm42_embedder` (sparse par poids
// d'attention, « un hack » de l'aveu même des docs de février) et le
// `CandleDualEmbedder` qui en dépendait. Zéro usage, et la seule brique qui
// aurait exigé un export ONNX côté PyTorch pour passer sur burn. Le sparse
// vient de BGE-M3 (tête apprise), sur candle ou sur burn.
#[cfg(feature = "candle-embedder")]
pub mod candle_embedder;
/// Un arbre de relations en texte, la forme du graphe de dépendances.
pub mod allocateur;
pub mod arbre;
pub mod builtin_templates;
#[cfg(test)]
#[path = "theme_labels_tests.rs"]
mod theme_labels_tests;
pub mod couches;
pub mod suivies;
pub mod views;
pub mod memory_image;
pub mod template_plan;
pub mod fusion;
pub mod en_tete;
pub mod fichiers_entite;
pub mod fautes_de_test;
pub mod ecritures;
/// Modèle BGE-M3 généré par burn-onnx depuis l'ONNX de BAAI — code machine, non édité.
/// Voir `generated/README.md` pour la provenance et la régénération.
/// Périphérique burn partagé (embedders, rerankers, OCR).
#[cfg(any(feature = "burn-embedder", feature = "burn-ocr"))]
pub mod burn_device;
#[cfg(feature = "burn-embedder")]
#[path = "../generated/bge_m3_onnx.rs"]
#[allow(clippy::all, dead_code, unused_imports)]
pub mod bge_m3_onnx;
#[cfg(feature = "burn-embedder")]
pub mod burn_bge_m3_embedder;
/// all-MiniLM-L6-v2 généré par burn-onnx depuis l'ONNX de sentence-transformers —
/// code machine, non édité. Voir `generated/README.md`.
#[cfg(feature = "burn-embedder")]
#[path = "../generated/minilm_onnx.rs"]
#[allow(clippy::all, dead_code, unused_imports)]
pub mod minilm_onnx;
#[cfg(feature = "burn-embedder")]
pub mod burn_minilm_embedder;
/// paraphrase-multilingual-MiniLM-L12-v2 (BERT 12 couches sur le vocabulaire XLM-R,
/// multilingue) généré par burn-onnx depuis l'ONNX de sentence-transformers — code
/// machine, non édité. Voir `generated/README.md`.
#[cfg(feature = "burn-embedder")]
#[path = "../generated/multilingual_minilm_onnx.rs"]
#[allow(clippy::all, dead_code, unused_imports)]
pub mod multilingual_minilm_onnx;
#[cfg(feature = "burn-embedder")]
pub mod burn_multilingual_minilm_embedder;
#[cfg(feature = "burn-embedder")]
pub use burn_multilingual_minilm_embedder::BurnMultilingualMiniLmEmbedder;
// **Granite embedding 107m / 278m** (IBM, Apache-2.0, XLM-R, texte et code,
// multilingue) : le premier étage d'indexation, classe bge-base mais
// multilingue (6 septembre 2026). Deux graphes, un seul embarqueur générique.
#[cfg(feature = "burn-embedder")]
#[path = "../generated/granite_107m_onnx.rs"]
#[allow(clippy::all, dead_code, unused_imports)]
pub mod granite_107m_onnx;
#[cfg(feature = "burn-embedder")]
#[path = "../generated/granite_278m_onnx.rs"]
#[allow(clippy::all, dead_code, unused_imports)]
pub mod granite_278m_onnx;
#[cfg(feature = "burn-embedder")]
pub mod burn_granite_embedder;
#[cfg(feature = "burn-embedder")]
pub use burn_granite_embedder::{BurnGranite107m, BurnGranite278m};
/// cross-encoder/ms-marco-MiniLM-L-6-v2 généré par burn-onnx depuis l'ONNX du
/// modèle — code machine, non édité. Voir `generated/README.md`.
#[cfg(feature = "burn-embedder")]
#[path = "../generated/msmarco_minilm_onnx.rs"]
#[allow(clippy::all, dead_code, unused_imports)]
pub mod msmarco_minilm_onnx;
#[cfg(feature = "burn-embedder")]
pub mod burn_reranker;
#[cfg(feature = "burn-embedder")]
pub use burn_reranker::BurnMiniLmReranker;
/// cross-encoder/mmarco-mMiniLMv2-L12-H384-v1 (XLM-RoBERTa, multilingue) généré par
/// burn-onnx depuis l'ONNX du modèle — code machine, non édité. Voir `generated/README.md`.
#[cfg(feature = "burn-embedder")]
#[path = "../generated/mmarco_mminilm_onnx.rs"]
#[allow(clippy::all, dead_code, unused_imports)]
pub mod mmarco_mminilm_onnx;
/// BAAI/bge-reranker-v2-m3 (XLM-RoBERTa, multilingue) généré par burn-onnx depuis
/// l'ONNX d'onnx-community — code machine, non édité. Voir `generated/README.md`.
#[cfg(feature = "burn-embedder")]
#[path = "../generated/bge_reranker_v2_m3_onnx.rs"]
#[allow(clippy::all, dead_code, unused_imports)]
pub mod bge_reranker_v2_m3_onnx;
#[cfg(feature = "burn-embedder")]
pub mod burn_xlmr_reranker;
#[cfg(feature = "burn-embedder")]
pub use burn_xlmr_reranker::{BurnBgeRerankerV2M3, BurnMMiniLmReranker};
/// PP-OCRv6_tiny_det (DBNet, PPLCNetV4 + RepLKFPN) généré par burn-onnx depuis
/// l'ONNX officiel de PaddlePaddle — code machine, non édité. Voir `generated/README.md`.
#[cfg(feature = "burn-ocr")]
#[path = "../generated/ppocrv6_tiny_det_onnx.rs"]
#[allow(clippy::all, dead_code, unused_imports)]
pub mod ppocrv6_tiny_det_onnx;
/// PP-OCRv6_tiny_rec (PPLCNetV4 + tête CTC, 6904 caractères) généré par burn-onnx
/// depuis l'ONNX officiel de PaddlePaddle — code machine, non édité. Voir `generated/README.md`.
#[cfg(feature = "burn-ocr")]
#[path = "../generated/ppocrv6_tiny_rec_onnx.rs"]
#[allow(clippy::all, dead_code, unused_imports)]
pub mod ppocrv6_tiny_rec_onnx;
#[cfg(feature = "burn-ocr")]
pub mod burn_ppocr;
/// Le code comme graphe : `File` / `Scope` / `Library` via `codeparsers`.
#[cfg(feature = "code")]
pub mod code;
#[cfg(all(test, feature = "code"))]
mod empreinte_de_l_analyse;
#[cfg(all(test, feature = "code"))]
mod source_docs;
/// Les gabarits (graphes, backends, composants, nœuds scriptés) indexés comme du code.
#[cfg(feature = "code")]
pub mod code_gabarits;
/// La migration 1b : une base de code de la forme d'avant vers la forme à versions.
#[cfg(feature = "code")]
pub mod migration_des_versions;
/// Les tests par requêtes (`workspace.queries_via`) : le relevé d'un lot.
#[cfg(feature = "code")]
pub mod queries_via;
/// `read` et `grep` sur une `FileSource`, annotés par le graphe.
#[cfg(feature = "code")]
pub mod code_tools;
/// The git repositories under a folder, and the refusal of an index over several (5 December 2026).
#[cfg(feature = "code")]
pub mod repos_under;
/// `glob` with a glob's sense, paged, its counts first (2 December 2026).
#[cfg(feature = "code")]
pub mod glob_listing;
/// Search named files with BM25 and a sparse signal under a deadline.
#[cfg(feature = "code")]
pub mod search_in_files;
#[cfg(feature = "code")]
pub mod symbol_navigation;
/// Le code sur la synchronisation déclarée : une édition, une source entière.
#[cfg(feature = "code")]
pub mod code_sync;
/// Les couches d'histoire (2a′-3, lot 3) : une génération par commit d'une branche, lue dans les objets git.
#[cfg(feature = "code")]
pub mod history_layers;
#[cfg(feature = "burn-ocr")]
pub use burn_ppocr::BurnPpOcr;
pub mod catalog;
/// Les fils de fond d'un catalogue, un seul registre d'arrêt.
pub mod catalog_threads;
/// La vue de lecture : ce qu'une lecture d'outil demande au catalogue, sans son mutex.
pub mod read_view;
/// Un instantané par appel d'outil, sur un pool de connexions de lecture (L6).
pub mod read_pool;
/// Le plein texte d'un lot, en tampon jusqu'au COMMIT (L3).
pub mod fts_tampon;
pub mod cypher_blob_store;
pub mod buffered_blob_store;
#[cfg(feature = "rag3db-native")]
pub mod rag3db_connection;
/// La marque de l'écrivain d'une base (`<base>.ecrivain`).
#[cfg(feature = "rag3db-native")]
pub mod marque_d_ecrivain;
pub mod build_check;
pub mod rag3db_search_backend;

/// Par où un lecteur atteint la base : lui-même, ou par le relais.
///
/// Le choix n'existe que là où les deux existent — le cœur embarqué et le
/// démon. Sous une seule des deux features, il n'y a pas de choix à faire, donc
/// pas de module à offrir.
#[cfg(all(feature = "rag3db-native", feature = "daemon"))]
pub mod acces;
#[cfg(feature = "postgres")]
pub mod postgres_connection;
#[cfg(feature = "postgres")]
pub mod postgres_blob_store;
#[cfg(feature = "postgres")]
pub mod postgres_search_backend;
pub mod chunker;
pub mod tokens;
pub mod config;
pub mod connection;
pub mod generations;
pub mod dialect;
pub mod embedder;
/// The memory of a batch, bounded before the call (20 November 2026).
pub mod lot_memory;
/// The embedder checks itself at start against a reference (20 November 2026).
pub mod embedder_check;
/// The vector of a text, shared by its chunks (21 November 2026, lot L1).
pub mod shared_text;
#[cfg(feature = "daemon")]
pub mod http_embedder;
pub mod chat;
// Fournisseur LLM distant (endpoint compatible OpenAI) et l'authentification
// Google qui va avec. Le trait `Llm` de `llm.rs` existe sans cette feature.
#[cfg(feature = "openai-llm")]
pub mod gcp_auth;
#[cfg(feature = "openai-llm")]
pub mod openai_llm;
// L'API Messages d'Anthropic, derrière le même trait `Llm`.
#[cfg(feature = "anthropic-llm")]
pub mod anthropic_llm;
pub mod events;
pub mod filter;
pub mod exclusion;
pub mod generated;
pub mod workspace_path;
/// A listing like `ls`: its summary, its depth, its page (`list_files` and the teammate's fallback).
pub mod listing;
pub mod workspace_snapshot;
/// Infrastructure read, planned and applied by declared nodes (systemd units first).
pub mod infra;
pub mod change_checks;
pub mod fts_handle;
pub mod fts_maintenance;
pub mod fts_directory;
pub mod disponibilite;
pub mod hash;
pub mod host_log;
pub mod node_id_cache;
pub mod derived_kb;
pub mod ocr;
pub mod manifestes;
pub mod origin;
pub mod plan;
#[cfg(all(test, feature = "rag3db-native"))]
mod plan_declare_tests;
pub mod records;
pub mod relation_directions;
pub mod dataflow;
#[cfg(feature = "documents")]
pub mod documents;
/// The bounded views of a document, for an agent (1 December 2026).
#[cfg(all(feature = "documents", feature = "code"))]
pub mod document_views;
/// A spreadsheet to write, in the intermediate format (1 December 2026).
/// Exact money: integer minor units of an ISO 4217 currency, never a float (2 December 2026).
pub mod money;
#[cfg(feature = "documents")]
pub mod spreadsheet;
/// How a cell's value reads as a type, for the typed filters of the document views (1 December 2026).
#[cfg(all(feature = "documents", feature = "code"))]
pub mod readers;
#[cfg(feature = "pdf")]
pub mod pdf;
pub mod refs;
#[cfg(feature = "daemon")]
pub mod atelier;
pub mod backend_tools;
pub mod declare;
/// Le lecteur des déclarations : le disque, ou un recouvrement en mémoire (valider sans écrire).
pub mod lecteur;
/// Les propositions de déclarations : validées sans écrire, gardées, appliquées ou rejetées.
pub mod propositions;
/// Les composants d'interface déclarés comme des nœuds (`components/`), et
/// leurs bibliothèques rangées par contenu (`libs.json`, `.libs/`).
pub mod components;
pub mod routes;
#[cfg(feature = "daemon")]
pub mod serve;
/// L'hôte du démon de la forme C : plusieurs backends, des sessions, des
/// clients minces sur la boucle locale.
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
pub mod daemon_host;
pub mod opening_clock;
/// The `PATH` of the user's login shell, for the host's commands (23 Nov 2026).
pub mod login_path;
/// L'IDE servi par l'hôte : la page, l'entrée par jeton, `/ide/call` et le
/// flux du bus (`/ide/flux`).
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
pub mod ide;
/// **The public entry of the host** (2 December 2026): `/public/…` for the visitors of a public site, without the
/// local token, under its declared table and its bounds.
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
pub mod public_entry;
/// Read by the browser witnesses' wait, under `daemon_host` (its features).
#[cfg(all(test, feature = "daemon", feature = "rag3db-native"))]
pub(crate) mod host_stacks;
/// Le client mince de cet hôte : un serveur MCP qui ne possède rien.
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
pub mod daemon_client;
// La commande mince des hooks de Claude Code : lit l'événement, parle à
// l'hôte, se tait sans lui (docs/07-novembre-2026-hooks-claude-code/01).
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
pub mod claude_code_hook;
// L'adaptateur de la transcription `.jsonl` de Claude Code : petit, tolérant.
pub mod claude_code_transcript;
// La requête du rappel des hooks, tirée du prompt sans modèle (3 ter).
pub mod rappel_du_prompt;
// Le pont navigateur : l'hôte Rust de l'extension Chrome (fork de jackwener/browsermcp, 15 nov. 2026).
pub mod pont_navigateur;
// La boîte de l'hôte vue d'un agent : `mail send|reply|pending|seen` et la
// lecture du hook (docs/07-novembre-2026-hooks-claude-code/07).
#[cfg(feature = "daemon")]
pub mod mail;
// Les fils Codex : découverte en lecture seule, nom → UUID, livraison par
// `codex queue` (même page).
#[cfg(feature = "daemon")]
pub mod codex_threads;
// Le canal : un serveur MCP en stdio que Claude Code charge comme canal, pour
// pousser la boîte dans une session occupée ou à l'arrêt (page 07 § 4).
#[cfg(feature = "daemon")]
pub mod canal;
/// `code-tree` : un arbre de code indexé par instantané, qui suit ses éditions.
pub mod code_tree;
/// Son cycle de vie (marche 4) : `daemon.json`, le jeton local, et le
/// lancement par le premier client.
#[cfg(feature = "daemon")]
pub mod daemon_lifecycle;
pub mod schema;
pub mod script;
/// **Le régime de travail** : un nom pour la composition « carte, rythme,
/// rafale » qui décide si le poste reste utilisable pendant qu'on travaille.
/// **Exécuter une commande sans donner la machine** : la porte, les faits, le
/// verdict et ce que la session a acquis. Voir
/// `docs/30-aout-2026-04h00/03-donner-des-commandes-a-un-agent.md`.
pub mod commande;
pub mod regime;
pub use regime::Regime;
pub mod postures;
pub mod meter;
pub mod usage_ledger;
pub use meter::{Consumption, Meter, Unit};
pub mod session;
pub use session::{Absorb, Compaction, Session, SessionTools};
pub mod scope;
/// Où vivent les vecteurs d'un modèle — un index en porte plusieurs (7 septembre 2026).
pub mod embedding_storage;
/// Par quel modèle on commence — l'heuristique du premier index (7 septembre 2026).
pub mod embedding_choice;
/// La rafale se règle en durée, pas en caractères — pour une carte que l'affichage partage (3 octobre 2026).
pub mod burst;
/// Dire ce que ça va coûter avant d'indexer : comptes, modèle, durée,
/// confirmation. Une lecture, générique — voir l'en-tête du module.
pub mod estimate;
/// Les chronomètres cumulés de l'ingestion (`RAG3WEAVER_INGEST_PROFILE`).
pub mod ingest_profile;
/// Un modèle, en service ou en local : la déclaration commune à toute
/// capacité, et sa résolution en un client.
pub mod model_source;
/// La décision : un texte, des options, une probabilité par option —
/// premier client neuf de `model_source`.
pub mod decider;
/// **Le catalogue de gabarits** : ce qu'on pose au lieu de l'écrire — des
/// entités, des graphes, des composants, et des motifs qui s'appliquent aux
/// trois. Voir `docs/vision_roadmap_09_2026/08-des-catalogues-de-gabarits.md`.
pub mod template;
pub mod work_domain;
/// **A repository's open tickets, for the board** (29 November 2026), read by the table `check_tickets.py` checks.
pub mod tickets;
/// **The themes derived from « ruche »** by the same deviations (30 November 2026).
pub mod theme_derivation;
pub mod tools;
pub mod reranker;
pub use reranker::{CallbackReranker, MockReranker, Reranker};
pub mod llm;
pub use llm::{
    emit, first_stop, holdback,
    CallbackLlm, ChannelSink, CountingSink, Finish, Flow, GenOptions, Llm, LlmError, LlmOutput,
    MockLlm, StringSink, TokenSink, Turn, Usage,
};
/// La boucle d'agent : générer, exécuter les outils, réinjecter, recommencer.
pub mod agent;
/// Les ports de la boucle d'agent : un sous-graphe sur n'importe lequel.
pub mod agent_ports;
/// L'annuaire de la session : à qui un agent peut écrire (`send`).
pub mod directory;
/// La montre de fichiers : l'index suit les éditions faites ailleurs.
pub mod watch;
pub use agent::{
    Agent, AgentLimits, AgentRun, CallbackToolBox, GraphToolBox, StopReason, ToolBox,
};
/// **Des processus qui tiennent une ressource rare, et la servent** : un modèle
/// chargé une fois (`daemon::embeddings`), et la base qu'un seul processus peut
/// ouvrir (`daemon::db`, alias rag3daemon). Leurs clients se font passer pour un
/// [`Embedder`] et une [`connection::DbConnection`] ordinaires.
#[cfg(feature = "daemon")]
pub mod daemon;
#[cfg(feature = "daemon")]
pub use daemon::{DaemonConnection, DaemonEmbedder, DbDaemon, EmbedDaemon};
/// **Démarrer un serveur, et savoir s'il est déjà là.** Le démon d'embedding,
/// le terminal à plusieurs, et le backend que la boucle étrange devra faire
/// tourner passent tous par là.
pub mod serveur;
pub use serveur::{Attache, Etat, Fin, Serveur, ServeurError, Sonde};
pub mod search;
pub mod search_backend;
/// Jaro et Jaro-Winkler : ordonner un sommet rapporté large par un index.
pub mod jaro;
pub mod search_strategy;
pub mod sparse_index;
pub mod uuid;
pub mod validator;

pub use chunker::{Chunk, Chunker, ChunkerConfig};
pub use config::{CatalogConfig, EntityConfig, SimpleFieldDef};
pub use connection::{CallbackConnection, DbConnection, SyncDbConnection};
pub use embedder::{AbsentEmbedder, AVERTISSEMENT_EMBARQUEUR_ABSENT, CallbackDualEmbedder, CallbackEmbedder, CallbackSparseEmbedder, DualEmbedFn, DualEmbedder, EmbedError, EmbedFn, Embedder, SparseEmbedder};
pub use events::{topic, CatalogEvent, Event, EventBus};
pub use filter::{FilterBuilder, FilterCondition, FilterOp, FilterParser, FilterValue, ParsedFilter};
pub use hash::content_hash;
pub use node_id_cache::{InternalNodeId, NodeIdCache};
pub use records::{EntityRecord, RelationRecord, UpdateRecord, DeleteRecord, PendingWork, RefOrUuid, FlushResult, DrainStats};
pub use refs::{EntityRef, EntityRefResolver, RefError, RelResolved, RelationRef, RelationRefResolver};
pub use schema::{generate_full_schema, FullSchema};
pub use sparse_index::{SparseSpan, SparseVector};
pub use uuid::{chunk_uuid, hashsafe_uuid};
pub use catalog::{Catalog, CatalogError, ReindexStats};
pub use records::{DeleteResult, UpdateResult, UpdateStatus};
pub use search::{
    AttributedChunk, BM25HitDiagnostic, BM25Mode, BoostType, ChunkInfo, ChunkOverlapDiag,
    Consistency, ExploreGraph, FusionConfig, FusionStrategy,
    GraphEdge, GraphNode, NormalizeMode, ResultMode, SearchDiagnostics, SearchMeta,
    SearchOptions, SearchResponse, SearchResult, SearchSignals, SignalConfig, SignalRole,
};
pub use search_strategy::{
    UnifiedResult, ChildSummary, SearchStrategy,
    ExpansionRule, ExpansionDirection,
};
pub use validator::{validate_schema, KBFieldRef};
#[cfg(feature = "rag3db-native")]
pub use rag3db_connection::{FailedCheckpointHook, Rag3dbConnection};

/// JSON Schema storage mapping and typed filter descriptors.
pub mod json_schema;

pub mod harness;
pub mod backend;
/// Declared schedules: graphs a backend plays on a timetable.
pub mod schedules;
pub mod bounded_results;
/// An agent's too-large tool outputs, kept on disk under a handle read by `read_result`.
pub mod tool_outputs;
pub mod entity_evolution;
pub mod storage_inspection;
/// La surface de code du backend déclaratif : la clé `workspace` (source de
/// fichiers, racine, porte de commandes) — et sa politique par outil.
pub mod backend_code;
/// Le filet des gabarits livrés : chacun doit se charger, sinon la lib rougit.
mod gabarits;
/// **Le serveur MCP** : les outils que le manifeste déclare, exposés à un
/// client MCP sur stdio. Le protocole seulement — l'hôte est un `Backend`.
pub mod mcp;
/// **The host's MCP client** (5 December 2026): the MCP servers a person declares, their tools offered to a task as a
/// set it loads.
pub mod mcp_client;
/// **The tool sets a task loads** (5 December 2026): a set's tools are not in the starting catalogue.
pub mod tool_sets;
/// **Secrets by their handle**, `secret://…` (5 December 2026): the host's store, outside any repository.
pub mod secret_handles;
/// **MCP over streamable HTTP, and its OAuth connection** (5 December 2026).
#[cfg(feature = "daemon")]
pub mod mcp_http;
mod backend_nodes;

/// **Rien à installer sur le poste pour le TLS** (14 novembre 2026 : openssl 4.1.0 posé par une
/// mise à jour du système à 13 h 51, que `openssl-sys` 0.9.111 refusait — tout target neuf
/// cassait). Le TLS passe par rustls, compilé dans le binaire : aucune dépendance, même de
/// témoin ou optionnelle, ne tire `native-tls` ni `openssl-sys`.
#[cfg(test)]
mod tests_hygiene;
#[cfg(test)]
mod le_tls_ne_tire_pas_openssl {
    #[test]
    fn the_lockfile_pulls_neither_openssl_nor_native_tls() {
        let lock = include_str!("../Cargo.lock");
        for paquet in ["openssl-sys", "openssl", "native-tls"] {
            assert!(
                !lock.contains(&format!("name = \"{paquet}\"\n")),
                "Cargo.lock tire {paquet} : une dépendance garde sa TLS par défaut (cargo tree -i {paquet} --all-features)"
            );
        }
    }
}

/// The witness of the lot judge's graph (24 November 2026).
#[cfg(test)]
mod lot_judge_tests;
#[cfg(test)]
mod lot_judge_rules_tests;

#[cfg(feature = "daemon")]
pub mod accounts;
