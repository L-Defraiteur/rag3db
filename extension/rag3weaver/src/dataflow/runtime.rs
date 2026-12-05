//! Dataflow runtime: executes a DataflowGraph.
//!
//! Processes nodes in topological order. Emits [`DataflowEvent`]s via async_broadcast.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

use async_broadcast::{InactiveReceiver, Sender};
use serde::Serialize;


use super::checkpoint::{
    CheckpointStore, ExecutionCheckpoint, CheckpointExecutionStatus,
    NodeCheckpoint, NodeCheckpointStatus,
    port_value_to_checkpoint, port_value_from_checkpoint, timestamp_ms,
};
use super::graph::DataflowGraph;
use super::node::{Node, NodeContext, NodeLogLevel};
use super::observe::{TapRegistry, TapSpec, TapEvent};
use super::port::{merge_port_values, PortType, PortValue};
use super::report::ExecutionReport;
use super::services::ServiceRegistry;

// ─── PortSnapshot ────────────────────────────────────────────────────────────

/// Snapshot of a port's data at a point in time.
///
/// Captures the port type, item count, and optional JSON serialization
/// (reusing the checkpoint serialization infrastructure).
#[derive(Debug, Clone, Serialize)]
pub struct PortSnapshot {
    pub name: String,
    pub port_type: PortType,
    pub count: Option<usize>,
    pub data_json: Option<String>,
}

impl PortSnapshot {
    /// Build a snapshot from a port name and value, using checkpoint serialization.
    ///
    /// **Un lot ne se sérialise pas.** L'instantané d'un `BatchPayload` porte
    /// son type et son compte, pas son JSON : personne ne le lit sur le chemin
    /// vivant (seul le résumé d'une requête regarde `data_json`), et le
    /// produire coûtait deux sérialisations par lot — en sortie, puis en
    /// entrée du nœud suivant. Sur le cœur C++ de rag3db (6 septembre 2026),
    /// c'était 5,8 s d'un drain de 225 000 liens, hors de tout nœud.
    pub(crate) fn from_port(name: &str, value: &PortValue) -> Self {
        if let Some(payload) = value.downcast::<super::port::BatchPayload>() {
            return PortSnapshot {
                name: name.to_string(),
                port_type: payload.batch_type,
                count: Some(payload.count()),
                data_json: None,
            };
        }
        match port_value_to_checkpoint(value) {
            Ok(cpv) => PortSnapshot {
                name: name.to_string(),
                port_type: cpv.port_type,
                count: cpv.record_count,
                data_json: cpv.data_json,
            },
            Err(_) => PortSnapshot {
                name: name.to_string(),
                port_type: PortType::Any,
                count: None,
                data_json: None,
            },
        }
    }
}

// ─── DataflowEvent ───────────────────────────────────────────────────────────

/// Events emitted during graph execution.
#[derive(Debug, Clone, Serialize)]
pub enum DataflowEvent {
    /// A node is about to execute.
    NodeStarted {
        node: String,
        node_type: String,
        inputs: Vec<PortSnapshot>,
    },
    /// A node completed successfully.
    NodeCompleted {
        node: String,
        duration_ms: u64,
        outputs: Vec<PortSnapshot>,
        metrics: HashMap<String, serde_json::Value>,
    },
    /// A structured log message emitted by a node during execution.
    NodeLog {
        node: String,
        node_type: String,
        level: NodeLogLevel,
        text: String,
    },
    /// A node failed.
    NodeFailed { node: String, error: String },
    /// **Un nœud sauté** : une entrée requise n'a rien reçu, ses producteurs
    /// ayant fini (ou été sautés) sans l'émettre — une branche non prise. Le
    /// run continue ; la raison nomme l'entrée et ses producteurs.
    NodeSkipped {
        node: String,
        node_type: String,
        reason: String,
    },
    /// Checkpoint resume: a node was skipped (already completed in a prior run).
    CheckpointResumed {
        node: String,
        output_ports: Vec<String>,
    },
    /// All processing completed.
    Completed {
        total_nodes: usize,
        duration_ms: u64,
    },
    /// Processing failed.
    Failed { error: String },
    /// **Un nœud arrêté** par l'annulation du run (un autre a échoué,
    /// l'hôte a arrêté, un interblocage) : pas sa faute. Exécuteur concurrent.
    NodeCancelled {
        node: String,
        node_type: String,
        cause: String,
    },
}

// ─── DataflowOutput ──────────────────────────────────────────────────────────

/// Final outputs of graph execution: all port values keyed by (node, port).
#[derive(Debug)]
pub struct DataflowOutput {
    data: HashMap<String, HashMap<String, PortValue>>,
    /// Les nœuds sautés (branche non prise), avec leur raison : ce qui
    /// distingue un résultat absent PARCE QUE sa branche n'a pas été prise
    /// d'un nœud qui a oublié de le poser (`GraphToolError::NotTaken` contre
    /// `NoResult`), sans payer le rapport et ses instantanés.
    skipped: HashMap<String, String>,
    /// Le run a été arrêté avant sa fin (par l'hôte) : la sortie est ce qui
    /// était fait.
    stopped: Option<super::node::CancelCause>,
    /// Combien d'éléments chaque sortie en flux sans arête a jetés (un
    /// sous-graphe : ce qui compte pour sa sortie libre non branchée).
    dropped: HashMap<(String, String), usize>,
    /// Combien d'éléments chaque sortie a envoyés sur ses canaux (un
    /// sous-graphe délégué : ce que ses nœuds ont posé sur les arêtes du parent).
    sent: HashMap<(String, String), usize>,
    /// How long each node took, in milliseconds, by name (23 November 2026).
    timings: std::collections::BTreeMap<String, u64>,
}

impl DataflowOutput {
    pub(super) fn new(
        data: HashMap<String, HashMap<String, PortValue>>,
        skipped: HashMap<String, String>,
        stopped: Option<super::node::CancelCause>,
        dropped: HashMap<(String, String), usize>,
    ) -> Self {
        Self { data, skipped, stopped, dropped, sent: HashMap::new(), timings: Default::default() }
    }

    pub(super) fn with_sent(mut self, sent: HashMap<(String, String), usize>) -> Self {
        self.sent = sent;
        self
    }

    pub(super) fn with_timings(mut self, timings: std::collections::BTreeMap<String, u64>) -> Self {
        self.timings = timings;
        self
    }

    /// Combien d'éléments la sortie `node.port` a envoyés sur ses canaux.
    pub(crate) fn sent(&self, node: &str, port: &str) -> usize {
        self.sent.get(&(node.to_string(), port.to_string())).copied().unwrap_or(0)
    }

    /// Combien d'éléments la sortie en flux `node.port`, sans arête, a jetés.
    pub(crate) fn dropped(&self, node: &str, port: &str) -> usize {
        self.dropped.get(&(node.to_string(), port.to_string())).copied().unwrap_or(0)
    }

    /// Pourquoi le run s'est arrêté avant sa fin, s'il l'a été (l'hôte a
    /// déclenché sa poignée d'arrêt).
    pub fn stopped(&self) -> Option<&super::node::CancelCause> {
        self.stopped.as_ref()
    }

    /// How long each node took, in milliseconds, by name (a node run several times: the sum).
    pub fn timings(&self) -> &std::collections::BTreeMap<String, u64> {
        &self.timings
    }

    /// Get a specific output value.
    pub fn get(&self, node: &str, port: &str) -> Option<&PortValue> {
        self.data.get(node).and_then(|ports| ports.get(port))
    }

    /// Create an empty output (for tests).
    pub fn empty() -> Self {
        Self {
            data: HashMap::new(),
            skipped: HashMap::new(),
            stopped: None,
            dropped: HashMap::new(),
            sent: HashMap::new(),
            timings: Default::default(),
        }
    }

    /// Les ports posés, (nœud, port), dans l'ordre : la sortie entière d'un
    /// run se compare par eux (témoin de parité des flux non branchés), et le
    /// rendu par défaut d'un run lancé en fond les parcourt.
    pub(crate) fn port_keys(&self) -> std::collections::BTreeSet<(String, String)> {
        self.data.iter().flat_map(|(n, ps)| ps.keys().map(move |p| (n.clone(), p.clone()))).collect()
    }

    #[cfg(test)]
    pub(super) fn ports(&self) -> std::collections::BTreeSet<(String, String)> {
        self.port_keys()
    }

    /// La raison du saut de ce nœud, s'il a été sauté (branche non prise).
    pub fn skip_reason(&self, node: &str) -> Option<&str> {
        self.skipped.get(node).map(String::as_str)
    }

}

// ─── DataflowRuntime ─────────────────────────────────────────────────────────

/// Executes a DataflowGraph.
pub struct DataflowRuntime {
    max_iterations: usize,
    event_tx: Sender<DataflowEvent>,
    _inactive_rx: InactiveReceiver<DataflowEvent>,
    pub(super) taps: TapRegistry,
    pub(super) services: Arc<ServiceRegistry>,
    /// La poignée d'arrêt des runs à flux de ce runtime.
    pub(super) cancel: super::concurrent::CancelHandle,
    /// Un graphe de valeurs passe aussi par l'exécuteur concurrent (le
    /// témoin de parité).
    pub(super) force_concurrent: bool,
    /// La cause d'arrêt de chaque run arrêté, par son identifiant, reprise
    /// pour `RunFinished.cause` (page 12-octobre-2026-recherche/05, §2.4). Par
    /// run et non par runtime : `execute` prend `&self`, deux runs d'un même
    /// runtime ne se volent pas leur cause.
    pub(super) last_stop: Arc<std::sync::Mutex<HashMap<String, super::node::CancelCause>>>,
}

/// Un nœud prêt, avec son contexte rempli — ce qui sort de la phase 1.
struct PreparedNode {
    name: String,
    idx: usize,
    node_type: String,
    ctx: NodeContext,
}

/// Un nœud exécuté — ce qui entre dans la phase 3.
struct DoneNode {
    name: String,
    idx: usize,
    node_type: String,
    ctx: NodeContext,
    result: Result<(), String>,
    duration_ms: u64,
}

