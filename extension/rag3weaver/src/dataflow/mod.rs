//! Dataflow graph framework.
//!
//! Replaces the round-based `SearchQueue` with a typed DAG of nodes.
//! Each node has typed input/output ports, and data flows through edges.
//!
//! ## Observability (Phase 2)
//!
//! - [`observe`] — Tap per-edge for debug (zero cost when inactive)
//! - [`report`] — Serializable [`ExecutionReport`] built from events
//! - [`record`] — Persist reports to rag3db or JSONL

pub mod checkpoint;
pub mod field_weight;
pub mod checkpoint_store;
pub mod background;
pub mod spawn_nodes;
/// One turn of an agent, the same node whatever the agent (30 November 2026, L1).
pub mod agent_turn_node;
/// The first layer of an agent's report, written by the host (30 November 2026, L2).
pub mod turn_trace_node;
pub mod guard_nodes;
pub mod step_conditions;
pub mod call_tool_node;
pub mod quote_nodes;
// A value set in one place: no input, one typed output (28 November 2026).
pub mod value_node;
pub mod graph;
pub mod node;
pub mod observe;
pub(crate) mod kinds;
pub(crate) mod stream;
pub(crate) mod concurrent;
pub use concurrent::CancelHandle;
pub use runs_in_flight::{RunsInFlight, RUNS_IN_FLIGHT_SERVICE};
#[cfg(test)]
mod flux_tests;
#[cfg(test)]
mod top_k_before_render_tests;
#[cfg(test)]
mod jetons_tests;
#[cfg(test)]
mod annulation_tests;
#[cfg(test)]
mod param_forms_tests;
#[cfg(test)]
mod param_editable_tests;
#[cfg(test)]
mod param_without_default_tests;
// Its witness reads CallersHopNode, a node of the feature `code`.
#[cfg(all(test, feature = "code"))]
mod port_types_tests;
#[cfg(all(test, feature = "rag3db-native", feature = "code"))]
mod copie_liens_tests;
#[cfg(all(test, feature = "rag3db-native", feature = "code"))]
mod chemin_d_ecriture_tests;
#[cfg(test)]
mod lecture_sans_mutex_tests;
pub mod port;
pub mod resultat;
pub mod record;
pub mod record_nodes;
pub mod ingest_node;
pub mod would_node;
pub mod declare_nodes;
pub mod derive_nodes;
pub mod report;
pub mod runtime;
pub mod graph_node;
pub mod graph_tool;
/// Lets an application through only on a person's yes to exactly this plan, read again, once.
pub mod accord_gate_node;
/// The plan between declared and read items, by identity, with its fingerprint.
pub mod diff_node;
/// A connector's declared authentication: handles resolved by the host, never values.
pub mod auth_node;
/// One declared HTTPS call: the generic brick of the connectors (`templates/connectors/`).
pub mod http_request_node;
/// Le graphe de clic d'un composant déclaré (marche 3, niveau 2).
pub mod clic;
/// Le graphe de clic transpilé en TSX, puis compilé (marche 3, niveau 2, lot 2).
pub mod clic_tsx;
pub mod mermaid;
// The editor's edits applied to a `.mmd` line by line (28 November 2026).
pub mod mermaid_edit;
pub mod node_factories;
pub mod node_registry;
pub mod search_nodes;
#[cfg(feature = "code")]
pub mod template_nodes;
/// **Lancer une commande, et attendre qu'un journal dise quelque chose.**
#[cfg(all(feature = "documents", feature = "code"))]
pub mod document_nodes;
pub mod table_node;
pub mod ask_node;
pub mod listen_node;
pub mod wiring;
#[cfg(feature = "code")]
pub mod run_nodes;
#[cfg(feature = "code")]
pub mod served_address;
/// L'atelier : attacher un worktree déjà sur le disque, par l'hôte (page 03 du 7 novembre, lot 0).
#[cfg(feature = "code")]
pub mod worktree_nodes;
/// L'atelier lit et écrit, par l'hôte (Lucie, 8 novembre 2026 au soir).
#[cfg(feature = "code")]
pub mod fichier_nodes;
#[cfg(feature = "code")]
pub mod invocation_nodes;
/// **La carte du graphe**, en Mermaid, pour qu'un agent cesse d'inventer des relations.
pub mod schema_nodes;
pub mod filter_results_node;
pub mod generic_search_nodes;
pub mod highlight_nodes;
pub mod reactor;
pub mod runs_in_flight;
pub mod render_nodes;
pub mod trace_nodes;
pub mod migration_nodes;
pub mod llm_nodes;
pub mod decide_nodes;
pub mod split_sections;
pub mod token_nodes;
/// Le drapeau d'arrêt servi aux réactions (`Arc<AtomicBool>`), levé par
/// `Backend::stop_reactions` : une réaction longue s'arrête entre deux unités.
pub const REACTION_STOP_SERVICE: &str = "reaction_stop";
#[cfg(feature = "code")]
pub mod reindex_nodes;
pub mod ocr_nodes;
#[cfg(feature = "code")]
pub mod code_nodes;
#[cfg(feature = "code")]
pub mod symbol_navigation_node;
#[cfg(feature = "code")]
pub mod index_nodes;
pub mod catalog_read;
pub(crate) mod rt;
pub mod react_nodes;
pub mod ref_nodes;
pub mod scripted_node;
pub mod usage_nodes;
// Un saut d'appel autour des premiers rangs de la recherche (lot call-hop, 23 novembre 2026).
pub mod callers_hop_node;
pub mod lock_order;
pub mod neighborhood_nodes;
pub mod graph_walk;
pub mod links_nodes;
/// **Le balayage des fichiers** : la recherche quand l'index ne sait pas (encore).
#[cfg(feature = "code")]
pub mod scan_nodes;
#[cfg(feature = "code")]
pub use scan_nodes::ScanFilesNode;
pub mod migrations;
pub mod services;