/// Exécute un **niveau** : les nœuds prêts en même temps. Un seul nœud
/// s'exécute en place ; plusieurs s'exécutent chacun dans un fil, sous une
/// portée bornée (`std::thread::scope`) — le niveau ne rend la main que
/// quand tous ont fini, et l'ordre des résultats est celui des entrées
/// (le tri topologique), quel que soit l'ordre d'arrivée.
///
/// C'est le parallélisme par niveau qu'apportait le pont luciole, sans
/// second exécuteur : les nœuds sont `Send`, leurs contextes aussi, et le
/// magasin de ports n'est touché qu'avant et après, en séquence.
fn run_level(nodes: &mut [Box<dyn Node>], prepared: Vec<PreparedNode>) -> Vec<DoneNode> {
    let execute_one = |node: &mut Box<dyn Node>, p: PreparedNode| -> DoneNode {
        let PreparedNode { name, idx, node_type, mut ctx } = p;
        let started = Instant::now();
        // Le run du nœud sur son fil : le catalogue l'appose à ce qu'il publie.
        let run = ctx.run_id().to_string();
        let result = crate::events::pendant_le_run(&run, || node.execute(&mut ctx));
        DoneNode { name, idx, node_type, ctx, result, duration_ms: started.elapsed().as_millis() as u64 }
    };
    if prepared.len() == 1 {
        let p = prepared.into_iter().next().unwrap();
        let idx = p.idx;
        return vec![execute_one(&mut nodes[idx], p)];
    }
    // Des emprunts mutables disjoints : un par nœud du niveau, dans l'ordre.
    let wanted: Vec<usize> = prepared.iter().map(|p| p.idx).collect();
    let mut slots: Vec<Option<&mut Box<dyn Node>>> = Vec::with_capacity(wanted.len());
    let mut by_idx: HashMap<usize, &mut Box<dyn Node>> = nodes
        .iter_mut()
        .enumerate()
        .filter(|(i, _)| wanted.contains(i))
        .collect();
    for idx in &wanted {
        slots.push(by_idx.remove(idx));
    }
    // L'échéance de l'appel (thread-local) suit les nœuds sur leurs fils : un
    // embarquement sous échéance la lit, où qu'il tourne.
    let echeance = crate::backend::current_call_deadline();
    std::thread::scope(|scope| {
        let handles: Vec<_> = prepared
            .into_iter()
            .zip(slots)
            .map(|(p, slot)| {
                let node = slot.expect("un nœud prêt existe dans le graphe");
                let echeance = echeance.clone();
                scope.spawn(move || crate::backend::with_call_deadline(echeance, || execute_one(node, p)))
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("un nœud a paniqué dans son fil"))
            .collect()
    })
}

/// **La voie asynchrone d'un niveau** : prise dès qu'un nœud du niveau est
/// déclaré async. Les nœuds s'exécutent dans l'ordre, `await` sur chacun —
/// un nœud synchrone y passe par son défaut (`block_in_place`), donc les
/// synchrones d'un niveau mixte se SÉQUENTIALISENT (dit, et vu par le
/// témoin « niveau mixte » ; le parallélisme des nœuds asynchrones entre
/// eux est l'étape d'après, les ports-flux). Un niveau tout-synchrone ne
/// passe jamais ici : il garde `run_level` et ses fils de portée, au fil
/// près. (Chantier C, 10 octobre 2026.)
async fn run_level_async(nodes: &mut [Box<dyn Node>], prepared: Vec<PreparedNode>) -> Vec<DoneNode> {
    let mut done = Vec::with_capacity(prepared.len());
    for p in prepared {
        let PreparedNode { name, idx, node_type, mut ctx } = p;
        let started = Instant::now();
        let result = nodes[idx].execute_async(&mut ctx).await;
        done.push(DoneNode {
            name,
            idx,
            node_type,
            ctx,
            result,
            duration_ms: started.elapsed().as_millis() as u64,
        });
    }
    done
}

/// Le niveau, par la voie que ses nœuds demandent — appelé depuis les
/// exécutions asynchrones du runtime : la voie synchrone y est annoncée à
/// tokio par UN `block_in_place` pour tout le niveau (ses fils de portée
/// bloquent ce fil le temps du niveau, comme avant le chantier C).
async fn run_level_auto(nodes: &mut [Box<dyn Node>], prepared: Vec<PreparedNode>) -> Vec<DoneNode> {
    if prepared.iter().any(|p| nodes[p.idx].is_async()) {
        run_level_async(nodes, prepared).await
    } else {
        tokio::task::block_in_place(|| run_level(nodes, prepared))
    }
}

impl DataflowRuntime {
    pub fn new(max_iterations: usize) -> Self {
        let (mut tx, rx) = async_broadcast::broadcast(128);
        tx.set_overflow(true);
        Self {
            max_iterations,
            event_tx: tx,
            _inactive_rx: rx.deactivate(),
            taps: TapRegistry::new(),
            services: Arc::new(ServiceRegistry::new()),
            cancel: Default::default(),
            force_concurrent: false,
            last_stop: Default::default(),
        }
    }

    /// Create a runtime with a service registry.
    pub fn with_services(max_iterations: usize, services: ServiceRegistry) -> Self {
        let (mut tx, rx) = async_broadcast::broadcast(128);
        tx.set_overflow(true);
        Self {
            max_iterations,
            event_tx: tx,
            _inactive_rx: rx.deactivate(),
            taps: TapRegistry::new(),
            services: Arc::new(services),
            cancel: Default::default(),
            force_concurrent: false,
            last_stop: Default::default(),
        }
    }

    /// Create a runtime sharing an existing service registry (for sub-graph execution).
    pub fn with_services_arc(max_iterations: usize, services: Arc<ServiceRegistry>) -> Self {
        let (mut tx, rx) = async_broadcast::broadcast(128);
        tx.set_overflow(true);
        Self {
            max_iterations,
            event_tx: tx,
            _inactive_rx: rx.deactivate(),
            taps: TapRegistry::new(),
            services,
            cancel: Default::default(),
            force_concurrent: false,
            last_stop: Default::default(),
        }
    }

    /// **La poignée d'arrêt** : l'hôte la prend avant le run et la déclenche
    /// quand la durée de l'agent se ferme, ou quand on arrête le run
    /// (`RunsInFlight::stop`, C4). Un graphe à flux s'arrête (les nœuds en
    /// cours finissent `Cancelled`, le run rend `Ok`) ; un graphe de valeurs
    /// s'arrête au niveau suivant, et ses nœuds la lisent par leur jeton
    /// (`ctx.cancellation()`).
    pub fn cancel_handle(&self) -> super::concurrent::CancelHandle {
        self.cancel.clone()
    }

    /// Un graphe de valeurs passe aussi par l'exécuteur concurrent (le
    /// témoin de parité des deux exécuteurs).
    #[cfg(test)]
    pub(crate) fn forcing_concurrent(mut self) -> Self {
        self.force_concurrent = true;
        self
    }

    /// Subscribe to execution events.
    pub fn subscribe(&self) -> async_broadcast::Receiver<DataflowEvent> {
        self._inactive_rx.activate_cloned()
    }

    /// Subscribe to events from a specific set of nodes only.
    /// Global events (Completed, Failed) are always included.
    pub fn subscribe_nodes(&self, nodes: &[&str]) -> NodeEventFilter {
        NodeEventFilter {
            rx: self._inactive_rx.activate_cloned(),
            nodes: nodes.iter().map(|s| s.to_string()).collect(),
        }
    }

    /// Tap a specific edge — receive cloned values flowing through it.
    pub fn tap(
        &mut self,
        from_node: &str,
        from_port: &str,
        to_node: &str,
        to_port: &str,
    ) -> async_broadcast::Receiver<TapEvent> {
        self.taps
            .add(TapSpec::new(from_node, from_port, to_node, to_port));
        self.taps.subscribe()
    }

    /// Tap all edges — receive cloned values flowing through every edge.
    pub fn tap_all(&mut self) -> async_broadcast::Receiver<TapEvent> {
        self.taps.set_all();
        self.taps.subscribe()
    }

    /// **Les sauts d'une itération, jusqu'au point fixe** — une seule copie
    /// pour les deux chemins (direct et avec points de reprise), pour qu'ils
    /// ne divergent pas (relecture de la session du proto). Voir
    /// `skip_reason` pour ce qui fait sauter un nœud.
    #[allow(clippy::too_many_arguments)]
    fn skip_until_fixpoint(
        &self,
        graph: &DataflowGraph,
        order: &[String],
        completed: &mut HashSet<String>,
        skipped: &mut HashMap<String, String>,
        port_data: &mut HashMap<(String, String), PortValue>,
        port_data_available: &HashSet<(String, String)>,
        remaining_consumers: &mut HashMap<(String, String), usize>,
        initial_inputs: &HashMap<String, HashMap<String, PortValue>>,
    ) {
        // **Les sauts d'abord, jusqu'au point fixe** (11 octobre 2026) :
        // une branche non prise ne tue plus le run. Un nœud dont une
        // entrée requise et branchée n'a rien reçu — tous ses producteurs
        // ayant fini ou été sautés — est sauté ; le saut se propage dans
        // la même itération, sans consommer le plafond d'itérations.
        loop {
            let to_skip: Vec<(String, String)> = order
                .iter()
                .filter(|n| !completed.contains(*n))
                .filter_map(|n| {
                    skip_reason(graph, n, completed, port_data_available, initial_inputs)
                        .map(|reason| (n.clone(), reason))
                })
                .collect();
            if to_skip.is_empty() {
                break;
            }
            for (skipped_name, reason) in to_skip {
                // Ce qui l'attendait n'a plus de lecteur : libéré, pas
                // laissé dans la sortie finale.
                for e in graph.edges.iter().filter(|e| e.to_node == skipped_name) {
                    let key = (e.from_node.clone(), e.from_port.clone());
                    if let Some(left) = remaining_consumers.get_mut(&key) {
                        *left = left.saturating_sub(1);
                        if *left == 0 {
                            port_data.remove(&key);
                        }
                    }
                }
                let node_type = graph
                    .nodes
                    .iter()
                    .find(|n| n.name() == skipped_name)
                    .map(|n| n.node_type().to_string())
                    .unwrap_or_default();
                completed.insert(skipped_name.clone());
                skipped.insert(skipped_name.clone(), reason.clone());
                self.emit(DataflowEvent::NodeSkipped { node: skipped_name, node_type, reason });
            }
        }
    }

    pub(super) fn emit(&self, event: DataflowEvent) {
        let _ = self.event_tx.try_broadcast(event);
    }

    /// Execute the graph and return both the output and an ExecutionReport.
    pub fn execute_with_report(
        &self,
        graph: &mut DataflowGraph,
    ) -> Result<(DataflowOutput, ExecutionReport), String> {
        crate::dataflow::rt::bloquer(
            "DataflowRuntime::execute_with_report",
            self.execute_with_report_async(graph),
        )?
    }

    /// La variante asynchrone d'[`Self::execute_with_report`].
    pub async fn execute_with_report_async(
        &self,
        graph: &mut DataflowGraph,
    ) -> Result<(DataflowOutput, ExecutionReport), String> {
        let mut rx = self.subscribe();
        let output = self.execute_async(graph).await?;

        // Collect all events
        let mut events = Vec::new();
        while let Ok(ev) = rx.try_recv() {
            events.push(ev);
        }

        let report = ExecutionReport::build(&events, graph, &output);
        Ok((output, report))
    }

    /// Execute the graph with checkpoint persistence for crash recovery.
    ///
    /// - If `execution_id` exists in the store with status Running, resumes from
    ///   the last completed node (skips completed, injects saved outputs).
    /// - If new, creates a checkpoint and persists after each node completes.
    /// - On success: marks execution completed and cleans up node data.
    /// - On failure: marks execution failed (node data preserved for resume).
    pub fn execute_with_checkpoint(
        &self,
        graph: &mut DataflowGraph,
        store: &dyn CheckpointStore,
        execution_id: &str,
    ) -> Result<DataflowOutput, String> {
        self.execute_with_checkpoint_mode(graph, store, execution_id, crate::config::CheckpointMode::Full)
    }

    /// La variante asynchrone d'[`Self::execute_with_checkpoint`].
    pub async fn execute_with_checkpoint_async(
        &self,
        graph: &mut DataflowGraph,
        store: &dyn CheckpointStore,
        execution_id: &str,
    ) -> Result<DataflowOutput, String> {
        self.execute_with_checkpoint_mode_async(graph, store, execution_id, crate::config::CheckpointMode::Full)
            .await
    }

    /// Le même, en disant ce que le checkpoint garde. `Operations` : les
    /// entrées seulement, aucun état de nœud — une reprise rejoue tout.
    /// `Off` : l'appelant n'a pas de magasin à donner, il appelle `execute`.
    pub fn execute_with_checkpoint_mode(
        &self,
        graph: &mut DataflowGraph,
        store: &dyn CheckpointStore,
        execution_id: &str,
        mode: crate::config::CheckpointMode,
    ) -> Result<DataflowOutput, String> {
        crate::dataflow::rt::bloquer(
            "DataflowRuntime::execute_with_checkpoint_mode",
            self.execute_with_checkpoint_mode_async(graph, store, execution_id, mode),
        )?
    }

    /// La variante asynchrone d'[`Self::execute_with_checkpoint_mode`].
    pub async fn execute_with_checkpoint_mode_async(
        &self,
        graph: &mut DataflowGraph,
        store: &dyn CheckpointStore,
        execution_id: &str,
        mode: crate::config::CheckpointMode,
    ) -> Result<DataflowOutput, String> {
        // L'identifiant du checkpoint est celui du run : une reprise garde
        // son adresse.
        let run_id = execution_id.to_string();
        let graph_def = graph.to_definition();
        let graph_hash = graph_def.hash();

        // Check for existing checkpoint
        let existing = store.load_execution(execution_id)?;

        if let Some(ref cp) = existing {
            // Validate graph hash matches
            if cp.graph_hash != graph_hash {
                return Err(format!(
                    "checkpoint graph_hash mismatch: stored={}, current={} — \
                     the graph structure has changed since the checkpoint was created",
                    cp.graph_hash, graph_hash
                ));
            }
            if cp.status == CheckpointExecutionStatus::Completed {
                // Already completed — no-op
                return Ok(DataflowOutput::empty());
            }
        }

        // Build initial checkpoint if new execution
        let checkpoint = match existing {
            Some(cp) => {
                // Resume: restore initial_inputs from checkpoint into the graph.
                // D'abord les clés des lignes enregistrées : un lien qui vise
                // une ligne née dans le même drain n'a que sa clé, et la
                // retrouve ici (19 octobre 2026).
                let mut cles = std::collections::HashMap::new();
                for ports in cp.initial_inputs.values() {
                    for cpv in ports.values() {
                        cles.extend(crate::dataflow::checkpoint::correspondances_des_entites(cpv)?);
                    }
                }
                for (node_name, ports) in &cp.initial_inputs {
                    for (port_name, cpv) in ports {
                        let port_value = crate::dataflow::checkpoint::port_value_from_checkpoint_avec(cpv.clone(), &cles).map_err(|e| {
                            format!("reprise de « {execution_id} » impossible, l'entrée {node_name}.{port_name} ne se relit pas : {e}")
                        })?;
                        graph
                            .initial_inputs
                            .entry(node_name.clone())
                            .or_default()
                            .insert(port_name.clone(), port_value);
                    }
                }
                cp
            }
            None => {
                let now = timestamp_ms();
                let mut nodes = HashMap::new();
                for slot in &graph.nodes {
                    nodes.insert(
                        slot.name().to_string(),
                        NodeCheckpoint {
                            status: NodeCheckpointStatus::Pending,
                            output_ports: HashMap::new(),
                            undo_context: None,
                            duration_ms: None,
                            error: None,
                            completed_at: None,
                        },
                    );
                }

                // Serialize initial_inputs for resume
                let horloge = Instant::now();
                let mut cp_initial_inputs = HashMap::new();
                for (node_name, ports) in &graph.initial_inputs {
                    let mut cp_ports = HashMap::new();
                    for (port_name, value) in ports {
                        let cpv = port_value_to_checkpoint(value)?;
                        cp_ports.insert(port_name.clone(), cpv);
                    }
                    cp_initial_inputs.insert(node_name.clone(), cp_ports);
                }

                let cp = ExecutionCheckpoint {
                    execution_id: execution_id.to_string(),
                    status: CheckpointExecutionStatus::Running,
                    graph_def,
                    graph_hash,
                    nodes,
                    initial_inputs: cp_initial_inputs,
                    created_at: now,
                    updated_at: now,
                };
                store.create_execution(&cp)?;
                if std::env::var_os("RAG3WEAVER_INGEST_PROFILE").is_some() {
                    let ms = horloge.elapsed().as_millis();
                    if ms >= 20 {
                        eprintln!("[runtime-profile] {ms:>6} ms  checkpoint/départ (entrées initiales sérialisées et écrites)");
                    }
                }
                cp
            }
        };

        // Run with checkpoint awareness
        let run_started = Instant::now();
        self.emit_run_started(&run_id, graph);
        let result = self
            .execute_inner_with_checkpoint(graph, store, execution_id, &checkpoint, mode)
            .await;
        self.emit_run_finished(&run_id, run_started.elapsed().as_millis() as u64, result.is_ok());

        match &result {
            Ok(_) => {
                store.mark_completed(execution_id)?;
            }
            Err(error) => {
                let _ = store.mark_failed(execution_id, error);
            }
        }

        result
    }

    /// Inner execution loop with checkpoint skip/save logic.
    async fn execute_inner_with_checkpoint(
        &self,
        graph: &mut DataflowGraph,
        store: &dyn CheckpointStore,
        execution_id: &str,
        checkpoint: &ExecutionCheckpoint,
        mode: crate::config::CheckpointMode,
    ) -> Result<DataflowOutput, String> {
        let run_id = execution_id.to_string();
        let garde_l_etat = mode == crate::config::CheckpointMode::Full;
        let start = Instant::now();
        graph.validate()?;

        let mut port_data: HashMap<(String, String), PortValue> = HashMap::new();
        let mut port_data_available: HashSet<(String, String)> = HashSet::new();
        let mut initial_inputs: HashMap<String, HashMap<String, PortValue>> =
            std::mem::take(&mut graph.initial_inputs);
        let mut completed: HashSet<String> = HashSet::new();
        let mut skipped: HashMap<String, String> = HashMap::new();
        let mut timings: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
        let order = graph.topological_sort()?;
        let stream_ports = stream_ports_of(graph)?;
        // Un graphe à flux, sous points de reprise : l'exécuteur concurrent,
        // qui range un flux par ses éléments (page 05, §3.7).
        if self.force_concurrent || graph.has_streams()? || !graph.initial_streams.is_empty() {
            let initial = std::mem::take(&mut initial_inputs);
            let checkpointing = super::concurrent::Checkpointing {
                store,
                execution_id,
                checkpoint,
                keep_state: garde_l_etat,
            };
            return tokio::task::block_in_place(|| {
                self.execute_concurrent(graph, &run_id, initial, &stream_ports, start, Some(checkpointing), None)
            });
        }
        graph.merge_initial_streams(&mut initial_inputs)?;
        // **Le hub d'annulation des niveaux** (page 12-octobre-2026-recherche/05) :
        // sans canal ni ouvrier, attaché à la poignée d'arrêt le temps du run.
        // Les nœuds le lisent par leur jeton ; la boucle le regarde à chaque
        // niveau.
        let annul = super::stream::StreamHub::<PortValue>::new();
        let _attache = self.cancel.attach_scoped(&annul);

        // Precompute remaining consumer count for each (from_node, from_port) key.
        let mut remaining_consumers: HashMap<(String, String), usize> = HashMap::new();
        for edge in &graph.edges {
            *remaining_consumers
                .entry((edge.from_node.clone(), edge.from_port.clone()))
                .or_insert(0) += 1;
        }

        // Inject saved outputs from completed nodes in the checkpoint
        for (node_name, node_cp) in &checkpoint.nodes {
            if node_cp.status == NodeCheckpointStatus::Completed {
                // **Un lot qui ne se relit pas n'est pas un nœud fait.** Le fil
                // d'écriture des checkpoints peut être mort avant d'avoir posé
                // le fichier : le nœud est rejoué (ils sont idempotents), pas
                // sauté sur un lot vide.
                let mut restaures: Vec<((String, String), PortValue)> = Vec::new();
                let mut manquant: Option<String> = None;
                for (port_name, cpv) in &node_cp.output_ports {
                    match port_value_from_checkpoint(cpv.clone()) {
                        Ok(v) => restaures.push(((node_name.clone(), port_name.clone()), v)),
                        Err(e) => {
                            manquant = Some(e);
                            break;
                        }
                    }
                }
                if let Some(e) = manquant {
                    self.emit(DataflowEvent::NodeLog {
                        node: node_name.clone(),
                        node_type: String::new(),
                        level: NodeLogLevel::Warn,
                        text: format!("checkpoint : sortie non relue, le nœud sera rejoué ({e})"),
                    });
                    continue;
                }
                completed.insert(node_name.clone());
                for (key, port_value) in restaures {
                    port_data_available.insert(key.clone());
                    port_data.insert(key, port_value);
                }

                self.emit(DataflowEvent::CheckpointResumed {
                    node: node_name.clone(),
                    output_ports: node_cp.output_ports.keys().cloned().collect(),
                });
            }
        }

        // Decrement consumer counts for edges whose downstream nodes were
        // already completed in the checkpoint (they won't consume again).
        for edge in &graph.edges {
            if completed.contains(&edge.to_node) {
                let key = (edge.from_node.clone(), edge.from_port.clone());
                if let Some(count) = remaining_consumers.get_mut(&key) {
                    *count = count.saturating_sub(1);
                }
            }
        }

        // Main execution loop (same structure as execute(), with checkpoint saves)
        for _iteration in 0..self.max_iterations {
            // **Annulé** : rien de plus ne part ; ce qui reste est dit arrêté.
            if let Some(cause) = annul.cancelled() {
                self.cancel_remaining(graph, &order, &completed, &skipped, &cause);
                break;
            }
            // Les sauts d'abord, jusqu'au point fixe : une branche non prise ne
            // tue plus le run (voir `skip_until_fixpoint`).
            self.skip_until_fixpoint(
                graph, &order, &mut completed, &mut skipped, &mut port_data,
                &port_data_available, &mut remaining_consumers, &initial_inputs,
            );

            let ready: Vec<String> = order
                .iter()
                .filter(|name| !completed.contains(*name))
                .filter(|name| {
                    let node = graph.nodes.iter().find(|n| n.name() == *name).unwrap();
                    node.inputs().iter().all(|input| {
                        let has_incoming_edge = graph.edges.iter().any(|e| {
                            e.to_node == **name && e.to_port == input.name
                        });
                        // Optional inputs with no connected edge are always satisfied
                        if !input.required && !has_incoming_edge {
                            return true;
                        }
                        // For required inputs, OR optional inputs with connected edges:
                        // wait for upstream data to be available
                        // Wait for every producer, even on a longer branch.
                        // An optional output may legitimately publish nothing
                        // (e.g. metadata from a disabled search signal).
                        let producers_finished = graph.edges.iter()
                            .filter(|e| e.to_node == **name && e.to_port == input.name)
                            .all(|e| completed.contains(&e.from_node));
                        let has_edge_data = graph.edges.iter()
                            .filter(|e| e.to_node == **name && e.to_port == input.name)
                            .any(|e| port_data_available.contains(&(
                                e.from_node.clone(), e.from_port.clone(),
                            )));
                        let has_initial = initial_inputs
                            .get(*name)
                            .map_or(false, |ports| ports.contains_key(&*input.name));
                        if has_incoming_edge { producers_finished && (!input.required || has_edge_data || has_initial) } else { has_initial }
                    })
                })
                .cloned()
                .collect();

            if ready.is_empty() {
                if completed.len() == graph.nodes.len() {
                    break;
                }
                let remaining: Vec<String> = order
                    .iter()
                    .filter(|n| !completed.contains(*n))
                    .cloned()
                    .collect();
                let error = format!("deadlock: nodes {:?} cannot execute", remaining);
                self.emit(DataflowEvent::Failed {
                    error: error.clone(),
                });
                return Err(error);
            }

            // ── Phase 1 : préparer (séquentiel) ──────────────────────────
            let fail_node = self.services.get::<String>("fail_node").cloned();
            let mut prepared: Vec<PreparedNode> = Vec::with_capacity(ready.len());
            let mut injected: Vec<DoneNode> = Vec::new();
            for node_name in &ready {
                let mut ctx = NodeContext::with_services(self.services.clone());
                ctx.set_run_id(&run_id);
                ctx.set_cancel_hub(annul.clone());
                if let Some(ports) = stream_ports.get(node_name.as_str()) {
                    ctx.set_stream_ports(ports.per_element.clone(), ports.stream_outputs.clone());
                    ctx.set_open_inputs(ports.open_inputs.clone());
                    ctx.set_input_kinds(ports.input_kinds.clone());
                }
                let edges_for_node: Vec<_> = graph
                    .edges
                    .iter()
                    .filter(|e| e.to_node == *node_name)
                    .collect();

                let mut port_inputs: HashMap<String, Vec<PortValue>> = HashMap::new();
                for edge in &edges_for_node {
                    let key = (edge.from_node.clone(), edge.from_port.clone());
                    if port_data.contains_key(&key) {
                        let count = remaining_consumers.get_mut(&key).unwrap();
                        *count -= 1;
                        let value = if *count == 0 {
                            port_data.remove(&key).unwrap()
                        } else {
                            port_data.get(&key).unwrap().clone()
                        };
                        self.taps.check_and_emit(edge, &value);
                        port_inputs
                            .entry(edge.to_port.clone())
                            .or_default()
                            .push(value);
                    }
                }

                for (port, values) in port_inputs {
                    let merged = values.into_iter().reduce(|a, b| {
                        match merge_port_values(a, b) {
                            Ok(v) => v,
                            Err(_) => PortValue::Trigger,
                        }
                    });
                    if let Some(v) = merged {
                        ctx.set_input(&port, v);
                    }
                }

                if let Some(node_initials) = initial_inputs.remove(node_name) {
                    for (port, value) in node_initials {
                        ctx.set_input(&port, value);
                    }
                }

                let node_idx = graph
                    .nodes
                    .iter()
                    .position(|n| n.name() == *node_name)
                    .unwrap();
                let node_type = graph.nodes[node_idx].node_type().to_string();

                // Snapshot inputs BEFORE execute
                let input_snapshots: Vec<PortSnapshot> = ctx.inputs().iter()
                    .map(|(name, value)| PortSnapshot::from_port(name, value))
                    .collect();

                self.emit(DataflowEvent::NodeStarted {
                    node: node_name.clone(),
                    node_type: node_type.clone(),
                    inputs: input_snapshots,
                });
                if fail_node.as_deref() == Some(node_name.as_str()) {
                    // Panne injectée (tests) : le nœud ne s'exécute pas.
                    injected.push(DoneNode {
                        name: node_name.clone(),
                        idx: node_idx,
                        node_type,
                        ctx,
                        result: Err(format!("injected failure for node '{}'", node_name)),
                        duration_ms: 0,
                    });
                } else {
                    prepared.push(PreparedNode { name: node_name.clone(), idx: node_idx, node_type, ctx });
                }
            }

            // ── Phase 2 : exécuter le niveau (parallèle si plusieurs) ─────
            let results = run_level_auto(&mut graph.nodes, prepared).await;

            // ── Phase 3 : persister et ranger, dans l'ordre (séquentiel) ──
            for done in injected.into_iter().chain(results) {
                let DoneNode { name: node_name, idx: node_idx, node_type, mut ctx, result: exec_result, duration_ms } = done;
                *timings.entry(node_name.clone()).or_insert(0) += duration_ms;
                let node_name = &node_name;
                // **Une sortie requise doit émettre** (11 octobre 2026) : un nœud qui
                // finit sans la poser est en faute, dit comme tel — pas un saut.
                // Seule une sortie optionnelle vide fait sauter l'aval.
                let exec_result = exec_result.and_then(|()| ctx.settle_streams()).and_then(|()| {
                    match required_output_missing(graph, &node_name, &ctx) {
                        Some(error) => Err(error),
                        None => Ok(()),
                    }
                });
                // **Arrêté pendant son exécution** (comme sous le concurrent) : un
                // nœud qui échoue, ou ne pose pas sa sortie requise, parce que le
                // run est annulé n'est pas en faute. Il reste non fini ; la tête
                // du niveau suivant le dit arrêté avec les autres.
                if exec_result.is_err() && annul.cancelled().is_some() {
                    continue;
                }
                // Vers le bus commun, s'il est là : la trace *sous* un outil.
                self.publish(crate::events::CatalogEvent::NodeRun {
                    run: run_id.clone(),
                    node: node_name.clone(),
                    node_type: node_type.clone(),
                    ms: duration_ms,
                    error: exec_result.as_ref().err().cloned(),
                });

                match exec_result {
                    Ok(()) => {
                        let outputs = ctx.drain_outputs();
                        let metrics = ctx.drain_metrics();
                        let logs = ctx.drain_logs();

                        // Emit NodeLog events
                        for log_entry in &logs {
                            self.emit(DataflowEvent::NodeLog {
                                node: node_name.clone(),
                                node_type: node_type.clone(),
                                level: log_entry.level.clone(),
                                text: log_entry.text.clone(),
                            });
                        }

                        // Capture undo context if the node supports it.
                        // The new trait returns Box<dyn Any + Send>; downcast to
                        // serde_json::Value for checkpoint serialization.
                        let undo_ctx_any = graph.nodes[node_idx].undo_context();
                        let undo_ctx: Option<serde_json::Value> = undo_ctx_any.and_then(|boxed| {
                            boxed.downcast::<serde_json::Value>().ok().map(|v| *v)
                        });

                        // Serialize outputs for checkpoint persistence + snapshots
                        let profil = std::env::var_os("RAG3WEAVER_INGEST_PROFILE").is_some();
                        let horloge = Instant::now();
                        let mut checkpoint_outputs = HashMap::new();
                        let mut output_snapshots: Vec<PortSnapshot> = Vec::new();
                        for (port, value) in &outputs {
                            // **Une sortie que personne ne consomme ne se
                            // checkpointe pas** : une reprise n'en aura pas
                            // besoin. Les 20 132 chunks avec leurs vecteurs
                            // en sortie de `chunk_insert` coûtaient 360 ms de
                            // sérialisation pour rien (6 septembre 2026).
                            let consommee = remaining_consumers
                                .get(&(node_name.clone(), port.clone()))
                                .is_some_and(|n| *n > 0);
                            if consommee {
                                let cpv = port_value_to_checkpoint(value)?;
                                output_snapshots.push(PortSnapshot {
                                    name: port.clone(),
                                    port_type: cpv.port_type,
                                    count: cpv.record_count,
                                    data_json: cpv.data_json.clone(),
                                });
                                checkpoint_outputs.insert(port.clone(), cpv);
                            } else {
                                output_snapshots.push(PortSnapshot::from_port(port, value));
                            }
                        }

                        let serialisation_ms = horloge.elapsed().as_millis();
                        let horloge = Instant::now();
                        // Persist to checkpoint store — en mode Operations,
                        // aucun état de nœud : la reprise rejouera tout.
                        if garde_l_etat {
                            store
                                .save_node_completed(
                                    execution_id,
                                    node_name,
                                    &checkpoint_outputs,
                                    undo_ctx.as_ref(),
                                    duration_ms,
                                )?;
                        }
                        if profil {
                            let ecriture_ms = horloge.elapsed().as_millis();
                            if serialisation_ms + ecriture_ms >= 20 {
                                eprintln!(
                                    "[runtime-profile] {:>6} ms  checkpoint/{node_name} (sérialisation {serialisation_ms} ms, écriture {ecriture_ms} ms)",
                                    serialisation_ms + ecriture_ms
                                );
                            }
                        }

                        for (port, value) in outputs {
                            let key = (node_name.clone(), port.clone());
                            port_data_available.insert(key.clone());
                            port_data.insert(key, value);
                        }

                        completed.insert(node_name.clone());
                        self.emit(DataflowEvent::NodeCompleted {
                            node: node_name.clone(),
                            duration_ms,
                            outputs: output_snapshots,
                            metrics,
                        });
                    }
                    Err(error) => {
                        let _ = store
                            .save_node_failed(execution_id, node_name, &error);
                        self.emit(DataflowEvent::NodeFailed {
                            node: node_name.clone(),
                            error: error.clone(),
                        });
                        self.emit(DataflowEvent::Failed {
                            error: error.clone(),
                        });
                        return Err(error);
                    }
                }
            }

            if completed.len() == graph.nodes.len() {
                break;
            }
        }

        // Un run annulé n'a pas tout fini, et ce n'est pas une faute.
        if completed.len() != graph.nodes.len() && annul.cancelled().is_none() {
            let error = format!(
                "max iterations ({}) exceeded, {} of {} nodes completed",
                self.max_iterations,
                completed.len(),
                graph.nodes.len()
            );
            self.emit(DataflowEvent::Failed {
                error: error.clone(),
            });
            return Err(error);
        }

        let total_ms = start.elapsed().as_millis() as u64;
        self.emit(DataflowEvent::Completed {
            total_nodes: completed.len(),
            duration_ms: total_ms,
        });

        let mut data: HashMap<String, HashMap<String, PortValue>> = HashMap::new();
        for ((node, port), value) in port_data {
            data.entry(node).or_default().insert(port, value);
        }

        let stopped = annul.cancelled();
        self.note_stop(&run_id, stopped.as_ref());
        Ok(DataflowOutput { data, skipped, stopped, dropped: HashMap::new(), sent: HashMap::new(), timings })
    }

    /// Execute the graph. Returns all output values.
    ///
    /// **Le pont synchrone** (chantier C) : le nom et les appelants ne
    /// bougent pas — « une variante async plutôt que forcé, pour les nœuds
    /// comme pour execute » (Lucie, 8 octobre). Joue [`Self::execute_async`]
    /// sur le runtime du crate ; depuis une tâche tokio, un refus nommé.
    pub fn execute(
        &self,
        graph: &mut DataflowGraph,
    ) -> Result<DataflowOutput, String> {
        crate::dataflow::rt::bloquer("DataflowRuntime::execute", self.execute_async(graph))?
    }

    /// La variante asynchrone d'[`Self::execute`] — le cœur.
    pub async fn execute_async(
        &self,
        graph: &mut DataflowGraph,
    ) -> Result<DataflowOutput, String> {
        let run_id = crate::events::new_run_id("graph");
        self.execute_as_async(graph, &run_id).await
    }

    /// La même, sous un identifiant de run choisi — l'adresse du graphe sur
    /// le bus (`run.<id>`). Publie `RunStarted` / `RunFinished` sur le
    /// service `"event_bus"` s'il est là, avec `parent` = service
    /// `"parent_run"` (le run de l'agent, pour le graphe d'un outil).
    pub fn execute_as(
        &self,
        graph: &mut DataflowGraph,
        run_id: &str,
    ) -> Result<DataflowOutput, String> {
        crate::dataflow::rt::bloquer("DataflowRuntime::execute_as", self.execute_as_async(graph, run_id))?
    }

    /// La variante asynchrone d'[`Self::execute_as`].
    pub async fn execute_as_async(
        &self,
        graph: &mut DataflowGraph,
        run_id: &str,
    ) -> Result<DataflowOutput, String> {
        let run_id = run_id.to_string();
        let started = Instant::now();
        // En vol le temps du run, si les services portent le registre : un
        // seul chemin d'arrêt pour tout run (C4).
        let _en_vol = self
            .services
            .get::<super::runs_in_flight::RunsInFlight>(super::runs_in_flight::RUNS_IN_FLIGHT_SERVICE)
            .map(|r| r.register(&run_id, self.cancel.clone()));
        self.emit_run_started(&run_id, graph);
        let result = self.execute_inner(graph, &run_id).await;
        self.emit_run_finished(&run_id, started.elapsed().as_millis() as u64, result.is_ok());
        result
    }

    /// Publie un événement de ce run sur le service `"event_bus"`, s'il est
    /// là. **Celui qui monte le runtime choisit le sujet** de ses runs par le
    /// service `"run_topic"` : sans lui, le sujet par défaut de l'événement
    /// (`dataflow`) ; avec, ce sujet-là — le catalogue met ses graphes
    /// d'ingestion sur `catalog`, pour qu'un graphe de trace qui écoute
    /// `dataflow` ne se voie pas écrire. `run.<id>` reçoit dans tous les cas.
    pub(super) fn publish(&self, event: crate::events::CatalogEvent) {
        let Some(bus) = self.services.get::<Arc<crate::events::EventBus>>("event_bus") else { return };
        match self.services.get::<String>("run_topic") {
            Some(topic) => {
                if let Some(run) = event.run() {
                    bus.emit_on(&crate::events::run_topic(run), event.clone());
                }
                bus.emit_on(topic, event);
            }
            None => bus.emit(event),
        }
    }

    pub(super) fn emit_run_started(&self, run_id: &str, graph: &DataflowGraph) {
        self.publish(crate::events::CatalogEvent::RunStarted {
            run: run_id.to_string(),
            parent: self.services.get::<String>("parent_run").cloned(),
            kind: "graph".to_string(),
            name: graph.nodes.iter().map(|n| n.name().to_string()).collect::<Vec<_>>().join(","),
            // La cellule où ce run tourne : celle de SA requête (le service
            // `scope`, que l'hôte pose par session — marche 1 bis), sinon celle
            // du bus qui reçoit. Sous un hôte à plusieurs cellules, le bus peut
            // être partagé : sa cellule ne dit pas où le run a tourné.
            // Un graphe n'a pas de domaine de travail : il fait ce qu'on lui demande.
            domain: String::new(),
            // Le nom déclaré de ce graphe, si qui l'a lancé l'a posé pour ce run.
            target: self
                .services
                .get::<crate::events::RunTarget>(crate::events::RUN_TARGET_SERVICE)
                .filter(|t| t.run == run_id)
                .map(|t| t.target.clone()),
            role: self
                .services
                .get::<crate::events::RunTarget>(crate::events::RUN_TARGET_SERVICE)
                .filter(|t| t.run == run_id)
                .and_then(|t| t.role.clone()),
            // A graph is never a teammate's step: the step is the agent's turn.
            step: None,
            scope: self
                .services
                .get::<crate::scope::Scope>("scope")
                .cloned()
                .or_else(|| {
                    self.services
                        .get::<Arc<crate::events::EventBus>>("event_bus")
                        .map(|b| b.scope().clone())
                }),
        });
    }

    /// La fin d'un run, avec sa cause s'il a été arrêté (la poignée, un
    /// échec sous le concurrent, un interblocage).
    pub(super) fn emit_run_finished(&self, run_id: &str, ms: u64, ok: bool) {
        let cause = self.take_stop(run_id);
        // Un arrêt demandé dit qui l'a demandé (`cancel_by`).
        let by = match cause {
            Some(super::node::CancelCause::External) => self.cancel.requested_by(),
            _ => None,
        };
        self.emit_run_finished_because(run_id, ms, ok, cause.as_ref().map(super::concurrent::cause_label), by);
    }

    /// Note la cause d'arrêt d'un run, s'il a été arrêté.
    pub(super) fn note_stop(&self, run_id: &str, cause: Option<&super::node::CancelCause>) {
        if let Some(c) = cause {
            self.last_stop.lock().unwrap_or_else(|p| p.into_inner()).insert(run_id.to_string(), c.clone());
        }
    }

    /// Reprend la cause d'arrêt d'un run, une fois : l'entrée part.
    pub(super) fn take_stop(&self, run_id: &str) -> Option<super::node::CancelCause> {
        self.last_stop.lock().unwrap_or_else(|p| p.into_inner()).remove(run_id)
    }

    /// Les nœuds qui ne partiront pas, dits arrêtés (comme sous le
    /// concurrent) : ni finis, ni sautés.
    fn cancel_remaining(
        &self,
        graph: &DataflowGraph,
        order: &[String],
        completed: &HashSet<String>,
        skipped: &HashMap<String, String>,
        cause: &super::node::CancelCause,
    ) {
        for name in order.iter().filter(|n| !completed.contains(*n) && !skipped.contains_key(*n)) {
            let node_type = graph.nodes.iter().find(|n| n.name() == name).map(|n| n.node_type().to_string()).unwrap_or_default();
            self.emit(DataflowEvent::NodeCancelled { node: name.clone(), node_type, cause: cause.to_string() });
        }
    }

    /// Le même, avec la cause d'un arrêt avant la fin et qui l'a demandé (un
    /// run lancé en fond : son registre les connaît).
    pub(super) fn emit_run_finished_because(&self, run_id: &str, ms: u64, ok: bool, cause: Option<String>, cancelled_by: Option<String>) {
        self.publish(crate::events::CatalogEvent::RunFinished {
            run: run_id.to_string(),
            kind: "graph".to_string(),
            ms,
            ok,
            cause,
            cancelled_by,
        });
    }

    pub(super) async fn execute_inner(
        &self,
        graph: &mut DataflowGraph,
        run_id: &str,
    ) -> Result<DataflowOutput, String> {
        let run_id = run_id.to_string();
        let start = Instant::now();
        graph.validate()?;

        // Port data store: (node_name, port_name) → PortValue
        // Values may be removed when consumed by the last downstream edge,
        // so that PortValue::take() works (Arc refcount=1).
        let mut port_data: HashMap<(String, String), PortValue> = HashMap::new();
        // Tracks which output ports have been produced (for readiness checks),
        // independent of whether the value is still in port_data.
        let mut port_data_available: HashSet<(String, String)> = HashSet::new();
        let mut initial_inputs: HashMap<String, HashMap<String, PortValue>> =
            std::mem::take(&mut graph.initial_inputs);
        let mut completed: HashSet<String> = HashSet::new();
        let mut skipped: HashMap<String, String> = HashMap::new();
        let mut timings: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
        let order = graph.topological_sort()?;
        let stream_ports = stream_ports_of(graph)?;
        // **Un flux, et l'exécuteur concurrent** (page 05) : un graphe de
        // valeurs garde les niveaux, inchangés.
        if self.force_concurrent || graph.has_streams()? || !graph.initial_streams.is_empty() {
            let initial = std::mem::take(&mut initial_inputs);
            return tokio::task::block_in_place(|| {
                self.execute_concurrent(graph, &run_id, initial, &stream_ports, start, None, None)
            });
        }
        graph.merge_initial_streams(&mut initial_inputs)?;
        // **Le hub d'annulation des niveaux** (page 12-octobre-2026-recherche/05) :
        // sans canal ni ouvrier, attaché à la poignée d'arrêt le temps du run.
        // Les nœuds le lisent par leur jeton ; la boucle le regarde à chaque
        // niveau.
        let annul = super::stream::StreamHub::<PortValue>::new();
        let _attache = self.cancel.attach_scoped(&annul);

        // Precompute remaining consumer count for each (from_node, from_port) key.
        // Each edge that reads from a port is one consumer. When the last consumer
        // takes the value, we remove it from port_data (giving ownership with
        // Arc refcount=1) so that PortValue::take() works.
        let mut remaining_consumers: HashMap<(String, String), usize> = HashMap::new();
        for edge in &graph.edges {
            *remaining_consumers
                .entry((edge.from_node.clone(), edge.from_port.clone()))
                .or_insert(0) += 1;
        }

        for _iteration in 0..self.max_iterations {
            // **Annulé** : rien de plus ne part ; ce qui reste est dit arrêté.
            if let Some(cause) = annul.cancelled() {
                self.cancel_remaining(graph, &order, &completed, &skipped, &cause);
                break;
            }
            // Find ready nodes: not completed, all required inputs available
            // Les sauts d'abord, jusqu'au point fixe : une branche non prise ne
            // tue plus le run (voir `skip_until_fixpoint`).
            self.skip_until_fixpoint(
                graph, &order, &mut completed, &mut skipped, &mut port_data,
                &port_data_available, &mut remaining_consumers, &initial_inputs,
            );

            let ready: Vec<String> = order
                .iter()
                .filter(|name| !completed.contains(*name))
                .filter(|name| {
                    let node = graph.nodes.iter().find(|n| n.name() == *name).unwrap();
                    node.inputs().iter().all(|input| {
                        let has_incoming_edge = graph.edges.iter().any(|e| {
                            e.to_node == **name && e.to_port == input.name
                        });
                        // Optional inputs with no connected edge are always satisfied
                        if !input.required && !has_incoming_edge {
                            return true;
                        }
                        // For required inputs, OR optional inputs with connected edges:
                        // wait for upstream data to be available
                        // Wait for every producer, even on a longer branch.
                        // An optional output may legitimately publish nothing
                        // (e.g. metadata from a disabled search signal).
                        let producers_finished = graph.edges.iter()
                            .filter(|e| e.to_node == **name && e.to_port == input.name)
                            .all(|e| completed.contains(&e.from_node));
                        let has_edge_data = graph.edges.iter()
                            .filter(|e| e.to_node == **name && e.to_port == input.name)
                            .any(|e| port_data_available.contains(&(
                                e.from_node.clone(), e.from_port.clone(),
                            )));
                        // Or initial_inputs provides it
                        let has_initial = initial_inputs
                            .get(*name)
                            .map_or(false, |ports| ports.contains_key(&*input.name));
                        if has_incoming_edge { producers_finished && (!input.required || has_edge_data || has_initial) } else { has_initial }
                    })
                })
                .cloned()
                .collect();

            if ready.is_empty() {
                if completed.len() == graph.nodes.len() {
                    break;
                }
                // Check for unfinished nodes
                let remaining: Vec<String> = order
                    .iter()
                    .filter(|n| !completed.contains(*n))
                    .cloned()
                    .collect();
                let error = format!("deadlock: nodes {:?} cannot execute", remaining);
                self.emit(DataflowEvent::Failed {
                    error: error.clone(),
                });
                return Err(error);
            }

            // `RAG3WEAVER_INGEST_PROFILE=1` : le temps du runtime lui-même,
            // par phase et par niveau, pour ce qui n'est dans aucun nœud.
            let profil = std::env::var_os("RAG3WEAVER_INGEST_PROFILE").is_some();
            let mut horloge = Instant::now();
            let phase = |nom: &str, horloge: &mut Instant, ready: &[String]| {
                let ms = horloge.elapsed().as_millis();
                if profil && ms >= 20 {
                    eprintln!("[runtime-profile] {ms:>6} ms  {nom} ({})", ready.join(","));
                }
                *horloge = Instant::now();
            };

            // ── Phase 1 : préparer chaque nœud prêt (séquentiel) ──────────
            // Les entrées sortent du magasin de ports avec le décompte des
            // consommateurs ; l'ordre est celui du tri topologique.
            let mut prepared: Vec<PreparedNode> = Vec::with_capacity(ready.len());
            for node_name in &ready {
                let mut ctx = NodeContext::with_services(self.services.clone());
                ctx.set_run_id(&run_id);
                ctx.set_cancel_hub(annul.clone());
                if let Some(ports) = stream_ports.get(node_name.as_str()) {
                    ctx.set_stream_ports(ports.per_element.clone(), ports.stream_outputs.clone());
                    ctx.set_open_inputs(ports.open_inputs.clone());
                    ctx.set_input_kinds(ports.input_kinds.clone());
                }
                let edges_for_node: Vec<_> = graph
                    .edges
                    .iter()
                    .filter(|e| e.to_node == *node_name)
                    .collect();

                // Group edges by target port for fan-in, emit taps.
                // Track remaining consumers so the last reader gets ownership
                // (Arc refcount=1) instead of a clone (refcount=2).
                let mut port_inputs: HashMap<String, Vec<PortValue>> = HashMap::new();
                for edge in &edges_for_node {
                    let key = (edge.from_node.clone(), edge.from_port.clone());
                    if port_data.contains_key(&key) {
                        let count = remaining_consumers.get_mut(&key).unwrap();
                        *count -= 1;
                        let value = if *count == 0 {
                            port_data.remove(&key).unwrap()
                        } else {
                            port_data.get(&key).unwrap().clone()
                        };
                        self.taps.check_and_emit(edge, &value);
                        port_inputs
                            .entry(edge.to_port.clone())
                            .or_default()
                            .push(value);
                    }
                }

                for (port, values) in port_inputs {
                    let merged = values.into_iter().reduce(|a, b| {
                        match merge_port_values(a, b) {
                            Ok(v) => v,
                            Err(_) => PortValue::Trigger,
                        }
                    });
                    if let Some(v) = merged {
                        ctx.set_input(&port, v);
                    }
                }

                if let Some(node_initials) = initial_inputs.remove(node_name) {
                    for (port, value) in node_initials {
                        ctx.set_input(&port, value);
                    }
                }

                let node_idx = graph
                    .nodes
                    .iter()
                    .position(|n| n.name() == *node_name)
                    .unwrap();
                let node_type = graph.nodes[node_idx].node_type().to_string();

                // Snapshot inputs BEFORE execute (they will be consumed by take_input)
                let input_snapshots: Vec<PortSnapshot> = ctx.inputs().iter()
                    .map(|(name, value)| PortSnapshot::from_port(name, value))
                    .collect();
                self.emit(DataflowEvent::NodeStarted {
                    node: node_name.clone(),
                    node_type: node_type.clone(),
                    inputs: input_snapshots,
                });
                prepared.push(PreparedNode { name: node_name.clone(), idx: node_idx, node_type, ctx });
            }

            // ── Phase 2 : exécuter le niveau — en parallèle s'il a plusieurs
            // nœuds (un fil par nœud, portée bornée), en place sinon. ──────
            phase("runtime/préparation", &mut horloge, &ready);
            let results = run_level_auto(&mut graph.nodes, prepared).await;
            phase("runtime/exécution du niveau", &mut horloge, &ready);

            // ── Phase 3 : ranger, dans l'ordre (séquentiel) ──────────────
            for done in results {
                let DoneNode { name: node_name, node_type, mut ctx, result: exec_result, duration_ms, .. } = done;
                *timings.entry(node_name.clone()).or_insert(0) += duration_ms;
                // **Une sortie requise doit émettre** (11 octobre 2026) : un nœud qui
                // finit sans la poser est en faute, dit comme tel — pas un saut.
                // Seule une sortie optionnelle vide fait sauter l'aval.
                let exec_result = exec_result.and_then(|()| ctx.settle_streams()).and_then(|()| {
                    match required_output_missing(graph, &node_name, &ctx) {
                        Some(error) => Err(error),
                        None => Ok(()),
                    }
                });
                // **Arrêté pendant son exécution** (comme sous le concurrent) : un
                // nœud qui échoue, ou ne pose pas sa sortie requise, parce que le
                // run est annulé n'est pas en faute. Il reste non fini ; la tête
                // du niveau suivant le dit arrêté avec les autres.
                if exec_result.is_err() && annul.cancelled().is_some() {
                    continue;
                }
                // Vers le bus commun, s'il est là : la trace *sous* un outil.
                self.publish(crate::events::CatalogEvent::NodeRun {
                    run: run_id.clone(),
                    node: node_name.clone(),
                    node_type: node_type.clone(),
                    ms: duration_ms,
                    error: exec_result.as_ref().err().cloned(),
                });

                match exec_result {
                    Ok(()) => {
                        let outputs = ctx.drain_outputs();
                        let metrics = ctx.drain_metrics();
                        let logs = ctx.drain_logs();

                        for log_entry in &logs {
                            self.emit(DataflowEvent::NodeLog {
                                node: node_name.clone(),
                                node_type: node_type.clone(),
                                level: log_entry.level.clone(),
                                text: log_entry.text.clone(),
                            });
                        }

                        let output_snapshots: Vec<PortSnapshot> = outputs.iter()
                            .map(|(name, value)| PortSnapshot::from_port(name, value))
                            .collect();

                        for (port, value) in outputs {
                            let key = (node_name.clone(), port.clone());
                            port_data_available.insert(key.clone());
                            port_data.insert(key, value);
                        }

                        completed.insert(node_name.clone());
                        self.emit(DataflowEvent::NodeCompleted {
                            node: node_name.clone(),
                            duration_ms,
                            outputs: output_snapshots,
                            metrics,
                        });
                    }
                    Err(error) => {
                        self.emit(DataflowEvent::NodeFailed {
                            node: node_name.clone(),
                            error: error.clone(),
                        });
                        self.emit(DataflowEvent::Failed {
                            error: error.clone(),
                        });
                        return Err(error);
                    }
                }
            }

            phase("runtime/rangement", &mut horloge, &ready);

            // Check if all done
            if completed.len() == graph.nodes.len() {
                break;
            }
        }

        // Un run annulé n'a pas tout fini, et ce n'est pas une faute.
        if completed.len() != graph.nodes.len() && annul.cancelled().is_none() {
            let error = format!(
                "max iterations ({}) exceeded, {} of {} nodes completed",
                self.max_iterations,
                completed.len(),
                graph.nodes.len()
            );
            self.emit(DataflowEvent::Failed {
                error: error.clone(),
            });
            return Err(error);
        }

        let total_ms = start.elapsed().as_millis() as u64;
        self.emit(DataflowEvent::Completed {
            total_nodes: completed.len(),
            duration_ms: total_ms,
        });

        // Build output from remaining (unconsumed) port_data entries
        let mut data: HashMap<String, HashMap<String, PortValue>> = HashMap::new();
        for ((node, port), value) in port_data {
            data.entry(node).or_default().insert(port, value);
        }

        let stopped = annul.cancelled();
        self.note_stop(&run_id, stopped.as_ref());
        Ok(DataflowOutput { data, skipped, stopped, dropped: HashMap::new(), sent: HashMap::new(), timings })
    }
}

// ─── NodeEventFilter ────────────────────────────────────────────────────────

/// Filtered event receiver that only yields events for a given set of nodes.
/// Global events (Completed, Failed) always pass through.
pub struct NodeEventFilter {
    rx: async_broadcast::Receiver<DataflowEvent>,
    nodes: HashSet<String>,
}

impl NodeEventFilter {
    /// Try to receive the next matching event (non-blocking).
    pub fn try_recv(&mut self) -> Result<DataflowEvent, async_broadcast::TryRecvError> {
        loop {
            let ev = self.rx.try_recv()?;
            if self.matches(&ev) {
                return Ok(ev);
            }
        }
    }

    fn matches(&self, ev: &DataflowEvent) -> bool {
        match ev {
            DataflowEvent::NodeStarted { node, .. } => self.nodes.contains(node),
            DataflowEvent::NodeCompleted { node, .. } => self.nodes.contains(node),
            DataflowEvent::NodeLog { node, .. } => self.nodes.contains(node),
            DataflowEvent::NodeFailed { node, .. } => self.nodes.contains(node),
            DataflowEvent::NodeSkipped { node, .. } => self.nodes.contains(node),
            DataflowEvent::NodeCancelled { node, .. } => self.nodes.contains(node),
            DataflowEvent::CheckpointResumed { node, .. } => self.nodes.contains(node),
            DataflowEvent::Completed { .. } | DataflowEvent::Failed { .. } => true,
        }
    }
}

/// **Les sorties requises qu'un nœud n'a pas posées**, nommées : une erreur du
/// nœud, pas une branche non prise. Le drapeau `required` d'une sortie était
/// déclaré partout et vérifié nulle part (sauf par les nœuds scriptés) ;
/// avec le saut, il devient ce qui sépare « vide parce que non prise »
/// (optionnelle) de « vide parce qu'oubliée » (requise).
/// Par nœud : ses entrées lues élément par élément et ses sorties en flux,
/// d'après les genres **résolus** (une sortie qui suit un flux est un flux).
/// Refuse d'abord `Complete ← Open` sur ces genres : un graphe monté à la
/// main (`connect`) n'est pas passé par `from_definition`.
/// Les ports de flux d'un nœud, d'après les genres résolus.
#[derive(Clone, Default)]
pub(super) struct StreamPorts {
    pub per_element: HashSet<String>,
    pub stream_outputs: HashSet<String>,
    /// Les entrées dont un producteur est un flux ouvert.
    pub open_inputs: HashSet<String>,
    /// Le genre de chaque entrée branchée : le plus ouvert de ses producteurs.
    pub input_kinds: HashMap<String, super::port::PortKind>,
}

fn stream_ports_of(graph: &DataflowGraph) -> Result<HashMap<String, StreamPorts>, String> {
    stream_ports_of_with(graph, &HashMap::new())
}

pub(super) fn stream_ports_of_with(
    graph: &DataflowGraph,
    free_inputs: &HashMap<(String, String), super::port::PortKind>,
) -> Result<HashMap<String, StreamPorts>, String> {
    graph.validate_streams()?;
    let kinds = graph.resolved_kinds_with(free_inputs)?;
    let mut out = HashMap::new();
    for node in &graph.nodes {
        let name = node.name().to_string();
        let per_element: HashSet<String> = node
            .inputs()
            .into_iter()
            .filter(|p| p.posture == super::port::Posture::PerElement)
            .map(|p| p.name.to_string())
            .collect();
        let stream_outputs: HashSet<String> = node
            .outputs()
            .into_iter()
            .filter(|p| kinds.get(&(name.clone(), p.name.to_string())).is_some_and(|k| k.is_stream()))
            .map(|p| p.name.to_string())
            .collect();
        let open_inputs: HashSet<String> = graph
            .edges
            .iter()
            .filter(|e| e.to_node == name)
            .filter(|e| kinds.get(&(e.from_node.clone(), e.from_port.clone())) == Some(&super::port::PortKind::Open))
            .map(|e| e.to_port.clone())
            .collect();
        let mut input_kinds: HashMap<String, super::port::PortKind> = HashMap::new();
        for e in graph.edges.iter().filter(|e| e.to_node == name) {
            let k = kinds.get(&(e.from_node.clone(), e.from_port.clone())).copied().unwrap_or_default();
            let slot = input_kinds.entry(e.to_port.clone()).or_default();
            *slot = slot.max(k);
        }
        for ((n, p), k) in free_inputs {
            if *n == name {
                let slot = input_kinds.entry(p.clone()).or_default();
                *slot = slot.max(*k);
            }
        }
        if !per_element.is_empty() || !stream_outputs.is_empty() || !open_inputs.is_empty() || !input_kinds.is_empty() {
            out.insert(name, StreamPorts { per_element, stream_outputs, open_inputs, input_kinds });
        }
    }
    Ok(out)
}

fn required_output_missing(graph: &DataflowGraph, name: &str, ctx: &NodeContext) -> Option<String> {
    let node = graph.nodes.iter().find(|n| n.name() == name)?;
    let missing: Vec<String> = node
        .outputs()
        .into_iter()
        .filter(|p| p.required && !ctx.has_output(&p.name))
        .map(|p| p.name.to_string())
        .collect();
    (!missing.is_empty()).then(|| {
        format!(
            "{name} : sortie requise non posée ({}) — une sortie requise doit émettre ; \
             seule une sortie optionnelle peut finir vide",
            missing.join(", ")
        )
    })
}

/// **Faut-il sauter ce nœud, et pourquoi ?** Oui quand chaque entrée branchée
/// est résolue (tous ses producteurs ont fini — un nœud sauté compte comme
/// fini sans donnée) et qu'une entrée **requise** branchée n'a reçu ni donnée
/// ni valeur initiale : c'est une branche non prise. Une entrée optionnelle
/// sans donnée ne fait rien sauter (le nœud tourne, port absent, comme
/// avant). Rend la raison, qui nomme l'entrée et ses producteurs.
fn skip_reason(
    graph: &DataflowGraph,
    name: &str,
    completed: &HashSet<String>,
    port_data_available: &HashSet<(String, String)>,
    initial_inputs: &HashMap<String, HashMap<String, PortValue>>,
) -> Option<String> {
    let node = graph.nodes.iter().find(|n| n.name() == name)?;
    let mut missing: Option<String> = None;
    for input in node.inputs() {
        let edges: Vec<_> = graph
            .edges
            .iter()
            .filter(|e| e.to_node == name && e.to_port == input.name)
            .collect();
        if edges.is_empty() {
            continue;
        }
        if !edges.iter().all(|e| completed.contains(&e.from_node)) {
            return None; // un producteur tourne encore : attendre
        }
        let has_data = edges
            .iter()
            .any(|e| port_data_available.contains(&(e.from_node.clone(), e.from_port.clone())));
        let has_initial = initial_inputs
            .get(name)
            .map_or(false, |p| p.contains_key(&*input.name));
        if input.required && !has_data && !has_initial && missing.is_none() {
            let producers: Vec<String> =
                edges.iter().map(|e| format!("{}.{}", e.from_node, e.from_port)).collect();
            missing = Some(format!(
                "entrée requise « {} » sans donnée : {} n'a rien émis (branche non prise)",
                input.name,
                producers.join(", ")
            ));
        }
    }
    missing
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// Un nœud qui dort : deux d'entre eux sur le même niveau prouvent le
    /// parallélisme par niveau — ensemble, ils durent comme un seul.
    struct SleepNode {
        name: String,
        ms: u64,
    }

    impl Node for SleepNode {
        fn node_type(&self) -> &'static str {
            "SleepNode"
        }
        fn name(&self) -> &str {
            &self.name
        }
        fn inputs(&self) -> Vec<PortDef> {
            vec![]
        }
        fn outputs(&self) -> Vec<PortDef> {
            vec![PortDef::value("out", PortType::Any, false)]
        }
        fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
            std::thread::sleep(Duration::from_millis(self.ms));
            ctx.set_output("out", PortValue::new(self.name.clone()));
            Ok(())
        }
    }

    /// **Le témoin asynchrone** (chantier C) : il n'implémente QUE
    /// `execute_async` — un sleep tokio — et déclare `is_async`.
    struct TemoinAsync {
        name: String,
        ms: u64,
    }

    impl Node for TemoinAsync {
        fn node_type(&self) -> &'static str {
            "TemoinAsync"
        }
        fn name(&self) -> &str {
            &self.name
        }
        fn outputs(&self) -> Vec<PortDef> {
            vec![PortDef::value("out", PortType::Any, false)]
        }
        fn is_async(&self) -> bool {
            true
        }
        fn execute_async<'a>(
            &'a mut self,
            ctx: &'a mut NodeContext,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'a>>
        {
            Box::pin(async move {
                tokio::time::sleep(Duration::from_millis(self.ms)).await;
                ctx.set_output("out", PortValue::new(self.name.clone()));
                Ok(())
            })
        }
    }

    /// Un nœud asynchrone traverse le PONT synchrone (`execute`) comme les
    /// autres : l'appelant d'aujourd'hui ne voit pas la différence.
    #[test]
    fn un_noeud_asynchrone_traverse_le_pont_synchrone() {
        let mut graph = DataflowGraph::new();
        graph.add_node(Box::new(TemoinAsync { name: "t".into(), ms: 30 })).unwrap();
        let runtime = DataflowRuntime::new(10);
        let output = runtime.execute(&mut graph).unwrap();
        assert!(output.get("t", "out").is_some());
    }

    /// **Le témoin du niveau mixte** : un nœud async et deux synchrones au
    /// même niveau — la voie async du niveau les SÉQUENTIALISE (assumé,
    /// documenté sur `run_level_async`) : trois nœuds de 100 ms durent au
    /// moins 300 ms, là où le niveau tout-synchrone du test voisin fait
    /// quatre nœuds de 120 ms en moins de 400 ms. La séquentialisation se
    /// VOIT ici ; le parallélisme async est l'étape d'après.
    #[test]
    fn un_niveau_mixte_sequentialise_et_ca_se_voit() {
        let mut graph = DataflowGraph::new();
        graph.add_node(Box::new(TemoinAsync { name: "t".into(), ms: 100 })).unwrap();
        graph.add_node(Box::new(SleepNode { name: "a".into(), ms: 100 })).unwrap();
        graph.add_node(Box::new(SleepNode { name: "b".into(), ms: 100 })).unwrap();
        let runtime = DataflowRuntime::new(10);
        let started = Instant::now();
        let output = runtime.execute(&mut graph).unwrap();
        let elapsed = started.elapsed();
        assert!(
            elapsed >= Duration::from_millis(295),
            "niveau mixte en {elapsed:?} : la séquentialisation attendue ne s'est pas vue"
        );
        for n in ["t", "a", "b"] {
            assert!(output.get(n, "out").is_some());
        }
    }

    /// Le pont depuis une tâche : la RÉENTRANCE est permise sur un runtime
    /// multi-fil (le « graphe dans le graphe » de l'ingestion, sous
    /// `block_in_place`) ; sur un runtime à fil unique, c'est un refus
    /// NOMMÉ — jamais la panique « cannot block the current thread ».
    #[test]
    fn le_pont_reentre_en_multifil_et_refuse_nomme_en_fil_unique() {
        let multi = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .build()
            .unwrap();
        let output = multi.block_on(async {
            let mut graph = DataflowGraph::new();
            graph.add_node(Box::new(SleepNode { name: "a".into(), ms: 1 })).unwrap();
            DataflowRuntime::new(10).execute(&mut graph).unwrap()
        });
        assert!(output.get("a", "out").is_some());

        let seul = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let erreur = seul.block_on(async {
            let mut graph = DataflowGraph::new();
            graph.add_node(Box::new(SleepNode { name: "a".into(), ms: 1 })).unwrap();
            DataflowRuntime::new(10).execute(&mut graph).unwrap_err()
        });
        assert!(erreur.contains("fil unique"), "{erreur}");
    }

    #[test]
    fn nodes_of_one_level_run_in_parallel_and_finish_in_order() {
        let mut graph = DataflowGraph::new();
        for n in ["a", "b", "c", "d"] {
            graph.add_node(Box::new(SleepNode { name: n.into(), ms: 120 })).unwrap();
        }
        let runtime = DataflowRuntime::new(10);
        let mut rx = runtime.subscribe();
        let started = Instant::now();
        let output = runtime.execute(&mut graph).unwrap();
        let elapsed = started.elapsed();
        assert!(elapsed < Duration::from_millis(400), "quatre nœuds de 120 ms en {elapsed:?} : pas en parallèle");
        for n in ["a", "b", "c", "d"] {
            assert!(output.get(n, "out").is_some());
        }
        // Les événements de fin sortent dans l'ordre topologique, pas dans
        // l'ordre d'arrivée des fils.
        let mut completed = Vec::new();
        while let Ok(ev) = rx.try_recv() {
            if let DataflowEvent::NodeCompleted { node, .. } = ev {
                completed.push(node);
            }
        }
        assert_eq!(completed, ["a", "b", "c", "d"]);
    }
    use crate::dataflow::graph::DataflowGraph;
    use crate::dataflow::node::Node;
    use crate::dataflow::port::{PortDef, PortType, PortValue};
    use crate::search_strategy::UnifiedResult;

    /// Test node that passes Results from "in" to "out".
    struct PassthroughNode {
        name: String,
    }

    
    impl Node for PassthroughNode {
        fn node_type(&self) -> &'static str {
            "PassthroughNode"
        }
        fn name(&self) -> &str {
            &self.name
        }
        fn inputs(&self) -> Vec<PortDef> {
            vec![PortDef::value("in", PortType::Results, true)]
        }
        fn outputs(&self) -> Vec<PortDef> {
            vec![PortDef::value("out", PortType::Results, false)]
        }
        fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
            if let Some(v) = ctx.take_input("in") {
                ctx.set_output("out", v);
            }
            Ok(())
        }
    }

    /// Source node that emits a fixed set of results.
    struct SourceNode {
        name: String,
        results: Vec<UnifiedResult>,
    }

    
    impl Node for SourceNode {
        fn node_type(&self) -> &'static str {
            "SourceNode"
        }
        fn name(&self) -> &str {
            &self.name
        }
        fn inputs(&self) -> Vec<PortDef> {
            vec![]
        }
        fn outputs(&self) -> Vec<PortDef> {
            vec![PortDef::value("out", PortType::Results, false)]
        }
        fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
            ctx.set_output("out", PortValue::new(self.results.clone()));
            Ok(())
        }
    }

    /// Sink node that accepts results.
    struct SinkNode {
        name: String,
    }

    
    impl Node for SinkNode {
        fn node_type(&self) -> &'static str {
            "SinkNode"
        }
        fn name(&self) -> &str {
            &self.name
        }
        fn inputs(&self) -> Vec<PortDef> {
            vec![PortDef::value("in", PortType::Results, true)]
        }
        fn outputs(&self) -> Vec<PortDef> {
            vec![]
        }
        fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
            let _ = ctx.take_input("in");
            Ok(())
        }
    }

    fn test_result(uuid: &str) -> UnifiedResult {
        UnifiedResult { sans_vecteur: false, copies: Vec::new(),
            signal: None,
            uuid: uuid.into(),
            score: 1.0,
            entity: None,
            data: None,
            chunk: None,
            chunks: None,
            relation: None,
            matched_children: None,
            other_children: None,
            graph: None,
            signals: Vec::new(),
            best_signal: None,
        }
    }

    #[test]
    fn fan_in_waits_for_longer_branches_in_live_and_checkpoint_execution() {
        use crate::dataflow::generic_search_nodes::FuseResultsNode;
        use crate::dataflow::checkpoint_store::MockCheckpointStore;
        struct SilentSource;
        impl Node for SilentSource {
            fn name(&self)->&str {"delay"}
            fn node_type(&self)->&'static str {"SilentSource"}
            fn inputs(&self)->Vec<PortDef>{vec![PortDef::value("in", PortType::Results, true)]}
            fn outputs(&self)->Vec<PortDef>{vec![PortDef::value("out", PortType::Results, false)]}
            fn execute(&mut self,_:&mut NodeContext)->Result<(),String>{Ok(())}
        }
        for checkpoint in [false, true] {
            for variant in 0..3 {
                let empty_late_branch=variant!=0;
                let mut graph = DataflowGraph::new();
                graph.add_node(Box::new(SourceNode{name:"early".into(),results:vec![test_result("early")]})).unwrap();
                graph.add_node(Box::new(SourceNode{name:"late_source".into(),results:if empty_late_branch {vec![]}else{vec![test_result("late")]}})).unwrap();
                if variant==2 {graph.add_node(Box::new(SilentSource)).unwrap();}
                else {graph.add_node(Box::new(PassthroughNode{name:"delay".into()})).unwrap();}
                graph.add_node(Box::new(FuseResultsNode::new("fuse"))).unwrap();
                graph.connect("early","out","fuse","signals").unwrap();
                graph.connect("late_source","out","delay","in").unwrap();
                graph.connect("delay","out","fuse","signals").unwrap();
                let runtime=DataflowRuntime::new(20);
                let store=MockCheckpointStore::new();
                let output=if checkpoint {runtime.execute_with_checkpoint(&mut graph,&store,"fanin").unwrap()}
                    else {runtime.execute(&mut graph).unwrap()};
                let results=output.get("fuse","results").unwrap().downcast::<Vec<UnifiedResult>>().unwrap();
                assert_eq!(results.len(),if empty_late_branch {1}else{2});
                assert!(results.iter().any(|r|r.uuid=="early"));
                assert_eq!(results.iter().any(|r|r.uuid=="late"),!empty_late_branch);
            }
        }
    }

    /// **Une branche non prise est sautée et dite** (lot 0 des agents qui se
    /// parlent, 11 octobre 2026). Un aiguillage ne pose que sa sortie `a` :
    /// la branche `b` (deux nœuds en chaîne, entrées requises) ne reçoit rien.
    /// Avant : « deadlock », le run entier mort, aucun rapport. Après : la
    /// branche est sautée, le saut se propage le long de la chaîne, le
    /// rapport le dit avec sa raison, et la fusion finit avec la seule
    /// branche prise — en direct comme avec points de reprise.
    #[test]
    fn une_branche_non_prise_est_sautee_et_dite() {
        use crate::dataflow::checkpoint_store::MockCheckpointStore;
        use crate::dataflow::generic_search_nodes::FuseResultsNode;
        use crate::dataflow::report::{ExecutionReport, NodeStatus};
        struct Aiguillage;
        impl Node for Aiguillage {
            fn name(&self) -> &str { "aiguillage" }
            fn node_type(&self) -> &'static str { "Aiguillage" }
            fn inputs(&self) -> Vec<PortDef> {
                vec![PortDef::value("in", PortType::Results, true)]
            }
            fn outputs(&self) -> Vec<PortDef> {
                vec![
                    PortDef::value("a", PortType::Results, false),
                    PortDef::value("b", PortType::Results, false),
                ]
            }
            fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
                let v = ctx.take_input("in").ok_or("in")?;
                ctx.set_output("a", v); // la branche `b` n'est pas prise
                Ok(())
            }
        }
        let monter = || {
            let mut g = DataflowGraph::new();
            g.add_node(Box::new(SourceNode { name: "src".into(), results: vec![test_result("pris")] })).unwrap();
            g.add_node(Box::new(Aiguillage)).unwrap();
            g.add_node(Box::new(PassthroughNode { name: "pa".into() })).unwrap();
            g.add_node(Box::new(PassthroughNode { name: "pb".into() })).unwrap();
            g.add_node(Box::new(PassthroughNode { name: "pb2".into() })).unwrap();
            g.add_node(Box::new(FuseResultsNode::new("fuse"))).unwrap();
            g.connect("src", "out", "aiguillage", "in").unwrap();
            g.connect("aiguillage", "a", "pa", "in").unwrap();
            g.connect("aiguillage", "b", "pb", "in").unwrap();
            g.connect("pb", "out", "pb2", "in").unwrap();
            g.connect("pa", "out", "fuse", "signals").unwrap();
            g.connect("pb2", "out", "fuse", "signals").unwrap();
            g
        };

        // En direct, avec le rapport.
        let mut g = monter();
        let (output, report): (_, ExecutionReport) = DataflowRuntime::new(20)
            .execute_with_report(&mut g)
            .expect("une branche non prise ne tue plus le run");
        let fusion = output.get("fuse", "results").unwrap().downcast::<Vec<UnifiedResult>>().unwrap();
        assert_eq!(fusion.len(), 1, "la seule branche prise arrive à la fusion");
        let statut = |n: &str| report.nodes.iter().find(|r| r.name == n).map(|r| r.status.clone());
        for saute in ["pb", "pb2"] {
            match statut(saute) {
                Some(NodeStatus::Skipped { reason }) => assert!(
                    reason.contains("in"),
                    "la raison nomme l'entrée sans donnée : {reason}"
                ),
                autre => panic!("{saute} doit être sauté et dit, rendu : {autre:?}"),
            }
        }
        assert!(matches!(statut("pa"), Some(NodeStatus::Completed)));
        assert!(matches!(statut("fuse"), Some(NodeStatus::Completed)));
        // La sortie le dit aussi, sans le rapport : c'est ce que lit
        // `GraphToolError::NotTaken` pour un résultat dont la branche n'a pas
        // été prise.
        assert!(
            output.skip_reason("pb2").is_some_and(|r| r.contains("pb.out")),
            "{:?}",
            output.skip_reason("pb2")
        );
        assert!(output.skip_reason("pa").is_none());

        // Avec points de reprise : le run finit aussi.
        let mut g = monter();
        let store = MockCheckpointStore::new();
        let output = DataflowRuntime::new(20)
            .execute_with_checkpoint(&mut g, &store, "branche")
            .expect("avec points de reprise aussi");
        let fusion = output.get("fuse", "results").unwrap().downcast::<Vec<UnifiedResult>>().unwrap();
        assert_eq!(fusion.len(), 1);
    }

    /// **Une sortie requise doit émettre** (11 octobre 2026). Un nœud qui
    /// déclare une sortie requise et finit sans la poser est en faute — dit
    /// comme tel, avec le nom du port. Avant : il finissait « Completed » et
    /// l'aval s'interbloquait (ou, avec le saut, aurait été sauté comme une
    /// branche non prise). Seule une sortie OPTIONNELLE vide fait sauter.
    #[test]
    fn une_sortie_requise_non_posee_est_une_faute_du_noeud() {
        struct Oublieux;
        impl Node for Oublieux {
            fn name(&self) -> &str { "oublieux" }
            fn node_type(&self) -> &'static str { "Oublieux" }
            fn outputs(&self) -> Vec<PortDef> {
                vec![PortDef::value("out", PortType::Results, true)]
            }
            fn execute(&mut self, _: &mut NodeContext) -> Result<(), String> { Ok(()) }
        }
        let mut g = DataflowGraph::new();
        g.add_node(Box::new(Oublieux)).unwrap();
        g.add_node(Box::new(PassthroughNode { name: "aval".into() })).unwrap();
        g.connect("oublieux", "out", "aval", "in").unwrap();
        let erreur = DataflowRuntime::new(20)
            .execute(&mut g)
            .err()
            .expect("une sortie requise non posée est une faute, pas un saut");
        assert!(
            erreur.contains("oublieux") && erreur.contains("sortie requise non posée (out)"),
            "{erreur}"
        );
    }

    /// **`RunStarted` dit la cellule de SA requête** (11 octobre 2026, pour la
    /// marche 1 bis de l'arbre principal) : sous un hôte à plusieurs cellules,
    /// le bus peut être partagé, et sa cellule ne dit pas où le run a tourné.
    /// Le service `scope`, quand il est là, passe avant la cellule du bus.
    #[test]
    fn run_started_dit_la_cellule_de_sa_requete() {
        use crate::scope::Scope;
        let cellule_du_bus = Scope { org: "bus".into(), project: "p".into() };
        let cellule_de_la_requete = Scope { org: "requete".into(), project: "p".into() };
        let bus = Arc::new(crate::events::EventBus::new(16).in_scope(&cellule_du_bus));
        let mut rx = bus.subscribe(crate::events::topic::DATAFLOW);
        let mut services = crate::dataflow::services::ServiceRegistry::new();
        services.register("event_bus", bus.clone());
        services.register("scope", cellule_de_la_requete.clone());
        let mut g = DataflowGraph::new();
        g.add_node(Box::new(SourceNode { name: "src".into(), results: vec![test_result("x")] })).unwrap();
        DataflowRuntime::with_services_arc(20, Arc::new(services)).execute(&mut g).unwrap();
        let cellule = std::iter::from_fn(|| rx.try_recv().ok())
            .find_map(|e| match e {
                crate::events::Event::RunStarted { scope, .. } => Some(scope),
                _ => None,
            })
            .expect("un RunStarted publié");
        assert_eq!(cellule, Some(cellule_de_la_requete), "la cellule de la requête, pas celle du bus");
    }

    #[test]
    fn runtime_linear_pipeline() {
        let mut graph = DataflowGraph::new();
        graph
            .add_node(Box::new(SourceNode {
                name: "source".into(),
                results: vec![test_result("u1")],
            }))
            .unwrap();
        graph
            .add_node(Box::new(PassthroughNode {
                name: "pass".into(),
            }))
            .unwrap();
        graph
            .add_node(Box::new(SinkNode {
                name: "sink".into(),
            }))
            .unwrap();
        graph.connect("source", "out", "pass", "in").unwrap();
        graph.connect("pass", "out", "sink", "in").unwrap();

        let runtime = DataflowRuntime::new(10);
        let mut rx = runtime.subscribe();
        let _output = runtime.execute(&mut graph).unwrap();

        // Verify execution completed (all nodes ran without errors)
        // Consumed intermediate outputs are removed from DataflowOutput,
        // so we verify via events instead.
        let mut completed_nodes = Vec::new();
        while let Ok(event) = rx.try_recv() {
            if let DataflowEvent::NodeCompleted { node, .. } = event {
                completed_nodes.push(node);
            }
        }
        assert!(completed_nodes.contains(&"source".to_string()));
        assert!(completed_nodes.contains(&"pass".to_string()));
        assert!(completed_nodes.contains(&"sink".to_string()));
    }

    #[test]
    fn runtime_fanout() {
        let mut graph = DataflowGraph::new();
        graph
            .add_node(Box::new(SourceNode {
                name: "source".into(),
                results: vec![test_result("u1")],
            }))
            .unwrap();
        graph
            .add_node(Box::new(SinkNode {
                name: "sink_a".into(),
            }))
            .unwrap();
        graph
            .add_node(Box::new(SinkNode {
                name: "sink_b".into(),
            }))
            .unwrap();
        graph.connect("source", "out", "sink_a", "in").unwrap();
        graph.connect("source", "out", "sink_b", "in").unwrap();

        let runtime = DataflowRuntime::new(10);
        // Fan-out: source.out goes to both sink_a and sink_b.
        // Both consume it, so it's removed from DataflowOutput.
        // Successful execution (no error) confirms fan-out worked.
        let _output = runtime.execute(&mut graph).unwrap();
    }

    #[test]
    fn runtime_fanin() {
        // Two sources feed into same input port of a sink
        struct DualInputSink;

        
        impl Node for DualInputSink {
            fn node_type(&self) -> &'static str {
                "DualInputSink"
            }
            fn name(&self) -> &str {
                "merge_sink"
            }
            fn inputs(&self) -> Vec<PortDef> {
                vec![PortDef::value("in", PortType::Results, true)]
            }
            fn outputs(&self) -> Vec<PortDef> {
                vec![PortDef::value("out", PortType::Results, false)]
            }
            fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
                if let Some(v) = ctx.take_input("in") {
                    ctx.set_output("out", v);
                }
                Ok(())
            }
        }

        let mut graph = DataflowGraph::new();
        graph
            .add_node(Box::new(SourceNode {
                name: "src_a".into(),
                results: vec![test_result("a1")],
            }))
            .unwrap();
        graph
            .add_node(Box::new(SourceNode {
                name: "src_b".into(),
                results: vec![test_result("b1"), test_result("b2")],
            }))
            .unwrap();
        graph.add_node(Box::new(DualInputSink)).unwrap();
        graph.connect("src_a", "out", "merge_sink", "in").unwrap();
        graph.connect("src_b", "out", "merge_sink", "in").unwrap();

        let runtime = DataflowRuntime::new(10);
        let output = runtime.execute(&mut graph).unwrap();

        let val = output.get("merge_sink", "out").unwrap();
        if let Some(r) = val.downcast::<Vec<UnifiedResult>>() {
            assert_eq!(r.len(), 3); // 1 from a + 2 from b
        } else {
            panic!("expected Results");
        }
    }

    #[test]
    fn runtime_tap_specific_edge() {
        let mut graph = DataflowGraph::new();
        graph
            .add_node(Box::new(SourceNode {
                name: "source".into(),
                results: vec![test_result("u1"), test_result("u2")],
            }))
            .unwrap();
        graph
            .add_node(Box::new(SinkNode {
                name: "sink".into(),
            }))
            .unwrap();
        graph.connect("source", "out", "sink", "in").unwrap();

        let mut runtime = DataflowRuntime::new(10);
        let mut tap_rx = runtime.tap("source", "out", "sink", "in");
        runtime.execute(&mut graph).unwrap();

        let event = tap_rx.try_recv().unwrap();
        assert_eq!(event.from_node, "source");
        assert_eq!(event.to_node, "sink");
        if let Some(r) = event.value.downcast::<Vec<UnifiedResult>>() {
            assert_eq!(r.len(), 2);
        } else {
            panic!("expected Results in tap event");
        }
    }

    #[test]
    fn runtime_tap_all() {
        let mut graph = DataflowGraph::new();
        graph
            .add_node(Box::new(SourceNode {
                name: "source".into(),
                results: vec![test_result("u1")],
            }))
            .unwrap();
        graph
            .add_node(Box::new(PassthroughNode {
                name: "pass".into(),
            }))
            .unwrap();
        graph
            .add_node(Box::new(SinkNode {
                name: "sink".into(),
            }))
            .unwrap();
        graph.connect("source", "out", "pass", "in").unwrap();
        graph.connect("pass", "out", "sink", "in").unwrap();

        let mut runtime = DataflowRuntime::new(10);
        let mut tap_rx = runtime.tap_all();
        runtime.execute(&mut graph).unwrap();

        // Should have 2 tap events (source→pass, pass→sink)
        let ev1 = tap_rx.try_recv().unwrap();
        let ev2 = tap_rx.try_recv().unwrap();
        assert_eq!(ev1.from_node, "source");
        assert_eq!(ev2.from_node, "pass");
    }

    #[test]
    fn runtime_execute_with_report() {
        let mut graph = DataflowGraph::new();
        graph
            .add_node(Box::new(SourceNode {
                name: "source".into(),
                results: vec![test_result("u1")],
            }))
            .unwrap();
        graph
            .add_node(Box::new(SinkNode {
                name: "sink".into(),
            }))
            .unwrap();
        graph.connect("source", "out", "sink", "in").unwrap();

        let runtime = DataflowRuntime::new(10);
        let (_output, report) = runtime.execute_with_report(&mut graph).unwrap();

        assert_eq!(report.nodes.len(), 2);
        assert!(matches!(
            report.status,
            super::super::report::ExecutionStatus::Completed
        ));
        assert!(report.total_duration_ms < 1000); // sanity check
        assert_eq!(report.edges.len(), 1);
        assert_eq!(report.edges[0].from_node, "source");
    }

    // ── Checkpoint tests ────────────────────────────────────────────────

    mod checkpoint_tests {
        use super::*;
        use crate::dataflow::checkpoint_store::MockCheckpointStore;
        use crate::dataflow::checkpoint::{
            CheckpointExecutionStatus, NodeCheckpointStatus,
        };

        /// Trigger node that emits Empty (checkpointable).
        struct TriggerNode {
            name: String,
        }

        
        impl Node for TriggerNode {
            fn name(&self) -> &str {
                &self.name
            }
            fn node_type(&self) -> &'static str {
                "TriggerNode"
            }
            fn inputs(&self) -> Vec<PortDef> {
                vec![]
            }
            fn outputs(&self) -> Vec<PortDef> {
                vec![PortDef::value("done", PortType::Empty, false)]
            }
            fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
                ctx.set_output("done", PortValue::Trigger);
                Ok(())
            }
        }

        /// Receiver node that accepts a trigger.
        struct ReceiverNode {
            name: String,
        }

        
        impl Node for ReceiverNode {
            fn name(&self) -> &str {
                &self.name
            }
            fn node_type(&self) -> &'static str {
                "ReceiverNode"
            }
            fn inputs(&self) -> Vec<PortDef> {
                vec![PortDef::value("trigger", PortType::Empty, true)]
            }
            fn outputs(&self) -> Vec<PortDef> {
                vec![PortDef::value("done", PortType::Empty, false)]
            }
            fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
                let _ = ctx.take_input("trigger");
                ctx.set_output("done", PortValue::Trigger);
                Ok(())
            }
        }

        /// Node that fails on first call, succeeds on second.
        struct FailOnceNode {
            name: String,
            fail: bool,
        }

        
        impl Node for FailOnceNode {
            fn name(&self) -> &str {
                &self.name
            }
            fn node_type(&self) -> &'static str {
                "FailOnceNode"
            }
            fn inputs(&self) -> Vec<PortDef> {
                vec![PortDef::value("trigger", PortType::Empty, false)]
            }
            fn outputs(&self) -> Vec<PortDef> {
                vec![PortDef::value("done", PortType::Empty, false)]
            }
            fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
                if self.fail {
                    self.fail = false;
                    Err("simulated crash".to_string())
                } else {
                    ctx.set_output("done", PortValue::Trigger);
                    Ok(())
                }
            }
        }

        #[test]
        fn checkpoint_full_execution() {
            let store = MockCheckpointStore::new();

            let mut graph = DataflowGraph::new();
            graph.add_node(Box::new(TriggerNode { name: "trigger".into() })).unwrap();
            graph.add_node(Box::new(ReceiverNode { name: "receiver".into() })).unwrap();
            graph.connect("trigger", "done", "receiver", "trigger").unwrap();

            let runtime = DataflowRuntime::new(10);
            let output = runtime
                .execute_with_checkpoint(&mut graph, &store, "exec-full")
                .unwrap();

            // "trigger.done" is consumed by "receiver", so it's removed from output.
            // "receiver.done" is terminal (no downstream consumer).
            assert!(output.get("receiver", "done").is_some());

            let cp = store.load_execution("exec-full").unwrap().unwrap();
            assert_eq!(cp.status, CheckpointExecutionStatus::Completed);
        }

        #[test]
        fn checkpoint_resume_after_failure() {
            let store = MockCheckpointStore::new();

            // First run: trigger succeeds, crasher fails
            {
                let mut graph = DataflowGraph::new();
                graph.add_node(Box::new(TriggerNode { name: "trigger".into() })).unwrap();
                graph
                    .add_node(Box::new(FailOnceNode {
                        name: "crasher".into(),
                        fail: true,
                    }))
                    .unwrap();
                graph.connect("trigger", "done", "crasher", "trigger").unwrap();

                let runtime = DataflowRuntime::new(10);
                let err = runtime
                    .execute_with_checkpoint(&mut graph, &store, "exec-resume")
                    .unwrap_err();
                assert!(err.contains("simulated crash"));
            }

            // Check store: execution failed, trigger completed, crasher failed
            let cp = store.load_execution("exec-resume").unwrap().unwrap();
            assert_eq!(cp.status, CheckpointExecutionStatus::Failed);
            assert_eq!(cp.nodes["trigger"].status, NodeCheckpointStatus::Completed);
            assert_eq!(cp.nodes["crasher"].status, NodeCheckpointStatus::Failed);

            // Reset for resume
            store.mutate("exec-resume", |cp| {
                cp.status = CheckpointExecutionStatus::Running;
                let crasher = cp.nodes.get_mut("crasher").unwrap();
                crasher.status = NodeCheckpointStatus::Pending;
                crasher.error = None;
            });

            // Second run: should skip trigger, re-execute crasher (succeeds)
            {
                let mut graph = DataflowGraph::new();
                graph.add_node(Box::new(TriggerNode { name: "trigger".into() })).unwrap();
                graph
                    .add_node(Box::new(FailOnceNode {
                        name: "crasher".into(),
                        fail: false,
                    }))
                    .unwrap();
                graph.connect("trigger", "done", "crasher", "trigger").unwrap();

                let runtime = DataflowRuntime::new(10);
                let mut rx = runtime.subscribe();
                let output = runtime
                    .execute_with_checkpoint(&mut graph, &store, "exec-resume")
                    .unwrap();

                assert!(output.get("crasher", "done").is_some());

                // Should have emitted CheckpointResumed for trigger
                let mut events = Vec::new();
                while let Ok(ev) = rx.try_recv() {
                    events.push(ev);
                }
                let resumed = events.iter().any(|e| {
                    matches!(e, DataflowEvent::CheckpointResumed { node, .. } if node == "trigger")
                });
                assert!(resumed, "should emit CheckpointResumed for trigger");
            }

            let cp = store.load_execution("exec-resume").unwrap().unwrap();
            assert_eq!(cp.status, CheckpointExecutionStatus::Completed);
        }

        #[test]
        fn checkpoint_graph_hash_mismatch() {
            let store = MockCheckpointStore::new();

            // First run
            {
                let mut graph = DataflowGraph::new();
                graph.add_node(Box::new(TriggerNode { name: "trigger".into() })).unwrap();

                let runtime = DataflowRuntime::new(10);
                runtime
                    .execute_with_checkpoint(&mut graph, &store, "exec-hash")
                    .unwrap();
            }

            // Reset to Running
            store.mutate("exec-hash", |cp| {
                cp.status = CheckpointExecutionStatus::Running;
            });

            // Second run with different graph → hash mismatch
            {
                let mut graph = DataflowGraph::new();
                graph.add_node(Box::new(TriggerNode { name: "trigger".into() })).unwrap();
                graph.add_node(Box::new(ReceiverNode { name: "extra".into() })).unwrap();
                graph.connect("trigger", "done", "extra", "trigger").unwrap();

                let runtime = DataflowRuntime::new(10);
                let err = runtime
                    .execute_with_checkpoint(&mut graph, &store, "exec-hash")
                    .unwrap_err();
                assert!(err.contains("graph_hash mismatch"));
            }
        }

        #[test]
        fn checkpoint_already_completed_is_noop() {
            let store = MockCheckpointStore::new();

            let mut graph = DataflowGraph::new();
            graph.add_node(Box::new(TriggerNode { name: "trigger".into() })).unwrap();

            let runtime = DataflowRuntime::new(10);
            runtime
                .execute_with_checkpoint(&mut graph, &store, "exec-done")
                .unwrap();

            // Second call → no-op
            let mut graph2 = DataflowGraph::new();
            graph2.add_node(Box::new(TriggerNode { name: "trigger".into() })).unwrap();
            let output = runtime
                .execute_with_checkpoint(&mut graph2, &store, "exec-done")
                .unwrap();

            assert!(output.get("trigger", "done").is_none());
        }

        /// Un nœud qui reçoit un lot d'entités et le passe, ou meurt une fois.
        struct PassBatchNode {
            name: String,
            fail_once: bool,
            recus: std::sync::Arc<std::sync::atomic::AtomicUsize>,
        }

        impl Node for PassBatchNode {
            fn name(&self) -> &str {
                &self.name
            }
            fn node_type(&self) -> &'static str {
                "PassBatchNode"
            }
            fn inputs(&self) -> Vec<PortDef> {
                vec![PortDef::value("entities", PortType::Entities, true)]
            }
            fn outputs(&self) -> Vec<PortDef> {
                vec![PortDef::value("out", PortType::Entities, false)]
            }
            fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
                if self.fail_once {
                    self.fail_once = false;
                    return Err("panne simulée".into());
                }
                let value = ctx.take_input("entities").ok_or("entrée absente")?;
                let n = value.downcast::<crate::dataflow::port::BatchPayload>().map(|p| p.count()).unwrap_or(0);
                self.recus.store(n, std::sync::atomic::Ordering::Relaxed);
                ctx.set_output("out", value);
                Ok(())
            }
        }

        fn lot_d_entites(n: usize) -> PortValue {
            use crate::dataflow::port::BatchPayload;
            use crate::records::EntityRecord;
            let records: Vec<EntityRecord> = (0..n)
                .map(|i| {
                    let mut data = std::collections::BTreeMap::new();
                    data.insert("_uuid".to_string(), crate::connection::CypherValue::String(format!("u{i}")));
                    data.insert("texte".to_string(), crate::connection::CypherValue::String(format!("ligne « {i} », avec\nun saut")));
                    EntityRecord::deja_resolu("T".into(), data, &format!("u{i}"))
                })
                .collect();
            PortValue::new(BatchPayload::new(PortType::Entities, records))
        }

        /// **Un lot se checkpointe en octets, pas en JSON, et se reprend.**
        /// Le premier nœud passe, le second meurt ; à la reprise, le premier
        /// est sauté et le second reçoit le lot entier, relu depuis les octets.
        #[test]
        fn un_lot_se_checkpointe_en_octets_et_se_reprend() {
            let store = MockCheckpointStore::new();
            let n = 6_000;
            let recus = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));

            let mut graph = DataflowGraph::new();
            graph.add_node(Box::new(PassBatchNode { name: "pass".into(), fail_once: false, recus: recus.clone() })).unwrap();
            graph.add_node(Box::new(PassBatchNode { name: "suite".into(), fail_once: true, recus: recus.clone() })).unwrap();
            graph.connect("pass", "out", "suite", "entities").unwrap();
            graph.set_initial_input("pass", "entities", lot_d_entites(n));

            let runtime = DataflowRuntime::new(10);
            let err = runtime.execute_with_checkpoint(&mut graph, &store, "exec-octets").unwrap_err();
            assert!(err.contains("panne simulée"), "{err}");

            let cp = store.load_execution("exec-octets").unwrap().unwrap();
            let entree = &cp.initial_inputs["pass"]["entities"];
            assert!(entree.data_json.is_none() && entree.data_bytes.is_some(), "le lot voyage en octets");
            assert_eq!(entree.record_count, Some(n));
            assert_eq!(cp.nodes["pass"].status, NodeCheckpointStatus::Completed);

            recus.store(0, std::sync::atomic::Ordering::Relaxed);
            let mut graph2 = DataflowGraph::new();
            graph2.add_node(Box::new(PassBatchNode { name: "pass".into(), fail_once: false, recus: recus.clone() })).unwrap();
            graph2.add_node(Box::new(PassBatchNode { name: "suite".into(), fail_once: false, recus: recus.clone() })).unwrap();
            graph2.connect("pass", "out", "suite", "entities").unwrap();
            runtime.execute_with_checkpoint(&mut graph2, &store, "exec-octets").unwrap();
            assert_eq!(recus.load(std::sync::atomic::Ordering::Relaxed), n, "le second nœud a reçu le lot relu");
            let cp = store.load_execution("exec-octets").unwrap().unwrap();
            assert_eq!(cp.status, CheckpointExecutionStatus::Completed);
        }

        /// **En mode opérations, le checkpoint ne garde que les entrées** :
        /// aucun état de nœud, et la reprise rejoue le graphe entier.
        #[test]
        fn en_mode_operations_la_reprise_rejoue_tout() {
            use crate::config::CheckpointMode;
            let store = MockCheckpointStore::new();
            let n = 50;
            let recus = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let passes = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));

            let mut graph = DataflowGraph::new();
            graph.add_node(Box::new(PassBatchNode { name: "pass".into(), fail_once: false, recus: passes.clone() })).unwrap();
            graph.add_node(Box::new(PassBatchNode { name: "suite".into(), fail_once: true, recus: recus.clone() })).unwrap();
            graph.connect("pass", "out", "suite", "entities").unwrap();
            graph.set_initial_input("pass", "entities", lot_d_entites(n));

            let runtime = DataflowRuntime::new(10);
            let err = runtime.execute_with_checkpoint_mode(&mut graph, &store, "exec-ops", CheckpointMode::Operations).unwrap_err();
            assert!(err.contains("panne simulée"), "{err}");
            assert_eq!(passes.load(std::sync::atomic::Ordering::Relaxed), n, "le premier nœud a tourné");

            let cp = store.load_execution("exec-ops").unwrap().unwrap();
            assert_eq!(cp.initial_inputs["pass"]["entities"].record_count, Some(n), "les entrées sont gardées");
            assert!(
                cp.nodes.values().all(|nc| nc.status != NodeCheckpointStatus::Completed),
                "aucun nœud n'est réputé fait"
            );

            passes.store(0, std::sync::atomic::Ordering::Relaxed);
            let mut graph2 = DataflowGraph::new();
            graph2.add_node(Box::new(PassBatchNode { name: "pass".into(), fail_once: false, recus: passes.clone() })).unwrap();
            graph2.add_node(Box::new(PassBatchNode { name: "suite".into(), fail_once: false, recus: recus.clone() })).unwrap();
            graph2.connect("pass", "out", "suite", "entities").unwrap();
            runtime.execute_with_checkpoint_mode(&mut graph2, &store, "exec-ops", CheckpointMode::Operations).unwrap();
            assert_eq!(passes.load(std::sync::atomic::Ordering::Relaxed), n, "le premier nœud est rejoué, pas sauté");
            assert_eq!(recus.load(std::sync::atomic::Ordering::Relaxed), n, "le second reçoit le lot");
        }
    }
}

#[cfg(test)]
#[path = "runtime/timings_tests.rs"]
mod timings_tests;