pub use graph::{DataflowGraph, Edge};
pub use node::{CancelCause, CancelToken, Cancelled, EmitSink, Node, NodeContext, NodeLogEntry, NodeLogLevel, Stopped};
pub use observe::{TapEvent, TapSpec};
pub use port::{merge_port_values, BatchPayload, PortDef, PortType, PortValue, QueryPayload};
pub use resultat::{source_info, ChildSummary, SignalScore, UnifiedResult};
pub use field_weight::FieldWeightNode;
pub use filter_results_node::FilterResultsNode;
pub use record::{DataflowRecorder, RecordRetention, RecordSink};
pub use report::{ExecutionReport, ExecutionStatus, NodeReport, EdgeReport, NodeStatus};
pub use runtime::{DataflowEvent, DataflowOutput, DataflowRuntime, NodeEventFilter};
pub use search_nodes::{
    ComposeNode, FetchRelatedNode, KBQuerySourceNode,
};
pub use generic_search_nodes::{
    adaptive_search_decision, SearchMode, SearchSourceNode, VectorSearchNode, BM25SearchNode,
    SparseSearchNode, FuseResultsNode, RerankNode, ResolveParentNode, PaginateNode,
};
pub use services::{ConnService, ServiceRegistry};
pub use node_registry::{Choices, NodeSchema, NodeFactory, NodeRegistry, ConfigParam, ConfigParamType};
pub use reactor::{as_message, doorbell_cursor, ReactPolicy, Reactor, ReactorHandle};
pub use render_nodes::{render_results_markdown, RenderResultsNode, RenderResultsNodeFactory};
pub use trace_nodes::{
    drain_events, horodatage, message_config, record_runs_and_messages, register_trace_schema, run_config, trace_config,
    trace_record, EventSourceNode, EventSourceNodeFactory, SendMessageNode, SendMessageNodeFactory, TraceSinkNode,
    TraceSinkNodeFactory, CHILD_OF, DEFAULT_CURSOR, DEFAULT_TOPICS, EVENTS_SERVICE, MESSAGE_ENTITY, RUN_ENTITY, SENT_BY,
    SENT_TO, TRACE_ENTITY, TRACE_GRAPH_MERMAID,
};
pub use graph_node::{GraphNode, GraphNodeFactory};
pub use graph_tool::{
    build_definition, builtin_graph_tools, check_choices, execute_definition, execute_definition_as, param_type_name, resolve_params,
    run_definition_as_tool_content, substitute_definition, template_vars, validate_node_types,
    GraphTool, GraphToolError, GraphToolRegistry, NodeTypePolicy, SEARCH_BASE_MERMAID,
    SEARCH_TOOL_MERMAID, SEARCH_TOOL_NODE_TYPE,
};
pub use migration_nodes::{CypherNode, CypherNodeFactory, ValidateNode, ValidateNodeFactory, Assertion};
pub use migrations::{MigrationRunner, MigrationFile, MigrationStatus, MigrationState, MigrationResult, MigrationError};
pub use mermaid::{parse_mermaid, parse_mermaid_template, to_mermaid, MermaidError};
pub use node_factories::register_builtins;
pub use ocr_nodes::{OcrNode, OcrNodeFactory, OCR_SERVICE};
#[cfg(feature = "code")]
pub use code_nodes::{
    CodeIngestNode, CodeIngestNodeFactory, EditFileNode, EditFileNodeFactory, GrepNode, GrepNodeFactory,
    ChunkTextNode, ChunkTextNodeFactory, SparseRankNode, SparseRankNodeFactory, GlobNode, GlobNodeFactory, ListFilesNode, ListFilesNodeFactory, ParseCodeNode, ParseCodeNodeFactory, ReadFileNode, ReadFileNodeFactory,
};
#[cfg(feature = "code")]
pub use index_nodes::{EstimateNode, EstimateNodeFactory, IndexNode, IndexNodeFactory};
pub use llm_nodes::{LlmNode, LlmNodeFactory, LLM_SERVICE, NODE_REGISTRY_SERVICE};
pub use decide_nodes::{DecideNode, DecideNodeFactory, RouteNode, RouteNodeFactory};
pub use split_sections::{split_sections, Section, SplitSectionsNode, SplitSectionsNodeFactory};
pub use checkpoint::{
    CheckpointPortValue, port_value_to_checkpoint, port_value_from_checkpoint,
    GraphDefinition, NodeDef, EdgeDef,
    CheckpointStore, ExecutionCheckpoint, CheckpointExecutionStatus,
    NodeCheckpoint, NodeCheckpointStatus, timestamp_ms,
};
pub use checkpoint_store::CypherCheckpointStore;
pub use record_nodes::{
    InsertRecordNode, LinkRecordNode,
    ChunkRecordNode, EmbedNode, FlushNode,
    SparseCommitNode, DeleteRecordNode, UpdateRecordNode, RechunkDeleteNode, MarquerDecoupeNode,
};

pub mod composable_results;
/// Le PlanNode : un Plan déclaré, lu par la vue (19 octobre 2026).
pub mod plan_node;
pub mod foreach_node;
/// **A cited graph played again while it says so, within a bound** (G1 of the teammate's loop as a graph).
pub mod repeat_node;
/// Transport-independent search verbs compiled into the ordinary dataflow DAG.
pub mod search_chain;

pub mod rhai_node;
pub mod collect_node;
pub mod validation_nodes;
