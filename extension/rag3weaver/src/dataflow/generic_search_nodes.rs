//! Generic search nodes for composable search pipelines.
//!
//! Each node wraps a primitive from [`search`](crate::search) and can be composed
//! via Mermaid templates to build custom search pipelines (BM25-only, vector-only,
//! hybrid, hybrid+sparse) without modifying Rust code.
//!
//! - [`SearchSourceNode`] — resolves SearchTarget + emits Query
//! - [`VectorSearchNode`] — vector similarity search on chunk embeddings
//! - [`BM25SearchNode`] — full-text BM25 search with highlight→chunk resolution
//! - [`SparseSearchNode`] — sparse vector search (SPLADE/BGE-M3)
//! - [`FuseResultsNode`] — fusion N-aire de signaux étiquetés (RRF ou pondérée)
//! - [`RerankNode`] — cross-encoder sur la tête des résultats
//! - [`ResolveParentNode`] — resolve chunks → parent entities with data enrichment
//!
//! # Signaux étiquetés
//!
//! Chaque nœud de recherche étiquette ses résultats (`UnifiedResult::signal`)
//! avec son nom, ou la config `signal`. `FuseResultsNode` accepte en plus de
//! ses trois ports historiques (`vector`, `bm25`, `sparse`) un port `signals`
//! en fan-in : N branches y arrivent concaténées, et sont retrouvées par leur
//! étiquette. La pondération est alors une topologie et des poids nommés —
//! deux BM25 sur deux champs, un vecteur, un reranker en `boost` — au lieu
//! d'un réglage figé dans la configuration du catalogue.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use std::sync::Mutex;

use crate::catalog::Catalog;
use crate::embedder::{DualEmbedder, Embedder, SparseEmbedder};
use crate::reranker::{passage_text, Reranker};
use crate::search::{
    embed_query, fuse_signals,
    search_bm25_chunked, search_vector_via_backend, BM25Mode,
    FusionConfig, FusionStrategy, ResultMode, SearchOptions, SearchResult, SearchTarget,
    SignalConfig, SignalRole, DEFAULT_RRF_K,
};
use crate::search_strategy::UnifiedResult;

use super::node::{Node, NodeContext};
use super::port::{take_or_clone, PortDef, PortValue, QueryPayload};
use super::services::ConnService;

// ─── Le statut d'une branche de signal (repli par branche, 5 octobre 2026) ──

/// **Ce qu'une branche de signal a rendu**, émis sur le port `status` de
/// chaque nœud de signal — TOUJOURS, « disponible » compris : l'exécution se
/// lit nœud par nœud, dans ce que le nœud a rendu, jamais dans un registre à
/// côté (la règle des ports de la vision). `FuseResultsNode` les lit en
/// fan-in : toutes les branches actives tombées, c'est une erreur — pas un
/// résultat vide.
#[derive(Debug, Clone, PartialEq)]
pub struct SignalBranchStatus {
    /// L'étiquette de fusion de la branche (« vector », « bm25 », « sparse »
    /// ou le `signal` déclaré du nœud).
    pub label: String,
    pub state: BranchState,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BranchState {
    /// La branche a répondu (même avec zéro résultat : un zéro légitime).
    Available,
    /// Le signal n'existe pas ici pour une raison connue : modèle absent,
    /// index jamais bâti, en retard sur sa table, plein texte en rebâti.
    NotAvailable(String),
    /// La branche a échoué sur une erreur du moteur.
    Failed(String),
}

impl SignalBranchStatus {
    /// Le message pour l'agent, en anglais comme le rendu : « dense signal
    /// is not available: … » / « text signal failed: … ».
    pub fn message(&self, mot: &str) -> Option<String> {
        match &self.state {
            BranchState::Available => None,
            BranchState::NotAvailable(raison) => {
                Some(format!("{mot} signal is not available: {raison}"))
            }
            BranchState::Failed(raison) => Some(format!("{mot} signal failed: {raison}")),
        }
    }

    pub fn tombee(&self) -> bool {
        !matches!(self.state, BranchState::Available)
    }
}

/// La chute d'une branche, classée au site de l'erreur.
enum Chute {
    Indisponible(String),
    Echec(String),
}

/// **Combien un signal attend le catalogue vivant** quand sa poignée manque
/// à la vue. Une écriture brève (la poignée qui s'ouvre, un lot de la montre)
/// se laisse finir ; une indexation longue ne fait pas attendre la recherche
/// au-delà.
pub(crate) const ATTENTE_DE_LA_POIGNEE: std::time::Duration = std::time::Duration::from_millis(1500);

/// La raison d'une branche dont la poignée manque parce qu'une écriture tient
/// le catalogue au-delà de [`ATTENTE_DE_LA_POIGNEE`].
fn absent_pendant_l_indexation(signal: &str) -> String {
    format!(
        "{signal} absent : indexation en cours (une écriture tient le catalogue depuis plus de {} ms ; \
         l'index s'ouvrira à sa sortie, la recherche suivante l'aura)",
        ATTENTE_DE_LA_POIGNEE.as_millis()
    )
}

/// **How long a `Strict` search waits for the catalog** before it answers « occupé » (ticket « un appel d'outil attend
/// derrière un index sans le dire »): `Strict` empties the queue first, under the lock, and an index holds that lock
/// during its whole text phase. A call never stays open without a word.
pub(crate) const ATTENTE_DU_STRICT: std::time::Duration = std::time::Duration::from_secs(10);

/// **The catalog's lock for a `Strict` search**, waited at most `attente`; beyond, a refusal that says the catalog is
/// busy, since when, and what to do instead.
pub(crate) fn garde_strict(c: &Mutex<Catalog>, attente: std::time::Duration) -> Result<std::sync::MutexGuard<'_, Catalog>, String> {
    let debut = std::time::Instant::now();
    loop {
        match c.try_lock() {
            Ok(g) => return Ok(g),
            Err(std::sync::TryLockError::Poisoned(p)) => return Ok(p.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) if debut.elapsed() < attente => std::thread::sleep(std::time::Duration::from_millis(20)),
            Err(std::sync::TryLockError::WouldBlock) => {
                return Err(format!(
                    "occupé : une écriture (une indexation) tient le catalogue depuis plus de {} s ; `Strict` attend que la \
                     file soit vidée sous ce verrou. Relancer plus tard, ou chercher sans `Strict` : la réponse vient alors de \
                     l'état validé, et dit ce qui reste en file",
                    attente.as_secs_f64().ceil() as u64
                ))
            }
        }
    }
}

/// **Le catalogue vivant, pour la poignée qui manque à la vue** (25 octobre
/// 2026 : la première recherche après l'ouverture de l'IDE perdait le plein
/// texte, ouvert sous le verrou que la montre tenait). Sans vue, on attend
/// comme avant (L4) ; par la vue, un court instant borné : `None` si
/// l'écriture tient encore, et la branche le dit.
fn catalogue_vivant(c: &Mutex<Catalog>, par_la_vue: bool) -> Option<std::sync::MutexGuard<'_, Catalog>> {
    if !par_la_vue {
        return Some(c.lock().unwrap_or_else(|p| p.into_inner())); // L4 : repli sans vue
    }
    let fin = std::time::Instant::now() + ATTENTE_DE_LA_POIGNEE;
    loop {
        match c.try_lock() {
            Ok(g) => return Some(g),
            Err(std::sync::TryLockError::Poisoned(p)) => return Some(p.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) if std::time::Instant::now() < fin => {
                std::thread::sleep(std::time::Duration::from_millis(20))
            }
            Err(std::sync::TryLockError::WouldBlock) => return None,
        }
    }
}

/// **Le repli d'un nœud de signal** : en mode par défaut, la branche tombée
/// rend une liste vide, son statut sur le port `status`, et le DIT
/// (`ctx.warn` → les warnings du résultat) — jamais un repli muet. En mode
/// strict (`SearchOptions.strict_signals`), l'erreur d'origine, entière,
/// comme avant le 5 octobre.
fn replier_la_branche(
    ctx: &mut NodeContext,
    strict: bool,
    label: &str,
    mot: &str,
    query: &str,
    target: &str,
    signals: crate::search::SearchSignals,
    chute: Chute,
) -> Result<(), String> {
    let (etat, erreur) = match chute {
        Chute::Indisponible(r) => (BranchState::NotAvailable(r.clone()), r),
        Chute::Echec(r) => (BranchState::Failed(r.clone()), r),
    };
    if strict {
        return Err(erreur);
    }
    let status = SignalBranchStatus { label: label.to_string(), state: etat };
    let message = status.message(mot).unwrap_or_default();
    // `ctx.warn` reste dans le journal du nœud ; ce qui touche à la justesse
    // du résultat passe par la MÉTA — un repli muet pour l'appelant serait
    // exactement ce que la décision interdit.
    ctx.warn(&message);
    ctx.set_output("results", PortValue::new(Vec::<UnifiedResult>::new()));
    ctx.set_output("status", PortValue::new(vec![status]));
    ctx.set_output(
        "meta",
        PortValue::new(crate::search::SearchMeta {
            query: query.to_string(),
            target: target.to_string(),
            signals,
            consistency: crate::search::Consistency::default(),
            partial: true,
            pending_count: 0,
            vector_count: 0,
            bm25_count: 0,
            sparse_count: 0,
            fused_count: 0,
            reranked_count: 0,
            warnings: vec![message],
            search_time_ms: 0,
            diagnostics: None,
        }),
    );
    Ok(())
}

/// **L'index vectoriel se lit-il, dans la transaction de l'appel ?** (ticket
/// 2026-10-25-un-signal-en-panne-fait-tomber-la-recherche-hybride-entiere).
/// `None` s'il se lit ; sinon la chute de la branche dense, indisponible et
/// non en échec. La question passe par le catalogue du moteur, qui ne peut pas
/// échouer au binder : lire l'index absent, lui, condamnait la transaction en
/// lecture que partagent tous les signaux de l'appel (L6), et le plein texte
/// tombait avec. La question elle-même est sans paramètre : une requête qui
/// échoue à l'analyse condamne l'instantané de la même façon. La raison vient
/// du drapeau que pose le rattrapage
/// (`Catalog::ajuster_l_index_pour_le_retard`), lu dans le même instantané.
fn index_vectoriel_illisible(
    conn: &dyn crate::connection::DbConnection,
    dialect: &dyn crate::dialect::SchemaDialect,
    table: &str,
    index: &str,
) -> Option<Chute> {
    let requete = dialect.vector_index_listing()?;
    let resultat = match conn.execute(&requete) {
        Ok(r) => r,
        Err(e) => return Some(Chute::Echec(format!("VectorSearchNode: vector index check failed: {e}"))),
    };
    // Les colonnes se lisent par leur nom : `RETURN *` rend toutes celles de
    // SHOW_INDEXES, et la lib du format 43 y ajoute `state` (l'état de
    // construction d'un index). Une lib d'avant ne l'a pas : l'index est alors
    // prêt dès qu'il est là, comme avant. Sans `table_name` ni `index_name`, on
    // ne sait rien : un échec nommé, pas un index cru absent.
    let colonne = |nom: &str| resultat.columns.iter().position(|c| c == nom);
    let (Some(col_table), Some(col_index)) = (colonne("table_name"), colonne("index_name")) else {
        return Some(Chute::Echec(format!(
            "VectorSearchNode: vector index check failed: SHOW_INDEXES has no table_name or index_name column ({:?})",
            resultat.columns
        )));
    };
    let (col_chargee, col_etat) = (colonne("extension_loaded"), colonne("state"));
    let ligne = resultat.rows.iter().find(|l| {
        l.get(col_table).and_then(|v| v.as_str()) == Some(table) && l.get(col_index).and_then(|v| v.as_str()) == Some(index)
    });
    let lisible = ligne.map(|l| {
        let chargee = col_chargee.and_then(|c| l.get(c)).and_then(|v| v.as_bool()).unwrap_or(true);
        let etat = col_etat.and_then(|c| l.get(c)).and_then(|v| v.as_str()).unwrap_or("READY").to_string();
        (chargee, etat)
    });
    match lisible {
        Some((true, etat)) if etat == "READY" => None,
        Some((false, _)) => Some(Chute::Indisponible(format!(
            "the vector index `{index}` exists but its extension is not loaded — answering from the other signals"
        ))),
        // Sa construction n'a pas fini : le catalogue le rebâtit à l'ouverture
        // (le CREATE avec skip_if_exists le refuse par « is behind its table »).
        Some((true, etat)) if etat == "INCOMPLETE" => Some(Chute::Indisponible(format!(
            "the vector index `{index}` is incomplete and will be rebuilt — answering from the other signals"
        ))),
        // NOTED ou MAINTAINED, les deux autres états : un CREATE le construit.
        // L'entrée est visible, mais la recherche dense serait refusée (« is
        // under construction ») et condamnerait la transaction que partagent
        // les signaux de l'appel.
        Some((true, _)) => Some(Chute::Indisponible(format!(
            "the vector index `{index}` is under construction — answering from the other signals"
        ))),
        None => {
            let cle = format!("vector_index_dropped:{table}:{index}");
            let tombe = crate::catalog::Catalog::read_meta_key_on(dialect, conn, &cle).ok().flatten().is_some_and(|v| !v.is_empty());
            Some(Chute::Indisponible(if tombe {
                format!("the vector index `{index}` is dropped while its vectors catch up — answering from the other signals")
            } else {
                format!("the vector index `{index}` is missing — answering from the other signals")
            }))
        }
    }
}

/// Le statut « disponible », émis au succès d'une branche.
fn statut_disponible(ctx: &mut NodeContext, label: &str) {
    ctx.set_output(
        "status",
        PortValue::new(vec![SignalBranchStatus {
            label: label.to_string(),
            state: BranchState::Available,
        }]),
    );
}

// ─── SearchSourceNode ────────────────────────────────────────────────────────

/// Resolves a `SearchTarget` from the catalog and emits a Query with it.
///
/// Unlike [`KBQuerySourceNode`](super::search_nodes::KBQuerySourceNode) which emits
/// a raw query without resolving the target, this node resolves table/column names
/// so downstream nodes can use them directly.
pub struct SearchSourceNode {
    node_name: String,
    target_name: String,
    query: String,
    options: SearchOptions,
    mode: SearchMode,
    pub(super) require_index: bool,
    /// Only what this author wrote (23 November 2026): « me » is the agent the call is made for, given by the host.
    author: Option<String>,
}

/// Comment la recherche choisit entre l'index et les fichiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchMode {
    /// La source décide d'après l'état de l'index : jamais indexé → balayage
    /// des fichiers ; partiel → l'index, avec une ligne qui dit ce qui est
    /// prêt ; prêt → l'index, en silence. C'est le défaut : un agent n'a pas
    /// à savoir où en est l'indexation pour poser sa question.
    #[default]
    Auto,
    /// Toujours l'index, comme avant ce mode — aucun balayage, aucune ligne.
    Indexed,
    /// Toujours le balayage des fichiers, index ou pas.
    Scan,
}

impl SearchMode {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "auto" => Ok(Self::Auto),
            "indexed" => Ok(Self::Indexed),
            "scan" => Ok(Self::Scan),
            other => Err(format!("mode inconnu : '{other}' (auto | indexed | scan)")),
        }
    }
}

/// **La décision du mode auto**, pure : l'état lu (ou pas) et la présence
/// d'une source de fichiers donnent le mode et, quand quelque chose mérite
/// d'être dit, la ligne d'état. `None` en état veut dire « illisible ou
/// occupé » — une indexation qui tient le verrou, par exemple : on ne
/// l'attend jamais, on balaye. Quand tout est prêt, pas de ligne : le
/// silence est l'état normal, et la ligne rend sous « ⚠ ».
pub fn adaptive_search_decision(
    state: Option<crate::catalog::IndexState>,
    has_file_source: bool,
) -> (bool, Option<String>) {
    use crate::catalog::Level;
    let scan_line = |pourquoi: &str| {
        Some(format!(
            "{}{pourquoi} — réponse par balayage des fichiers (mots exacts seulement) ; \
             lancez `index` pour chercher par sens",
            crate::search::INDEX_STATUS_PREFIX
        ))
    };
    match state {
        None if has_file_source => (true, scan_line("occupé ou illisible")),
        None => (
            false,
            Some(format!(
                "{}état illisible — recherche sur ce qui est posé",
                crate::search::INDEX_STATUS_PREFIX
            )),
        ),
        Some(s) => match (s.text, s.vectors) {
            (Level::Never, _) if has_file_source => (true, scan_line("jamais construit")),
            (Level::Never, _) => (
                false,
                Some(format!(
                    "{}jamais construit — lancez `index` avant de chercher",
                    crate::search::INDEX_STATUS_PREFIX
                )),
            ),
            // Un signal non déclaré ne manque pas : « prêt pour ce qui est
            // déclaré ».
            (Level::Ready, Level::Ready | Level::NotDeclared)
                if s.sparse.as_ref().is_none_or(|sp| matches!(sp.level, Level::Ready | Level::NotDeclared)) =>
            {
                (false, None)
            }
            (text, _) => (
                false,
                Some(format!(
                    "{}partiel — plein texte {}, vecteurs {} %{}{} ; les résultats viennent de ce qui est prêt",
                    crate::search::INDEX_STATUS_PREFIX,
                    match (text, s.text_percent) {
                        (Level::Ready, _) => "prêt".to_string(),
                        (_, Some(p)) => format!("en cours de rebâti ({p} %, les mots répondent sur ce qui est déjà rebâti)"),
                        _ => "en cours".to_string(),
                    },
                    s.vectors_percent,
                    s.vectors_seconds_left
                        .map(|sec| format!(" (reste environ {} min)", sec.div_ceil(60)))
                        .unwrap_or_default(),
                    s.sparse
                        .as_ref()
                        .filter(|sp| !matches!(sp.level, Level::Ready | Level::NotDeclared))
                        .map(|sp| format!(", creux {} %", sp.percent))
                        .unwrap_or_default()
                )),
            ),
        },
    }
}

impl SearchSourceNode {
    pub fn new(name: &str, target_name: &str, query: &str, options: SearchOptions) -> Self {
        Self {
            node_name: name.to_string(),
            target_name: target_name.to_string(),
            query: query.to_string(),
            options,
            mode: SearchMode::Auto,
            require_index: false,
            author: None,
        }
    }
    /// Only what `author` wrote: « me » (the agent the call is made for), an agent key; empty or « * »: every author.
    pub fn with_author(mut self, author: &str) -> Self {
        self.author = Some(author.to_string()).filter(|a| !a.is_empty() && a != "*");
        self
    }

    pub fn with_mode(mut self, mode: SearchMode) -> Self {
        self.mode = mode;
        self
    }
}


impl Node for SearchSourceNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "SearchSourceNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({
            "target_name": self.target_name,
            "query": self.query,
        })))
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::SearchSourceNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::SearchSourceNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        // **L'entrée optionnelle** (pas B du doc 02) : un `QueryPayload`
        // posé par l'amont — un nœud qui calcule la requête — remplace la
        // fiche. Non câblée, la fiche décide, comme toujours ; le runtime
        // sait qu'un port optionnel sans arête n'est pas une attente
        // (runtime.rs, « !input.required && !has_incoming_edge »). C'est ce
        // qui rend le sous-graphe de recherche branchable en aval d'un
        // autre nœud.
        if let Some(qp) = ctx.take_input("query").and_then(|pv| take_or_clone::<QueryPayload>(pv)) {
            self.target_name = qp.target_name;
            self.query = qp.query;
            self.options = qp.options;
        }

        // **The author filter** (23 November 2026): added to the caller's filter, never in its place. « me » is the
        // agent the call is made for (the key the host gave, the same `writes.author` signs); without one, refused.
        if let Some(author) = self.author.clone() {
            let who = if author == "me" {
                ctx.service::<String>(crate::backend::AGENT_SERVICE).cloned().ok_or(
                    "SearchSourceNode: author « me » needs an agent behind the call; give an agent key, or « * »",
                )?
            } else {
                author
            };
            let by_author: crate::filter::FilterCondition =
                serde_json::from_value(serde_json::json!({"field": {"key": "author", "value": who}}))
                    .map_err(|e| format!("SearchSourceNode: the author filter: {e}"))?;
            self.options.filter_condition = Some(match self.options.filter_condition.take() {
                Some(theirs) => crate::filter::FilterCondition::Must(vec![theirs, by_author]),
                None => by_author,
            });
        }

        let catalog = ctx
            .service::<Arc<Mutex<Catalog>>>("catalog").cloned()
            .ok_or("SearchSourceNode: 'catalog' service not found")?;

        // ── Le mode se décide ici, une fois, et descend par la requête ──────
        // Deux lecteurs d'état indépendants pourraient diverger pendant une
        // course (l'un lit « jamais », l'autre « en cours ») et rendre des
        // doublons index + balayage.
        #[cfg(feature = "code")]
        let has_source = ctx
            .service::<Arc<dyn crate::code_tools::FileSource>>(crate::code_tools::FILE_SOURCE_SERVICE)
            .is_some();
        #[cfg(not(feature = "code"))]
        let has_source = false;
        // Résoudre avant le choix du mode : une projection ne peut pas
        // abandonner son masque d'occurrences pour balayer des fichiers.
        let vue = vue_de(ctx);
        let resolved = match &vue {
            Some(v) => Some(v.forme().resolve_search_target(&self.target_name)),
            // Comme l'état ci-dessous : une tenue courte (une lecture d'état, la réindexation d'un
            // fichier) s'attend, bornée à READ_WAIT.
            None => crate::dataflow::catalog_read::lock_for_read(&catalog).map(|cat| cat.resolve_search_target(&self.target_name)),
        }.transpose().map_err(|e| format!("SearchSourceNode: {e}"))?;
        let projected = resolved.as_ref().is_some_and(|target| target.occurrence_projection.is_some());
        // A declared precondition, even for an explicit mode. Read the committed
        // target's metadata through the pinned view when the writer holds the catalog.
        // A short hold is waited for, bounded at READ_WAIT, as in mode auto: a bare `try_lock` refused a search as soon
        // as a state read held the catalog an instant. Held longer (an indexing run), the state is read through the
        // pinned view, nothing is scanned, and the answer says why it is partial (Lucie, 5 December 2026).
        let mut held_by_indexing = false;
        let required = if self.require_index {
            let state = match crate::dataflow::catalog_read::lock_for_read(&catalog) {
                Some(cat) => cat.index_state_for(&self.target_name).map_err(|e| format!("Index status unavailable: {e}"))?,
                None => {
                    held_by_indexing = true;
                    use crate::read_view::ReadCatalog;
                    let busy = "Index status unavailable while the catalog is busy. Use standard tools for now.";
                    let view = vue.as_ref().ok_or(busy)?;
                    let storage = &resolved.as_ref().ok_or(busy)?.parent_table;
                    let raw = view.read_meta_key(&crate::catalog::entity_state_key(storage)).map_err(|e| format!("Index status unavailable: {e}"))?.ok_or(busy)?;
                    serde_json::from_str::<crate::catalog::IndexState>(&raw).map_err(|e| format!("Index status unavailable: {e}"))?
                }
            };
            if state.text == crate::catalog::Level::Never {
                return Err("aucun index pour ce dépôt : lance l'indexation par `index` (`estimate` en donne le coût d'abord), ou lis en attendant par `grep_files` / `read_file` — rien n'a été balayé".into());
            }
            Some(state)
        } else {
            None
        };
        if projected && self.mode == SearchMode::Scan {
            return Err("SearchSourceNode: mode scan indisponible pour une projection d'occurrences sans masque de fichiers déclaré".into());
        }
        let held_line = |state: &crate::catalog::IndexState| {
            let done = state.text_percent.map(|p| format!(", {p} % fait")).unwrap_or_default();
            format!(
                "{}catalogue tenu plus de {} s par une indexation en cours{done} — résultats partiels, tirés de ce qui est déjà \
                 indexé ; relancez la recherche quand elle aura fini",
                crate::search::INDEX_STATUS_PREFIX,
                crate::dataflow::catalog_read::READ_WAIT.as_secs()
            )
        };
        let (scan_mode, ligne_etat) = match self.mode {
            SearchMode::Auto if held_by_indexing => (false, required.as_ref().map(held_line)),
            SearchMode::Auto if required.is_some() => adaptive_search_decision(required, false),
            SearchMode::Indexed => (false, None),
            SearchMode::Scan if has_source => (true, None),
            SearchMode::Scan => (
                false,
                Some("mode scan demandé sans source de fichiers — recherche sur l'index".to_string()),
            ),
            // `lock_for_read` (14 novembre 2026) : une tenue courte s'attend, bornée à
            // READ_WAIT, comme pour `index_states` — un `try_lock` nu balayait dès qu'une
            // lecture d'état (`/ide/etat`, à chaque chargement de page de l'IDE) tenait le
            // catalogue un instant (ticket « une recherche qui croise une lecture d'état
            // répond par balayage »). Au-delà, une indexation entière : elle ne s'attend
            // jamais, la recherche balaye et le dit.
            // L'état est celui de la CIBLE : l'état global mentait dès que le
            // journal de conversation écrivait dans la même base (trouvé par
            // la reprise de passe du 3 octobre — `index_state_for`, session
            // embarquements, et son test « le journal d'une conversation ne
            // fait pas croire le code indexé »).
            SearchMode::Auto => match crate::dataflow::catalog_read::lock_for_read(&catalog) {
                Some(cat) => {
                    let state = cat.index_state_for(&self.target_name).ok();
                    // **Before any index, without a view** (Lucie, 18 November 2026): no admission
                    // mask exists yet, the only view is the backend's worktree, and its files are what
                    // the scan reads. Under an explicit `view`, or once an index exists, a projection
                    // never falls back on unmasked files (c67ca39c6).
                    let never_indexed = state.as_ref().is_some_and(|s| s.text == crate::catalog::Level::Never);
                    let explicit_view = ctx.service::<crate::views::ViewRequest>(crate::views::REQUESTED_VIEW_SERVICE).is_some();
                    adaptive_search_decision(state, has_source && (!projected || (never_indexed && !explicit_view)))
                }
                None if has_source && !projected => (
                    true,
                    Some(format!(
                        "{}catalogue tenu plus de {} s (une indexation en cours) — réponse par balayage des fichiers \
                         (mots exacts seulement) ; relancez la recherche quand elle aura fini",
                        crate::search::INDEX_STATUS_PREFIX,
                        crate::dataflow::catalog_read::READ_WAIT.as_secs()
                    )),
                ),
                None => (
                    false,
                    Some(format!(
                        "{}catalogue tenu plus de {} s (une indexation en cours) — recherche sur ce qui est posé",
                        crate::search::INDEX_STATUS_PREFIX,
                        crate::dataflow::catalog_read::READ_WAIT.as_secs()
                    )),
                ),
            },
        };

        if scan_mode {
            // Les nœuds de signal se taisent (signals NONE, et `scan` posé
            // pour ceux qui n'ont pas de cible résolue) ; `ScanFilesNode`
            // répondra. La cible se résout si le catalogue est libre — sans
            // elle, les étages passent leur tour proprement.
            let mut options = self.options.clone();
            options.signals = Some(crate::search::SearchSignals::NONE);
            let target = Some(resolved.ok_or("SearchSourceNode: cible indisponible ; impossible de garantir le masque du balayage")?);
            if let Some(l) = &ligne_etat {
                ctx.warn(l);
            }
            ctx.set_output(
                "query",
                PortValue::new(QueryPayload {
                    target_name: self.target_name.clone(),
                    query: self.query.clone(),
                    options,
                    target,
                    embedding: None,
                    sparse: None,
                    scan: true,
                }),
            );
            ctx.set_output(
                "meta",
                PortValue::new(crate::search::SearchMeta {
                    query: self.query.clone(),
                    target: self.target_name.clone(),
                    signals: crate::search::SearchSignals::NONE,
                    consistency: self.options.consistency,
                    partial: false,
                    pending_count: 0,
                    vector_count: 0,
                    bm25_count: 0,
                    sparse_count: 0,
                    fused_count: 0,
                    reranked_count: 0,
                    warnings: ligne_etat.into_iter().collect(),
                    search_time_ms: 0,
                    diagnostics: None,
                }),
            );
            return Ok(());
        }

        // **La forme se lit par la vue** (lot L4) : la cible et les champs ne
        // prennent pas le mutex que tient un écrivain (la réaction de la
        // montre). Sans vue valable pour la cellule de l'appel, le catalogue.
        let target = match resolved {
            Some(target) => target,
            None => catalog.lock().unwrap().resolve_search_target(&self.target_name) // L4 : repli sans vue
                .map_err(|e| format!("SearchSourceNode: {e}"))?,
        };
        let champs_de = |cible: &str| -> Option<std::collections::HashSet<String>> {
            let lire = |c: &crate::config::EntityConfig| c.fields.keys().cloned().collect::<std::collections::HashSet<_>>();
            match &vue {
                Some(v) => v.entity_configs().get(cible).map(lire),
                None => catalog.lock().unwrap().entity_configs().get(cible).map(lire), // L4 : repli sans vue
            }
        };

        // Le domaine de travail, s'il y en a un dans le registre : la vision
        // de l'agent rétrécit la recherche, par câblage et sans que la fiche
        // ait rien à déclarer. Un filtre déjà posé par l'appelant l'emporte —
        // il est plus précis que la vision générale.
        let mut options = self.options.clone();
        // **Le filtre hérité descend aussi.** `filters` (le `HashMap`) était
        // ignoré sur ce chemin : seul `filter_condition` était lu. Même
        // précédence que le monolithe — le précis (`filter_condition`)
        // l'emporte sur le grossier (`filters`) — B5 de la réconciliation.
        if options.filter_condition.is_none() && !options.filters.is_empty() {
            options.filter_condition = Some(options.filters.clone().into());
        }
        if options.filter_condition.is_none() {
            if let Some(domain) = ctx.service::<Arc<crate::work_domain::WorkDomain>>(crate::work_domain::WORK_DOMAIN_SERVICE).cloned() {
                let fields = champs_de(&self.target_name);
                let has = |f: &str| fields.as_ref().is_some_and(|s| s.contains(f));
                let path_field = if has("file_path") { "file_path" } else { "path" };
                if domain.applies_to(has, path_field) {
                    options.filter_condition = domain.to_filter(path_field);
                } else if !domain.is_everything() {
                    // Ne jamais rétrécir en silence, et ne jamais faire
                    // semblant de rétrécir : `Symbol` n'a ni dépôt ni
                    // fichier, le domaine ne peut rien y faire, et il faut
                    // que ça se sache.
                    ctx.warn(&format!(
                        "SearchSourceNode: le domaine « {} » ne s'applique pas à {} (champs manquants : {})",
                        domain.name,
                        self.target_name,
                        domain.required_fields(path_field).into_iter().filter(|f| !has(f)).collect::<Vec<_>>().join(", ")
                    ));
                }
            }
        }

        // **La portée de la question** : composée en `Must` avec ce qui
        // précède (le filtre de l'appelant ou le domaine), jamais à sa place.
        if !options.portee.is_empty() {
            let fields = champs_de(&self.target_name);
            let has = |f: &str| fields.as_ref().is_some_and(|s| s.contains(f));
            let path_field = if has("file_path") { "file_path" } else { "path" };
            if let Some(portee) = options.portee.to_filter(path_field) {
                options.filter_condition = Some(match options.filter_condition.take() {
                    Some(appelant) => crate::filter::FilterCondition::Must(vec![appelant, portee]),
                    None => portee,
                });
            }
        }

        // **The words to exclude, to require, and the phrases** (22 November 2026): composed in `Must` like the
        // scope, on the target's text, so every signal sees them before its limit.
        if let Some(text) = {
            let fields = champs_de(&self.target_name);
            if options.text.is_empty() {
                None
            } else if fields.as_ref().is_some_and(|s| s.contains("content")) {
                options.text.to_filter("content")
            } else {
                return Err(format!(
                    "SearchSourceNode: exclude, must et phrase cherchent dans le champ « content », que {} n'a pas",
                    self.target_name
                ));
            }
        } {
            options.filter_condition = Some(match options.filter_condition.take() {
                Some(appelant) => crate::filter::FilterCondition::Must(vec![appelant, text]),
                None => text,
            });
        }

        // **La consigne de cohérence, enfin appliquée sur ce chemin.** Elle
        // vivait dans le corps de `Catalog::search`, que ce graphe
        // n'empruntait pas : l'outil `search` des agents traversait zéro des trois
        // branches, et `Consistency::Strict` n'était construit nulle part.
        // C'est ici le seul endroit qui convienne — après la résolution de la
        // cible, avant que les signaux ne lisent quoi que ce soit.
        //
        // **Un écrivain tient le catalogue** (la réaction de la montre) : la
        // recherche n'attend pas, elle répond sur l'état validé par la vue et
        // le dit (la règle de L2). La consigne ne s'applique pas (ce qui est en
        // file n'est pas vidé ici), et la requête s'embarque dans les nœuds de
        // signal. `Strict` garde l'attente : c'est son contrat.
        let strict = options.consistency == crate::search::Consistency::Strict || options.attendre_les_autres == Some(true);
        let garde = match &vue {
            Some(_) if !strict => match catalog.try_lock() {
                Ok(g) => Some(g),
                Err(std::sync::TryLockError::Poisoned(p)) => Some(p.into_inner()),
                Err(std::sync::TryLockError::WouldBlock) => None,
            },
            // `Strict` par la vue : le verrou, mais jamais sans borne (« occupé » au-delà).
            Some(_) => Some(garde_strict(&catalog, ATTENTE_DU_STRICT)?),
            None => Some(catalog.lock().unwrap()), // L4 : sans vue (l'ouverture)
        };
        // Par la vue sans instantané (pool plein, L6) : la réponse le dit.
        let sans_instantane = garde.is_none() && vue.as_ref().is_some_and(|v| v.sans_instantane);
        let (reste_en_file, partiel, mut avertissements, embedding, sparse) = if let (None, Some(v)) = (&garde, &vue) {
            let mut w: Vec<String> = Vec::new();
            if let Some(condition) = options.filter_condition.as_ref() {
                if let Some(config) = v.entity_configs().get(target.occurrence_projection.as_ref().map(|p| &p.entity).unwrap_or(&target.parent_table)) {
                    crate::json_schema::validate_structured_filter(condition, &config.fields)?;
                    if config.derived.is_none() {
                        crate::json_schema::check_field_names(condition, &config.fields)?;
                    }
                }
                v.forme().compile_filter_utilisateur(target.occurrence_projection.as_ref().map(|p| p.entity.as_str()).unwrap_or(&target.parent_table), Some(condition)).map_err(|e| e.to_string())?;
            }
            if self.query.trim().is_empty() {
                w.push(
                    "requête vide : une recherche part d'un texte (un nom, un effet décrit) ; \
                     pour ne filtrer que par critères, utiliser l'outil de sélection (select_*) \
                     avec le même filtre"
                        .into(),
                );
            }
            w.push(format!(
                "{} La consigne de cohérence ne s'applique pas pendant cette écriture : ce qui est en file n'est pas encore cherchable \
                 (consistency « strict » pour l'attendre).",
                crate::dataflow::catalog_read::WRITER_HOLDS
            ));
            // **La requête s'embarque ici, avant toute lecture** (L6) : c'est le
            // travail le plus lent d'une recherche, et il ne lit pas la base.
            // L'instantané de l'appel s'ouvre à la première requête : fait par
            // le nœud vectoriel, en parallèle du plein texte, l'embarquement
            // l'aurait tenu ouvert, et un point de reprise forcé avec lui.
            let signaux = options.signals.unwrap_or(target.default_signals);
            let embedding = if signaux.vector() {
                let plafond = ctx.service::<usize>(crate::search::QUERY_MAX_CHARS_SERVICE).copied().unwrap_or(crate::search::DEFAULT_QUERY_MAX_CHARS);
                let (requete, coupe) = crate::search::query_for_embedding(&self.query, plafond);
                w.extend(coupe);
                ctx.service::<Arc<dyn Embedder>>("embedder")
                    .filter(|e| !e.is_absent())
                    .and_then(|e| crate::search::embed_query(&**e, &requete, &mut HashMap::new()).ok())
                    .filter(|e| !e.is_empty())
            } else {
                None
            };
            (0, true, w, embedding, None)
        } else {
            let mut cat = garde.expect("le catalogue est tenu quand la vue ne sert pas");
            if let Some(condition) = options.filter_condition.as_ref() {
                if let Some(config) = cat.entity_configs().get(target.occurrence_projection.as_ref().map(|p| &p.entity).unwrap_or(&target.parent_table)) {
                    crate::json_schema::validate_structured_filter(condition, &config.fields)?;
                    if config.derived.is_none() {
                        crate::json_schema::check_field_names(condition, &config.fields)?;
                    }
                }
                // A malformed restriction must abort before any signal can broaden it.
                cat.compile_filter_utilisateur(target.occurrence_projection.as_ref().map(|p| p.entity.as_str()).unwrap_or(&target.parent_table), Some(condition)).map_err(|e|e.to_string())?;
            }
            let mut w: Vec<String> = Vec::new();
            // **Une requête vide ne cherche rien.** Le plein texte n'a aucun terme
            // à trouver, le vectoriel embarque une chaîne vide : un filtre seul
            // rendait 0 résultat muet, qu'un agent lisait « la carte n'existe
            // pas » (27 septembre 2026). Le dire, et dire quoi faire.
            if self.query.trim().is_empty() {
                w.push(
                    "requête vide : une recherche part d'un texte (un nom, un effet décrit) ; \
                     pour ne filtrer que par critères, utiliser l'outil de sélection (select_*) \
                     avec le même filtre"
                        .into(),
                );
            }
            let (exige, attendre_ailleurs) = options.ce_qui_doit_etre_pret();
            // Bornée à la fermeture de la cible : ce que d'autres entités ont
            // en file n'attend pas cette recherche, et ne la rend pas partielle.
            let wanted = ctx.service::<crate::scope::Scope>("scope").cloned().unwrap_or_else(|| cat.scope().clone());
            let (reste, partiel) = cat.dans_la_cellule(&wanted, |cat| {
                let result = cat.appliquer_la_consigne_pour(
                    &self.target_name, exige, attendre_ailleurs, options.timeout_ms, &mut w,
                );
                if options.signals.unwrap_or(target.default_signals).bm25() && !cat.plein_texte_natif() {
                    cat.ensure_fts_handle(&target.parent_table, &target.bm25_fields, &crate::scope::fts_filter_fields());
                }
                Ok(result)
            }).map_err(|e| format!("SearchSourceNode: {e}"))?;
            let signaux = options.signals.unwrap_or(target.default_signals);
            // **La requête s'embarque une fois**, dual si les deux signaux sont
            // demandés, avec le cache du catalogue — B6. Un échec ne casse pas
            // la recherche : les nœuds savent embarquer eux-mêmes, et ça se dit.
            let (embedding, sparse) = if signaux.vector() || signaux.sparse() {
                match cat.embarquer_la_requete(&self.query, signaux.vector(), signaux.sparse(), &mut w) {
                    Ok((e, s)) => ((!e.is_empty()).then_some(e), s),
                    Err(e) => {
                        w.push(format!(
                            "embarquement de la requête impossible ici ({e}) : les signaux \
                             vectoriels embarqueront eux-mêmes"
                        ));
                        (None, None)
                    }
                }
            } else {
                (None, None)
            };
            (reste, partiel, w, embedding, sparse)
        };
        // **Un plein texte en fichiers à rebâtir se rebâtit en fond** : la
        // recherche n'attend pas, elle répond sur ce qui est prêt et le dit.
        crate::catalog::spawn_fts_rebuild(catalog.clone());
        // La ligne d'état du mode auto en tête : c'est elle qui explique un
        // résultat plus pauvre que prévu (vecteurs en cours, index occupé).
        if let Some(l) = ligne_etat {
            avertissements.insert(0, l);
        }
        if sans_instantane {
            avertissements.push(crate::read_pool::SANS_INSTANTANE.to_string());
        }
        for a in &avertissements {
            ctx.warn(a);
        }

        ctx.set_output(
            "query",
            PortValue::new(QueryPayload {
                target_name: self.target_name.clone(),
                query: self.query.clone(),
                options: options.clone(),
                target: Some(target.clone()),
                embedding,
                sparse,
                scan: false,
            }),
        );

        // Le journal du nœud ne va nulle part pour un agent — c'est ce qu'on a
        // découvert avec l'avertissement de filtre du nœud vectoriel. La méta
        // est le seul canal qui remonte jusqu'à la fiche rendue, et
        // `merge_port_values` sait déjà fondre deux `SearchMeta` (les
        // avertissements se concatènent, `partial` s'ajoute par `|=`).
        ctx.set_output(
            "meta",
            PortValue::new(crate::search::SearchMeta {
                query: self.query.clone(),
                target: target.name.clone(),
                signals: crate::search::SearchSignals::NONE,
                consistency: options.consistency,
                partial: partiel,
                pending_count: reste_en_file,
                vector_count: 0,
                bm25_count: 0,
                sparse_count: 0,
                fused_count: 0,
                reranked_count: 0,
                warnings: std::mem::take(&mut avertissements),
                search_time_ms: 0,
                diagnostics: None,
            }),
        );
        Ok(())
    }
}

// ─── VectorSearchNode ────────────────────────────────────────────────────────

/// Vector similarity search on chunk embeddings.
///
/// Embeds the query string, then searches the chunk table. Passe par le
/// `SearchBackend` du catalogue quand le service `catalog` en expose un
/// (le même chemin agnostique du moteur qu'empruntait le monolithe) ; sans catalogue,
/// retombe sur le chemin Cypher direct.
pub struct VectorSearchNode {
    node_name: String,
    /// `None` : le budget vient de la requête (`budget_de_recherche`).
    limit: Option<usize>,
    /// `None` : celui de la requête (`options.result_mode`) — même motif que
    /// `bm25_mode` (B10). `Detailed` par `rechercher` rendait de l'agrégé.
    result_mode: Option<ResultMode>,
    signal: Option<String>,
}

impl VectorSearchNode {
    pub fn new(name: &str, limit: usize) -> Self {
        Self::avec_limite(name, Some(limit))
    }

    /// Le nœud dont le budget vient de la requête — la forme du gabarit
    /// (`budget_de_recherche`).
    pub fn depuis_la_requete(name: &str) -> Self {
        Self::avec_limite(name, None)
    }

    fn avec_limite(name: &str, limit: Option<usize>) -> Self {
        Self {
            node_name: name.to_string(),
            limit,
            result_mode: None,
            signal: None,
        }
    }

    pub fn with_result_mode(mut self, mode: ResultMode) -> Self {
        self.result_mode = Some(mode);
        self
    }

    /// Forme des fabriques : `None` = hériter de la requête.
    pub fn with_result_mode_opt(mut self, mode: Option<ResultMode>) -> Self {
        self.result_mode = mode;
        self
    }

    /// Étiquette des résultats (défaut : le nom du nœud).
    pub fn with_signal(mut self, signal: impl Into<String>) -> Self {
        self.signal = Some(signal.into());
        self
    }
}


impl Node for VectorSearchNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "VectorSearchNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({
            "limit": self.limit,
            "result_mode": self.result_mode,
            "signal": self.signal,
        })))
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::VectorSearchNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::VectorSearchNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let debut = std::time::Instant::now();
        let (query_str, target, options, vecteurs) = match extract_query_and_target(ctx, "VectorSearchNode")? {
            // Mode balayage : ce signal se tait, la source de fichiers répond.
            SignalInput::Scan => {
                ctx.set_output("results", PortValue::new(Vec::<UnifiedResult>::new()));
                return Ok(());
            }
            SignalInput::Query(q, t, o, v) => (q, t, o, v),
        };
        let limite = budget_de_recherche(self.limit, &options);

        // Une cible sans vecteurs n'est pas une panne, c'est une cible sans
        // vecteurs. On rend une liste vide en le disant, plutôt que d'échouer :
        // sinon un outil hybride serait inutilisable sur `Symbol`, déclaré
        // BM25 seul, et le seul recours serait de rendre `search` borgne pour
        // tout le monde — ce qu'on a fait pendant des mois sans le voir.
        if !declares(&target, &options, "vector") {
            ctx.warn(&format!(
                "VectorSearchNode: '{}' ne déclare pas le signal 'vector' — aucun résultat vectoriel",
                target.name
            ));
            ctx.set_output("results", PortValue::new(Vec::<UnifiedResult>::new()));
            return Ok(());
        }

        // Le repli par branche (5 octobre 2026) : l'étiquette et le mode,
        // connus d'emblée — chaque chute du signal passe par replier_la_branche.
        let label = self.signal.clone().unwrap_or_else(|| self.node_name.clone());
        let strict = options.strict_signals;

        let conn = ctx
            .service::<ConnService>("conn")
            .ok_or("VectorSearchNode: 'conn' service not found")?
            .0.clone();
        let (options, admitted_occurrences) = occurrence_mask_options(ctx, &target, options, &conn)?;
        let embedder = ctx
            .service::<Arc<dyn Embedder>>("embedder").cloned()
            .ok_or("VectorSearchNode: 'embedder' service not found")?;
        if embedder.is_absent() {
            return replier_la_branche(
                ctx,
                strict,
                &label,
                "dense",
                &query_str,
                &target.name,
                crate::search::SearchSignals::VECTOR,
                Chute::Indisponible(format!(
                    "no embedding service ({}), the vectors of « {} » are not computed",
                    crate::embedder::AVERTISSEMENT_EMBARQUEUR_ABSENT,
                    embedder.name()
                )),
            );
        }

        // Ce que l'agent doit entendre. `ctx.warn` va dans le journal du nœud,
        // que personne ne lit du côté de l'appelant : ce qui touche à la
        // justesse d'un résultat passe par la méta.
        let mut node_warnings: Vec<String> = Vec::new();

        // Le vecteur ne se pré-filtre pas par offsets — le HNSW ne connaît
        // pas nos identités — mais par du Cypher sur l'entité parente. Le
        // catalogue sait le compiler, **cellule comprise** : il se consulte
        // donc même sans condition utilisateur — sinon une base à plusieurs
        // cellules fuyait entre elles par le chemin composable (trouvé le
        // 18 septembre en migrant e2e_scope sur le lanceur).
        let vue = vue_de(ctx);
        let (filter_where, filter_params, filter_match) =
            match ctx.service::<Arc<Mutex<Catalog>>>("catalog").cloned() {
                Some(catalog) => {
                    // La cellule de la requête (ses services), pas celle du
                    // catalogue : marche 1 bis, pas b. Par la vue sans le
                    // mutex (lot L4), sinon par le catalogue.
                    let compiled = match &vue {
                        Some(v) => {
                            let cell = ctx.service::<crate::scope::Scope>("scope").cloned().unwrap_or_else(|| v.scope().clone());
                            v.forme().compile_filter_for_vector_in(&cell, &target.parent_table, options.filter_condition.as_ref())
                        }
                        None => {
                            let guard = catalog.lock().unwrap(); // L4 : repli sans vue
                            let cell = ctx.service::<crate::scope::Scope>("scope").cloned().unwrap_or_else(|| guard.scope().clone());
                            guard.compile_filter_for_vector_in(&cell, &target.parent_table, options.filter_condition.as_ref())
                        }
                    };
                    match compiled {
                        Ok(c) => c,
                        Err(e) => {
                            if target.occurrence_projection.is_some() { return Err(format!("masque des occurrences non compilé : {e}")); }
                            node_warnings.push(format!(
                                "VectorSearchNode: filtre non compilé ({e}) — les \
                                 résultats ne sont PAS restreints au domaine demandé"
                            ));
                            (None, vec![], None)
                        }
                    }
                }
                None => {
                    if options.filter_condition.is_some() {
                        node_warnings.push(
                            "VectorSearchNode: un filtre est demandé mais le service \
                             'catalog' manque — les résultats ne sont PAS restreints au \
                             domaine demandé"
                                .to_string(),
                        );
                    }
                    (None, vec![], None)
                }
            };

        // Le vecteur de la requête, embarqué une fois par la source ; sinon
        // on l'embarque ici — le montage minimal des tests.
        let embedding = match vecteurs.0 {
            Some(e) => e,
            None => {
                let mut cache = HashMap::new();
                let plafond = ctx.service::<usize>(crate::search::QUERY_MAX_CHARS_SERVICE).copied().unwrap_or(crate::search::DEFAULT_QUERY_MAX_CHARS);
                let (requete, coupe) = crate::search::query_for_embedding(&query_str, plafond);
                if let Some(c) = coupe {
                    ctx.warn(&c);
                }
                match embed_query(&*embedder, &requete, &mut cache) {
                    Ok(e) => e,
                    Err(e) => {
                        return replier_la_branche(
                            ctx,
                            strict,
                            &label,
                            "dense",
                            &query_str,
                            &target.name,
                            crate::search::SearchSignals::VECTOR,
                            Chute::Indisponible(format!("VectorSearchNode: embed failed: {e}")),
                        )
                    }
                }
            }
        };

        // **Le stockage du modèle courant sur cette table**, résolu depuis la
        // méta : l'index pour rag3db, la colonne pour pgvector. Un modèle
        // absent refuse en nommant ceux qui sont là — jamais zéro en silence.
        // Sans catalogue (montage minimal), les noms d'avant.
        let (index_name, column) = {
            let models = ctx
                .service::<Vec<crate::embedding_storage::EmbeddingModelEntry>>("embedding_models")
                .cloned();
            let slug = ctx.service::<String>("embedding_slug").cloned();
            match (models, slug) {
                (Some(m), Some(s)) => {
                    match m.iter().find(|e| e.slug() == s) {
                        Some(entry) => {
                            let st = crate::embedding_storage::VectorStorage::resolve(&target.chunk_table, entry);
                            (st.index, st.column)
                        }
                        // L'instantané des services date du montage du graphe ;
                        // une consigne `Immediate` draine PENDANT l'exécution et
                        // peut enregistrer le modèle sur un index tout neuf. On
                        // redemande au catalogue **vivant** — même motif que le
                        // handle FTS du nœud BM25 — et on ne refuse qu'après lui.
                        None => {
                            // Par la vue, le catalogue vivant s'attend un court instant
                            // borné : tenu au-delà, le modèle est indisponible pour cette
                            // requête, et la branche dit pourquoi.
                            let mut tenu = false;
                            let vivant = ctx
                                .service::<Arc<Mutex<Catalog>>>("catalog")
                                .cloned()
                                .and_then(|c| {
                                    let Some(cat) = catalogue_vivant(&c, vue.is_some()) else {
                                        tenu = true;
                                        return None;
                                    };
                                    Some(cat.vector_storage(&target.chunk_table))
                                });
                            match vivant {
                                Some(Ok(st)) => (st.index, st.column),
                                None if tenu => {
                                    return replier_la_branche(
                                        ctx,
                                        strict,
                                        &label,
                                        "dense",
                                        &query_str,
                                        &target.name,
                                        crate::search::SearchSignals::VECTOR,
                                        Chute::Indisponible(absent_pendant_l_indexation("dense")),
                                    )
                                }
                                Some(Err(e)) => {
                                    return replier_la_branche(
                                        ctx,
                                        strict,
                                        &label,
                                        "dense",
                                        &query_str,
                                        &target.name,
                                        crate::search::SearchSignals::VECTOR,
                                        Chute::Indisponible(format!("VectorSearchNode: {e}")),
                                    )
                                }
                                None => {
                                    return replier_la_branche(
                                        ctx,
                                        strict,
                                        &label,
                                        "dense",
                                        &query_str,
                                        &target.name,
                                        crate::search::SearchSignals::VECTOR,
                                        Chute::Indisponible(format!(
                                            "VectorSearchNode: {}",
                                            crate::embedding_storage::unavailable_message(&s, &m)
                                        )),
                                    )
                                }
                            }
                        }
                    }
                }
                _ => (format!("{}_vec", target.chunk_table), "embedding".to_string()),
            }
        };

        // Le dialecte du service, pas rag3db en dur : la question de l'index
        // comme la résolution des chunks plus bas.
        let dialect = ctx
            .service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect")
            .cloned()
            .ok_or("'dialect' service not found")?;
        // **The shared texts** (lot L3, `crate::shared_text`) : a chunk table that shares its
        // texts is searched through the vector index of its texts, the view's filter staying on
        // the chunks ; the results are the admitted chunks of the texts found.
        let shared_text: Option<(String, String, String, String)> = ctx
            .service::<crate::shared_text::SharedTextTables>(crate::shared_text::SERVICE_SHARED_TEXT_TABLES)
            .filter(|t| t.contains(target.chunk_table.as_str()))
            .and_then(|_| {
                let models = ctx.service::<Vec<crate::embedding_storage::EmbeddingModelEntry>>("embedding_models")?;
                let slug = ctx.service::<String>("embedding_slug")?;
                models.iter().find(|e| e.slug() == *slug).cloned()
            })
            .map(|entry| {
                let st = crate::shared_text::text_storage(&target.chunk_table, &entry);
                (crate::shared_text::text_table_of(&target.chunk_table), crate::shared_text::has_text_rel_of(&target.chunk_table), st.index, st.column)
            });
        let (index_table, index_checked) = match &shared_text {
            Some((text, _, index, _)) => (text.as_str(), index.as_str()),
            None => (target.chunk_table.as_str(), index_name.as_str()),
        };
        if let Some(chute) = index_vectoriel_illisible(&*conn, dialect.as_ref(), index_table, index_checked) {
            return replier_la_branche(
                ctx,
                strict,
                &label,
                "dense",
                &query_str,
                &target.name,
                crate::search::SearchSignals::VECTOR,
                chute,
            );
        }

        let backend = moteur_de_recherche(ctx, &conn);
        let from_texts = shared_text.as_ref().and_then(|(text, rel, index, column)| {
            crate::search::search_shared_texts_via_backend(
                backend.as_ref(),
                &target.chunk_table,
                text,
                rel,
                index,
                column,
                &embedding,
                limite,
                filter_where.as_deref(),
                &filter_params,
                filter_match.as_deref(),
            )
        });
        if shared_text.is_some() {
            ctx.metric("dense_from_texts", from_texts.is_some() as u8 as f64);
        }
        let chunk_results = match from_texts {
            Some(r) => r,
            None => search_vector_via_backend(
                backend.as_ref(),
                &target.chunk_table,
                &index_name,
                &column,
                &embedding,
                limite,
                filter_where.as_deref(),
                &filter_params,
                filter_match.as_deref(),
                &mut node_warnings,
            ),
        };
        let chunk_results = match chunk_results {
            Ok(r) => r,
            Err(e) => {
                return replier_la_branche(
                    ctx,
                    strict,
                    &label,
                    "dense",
                    &query_str,
                    &target.name,
                    crate::search::SearchSignals::VECTOR,
                    Chute::Echec(format!("VectorSearchNode: search failed: {e}")),
                )
            }
        };

        // Resolve chunk-level results → parent-level with data enrichment
        // **Le dialecte du service, pas rag3db en dur** : sans lui, ce chemin
        // résolvait les chunks en Cypher sur PostgreSQL — B2 de la
        // réconciliation du 6 septembre 2026.
        let admitted_parents = admitted_parent_uuids_for(ctx, &target, &options, &conn)?;
        let results = crate::search::resolve_vector_chunks_admitted(
            &*conn,
            &target,
            chunk_results,
            &target.enrich_fields,
            self.result_mode.unwrap_or(options.result_mode),
            dialect.as_ref(),
            admitted_parents.as_ref(),
        )
        ;
        let results = match results {
            Ok(r) => r,
            Err(e) => {
                return replier_la_branche(
                    ctx,
                    strict,
                    &label,
                    "dense",
                    &query_str,
                    &target.name,
                    crate::search::SearchSignals::VECTOR,
                    Chute::Echec(format!("VectorSearchNode: resolve chunks failed: {e}")),
                )
            }
        };

        let unified = finish_signal(ctx, "VectorSearchNode", &target, results, self.result_mode.unwrap_or(options.result_mode), admitted_occurrences.as_ref(), &label)?;
        for w in &node_warnings {
            ctx.warn(w);
        }
        let nombre = unified.len();

        // **Un signal muet dit pourquoi.** Zéro résultat vectoriel peut vouloir
        // dire « ça n'existe pas » ou « ce n'est pas encore embarqué ».
        // L'appelant ne peut pas distinguer, et c'est le chemin que les agents
        // empruntent. Le compte n'est fait que dans ce cas-là.
        if nombre == 0 {
            if let Some(v) = vue_de(ctx) {
                let marqueur = marqueur_dense_de(ctx, &target.chunk_table);
                v.forme().expliquer_le_silence_d_un_signal(
                    &target.chunk_table,
                    &marqueur,
                    crate::search::SearchSignals::VECTOR,
                    &mut node_warnings,
                );
            } else if let Some(cat) = ctx.service::<Arc<Mutex<Catalog>>>("catalog").cloned() {
                if let Ok(c) = cat.lock() { // L4 : repli sans vue
                    c.expliquer_le_silence_d_un_signal(
                        &target.chunk_table,
                        crate::search::SearchSignals::VECTOR,
                        &mut node_warnings,
                    );
                }
            }
        }

        ctx.set_output("results", PortValue::new(unified));
        statut_disponible(ctx, &label);
        ctx.set_output(
            "meta",
            PortValue::new(crate::search::SearchMeta {
                query: query_str.clone(),
                target: target.name.clone(),
                signals: crate::search::SearchSignals::VECTOR,
                consistency: options.consistency,
                partial: false,
                pending_count: 0,
                vector_count: nombre,
                bm25_count: 0,
                sparse_count: 0,
                fused_count: nombre,
                reranked_count: 0,
                warnings: node_warnings,
                search_time_ms: debut.elapsed().as_millis() as u64,
                diagnostics: None,
            }),
        );
        Ok(())
    }
}

// ─── BM25SearchNode ──────────────────────────────────────────────────────────

/// BM25 full-text search with highlight→chunk resolution.
///
/// `fields` restreint la recherche à certains champs de l'index (par défaut
/// tous ceux de la cible). C'est ce qui permet deux branches BM25 sur `_title`
/// et `_content`, pesées séparément à la fusion — le « boost de titre » sans
/// pondération par champ dans le moteur.
pub struct BM25SearchNode {
    node_name: String,
    /// `None` : le budget vient de la requête (`budget_de_recherche`).
    limit: Option<usize>,
    /// `None` : celui de la requête (`options.fuzzy_distance`).
    fuzzy_distance: Option<u8>,
    /// `None` : celui de la requête (`options.result_mode`) — même motif que
    /// `bm25_mode` (B10). `Detailed` par `rechercher` rendait de l'agrégé.
    result_mode: Option<ResultMode>,
    /// `None` : celui de la requête (`options.bm25_mode`, `Auto` par défaut).
    mode: Option<BM25Mode>,
    fields: Option<Vec<String>>,
    signal: Option<String>,
}

impl BM25SearchNode {
    pub fn new(name: &str, limit: usize) -> Self {
        Self::avec_limite(name, Some(limit))
    }

    /// Le nœud dont le budget vient de la requête — la forme du gabarit
    /// (`budget_de_recherche`).
    pub fn depuis_la_requete(name: &str) -> Self {
        Self::avec_limite(name, None)
    }

    fn avec_limite(name: &str, limit: Option<usize>) -> Self {
        Self {
            node_name: name.to_string(),
            limit,
            fuzzy_distance: None,
            result_mode: None,
            mode: None,
            fields: None,
            signal: None,
        }
    }

    pub fn with_fuzzy(mut self, distance: u8) -> Self {
        self.fuzzy_distance = Some(distance);
        self
    }

    pub fn with_result_mode(mut self, mode: ResultMode) -> Self {
        self.result_mode = Some(mode);
        self
    }

    /// Forme des fabriques : `None` = hériter de la requête.
    pub fn with_result_mode_opt(mut self, mode: Option<ResultMode>) -> Self {
        self.result_mode = mode;
        self
    }

    pub fn with_mode(mut self, mode: BM25Mode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// Champs interrogés, à la place de ceux de la cible.
    pub fn with_fields(mut self, fields: Vec<String>) -> Self {
        self.fields = Some(fields);
        self
    }

    /// Étiquette des résultats (défaut : le nom du nœud).
    pub fn with_signal(mut self, signal: impl Into<String>) -> Self {
        self.signal = Some(signal.into());
        self
    }
}


impl Node for BM25SearchNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "BM25SearchNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({
            "limit": self.limit,
            "fuzzy_distance": self.fuzzy_distance,
            "result_mode": self.result_mode,
            "mode": self.mode,
            "fields": self.fields,
            "signal": self.signal,
        })))
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::BM25SearchNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::BM25SearchNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let debut = std::time::Instant::now();
        let (query_str, target, options, _vecteurs) = match extract_query_and_target(ctx, "BM25SearchNode")? {
            // Mode balayage : ce signal se tait, la source de fichiers répond.
            SignalInput::Scan => {
                ctx.set_output("results", PortValue::new(Vec::<UnifiedResult>::new()));
                return Ok(());
            }
            SignalInput::Query(q, t, o, v) => (q, t, o, v),
        };
        // Même règle que pour le vecteur et le sparse : une cible qui ne
        // déclare pas BM25 rend vide et le dit, elle ne casse pas le graphe.
        if !declares(&target, &options, "bm25") {
            ctx.warn(&format!(
                "BM25SearchNode: '{}' ne déclare pas le signal 'bm25' — aucun résultat plein texte",
                target.name
            ));
            ctx.set_output("results", PortValue::new(Vec::<UnifiedResult>::new()));
            return Ok(());
        }
        let limite = budget_de_recherche(self.limit, &options);
        // Diagnostics par hit (recouvrement highlight/chunk) et avertissements
        // du moteur : le monolithe les remontait, le nœud passait `None`.
        // Ils rentrent par la méta ; `rechercher` y superpose les durées.
        let mut diag_bm25 = options.diagnostics.then(crate::search::SearchDiagnostics::default);

        let conn = ctx
            .service::<ConnService>("conn")
            .ok_or("BM25SearchNode: 'conn' service not found")?
            .0.clone();
        let (options, admitted_occurrences) = occurrence_mask_options(ctx, &target, options, &conn)?;

        // Le handle FTS de la table parente : d'abord l'instantané du service
        // `fts_handles`, sinon le catalogue **vivant** — une entité
        // enregistrée après la construction des services (une trace, un
        // message) a son index dans le catalogue, pas dans l'instantané.
        let mut catalogue_tenu = false;
        let fts_handle = ctx
            .service::<std::collections::HashMap<String, std::sync::Arc<lucivy_core::sharded_handle::ShardedHandle>>>("fts_handles")
            .and_then(|h| h.get(&target.parent_table).cloned())
            .or_else(|| {
                // Le catalogue vivant, attendu un court instant borné quand la
                // vue sert (lot L4) : tenu au-delà, la poignée manque et la
                // branche dit pourquoi. Obtenu, la poignée s'ouvre ici si la
                // source n'a pas pu l'ouvrir (le catalogue lui était tenu), et
                // la vue republiée la porte pour la recherche suivante.
                let par_la_vue = vue_de(ctx).is_some();
                let c = ctx.service::<Arc<Mutex<Catalog>>>("catalog")?;
                let Some(mut cat) = catalogue_vivant(c, par_la_vue) else {
                    catalogue_tenu = true;
                    return None;
                };
                if cat.plein_texte_natif() {
                    return cat.fts_handle(&target.parent_table);
                }
                cat.ensure_fts_handle(&target.parent_table, &target.bm25_fields, &crate::scope::fts_filter_fields())
            });

        let fields: &[String] = match &self.fields {
            Some(f) => {
                if let Some(unknown) = f.iter().find(|x| !target.bm25_fields.contains(x)) {
                    return Err(format!(
                        "BM25SearchNode: field '{unknown}' is not indexed on '{}' (indexed: {:?})",
                        target.name, target.bm25_fields
                    ));
                }
                f
            }
            None => &target.bm25_fields,
        };

        let mut node_warnings: Vec<String> = Vec::new();

        // **Le plein texte servi par la base**, quand elle sait le faire.
        //
        // On demande au catalogue plutôt qu'au service `fts_handles` : c'est
        // lui qui porte l'option (`MoteurTexte`), et c'est la même décision
        // qu'à l'ingestion — sinon on chercherait dans un index qu'on n'a pas
        // écrit.
        // Le service n'existe que si le catalogue a choisi ce chemin. S'il
        // manque alors qu'il devrait être là, la retombée sur lucivy échoue
        // bruyamment — « aucun index FTS ouvert » — parce qu'on n'aura pas
        // ouvert d'index non plus. Le défaut de câblage se voit au lieu de se
        // déguiser en zéro résultat.
        let natif = ctx
            .service::<Arc<dyn crate::search_backend::SearchBackend>>("texte_natif")
            .cloned();

        if let Some(backend) = natif {
            // Filet du ticket docs/arbre-principal/tickets/2026-11-11-deux-occurrences-identiques-reembarquent-le-meme-contenu.md
            if target.occurrence_projection.is_some() {
                return Err("BM25 natif : masque des occurrences non garanti par ce signal".into());
            }
            // Le domaine de travail descend en SQL ici, pas en offsets : c'est
            // la base qui cherche. Même exigence que sur l'autre chemin — s'il
            // ne peut pas descendre, on le **dit**.
            let filtre = filtre_utilisateur_for(ctx, "BM25SearchNode", &target, &options);
            let cellule: Option<crate::scope::Scope> = options
                .scope
                .clone()
                .or_else(|| ctx.service::<crate::scope::Scope>("cellule").cloned());
            let results = crate::search::search_texte_natif(
                backend.as_ref(),
                &target,
                &query_str,
                limite,
                &target.enrich_fields,
                self.result_mode.unwrap_or(options.result_mode),
                // `options.scope` prime : c'est une recherche explicitement
                // dirigée vers une autre cellule. Sinon, celle du catalogue.
                cellule.as_ref().map(|s| (s.org.as_str(), s.project.as_str())),
                filtre.as_ref().map(|(j, w, _)| (j.as_str(), w.as_str())),
                filtre.as_ref().map(|(_, _, p)| p.as_slice()).unwrap_or(&[]),
                diag_bm25.as_mut(),
                &mut node_warnings,
            )
            ;
            let label = self.signal.clone().unwrap_or_else(|| self.node_name.clone());
            let results = match results {
                Ok(r) => r,
                Err(e) => {
                    for w in &node_warnings {
                        ctx.warn(w);
                    }
                    return replier_la_branche(
                        ctx,
                        options.strict_signals,
                        &label,
                        "text",
                        &query_str,
                        &target.name,
                        crate::search::SearchSignals::BM25,
                        Chute::Echec(format!("BM25SearchNode: recherche native: {e}")),
                    );
                }
            };
            for w in &node_warnings {
                ctx.warn(w);
            }
            let unified =
                finish_signal(ctx, "BM25SearchNode", &target, results, self.result_mode.unwrap_or(options.result_mode), admitted_occurrences.as_ref(), &label)?;
            let nombre = unified.len();
            ctx.set_output("results", PortValue::new(unified));
            statut_disponible(ctx, &label);
            ctx.set_output(
                "meta",
                PortValue::new(crate::search::SearchMeta {
                    query: query_str.clone(),
                    target: target.name.clone(),
                    signals: crate::search::SearchSignals::BM25,
                    consistency: options.consistency,
                    partial: false,
                    pending_count: 0,
                    vector_count: 0,
                    bm25_count: nombre,
                    sparse_count: 0,
                    fused_count: nombre,
                    reranked_count: 0,
                    warnings: node_warnings.clone(),
                    search_time_ms: debut.elapsed().as_millis() as u64,
                    diagnostics: diag_bm25.clone(),
                }),
            );
            return Ok(());
        }

        // Le chemin lucivy, lui, veut des offsets. Résolus ici et pas plus
        // haut : le chemin natif est déjà parti avec son propre filtre, et
        // résoudre pour rien ferait un aller de base par recherche.
        let allowed = allowed_ids_for(ctx, "BM25SearchNode", &target, &options)?;

        let dialect = ctx
            .service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect")
            .cloned()
            .ok_or("BM25SearchNode: 'dialect' service not registered")?;
        // Le gabarit s'il a parlé, sinon la requête — dont les défauts sont
        // ceux du monolithe (`Auto`, distance 1). Le nœud disait `Contains` et
        // 0 : celui-là même qui rend zéro sur une phrase française — B10 de la
        // réconciliation.
        let mode = self.mode.unwrap_or(options.bm25_mode);
        let distance = self.fuzzy_distance.unwrap_or(options.fuzzy_distance);
        let result_mode = self.result_mode.unwrap_or(options.result_mode);
        let label = self.signal.clone().unwrap_or_else(|| self.node_name.clone());
        let cherche = |requete: &str, mode: BM25Mode, distance: u8, diag: Option<&mut crate::search::SearchDiagnostics>, avert: &mut Vec<String>| {
            search_bm25_chunked(
                &*conn,
                dialect.as_ref(),
                &target,
                requete,
                fields,
                mode,
                distance,
                limite,
                allowed.as_deref(),
                &target.enrich_fields,
                result_mode,
                diag,
                avert,
                // Le handle FTS de la table parente ; son absence est une
                // erreur nommée (voir `search_bm25_chunked`).
                fts_handle.as_deref(),
            )
        };

        // **Deux requêtes, la requête entière devant** (Lucie, 25 octobre
        // 2026 : « uniquement distance 1 direct relaxed, puis boolean, deux
        // requêtes faites en parallèle, les résultats exacts passent devant
        // les unionnés »). Sous le mode par défaut, lucivy reçoit la requête
        // **entière**, comme la démo WASM : un `contains` relâché à distance
        // 1 (lucivy 4.3.2 unifie lui-même les deux apostrophes : plus rien à
        // doubler ici) ; et, pour plusieurs mots, la recherche par
        // mots (`Parse`, l'IDF : les questions du 29 août). Les résultats de la
        // première passent devant ; ceux de la seconde suivent sans doublon.
        // La première sort aussi sur le port `exact`, sous l'étiquette
        // `<signal>_exact`, pour qu'une fusion la déclare dominante.
        let (results, exacts) = if matches!(mode, BM25Mode::Auto) {
            let plusieurs_mots = query_str.split_whitespace().take(2).count() > 1;
            // **Une requête longue est bornée** (ticket du 7 novembre 2026, mesuré) : la
            // requête entière perd son flou au-delà de `MAX_FUZZY_WHOLE_QUERY_CHARS`, la
            // recherche par mots garde au plus `MAX_WORD_TERMS` termes ; les deux coupes se
            // disent dans la méta.
            let longueur = query_str.chars().count();
            let distance_entiere = crate::search::whole_query_distance(&query_str);
            if longueur > crate::search::MAX_FUZZY_WHOLE_QUERY_CHARS {
                node_warnings.push(format!(
                    "requête longue : la requête entière ({longueur} caractères) se cherche sans flou au-delà de {}",
                    crate::search::MAX_FUZZY_WHOLE_QUERY_CHARS
                ));
            }
            let requete_mots = match crate::search::bound_word_terms(&query_str) {
                Some((reduite, gardes, total)) => {
                    node_warnings.push(format!(
                        "requête longue : {gardes} termes sur {total} gardés pour la recherche par mots (les plus longs)"
                    ));
                    reduite
                }
                None => query_str.clone(),
            };
            let (exact, mots) = std::thread::scope(|s| {
                let fil = plusieurs_mots.then(|| {
                    s.spawn(|| {
                        let mut avert = Vec::new();
                        let r = cherche(&requete_mots, BM25Mode::Words, distance, None, &mut avert);
                        (r, avert)
                    })
                });
                let exact = cherche(&query_str, BM25Mode::Contains, distance_entiere, diag_bm25.as_mut(), &mut node_warnings);
                (exact, fil.map(|f| f.join().unwrap_or_else(|_| (Ok(Vec::new()), vec!["la recherche par mots a paniqué".to_string()]))))
            });
            match exact {
                Ok(exact) => {
                    let mut tout = exact.clone();
                    if let Some((mots, mut avert)) = mots {
                        // La confiance se mesure sur le premier rendu : celui
                        // de la requête entière quand elle a trouvé. La phrase
                        // de la recherche par mots parlerait de son premier à
                        // elle, qui passe derrière (G, 25 octobre 2026 : « rien
                        // de probant » sur une phrase trouvée dix fois).
                        if !exact.is_empty() {
                            avert.retain(|w| !w.starts_with(crate::search::RIEN_DE_PROBANT));
                        }
                        node_warnings.extend(avert);
                        match mots {
                            Ok(mots) => {
                                let vus: std::collections::HashSet<(Option<String>, String)> =
                                    exact.iter().map(|r| (r.entity.clone(), r.uuid.clone())).collect();
                                tout.extend(mots.into_iter().filter(|r| !vus.contains(&(r.entity.clone(), r.uuid.clone()))));
                            }
                            // La recherche par mots tombée : la requête entière
                            // répond seule, et le dit.
                            Err(e) => node_warnings.push(format!("BM25SearchNode: la recherche par mots a échoué ({e}) ; la requête entière répond seule")),
                        }
                    }
                    (Ok(tout), Some(exact))
                }
                Err(e) => (Err(e), None),
            }
        } else {
            (cherche(&query_str, mode, distance, diag_bm25.as_mut(), &mut node_warnings), None)
        };
        let results = match results {
            Ok(r) => r,
            Err(e) => {
                for w in &node_warnings {
                    ctx.warn(w);
                }
                let texte = format!("BM25SearchNode: search failed: {e}");
                // « aucun index FTS ouvert » : le signal n'existe pas ici —
                // index jamais bâti ou en rebâti — contre un vrai échec.
                let chute = if catalogue_tenu && fts_handle.is_none() {
                    Chute::Indisponible(absent_pendant_l_indexation("plein texte"))
                } else if texte.contains("aucun index FTS") {
                    Chute::Indisponible(texte)
                } else {
                    Chute::Echec(texte)
                };
                return replier_la_branche(
                    ctx,
                    options.strict_signals,
                    &label,
                    "text",
                    &query_str,
                    &target.name,
                    crate::search::SearchSignals::BM25,
                    chute,
                );
            }
        };

        for w in &node_warnings {
            ctx.warn(w);
        }

        if let Some(exacts) = exacts {
            let unified = finish_signal(ctx, "BM25SearchNode", &target, exacts, result_mode, admitted_occurrences.as_ref(), &format!("{label}_exact"))?;
            ctx.set_output("exact", PortValue::new(unified));
        }
        let unified = finish_signal(ctx, "BM25SearchNode", &target, results, result_mode, admitted_occurrences.as_ref(), &label)?;
        let nombre = unified.len();
        ctx.set_output("results", PortValue::new(unified));
        statut_disponible(ctx, &label);

        // **Une fiche honnête de ce que *ce* nœud a fait.** Les compteurs des
        // autres signaux sont à zéro parce qu'il ne les a pas exécutés — c'est
        // vrai, pas une omission. Le port est facultatif : un graphe qui ne le
        // branche pas se comporte exactement comme avant.
        ctx.set_output(
            "meta",
            PortValue::new(crate::search::SearchMeta {
                query: query_str.clone(),
                target: target.name.clone(),
                signals: crate::search::SearchSignals::BM25,
                consistency: options.consistency,
                partial: false,
                pending_count: 0,
                vector_count: 0,
                bm25_count: nombre,
                sparse_count: 0,
                fused_count: nombre,
                reranked_count: 0,
                search_time_ms: debut.elapsed().as_millis() as u64,
                warnings: node_warnings.clone(),
                diagnostics: diag_bm25,
            }),
        );
        Ok(())
    }
}

// ─── SparseSearchNode ────────────────────────────────────────────────────────

/// Sparse vector search (SPLADE / BGE-M3).
pub struct SparseSearchNode {
    node_name: String,
    /// `None` : le budget vient de la requête (`budget_de_recherche`).
    limit: Option<usize>,
    /// `None` : celui de la requête (`options.result_mode`) — même motif que
    /// `bm25_mode` (B10). `Detailed` par `rechercher` rendait de l'agrégé.
    result_mode: Option<ResultMode>,
    signal: Option<String>,
}

impl SparseSearchNode {
    pub fn new(name: &str, limit: usize) -> Self {
        Self::avec_limite(name, Some(limit))
    }

    /// Le nœud dont le budget vient de la requête — la forme du gabarit
    /// (`budget_de_recherche`).
    pub fn depuis_la_requete(name: &str) -> Self {
        Self::avec_limite(name, None)
    }

    fn avec_limite(name: &str, limit: Option<usize>) -> Self {
        Self {
            node_name: name.to_string(),
            limit,
            result_mode: None,
            signal: None,
        }
    }

    pub fn with_result_mode(mut self, mode: ResultMode) -> Self {
        self.result_mode = Some(mode);
        self
    }

    /// Forme des fabriques : `None` = hériter de la requête.
    pub fn with_result_mode_opt(mut self, mode: Option<ResultMode>) -> Self {
        self.result_mode = mode;
        self
    }

    /// Étiquette des résultats (défaut : le nom du nœud).
    pub fn with_signal(mut self, signal: impl Into<String>) -> Self {
        self.signal = Some(signal.into());
        self
    }
}


impl Node for SparseSearchNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "SparseSearchNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({
            "limit": self.limit,
            "result_mode": self.result_mode,
            "signal": self.signal,
        })))
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::SparseSearchNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::SparseSearchNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let debut = std::time::Instant::now();
        let (query_str, target, options, vecteurs) = match extract_query_and_target(ctx, "SparseSearchNode")? {
            // Mode balayage : ce signal se tait, la source de fichiers répond.
            SignalInput::Scan => {
                ctx.set_output("results", PortValue::new(Vec::<UnifiedResult>::new()));
                return Ok(());
            }
            SignalInput::Query(q, t, o, v) => (q, t, o, v),
        };
        let limite = budget_de_recherche(self.limit, &options);

        // Ce que l'agent doit entendre — par la méta, pas par le journal du
        // nœud, que personne ne lit du côté de l'appelant. Même règle que
        // `VectorSearchNode`, appliquée ici avec un jour de retard : le
        // demi-portage que la réconciliation du 6 septembre a relevé.
        let mut node_warnings: Vec<String> = Vec::new();

        // Même règle que pour le vecteur : une cible qui ne déclare pas
        // `sparse` rend vide, elle ne casse pas le graphe qui la traverse.
        if !declares(&target, &options, "sparse") {
            ctx.warn(&format!(
                "SparseSearchNode: '{}' ne déclare pas le signal 'sparse' — aucun résultat épars",
                target.name
            ));
            ctx.set_output("results", PortValue::new(Vec::<UnifiedResult>::new()));
            return Ok(());
        }

        let conn = ctx
            .service::<ConnService>("conn")
            .ok_or("SparseSearchNode: 'conn' service not found")?
            .0.clone();
        let (options, admitted_occurrences) = occurrence_mask_options(ctx, &target, options, &conn)?;
        let label = self.signal.clone().unwrap_or_else(|| self.node_name.clone());
        let strict = options.strict_signals;

        // Le pré-filtre sparse est **exact** : pas de statistique de corpus,
        // donc un filtre ne peut retirer que des lignes, jamais changer un
        // score (doc 09 §1, prouvé par leur `test_filter_truth.rs`). Et il
        // n'est jamais perdant — au pire 30 % au-dessus d'une recherche
        // complète, gagnant sous 1 % du corpus (doc 09 §2.3). On le pose
        // sans arrière-pensée.
        // La poignée creuse est rangée par morceaux : le filtre aussi.
        let allowed = allowed_chunk_ids_for(ctx, "SparseSearchNode", &target, &options)?;

        // Try dual embedder first, then sparse embedder
        let dual_emb = ctx.service::<Arc<dyn DualEmbedder>>("dual_embedder").cloned();
        let sparse_emb = ctx.service::<Arc<dyn SparseEmbedder>>("sparse_embedder").cloned();
        let sparse_vec = if let Some(sv) = vecteurs.1 {
            // Embarqué une fois par la source, dual si le dense était demandé
            // aussi : pas de seconde passe avant ici.
            sv
        } else if let Some(dual) = dual_emb {
            match dual.embed_dual(&[query_str.clone()]) {
                Ok((_, sparse_vecs)) => sparse_vecs.into_iter().next().unwrap(),
                Err(e) => {
                    return replier_la_branche(
                        ctx,
                        strict,
                        &label,
                        "sparse",
                        &query_str,
                        &target.name,
                        crate::search::SearchSignals::SPARSE,
                        Chute::Indisponible(format!("SparseSearchNode: dual embed failed: {e}")),
                    )
                }
            }
        } else if let Some(sparse) = sparse_emb {
            match sparse.embed_sparse(&[query_str.clone()]) {
                Ok(vecs) => vecs.into_iter().next().unwrap(),
                Err(e) => {
                    return replier_la_branche(
                        ctx,
                        strict,
                        &label,
                        "sparse",
                        &query_str,
                        &target.name,
                        crate::search::SearchSignals::SPARSE,
                        Chute::Indisponible(format!("SparseSearchNode: sparse embed failed: {e}")),
                    )
                }
            }
        } else {
            return replier_la_branche(
                ctx,
                strict,
                &label,
                "sparse",
                &query_str,
                &target.name,
                crate::search::SearchSignals::SPARSE,
                Chute::Indisponible(
                    "SparseSearchNode: no 'dual_embedder' or 'sparse_embedder' service".to_string(),
                ),
            );
        };

        let handles = ctx
            .service::<HashMap<String, Arc<sparse_vector::handle::SparseHandle>>>("sparse_handles").cloned()
            .ok_or("SparseSearchNode: 'sparse_handles' service not found")?;

        let handle = match handles.get(&target.chunk_table) {
            Some(h) => h,
            None => {
                return replier_la_branche(
                    ctx,
                    strict,
                    &label,
                    "sparse",
                    &query_str,
                    &target.name,
                    crate::search::SearchSignals::SPARSE,
                    Chute::Indisponible(format!(
                        "SparseSearchNode: no sparse handle for '{}'",
                        target.chunk_table
                    )),
                )
            }
        };

        // Toujours par un backend : celui du catalogue, sinon celui de rag3db
        // sur la connexion du graphe ; le filtre (ids permis) suit.
        let backend = moteur_de_recherche(ctx, &conn);
        let chunk_results = crate::search::search_sparse_via_backend(
            handle,
            backend.as_ref(),
            &target.chunk_table,
            &sparse_vec,
            limite,
            &[], // empty fields for chunked entities (fields are on parent table)
            allowed.as_deref(),
        );
        let chunk_results = match chunk_results {
            Ok(r) => r,
            Err(e) => {
                return replier_la_branche(
                    ctx,
                    strict,
                    &label,
                    "sparse",
                    &query_str,
                    &target.name,
                    crate::search::SearchSignals::SPARSE,
                    Chute::Echec(format!("SparseSearchNode: search failed: {e}")),
                )
            }
        };

        // Resolve chunk-level results → parent-level with data enrichment
        // **Le dialecte du service, pas rag3db en dur** : sans lui, ce chemin
        // résolvait les chunks en Cypher sur PostgreSQL — B2 de la
        // réconciliation du 6 septembre 2026.
        let dialect = ctx
            .service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect")
            .cloned()
            .ok_or("'dialect' service not found")?;
        let admitted_parents = admitted_parent_uuids_for(ctx, &target, &options, &conn)?;
        let results = crate::search::resolve_vector_chunks_admitted(
            &*conn,
            &target,
            chunk_results,
            &target.enrich_fields,
            self.result_mode.unwrap_or(options.result_mode),
            dialect.as_ref(),
            admitted_parents.as_ref(),
        )
        ;
        let results = match results {
            Ok(r) => r,
            Err(e) => {
                return replier_la_branche(
                    ctx,
                    strict,
                    &label,
                    "sparse",
                    &query_str,
                    &target.name,
                    crate::search::SearchSignals::SPARSE,
                    Chute::Echec(format!("SparseSearchNode: resolve chunks failed: {e}")),
                )
            }
        };

        let unified = finish_signal(ctx, "SparseSearchNode", &target, results, self.result_mode.unwrap_or(options.result_mode), admitted_occurrences.as_ref(), &label)?;
        for w in &node_warnings {
            ctx.warn(w);
        }
        let nombre = unified.len();

        // **Un signal muet dit pourquoi.** Zéro résultat sparse peut vouloir
        // dire « ça n'existe pas » ou « ce n'est pas encore embarqué » ; le
        // marqueur `_sparse_hash` sait répondre, et le compte n'est fait que
        // dans ce cas-là. `Catalog::search` le faisait pour les deux signaux ;
        // ce chemin ne le faisait que pour le vecteur.
        if nombre == 0 {
            if let Some(v) = vue_de(ctx) {
                let marqueur = marqueur_dense_de(ctx, &target.chunk_table);
                v.forme().expliquer_le_silence_d_un_signal(
                    &target.chunk_table,
                    &marqueur,
                    crate::search::SearchSignals::SPARSE,
                    &mut node_warnings,
                );
            } else if let Some(cat) = ctx.service::<Arc<Mutex<Catalog>>>("catalog").cloned() {
                if let Ok(c) = cat.lock() { // L4 : repli sans vue
                    c.expliquer_le_silence_d_un_signal(
                        &target.chunk_table,
                        crate::search::SearchSignals::SPARSE,
                        &mut node_warnings,
                    );
                }
            }
        }

        ctx.set_output("results", PortValue::new(unified));
        statut_disponible(ctx, &label);
        ctx.set_output(
            "meta",
            PortValue::new(crate::search::SearchMeta {
                query: query_str.clone(),
                target: target.name.clone(),
                signals: crate::search::SearchSignals::SPARSE,
                consistency: options.consistency,
                partial: false,
                pending_count: 0,
                vector_count: 0,
                bm25_count: 0,
                sparse_count: nombre,
                fused_count: nombre,
                reranked_count: 0,
                warnings: node_warnings,
                search_time_ms: debut.elapsed().as_millis() as u64,
                diagnostics: None,
            }),
        );
        Ok(())
    }
}

// ─── FuseResultsNode ─────────────────────────────────────────────────────────

/// Ce que [`FuseResultsNode`] fait d'un résultat venu par plusieurs signaux. `Merge` (le défaut) en rend une ligne,
/// ses étiquettes jointes (`ability+text`) et ses enfants réunis ; `Keep` rend chaque venue avec l'étiquette de sa
/// branche, toutes au score fusionné de l'objet.
#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DuplicatePolicy {
    #[default]
    Merge,
    Keep,
}

/// L'étage qui a fourni le bloc de fusion (voir `base_de_fusion`).
#[derive(Clone, Copy, PartialEq)]
enum WeightSource {
    Caller,
    Entity,
    Engine,
}

/// Fusion N-aire de signaux étiquetés.
///
/// Entrées : les trois ports historiques `vector`, `bm25`, `sparse` (une liste
/// chacun, étiquetée par le nom du port), et le port `signals` en **fan-in** :
/// tout ce qui y arrive est regroupé par `UnifiedResult::signal`, dans l'ordre
/// de première apparition. Une étiquette présente des deux côtés est fusionnée
/// en une seule liste.
///
/// Poids : `weights` par étiquette ; sans entrée, `vector`/`bm25`/`sparse`
/// gardent les défauts de [`FusionConfig`] (0,7 / 0,3 / 0,2) et toute autre
/// étiquette vaut 1,0. `boost` nomme les étiquettes en rôle `Boost` : elles ne
/// participent pas à la fusion mais modulent le score fusionné — c'est ainsi
/// qu'un [`RerankNode`] se **mélange** au lieu de remplacer.
pub struct FuseResultsNode {
    duplicates: DuplicatePolicy,
    node_name: String,
    strategy: FusionStrategy,
    rrf_k: f64,
    weights: HashMap<String, f64>,
    default_weights: HashMap<String, f64>,
    boost: HashSet<String>,
    /// **Les étiquettes dominantes**, dans l'ordre : un résultat qu'elles ont
    /// trouvé passe devant tous les autres, par étiquette puis par son rang
    /// dans elle ; le reste suit dans l'ordre de la fusion. C'est la requête
    /// entière du plein texte (`bm25_exact`) qui ne se noie plus sous des
    /// signaux faibles (Lucie, 25 octobre 2026).
    dominant: Vec<String>,
    /// **The field of a result's name, when the query names it exactly** (c7's decision (B), 20 November 2026): a
    /// result whose `exact_name` field is the query, case included, goes before every other, dominant ones included.
    /// Typing `research` gives `research` first, as it did when its own short vector was there (Lucie's invariant: no
    /// difference of use). None: no such rule.
    exact_name: Option<String>,
    /// **The field that says a result folds children** (the bench on (B), 20 November 2026: a folded `namespace
    /// rag3db {` and an `impl PortDef {` came first; c7: (B) never brings a folded container first). A result whose
    /// field is not empty is not brought first by its name. None: no such rule.
    exact_name_leaf: Option<String>,
    top_k: Option<usize>,
    signal: Option<String>,
}

impl FuseResultsNode {
    pub fn new(name: &str) -> Self {
        Self {
            duplicates: DuplicatePolicy::Merge,
            node_name: name.to_string(),
            strategy: FusionStrategy::Rrf,
            rrf_k: DEFAULT_RRF_K,
            weights: HashMap::new(),
            default_weights: HashMap::new(),
            boost: HashSet::new(),
            dominant: Vec::new(),
            exact_name: None,
            exact_name_leaf: None,
            top_k: None,
            signal: None,
        }
    }

    pub fn with_duplicates(mut self, policy: DuplicatePolicy) -> Self {
        self.duplicates = policy;
        self
    }

    pub fn with_strategy(mut self, strategy: FusionStrategy) -> Self {
        self.strategy = strategy;
        self
    }

    pub fn with_rrf_k(mut self, k: f64) -> Self {
        self.rrf_k = k;
        self
    }

    /// Poids d'une étiquette — un **choix** du graphe : il prime sur la
    /// fusion déclarée par l'entité (échelle du 2 octobre 2026, pas C).
    pub fn with_weight(mut self, label: impl Into<String>, weight: f64) -> Self {
        self.weights.insert(label.into(), weight);
        self
    }

    /// Poids **par défaut** d'une étiquette : ne s'applique que si personne
    /// ne déclare — ni l'appelant, ni l'entité, ni un `with_weight`.
    pub fn with_default_weight(mut self, label: impl Into<String>, weight: f64) -> Self {
        self.default_weights.insert(label.into(), weight);
        self
    }

    /// Étiquette en rôle `Boost` (module le score fusionné au lieu d'y entrer).
    /// Names the field of a result's name: a result whose name is the query goes first (see `exact_name`).
    pub fn with_exact_name(mut self, field: impl Into<String>) -> Self {
        self.exact_name = Some(field.into());
        self
    }

    /// Names the field that says a result folds children: such a result is not brought first (see
    /// `exact_name_leaf`).
    pub fn with_exact_name_leaf(mut self, field: impl Into<String>) -> Self {
        self.exact_name_leaf = Some(field.into());
        self
    }

    /// Déclare une étiquette dominante (voir le champ `dominant`).
    pub fn with_dominant(mut self, label: impl Into<String>) -> Self {
        self.dominant.push(label.into());
        self
    }

    pub fn with_boost(mut self, label: impl Into<String>) -> Self {
        self.boost.insert(label.into());
        self
    }

    /// Troncature de chaque liste avant fusion.
    pub fn with_top_k(mut self, k: usize) -> Self {
        self.top_k = Some(k);
        self
    }

    /// Étiquette des résultats fusionnés (défaut : le nom du nœud).
    pub fn with_signal(mut self, signal: impl Into<String>) -> Self {
        self.signal = Some(signal.into());
        self
    }

    /// La configuration d'un signal, sur une base donnée.
    ///
    /// `gabarit_decide` : la base est le défaut du moteur, et ce que le
    /// gabarit a posé (poids, rôle) s'applique par-dessus. Sinon la base est
    /// une **déclaration** — celle de l'appelant ou d'une base de
    /// connaissances — et le gabarit ne la retouche pas ; seule sa
    /// troncature (`top_k`) reste, ce n'est pas un poids.
    fn signal_config(&self, label: &str, base: &FusionConfig, source: WeightSource) -> SignalConfig {
        let mut cfg = base.signal_config(label);
        match source {
            // L'appelant a parlé : rien ne le retouche.
            WeightSource::Caller => {}
            // L'entité a déclaré : seul un **choix** du graphe la retouche.
            WeightSource::Entity => {
                if let Some(w) = self.weights.get(label) {
                    cfg.weight = *w;
                }
            }
            // Personne n'a déclaré : le choix, sinon le défaut du gabarit.
            WeightSource::Engine => {
                if let Some(w) = self.weights.get(label) {
                    cfg.weight = *w;
                } else if let Some(w) = self.default_weights.get(label) {
                    cfg.weight = *w;
                }
            }
        }
        // Le rôle `Boost` décrit le **câblage** du graphe — un reranker
        // branché en `signals` module au lieu de fusionner. Structurel, il
        // s'applique quel que soit l'étage des poids : l'éteindre quand une
        // entité ou l'appelant déclarait sa fusion cassait le graphe, pas
        // les poids (latent jusqu'au 2 octobre 2026, personne ne combinait
        // boost et fusion déclarée).
        if self.boost.contains(label) {
            cfg.role = SignalRole::Boost;
        }
        if self.top_k.is_some() {
            cfg.top_k = self.top_k;
        }
        cfg
    }

    /// **D'où viennent les poids — l'échelle du 2 octobre 2026 (pas C).**
    /// Du plus fort au plus faible : l'appelant (`options.fusion`), le
    /// **choix** du graphe (`weights`), la fusion **déclarée** par l'entité
    /// (`fusion` de sa config, transportée en `Option` — jamais aplatie, la
    /// leçon du 18 septembre), le **défaut** du gabarit (`default_weights`),
    /// le moteur. Distinguer le choix du défaut est ce qui donne les deux
    /// pouvoirs : l'auteur de graphe qui écrit `weights` obtient toujours
    /// (l'exigence de Lucie), l'auteur d'entité continue de battre le défaut
    /// générique de `search_base.mmd`.
    ///
    /// Ce helper rend le **bloc** de base (stratégie, rrf_k, rôles) et son
    /// étage ; les poids par étiquette se superposent dans `signal_config`.
    fn base_de_fusion(qp: Option<&QueryPayload>) -> (FusionConfig, WeightSource) {
        match qp {
            Some(qp) if qp.options.fusion.is_some() => {
                (qp.options.fusion.clone().unwrap(), WeightSource::Caller)
            }
            Some(qp) if qp.target.as_ref().is_some_and(|t| t.default_fusion.is_some()) => (
                qp.target.as_ref().unwrap().default_fusion.clone().unwrap(),
                WeightSource::Entity,
            ),
            _ => (FusionConfig::default(), WeightSource::Engine),
        }
    }
}


impl Node for FuseResultsNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "FuseResultsNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        let mut boost: Vec<&String> = self.boost.iter().collect();
        boost.sort();
        Some(Box::new(serde_json::json!({
            "duplicates": self.duplicates,
            "strategy": self.strategy,
            "rrf_k": self.rrf_k,
            "weights": self.weights.iter().collect::<std::collections::BTreeMap<_, _>>(),
            "default_weights": self.default_weights.iter().collect::<std::collections::BTreeMap<_, _>>(),
            "boost": boost,
            "dominant": self.dominant,
            "exact_name": self.exact_name,
            "exact_name_leaf": self.exact_name_leaf,
            "top_k": self.top_k,
            "signal": self.signal,
        })))
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::FuseResultsNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::FuseResultsNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        // **Les statuts des branches** (port `status`, fan-in, facultatif —
        // repli par branche du 5 octobre 2026) : une branche tombée a rendu
        // une liste vide et son état ; la fusion tourne avec ce qui reste.
        // TOUTES les branches actives tombées, c'est une erreur agrégée —
        // jamais un résultat vide qui se fait passer pour un zéro légitime.
        let statuts: Vec<SignalBranchStatus> = ctx
            .take_input("status")
            .and_then(|pv| take_or_clone::<Vec<SignalBranchStatus>>(pv))
            .unwrap_or_default();
        if !statuts.is_empty() && statuts.iter().all(SignalBranchStatus::tombee) {
            let raisons: Vec<String> = statuts
                .iter()
                .filter_map(|st| {
                    let mot = match st.label.as_str() {
                        "vector" => "dense",
                        "bm25" => "text",
                        autre => autre,
                    };
                    st.message(mot)
                })
                .collect();
            return Err(format!(
                "FuseResultsNode: every signal branch is down — {}",
                raisons.join(" ; ")
            ));
        }

        // Listes étiquetées, dans l'ordre : ports nommés, puis fan-in par
        // étiquette (ordre de première apparition).
        let mut groups: Vec<(String, Vec<UnifiedResult>)> = Vec::new();
        fn push(groups: &mut Vec<(String, Vec<UnifiedResult>)>, label: String, r: UnifiedResult) {
            match groups.iter_mut().find(|(l, _)| *l == label) {
                Some((_, v)) => v.push(r),
                None => groups.push((label, vec![r])),
            }
        }
        for port in ["vector", "bm25", "sparse"] {
            for r in take_results(ctx, port) {
                push(&mut groups, port.to_string(), r);
            }
        }
        for r in take_results(ctx, "signals") {
            let label = r.signal.clone().unwrap_or_else(|| "signals".to_string());
            push(&mut groups, label, r);
        }

        let label_out = self.signal.clone().unwrap_or_else(|| self.node_name.clone());

        // La requête, si le gabarit l'a câblée : c'est elle qui dit d'où
        // viennent les poids.
        let qp = ctx.take_input("query").and_then(|pv| take_or_clone::<QueryPayload>(pv));
        let requete = qp.as_ref().map(|q| q.query.trim().to_string()).filter(|q| !q.is_empty());
        let (base, source) = Self::base_de_fusion(qp.as_ref());
        let (strategy, rrf_k) = if source == WeightSource::Engine {
            (self.strategy, self.rrf_k)
        } else {
            (base.strategy, base.rrf_k)
        };

        // Encode the typed identity only while scoring; external UUIDs remain untouched.
        let identity = |r: &UnifiedResult| serde_json::to_string(&(&r.entity, &r.uuid)).unwrap();
        let mut originals: HashMap<String, Vec<(String, UnifiedResult)>> = HashMap::new();
        // **Ce que chaque signal a dit**, avant que la fusion n'en garde qu'un
        // score : le score brut et le rang dans la liste du signal (pièce 1 de
        // la recherche de l'IDE).
        let mut evidence: HashMap<String, Vec<crate::dataflow::resultat::SignalScore>> = HashMap::new();
        let mut lists = Vec::new();
        // Le poids et le rôle de chaque étiquette, pour dire qui a porté une
        // ligne (`best_signal`).
        let mut poids_des_signaux: Vec<(String, SignalConfig)> = Vec::new();
        for (label, rows) in groups {
            let mut cfg = self.signal_config(&label, &base, source);
            poids_des_signaux.push((label.clone(), cfg));
            let mut seen = HashSet::new();
            let mut scored = Vec::new();
            // top_k bounds occurrences before either deduplication or evidence collection.
            for mut r in rows.into_iter().take(cfg.top_k.unwrap_or(usize::MAX)) {
                // `chunk.signal` : l'échelle de `chunk.score`. Une fusion en
                // amont l'a peut-être déjà dite ; c'est la sienne qui vaut.
                if let Some(c) = r.chunk.as_mut() {
                    c.signal.get_or_insert_with(|| label.clone());
                }
                for c in r.chunks.iter_mut().flatten() {
                    c.signal.get_or_insert_with(|| label.clone());
                }
                let id = identity(&r);
                originals.entry(id.clone()).or_default().push((label.clone(), r.clone()));
                if seen.insert(id.clone()) {
                    evidence.entry(id.clone()).or_default().push(crate::dataflow::resultat::SignalScore {
                        label: label.clone(),
                        score: r.score,
                        rank: scored.len() + 1,
                    });
                    let mut sr = SearchResult::from(r);
                    sr.uuid = id;
                    scored.push(sr);
                }
            }
            cfg.top_k = None;
            ctx.metric(&format!("signal.{label}"), scored.len() as f64);
            lists.push((scored, cfg));
        }
        let borrowed: Vec<(&[SearchResult], SignalConfig)> =
            lists.iter().map(|(l, c)| (l.as_slice(), *c)).collect();
        let mut scores = fuse_signals(&borrowed, strategy, rrf_k);
        // **A row that cannot carry a vector by design** (`sans_vecteur`: its parent has no chunk, a short declaration
        // of a value) is counted by each signal that reads chunks (`vector`, `sparse`) at the rank after the last of
        // that signal's list (c7's decision (A'), 20 November 2026). Not at zero: it is not buried under rows the
        // dense signal merely did not reach. Not rescaled to the total weight, as (A) did: a first in BM25 by a word
        // of the query then beat every row found by the sense (the bench: `manifest`, `index` first). A search by
        // the name itself is held by `exact_name`. An empty list imputes nothing (its last rank would be the first),
        // and only the RRF has ranks to impute.
        if strategy == crate::search::FusionStrategy::Rrf {
            let lisent_les_morceaux = |l: &str| l == "vector" || l == "sparse";
            let imputation: f64 = poids_des_signaux
                .iter()
                .zip(lists.iter())
                .filter(|((l, c), (liste, _))| c.role == SignalRole::Fuse && lisent_les_morceaux(l) && !liste.is_empty())
                .map(|((_, c), (liste, _))| c.weight / (rrf_k + liste.len() as f64 + 1.0))
                .sum();
            if imputation > 0.0 {
                for s in scores.iter_mut() {
                    if originals.get(&s.uuid).is_some_and(|v| v.iter().any(|(_, r)| r.sans_vecteur)) {
                        s.score += imputation;
                    }
                }
            }
        }
        scores.sort_by(crate::search::stable_order);
        // **Qui a porté la ligne** : la contribution de chaque signal à son
        // rang, poids / (k + rang), comme le RRF la compte. Les signaux en
        // rôle `boost` modulent sans faire le rang ; ils ne comptent que si
        // aucun signal ne fusionne (la fusion les traite alors comme tels).
        let fusionnent = poids_des_signaux.iter().any(|(_, c)| c.role == SignalRole::Fuse);
        let porteur = |dits: &[crate::dataflow::resultat::SignalScore]| {
            let mut meilleur: Option<(&crate::dataflow::resultat::SignalScore, f64)> = None;
            for s in dits {
                let Some((_, cfg)) = poids_des_signaux.iter().find(|(l, _)| *l == s.label) else { continue };
                if fusionnent && cfg.role != SignalRole::Fuse {
                    continue;
                }
                let part = cfg.weight / (rrf_k + s.rank as f64);
                if meilleur.is_none_or(|(_, m)| part > m) {
                    meilleur = Some((s, part));
                }
            }
            meilleur.map(|(s, _)| s.clone())
        };
        let mut fused = Vec::new();
        for sr in scores {
            let occurrences = originals.remove(&sr.uuid).unwrap_or_default();
            let dits = evidence.remove(&sr.uuid).unwrap_or_default();
            let best = porteur(&dits);
            if self.duplicates == DuplicatePolicy::Keep {
                // Keep the original evidence and branch label on each occurrence.
                // The score remains the object's fused score, not a raw branch score.
                for (label, mut r) in occurrences {
                    r.score = sr.score;
                    r.signal = Some(label);
                    r.signals = dits.clone();
                    r.best_signal = best.clone();
                    fused.push(r);
                }
                continue;
            }
            let Some((_, first)) = occurrences.first() else {continue;};
            let mut u = first.clone();
            u.score = sr.score;
            u.signals = dits;
            u.best_signal = best;
            u.chunk = sr.chunk;
            u.chunks = sr.chunks;
            let mut labels = Vec::new();
            for (label, r) in &occurrences {
                if !labels.contains(label) {labels.push(label.clone());}
                if let Some(children) = &r.matched_children {
                    let merged = u.matched_children.get_or_insert_with(Vec::new);
                    for child in children {
                        // Distinct proofs for the same entity are preserved as well.
                        if !merged.iter().any(|old| serde_json::to_value(old).ok() == serde_json::to_value(child).ok()) {
                            merged.push(child.clone());
                        }
                    }
                }
                if let Some(children) = &r.other_children {
                    let merged = u.other_children.get_or_insert_with(Vec::new);
                    for child in children {
                        if !merged.iter().any(|old| serde_json::to_value(old).ok() == serde_json::to_value(child).ok()) {
                            merged.push(child.clone());
                        }
                    }
                }
            }
            u.signal = Some(self.signal.clone().unwrap_or_else(|| if labels.is_empty(){label_out.clone()}else{labels.join("+")}));
            fused.push(u);
        }

        // **Les dominants devant** : par étiquette dominante puis par rang
        // dans elle ; les autres gardent l'ordre de la fusion.
        if !self.dominant.is_empty() {
            let cle = |u: &UnifiedResult| -> Option<(usize, usize)> {
                self.dominant
                    .iter()
                    .enumerate()
                    .filter_map(|(d, label)| u.signals.iter().find(|s| &s.label == label).map(|s| (d, s.rank)))
                    .min()
            };
            let mut ranges: Vec<(Option<(usize, usize)>, usize, UnifiedResult)> =
                fused.into_iter().enumerate().map(|(i, u)| (cle(&u), i, u)).collect();
            ranges.sort_by(|a, b| match (a.0, b.0) {
                (Some(x), Some(y)) => x.cmp(&y).then(a.1.cmp(&b.1)),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => a.1.cmp(&b.1),
            });
            fused = ranges.into_iter().map(|(_, _, u)| u).collect();
        }

        // **A row without a vector never passes the best row with a vector** (c7, 20 November 2026; the bench on (A'):
        // `manifest` and `s = index.read_text()`, without a vector, stayed first by the dominant `bm25_exact`, a word
        // of the query being their name or in their content). After the dominant ones, the first row with a vector
        // goes before the rows without one that preceded it; they follow it in their order. Only the name typed
        // exactly, below, brings a row without a vector first.
        if let Some(p) = fused.iter().position(|u| !u.sans_vecteur) {
            if p > 0 {
                let meilleur = fused.remove(p);
                fused.insert(0, meilleur);
            }
        }

        // **A name typed exactly first** (c7's decision (B)): the results whose name field is the whole query, trimmed,
        // case included, go before every other, in the order they had; the rest follows in its order.
        if let (Some(champ), Some(q)) = (self.exact_name.as_deref(), requete.as_deref().map(str::trim)) {
            // A folded container (it folds children) is never brought first by its name.
            let feuille = |u: &UnifiedResult| match &self.exact_name_leaf {
                None => true,
                Some(plis) => u.data.as_ref().and_then(|d| d.get(plis)).and_then(|v| v.as_str()).is_none_or(|s| s.is_empty() || s == "?"),
            };
            let nom = |u: &UnifiedResult| u.data.as_ref().and_then(|d| d.get(champ)).and_then(|v| v.as_str()).map(str::to_string);
            // **Within a typo** (c7, 22 November 2026): when no result is named the query, a query of one token
            // brings first the names within as many edits as the whole query searches it (`whole_query_distance`).
            let aucun_exact = !fused.iter().any(|u| feuille(u) && nom(u).as_deref() == Some(q));
            let nomme = |u: &UnifiedResult| {
                feuille(u) && nom(u).is_some_and(|n| n == q || (aucun_exact && crate::search::typo_of(&n, q)))
            };
            let (devant, reste): (Vec<UnifiedResult>, Vec<UnifiedResult>) = fused.into_iter().partition(nomme);
            fused = devant.into_iter().chain(reste).collect();
        }

        ctx.set_output("results", PortValue::new(fused));
        Ok(())
    }
}

// ─── RerankNode ──────────────────────────────────────────────────────────────

/// Cross-encoder sur la tête des résultats.
///
/// Re-score les `candidates` premiers résultats avec le service `service`
/// (`Arc<dyn Reranker>`, `"reranker"` par défaut) et laisse passer la queue
/// inchangée. Sa sortie est un signal comme un autre : placé après la fusion il
/// **remplace** l'ordre ; branché sur le port `signals` d'un `FuseResultsNode`
/// avec `boost='<son étiquette>'`, il **module** l'ordre fusionné.
///
/// Il a besoin du texte des passages (chunk retrouvé, ou `_content` enrichi) :
/// s'il n'y en a aucun, ou si aucun reranker n'est configuré, il avertit et
/// laisse passer — comme le faisait le monolithe.
pub struct RerankNode {
    node_name: String,
    /// `None` : le pool vient de la requête (`options.rerank`), `0` = passe.
    candidates: Option<usize>,
    service: String,
    signal: Option<String>,
    keep_signal: bool,
}

impl RerankNode {
    pub const DEFAULT_CANDIDATES: usize = 20;

    pub fn new(name: &str) -> Self {
        Self {
            node_name: name.to_string(),
            candidates: None,
            service: "reranker".to_string(),
            signal: None,
            keep_signal: false,
        }
    }

    /// Taille du pool re-scoré (le reste passe inchangé).
    ///
    /// **`0` est un passe-plat exact** : ni service consulté, ni étiquette
    /// touchée, ni journal. C'est ce qui permet à un graphe figé de porter un
    /// cross-encoder que l'appelant allume ou non — un graphe-outil n'a pas de
    /// conditionnelle, mais un nœud peut avoir un zéro qui veut dire « passe ».
    pub fn with_candidates(mut self, n: usize) -> Self {
        self.candidates = Some(n);
        self
    }

    /// Garder l'étiquette d'origine des résultats au lieu de la remplacer.
    ///
    /// Par défaut le nœud ré-étiquette (c'est ce qui permet à une fusion en
    /// aval de le reconnaître par son nom et de l'utiliser en `boost`). Dans
    /// une chaîne où le rerank est la dernière étape, la provenance —
    /// `bm25+vector` — vaut plus que le nom du dernier nœud traversé.
    pub fn with_keep_signal(mut self, keep: bool) -> Self {
        self.keep_signal = keep;
        self
    }

    /// Clé du service `Arc<dyn Reranker>` à utiliser.
    pub fn with_service(mut self, key: impl Into<String>) -> Self {
        self.service = key.into();
        self
    }

    /// Étiquette des résultats (défaut : le nom du nœud).
    pub fn with_signal(mut self, signal: impl Into<String>) -> Self {
        self.signal = Some(signal.into());
        self
    }
}

impl Node for RerankNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "RerankNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({
            "candidates": self.candidates,
            "service": self.service,
            "signal": self.signal,
            "keep_signal": self.keep_signal,
        })))
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::RerankNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::RerankNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let mut results = ctx.take_input("results")
            .and_then(|pv| take_or_clone::<Vec<UnifiedResult>>(pv))
            .ok_or("RerankNode: missing 'results' input")?;
        let qp = ctx.take_input("query")
            .and_then(|pv| take_or_clone::<QueryPayload>(pv))
            .ok_or("RerankNode: missing 'query' input")?;

        // Le pool : celui du nœud si le gabarit l'a posé, sinon celui de la
        // requête (`options.rerank`), sinon zéro.
        let candidats = self
            .candidates
            .unwrap_or_else(|| qp.options.rerank.as_ref().map(|r| r.candidates).unwrap_or(0));

        // Zéro candidat : on ne fait rien, et on ne dit rien non plus. Pas de
        // service consulté, pas d'avertissement, pas d'étiquette changée —
        // sinon un outil qui porte un cross-encoder éteint remplirait ses
        // journaux d'une absence voulue.
        if candidats == 0 {
            ctx.set_output("results", PortValue::new(results));
            return Ok(());
        }
        let label = self.signal.clone().unwrap_or_else(|| self.node_name.clone());

        // Ce que l'agent doit entendre passe par la méta, pas par le journal
        // du nœud : « aucun reranker configuré » n'atteignait jamais
        // l'appelant sur ce chemin — B7 de la réconciliation.
        let mut node_warnings: Vec<String> = Vec::new();
        let mut reranked_count = 0usize;
        let emettre_meta = |ctx: &mut NodeContext, warnings: Vec<String>, reranked: usize| {
            ctx.set_output(
                "meta",
                PortValue::new(crate::search::SearchMeta {
                    query: qp.query.clone(),
                    target: qp.target_name.clone(),
                    signals: crate::search::SearchSignals::NONE,
                    consistency: qp.options.consistency,
                    partial: false,
                    pending_count: 0,
                    vector_count: 0,
                    bm25_count: 0,
                    sparse_count: 0,
                    fused_count: 0,
                    reranked_count: reranked,
                    warnings,
                    search_time_ms: 0,
                    diagnostics: None,
                }),
            );
        };

        let reranker = ctx.service::<Arc<dyn Reranker>>(&self.service).cloned();
        let Some(reranker) = reranker else {
            node_warnings.push(format!(
                "rerank demandé, aucun reranker configuré (service '{}') — ordre de fusion conservé",
                self.service
            ));
            for w in &node_warnings {
                ctx.warn(w);
            }
            if !self.keep_signal {
                retag(&mut results, &label);
            }
            ctx.set_output("results", PortValue::new(results));
            emettre_meta(ctx, node_warnings, 0);
            return Ok(());
        };

        // Rien à relire (le balayage, ou aucune réponse) : on ne dérange pas
        // le relecteur. Sa présence, elle, a déjà été dite plus haut.
        if results.is_empty() {
            ctx.set_output("results", PortValue::new(results));
            return Ok(());
        }

        // **Le plancher du pool** : au moins `limit + offset`, sinon la
        // pagination coupe dans des résultats que le cross-encoder n'a pas vus.
        let pool = candidats
            .max(qp.options.limit + qp.options.offset)
            .min(results.len());
        let tail = results.split_off(pool);

        // **Le pool a besoin de texte.** Un résultat sans chunk ni `_content`
        // ne donne rien au cross-encoder ; le monolithe allait le chercher
        // avant de constituer les passages, ce nœud avertissait et laissait
        // passer.
        if let Some(target) = qp.target.as_ref() {
            if results.iter().any(|r| r.data.is_none()) && !target.enrich_fields.is_empty() {
                let conn = ctx.service::<ConnService>("conn").map(|c| c.0.clone());
                let backend = conn.as_ref().map(|c| moteur_de_recherche(ctx, c));
                let signaux: Vec<crate::dataflow::resultat::Provenance> =
                    results.iter().map(crate::dataflow::resultat::Provenance::of).collect();
                let mut plats: Vec<SearchResult> =
                    results.iter().cloned().map(SearchResult::from).collect();
                let issue = match backend {
                    Some(b) => crate::search::enrich_results_with_data_via_backend(
                        b.as_ref(), &target.parent_table, &target.enrich_fields, &mut plats,
                    ),
                    None => Ok(()),
                };
                match issue {
                    Ok(()) => {
                        results = plats
                            .into_iter()
                            .zip(signaux)
                            .map(|(r, provenance)| provenance.restore(r))
                            .collect();
                    }
                    Err(e) => node_warnings.push(format!(
                        "RerankNode: enrichissement du pool impossible ({e}) — le cross-encoder \
                         travaille sur ce qu'il a"
                    )),
                }
            }
        }

        let passages: Vec<String> = results
            .iter()
            .map(|u| passage_text(&SearchResult::from(u.clone())))
            .collect();

        if !passages.is_empty() && passages.iter().all(|p| p.is_empty()) {
            node_warnings.push(
                "RerankNode: aucun texte de passage disponible (ni chunk, ni _content) — ordre d'entrée conservé"
                    .to_string(),
            );
            for w in &node_warnings {
                ctx.warn(w);
            }
            results.extend(tail);
            if !self.keep_signal {
                retag(&mut results, &label);
            }
            ctx.set_output("results", PortValue::new(results));
            emettre_meta(ctx, node_warnings, 0);
            return Ok(());
        }

        match reranker.rerank(&qp.query, &passages) {
            Ok(scores) if scores.len() == results.len() => {
                let mut idx: Vec<usize> = (0..results.len()).collect();
                idx.sort_by(|&a, &b| {
                    scores[b]
                        .partial_cmp(&scores[a])
                        .unwrap_or(std::cmp::Ordering::Equal)
                        .then(a.cmp(&b))
                });
                // Le score du relecteur devient le score du résultat, et sa
                // ligne s'ajoute à ce que chaque signal a dit (pièce 2 de la
                // recherche de l'IDE) : la page montre l'avant et l'après.
                let mut reordered: Vec<UnifiedResult> = idx
                    .into_iter()
                    .enumerate()
                    .map(|(rang, i)| {
                        let mut r = results[i].clone();
                        r.score = scores[i] as f64;
                        // Le relecteur fait le rang de la tête : c'est lui qui
                        // porte la ligne désormais.
                        let dit = crate::dataflow::resultat::SignalScore {
                            label: label.clone(),
                            score: scores[i] as f64,
                            rank: rang + 1,
                        };
                        r.best_signal = Some(dit.clone());
                        r.signals.push(dit);
                        r
                    })
                    .collect();
                ctx.metric("reranked", reordered.len() as f64);
                reranked_count = reordered.len();
                reordered.extend(tail);
                results = reordered;
            }
            Ok(scores) => {
                node_warnings.push(format!(
                    "RerankNode ({}): {} scores pour {} passages — ordre d'entrée conservé",
                    reranker.name(),
                    scores.len(),
                    results.len()
                ));
                results.extend(tail);
            }
            Err(e) => {
                node_warnings.push(format!(
                    "RerankNode ({}): {e} — ordre d'entrée conservé",
                    reranker.name()
                ));
                results.extend(tail);
            }
        }
        for w in &node_warnings {
            ctx.warn(w);
        }
        if !self.keep_signal {
            retag(&mut results, &label);
        }
        ctx.set_output("results", PortValue::new(results));
        emettre_meta(ctx, node_warnings, reranked_count);
        Ok(())
    }
}

// ─── PaginateNode ────────────────────────────────────────────────────────────

/// **La page demandée, et rien de plus.** `offset` puis `limit`, lus dans la
/// requête — après le rerank, avant la résolution, comme le monolithe.
///
/// Sans lui, le chemin composable rendait l'union des branches (jusqu'à
/// `2 × limit`) et `offset` était inerte — B3 de la réconciliation du
/// 6 septembre 2026. Il n'a pas de configuration : ce que la page vaut est
/// une décision de l'appelant, elle voyage avec la requête.
pub struct PaginateNode {
    node_name: String,
}

impl PaginateNode {
    pub fn new(name: &str) -> Self {
        Self { node_name: name.to_string() }
    }
}

impl Node for PaginateNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "PaginateNode"
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::PaginateNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::PaginateNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let mut results = ctx.take_input("results")
            .and_then(|pv| take_or_clone::<Vec<UnifiedResult>>(pv))
            .ok_or("PaginateNode: missing 'results' input")?;
        let qp = ctx.take_input("query")
            .and_then(|pv| take_or_clone::<QueryPayload>(pv))
            .ok_or("PaginateNode: missing 'query' input")?;
        let (offset, limit) = (qp.options.offset, qp.options.limit);
        ctx.metric("avant", results.len() as f64);
        if offset >= results.len() {
            results.clear();
        } else if offset > 0 {
            results = results.split_off(offset);
        }
        results.truncate(limit);
        ctx.metric("apres", results.len() as f64);
        ctx.set_output("results", PortValue::new(results));
        Ok(())
    }
}

// ─── ResolveParentNode ───────────────────────────────────────────────────────

/// Resolves chunk results → parent entities with data enrichment.
///
/// Takes `results` and optionally `query` (for the SearchTarget). If no query
/// input is provided, the SearchTarget must be registered as a service.
pub struct ResolveParentNode {
    node_name: String,
    return_fields: Vec<String>,
}

impl ResolveParentNode {
    pub fn new(name: &str) -> Self {
        Self {
            node_name: name.to_string(),
            return_fields: vec![],
        }
    }

    pub fn with_return_fields(mut self, fields: Vec<String>) -> Self {
        self.return_fields = fields;
        self
    }
}


impl Node for ResolveParentNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "ResolveParentNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(if self.return_fields.is_empty() {
            serde_json::json!({})
        } else {
            serde_json::json!({ "return_fields": self.return_fields })
        }))
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::ResolveParentNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::ResolveParentNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let results = ctx.take_input("results")
            .and_then(|pv| take_or_clone::<Vec<UnifiedResult>>(pv))
            .ok_or("ResolveParentNode: missing 'results' input")?;

        // Get SearchTarget from query input
        let qp = ctx.take_input("query")
            .and_then(|pv| take_or_clone::<QueryPayload>(pv))
            .ok_or("ResolveParentNode: no 'query' input with resolved SearchTarget")?;

        // Rien à résoudre sur rien — avant d'exiger la cible : en mode
        // balayage (catalogue occupé), la requête descend sans cible résolue
        // et les signaux sont vides ; ce nœud n'a pas à casser le graphe.
        if results.is_empty() {
            ctx.set_output("results", PortValue::new(Vec::<UnifiedResult>::new()));
            return Ok(());
        }

        let target = qp.target
            .ok_or("ResolveParentNode: Query has no resolved SearchTarget")?;

        let conn = ctx
            .service::<ConnService>("conn")
            .ok_or("ResolveParentNode: 'conn' service not found")?
            .0.clone();

        // Les signaux ont déjà projeté leurs UUID vers les occurrences :
        // enrichir ces résultats suit leur entité, pas leur table d'index.
        let (result_entity, default_fields) = match &target.occurrence_projection {
            Some(p) => (p.entity.as_str(), p.fields.as_slice()),
            None => (target.parent_table.as_str(), target.enrich_fields.as_slice()),
        };
        let return_fields = if self.return_fields.is_empty() {
            default_fields
        } else {
            self.return_fields.as_slice()
        };

        // Results are already parent-level (resolved by upstream nodes).
        // Enrich with data fields via UUID-based lookup. L'étiquette de signal
        // ne survit pas au passage par `SearchResult` : on la garde à part.
        // Et ce que chaque signal en a dit (`signals`, pièce 1 de la recherche de l'IDE).
        let signals: Vec<crate::dataflow::resultat::Provenance> =
            results.iter().map(crate::dataflow::resultat::Provenance::of).collect();
        let mut search_results: Vec<SearchResult> =
            results.into_iter().map(SearchResult::from).collect();

        // **`parent_table`, pas `name`.** Pour une base de connaissances, le nom
        // est `MaKB` et la table qui porte les lignes est `MaKB_Index` :
        // enrichir sur le nom faisait un `MATCH (n:MaKB)` sur une table qui
        // n'existe pas. Le monolithe passait la table ; ce nœud passait le
        // nom — B1 de la réconciliation du 6 septembre 2026.
        //
        // **Et par le backend quand il y en a un** : l'enrichissement direct
        // est du Cypher, qui ne parle à aucune base SQL. Le monolithe passait
        // par `enrich_results_with_data_via_backend` ; ce nœud non, et sur
        // PostgreSQL il échouait sur `MATCH`. Sans service `catalog`, le
        // Cypher direct reste le chemin — c'est le montage minimal des tests.
        let backend = moteur_de_recherche(ctx, &conn);
        crate::search::enrich_results_with_data_via_backend(
            backend.as_ref(), result_entity, return_fields, &mut search_results,
        )
        .map_err(|e| format!("ResolveParentNode: enrich failed: {e}"))?;

        // **Vers l'entité source, après la page** (`SourceResolved`), avec la
        // déduplication du monolithe : deux lignes d'index du même document
        // ne rendent qu'un document. La provenance suit par la source : c'est
        // le signal du meilleur original qui reste.
        // Une projection publique a déjà atteint l'identité de sortie :
        // elle ne porte pas les références singulières des anciennes KB.
        let signals: Vec<crate::dataflow::resultat::Provenance> = if qp.options.result_mode == ResultMode::SourceResolved
            && target.has_source_refs
            && target.occurrence_projection.is_none()
        {
            let mut par_source: HashMap<String, crate::dataflow::resultat::Provenance> = HashMap::new();
            for (r, sig) in search_results.iter().zip(signals.iter()) {
                if let Some(src) = r.data.as_ref().and_then(|d| d.get("_source_uuid")).and_then(|v| v.as_str()) {
                    par_source.entry(src.to_string()).or_insert_with(|| sig.clone());
                }
            }
            match vue_de(ctx) {
                Some(v) => v.forme().resolve_to_source_entities(&mut search_results),
                None => ctx
                    .service::<Arc<Mutex<Catalog>>>("catalog")
                    .cloned()
                    .ok_or("ResolveParentNode: result_mode=source_resolved needs the 'catalog' service")?
                    .lock() // L4 : repli sans vue
                    .unwrap()
                    .resolve_to_source_entities(&mut search_results),
            }
            .map_err(|e| format!("ResolveParentNode: source resolution failed: {e}"))?;
            search_results
                .iter()
                .map(|r| par_source.get(&r.uuid).cloned().unwrap_or_default())
                .collect()
        } else {
            signals
        };

        let enriched: Vec<UnifiedResult> = search_results
            .into_iter()
            .zip(signals)
            .map(|(r, provenance)| provenance.restore(r))
            .collect();

        ctx.set_output("results", PortValue::new(enriched));
        Ok(())
    }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

/// Extract query string and resolved SearchTarget from a Query input.
/// Les vecteurs de la requête, quand la source les a embarqués.
type VecteursDeRequete = (Option<Vec<f32>>, Option<crate::sparse_index::SparseVector>);

/// **The rows whose name is the whole query, read by the name** (c7, 20 November 2026; the bench on the tablet's depot:
/// `lib`, `result`, `con`, `__all__`, `PORT` absent from the top 10, while a search bounded to their file gave them
/// first). The promotion of the exact name (`FuseResultsNode`'s `exact_name`) only sees the fused list, bounded
/// before it: a common name, or one the full text finds inside many words (`con` in `release_connection`), never
/// entered it. This node reads them directly, bounded to `limit`, with the filter of the query (paths, languages,
/// the caller's) and the visible generation, and gives them to the fusion as one more signal; the promotion then
/// brings them first. On an entity with occurrences, the occurrences are read (`Scope`, where the name lives), with
/// the fields the other signals project.
pub struct ExactNameNode {
    node_name: String,
    field: String,
    /// A folded container (this field names the children it folds) is never read by its name: the fusion never
    /// brings it first by its name either (`exact_name_leaf`), and a small one is not a search candidate at all.
    leaf: Option<String>,
    limit: usize,
    signal: String,
}

impl ExactNameNode {
    pub fn new(name: &str) -> Self {
        Self { node_name: name.to_string(), field: "name".into(), leaf: None, limit: 20, signal: "name_exact".into() }
    }
    pub fn with_leaf(mut self, field: impl Into<String>) -> Self {
        self.leaf = Some(field.into());
        self
    }
    pub fn with_field(mut self, field: impl Into<String>) -> Self {
        self.field = field.into();
        self
    }
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }
    pub fn with_signal(mut self, signal: impl Into<String>) -> Self {
        self.signal = signal.into();
        self
    }
}

impl Node for ExactNameNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "ExactNameNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({ "field": self.field, "leaf": self.leaf, "limit": self.limit, "signal": self.signal })))
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::ExactNameNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::ExactNameNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        use crate::filter::{FilterCondition, FilterValue};
        let vide = |ctx: &mut NodeContext| {
            ctx.set_output("results", PortValue::new(Vec::<UnifiedResult>::new()));
            Ok(())
        };
        let (requete, target, options, _) = match extract_query_and_target(ctx, "ExactNameNode")? {
            SignalInput::Scan => return vide(ctx),
            SignalInput::Query(q, t, o, v) => (q, t, o, v),
        };
        let nom = requete.trim().to_string();
        if nom.is_empty() || self.limit == 0 {
            return vide(ctx);
        }
        let conn = ctx.service::<ConnService>("conn").ok_or("ExactNameNode: 'conn' service not found")?.0.clone();
        // The public entity: the occurrences when the target has some (the name lives there), the target otherwise.
        let mut public = target.clone();
        let champs: Vec<String> = match &target.occurrence_projection {
            Some(p) => {
                public.parent_table = p.entity.clone();
                p.fields.clone()
            }
            None => Vec::new(),
        };
        public.filter_indirection = None;
        public.occurrence_projection = None;
        // The filter of the query, the cell, and the visible generation, as every signal reads them.
        let admitted = |ctx: &mut NodeContext, par_le_nom: FilterCondition| -> Result<Vec<String>, String> {
            let mut opts = options.clone();
            opts.filter_condition = Some(match options.filter_condition.clone() {
                Some(f) => FilterCondition::Must(vec![f, par_le_nom]),
                None => par_le_nom,
            });
            Ok(admitted_parent_uuids_for(ctx, &public, &opts, &conn)?.unwrap_or_default().into_iter().collect())
        };
        let mut uuids = admitted(ctx, FilterCondition::Field { key: self.field.clone(), value: FilterValue::Direct(crate::connection::CypherValue::String(nom.clone())) })?;
        // **A name typed with one typo** (c7, 22 November 2026, the bench's q42 to q45): no name is the query, the
        // query is one token, and the whole query searches it within a typo — then the names within that many edits,
        // so « FuseResultNode » gives `FuseResultsNode`'s declaration as « FuseResultsNode » does. Only where the
        // dialect has an edit distance.
        let distance = crate::search::whole_query_distance(&nom);
        let sait = ctx
            .service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect")
            .is_some_and(|d| d.filter_within_edits("n", "p", 1).is_some());
        // Two swapped letters are one typo (OSA, c7): Levenshtein counts them two, so the base preselects within
        // twice the distance and `typo_of` decides below, on the names read.
        let mut par_faute = false;
        if uuids.is_empty() && distance > 0 && !nom.contains(char::is_whitespace) && nom.chars().count() >= crate::search::MIN_TYPO_NAME_CHARS && sait {
            par_faute = true;
            uuids = admitted(
                ctx,
                FilterCondition::Field {
                    key: self.field.clone(),
                    value: FilterValue::Ops(vec![crate::filter::FilterOp::WithinEdits { value: nom.clone(), max: distance.saturating_mul(2) }]),
                },
            )?;
        }
        uuids.sort();
        uuids.truncate(if par_faute { self.limit.saturating_mul(10) } else { self.limit });
        if uuids.is_empty() {
            return vide(ctx);
        }
        let mut lus: Vec<&str> = champs.iter().map(String::as_str).collect();
        for f in std::iter::once(self.field.as_str()).chain(self.leaf.as_deref()) {
            if !lus.contains(&f) {
                lus.push(f);
            }
        }
        let refs: Vec<&str> = uuids.iter().map(String::as_str).collect();
        let lignes = moteur_de_recherche(ctx, &conn).fetch_entities(&public.parent_table, &refs, &lus)?;
        let feuille = |l: &crate::search_backend::EntityRow| match &self.leaf {
            None => true,
            Some(plis) => l.data.get(plis).and_then(|v| v.as_str()).is_none_or(|s| s.is_empty() || s == "?"),
        };
        let champ = self.field.clone();
        let faute = |l: &crate::search_backend::EntityRow| {
            !par_faute || l.data.get(&champ).and_then(|v| v.as_str()).is_some_and(|n| crate::search::typo_of(n, &nom))
        };
        let resultats: Vec<UnifiedResult> = lignes
            .into_iter()
            .filter(feuille)
            .filter(faute)
            .take(self.limit)
            .map(|l| {
                let mut u = UnifiedResult::from(crate::search::SearchResult {
                    uuid: l.uuid,
                    score: 1.0,
                    entity: Some(public.parent_table.clone()),
                    data: Some(l.data),
                    chunk: None,
                    chunks: None,
                    sans_vecteur: false,
                });
                u.signal = Some(self.signal.clone());
                u
            })
            .collect();
        ctx.metric(&format!("signal.{}", self.signal), resultats.len() as f64);
        ctx.set_output("results", PortValue::new(resultats));
        Ok(())
    }
}

/// Ce qu'un nœud de signal reçoit : une requête à chercher, ou l'ordre de se
/// taire — le mode balayage répond par les fichiers, pas par l'index, et la
/// cible peut même ne pas être résolue (catalogue occupé).
enum SignalInput {
    Scan,
    Query(String, SearchTarget, crate::search::SearchOptions, VecteursDeRequete),
}

fn extract_query_and_target(
    ctx: &mut NodeContext,
    node_type: &str,
) -> Result<SignalInput, String> {
    let qp = ctx.take_input("query")
        .and_then(|pv| take_or_clone::<QueryPayload>(pv))
        .ok_or_else(|| format!("{node_type}: missing 'query' input"))?;
    if qp.scan {
        return Ok(SignalInput::Scan);
    }
    let vecteurs = (qp.embedding, qp.sparse);
    match qp.target {
        // Les options **voyagent avec la requête**. Elles étaient jetées ici
        // jusqu'au 27 août : un graphe composé à la main filtrait ou ne
        // filtrait pas selon le nœud branché, sans rien dire
        // (`e2e_code::the_per_signal_path_drops_the_search_options_today`).
        Some(t) => Ok(SignalInput::Query(qp.query, t, qp.options, vecteurs)),
        None => Err(format!("{node_type}: Query has no resolved SearchTarget (use SearchSourceNode upstream)")),
    }
}

/// **Le pré-filtre du chemin par signal.**
///
/// La condition portée par la requête — celle de l'appelant, ou celle qu'un
/// domaine de travail a posée — devient des offsets lucivy. Ce n'est pas un
/// tri après coup : le jeu d'ids descend jusqu'aux résolveurs, et la
/// `doc_freq` est comptée sur le sous-ensemble. Un document score donc comme
/// si l'index ne contenait que ce qui est autorisé.
///
/// Sans catalogue dans le registre, on ne peut pas résoudre : on le **dit**
/// plutôt que de rendre un résultat trop large en silence.
/// **Le moteur de recherche du graphe** : celui du catalogue s'il est
/// servi, sinon celui de rag3db sur la connexion du graphe (le montage
/// minimal des tests). Les requêtes de recherche vivent sous lui, jamais
/// en Cypher direct dans un nœud.
/// **Le marqueur dense du modèle courant**, d'après les services de l'appel
/// (les modèles enregistrés et le modèle courant, figés avec la vue) ; à
/// défaut, celui d'avant.
fn marqueur_dense_de(ctx: &NodeContext, chunk_table: &str) -> String {
    let modeles = ctx.service::<Vec<crate::embedding_storage::EmbeddingModelEntry>>("embedding_models");
    let slug = ctx.service::<String>("embedding_slug");
    match (modeles, slug) {
        (Some(m), Some(s)) => crate::read_view::vector_storage_from(chunk_table, s, m).map(|st| st.marker).unwrap_or_else(|_| "_embed_hash".to_string()),
        _ => "_embed_hash".to_string(),
    }
}

/// **La vue de lecture de l'appel** (lot L4), si elle vaut pour sa cellule :
/// la forme s'y lit sans le mutex du catalogue. Une autre cellule que celle
/// de la vue lit par le catalogue.
pub(crate) fn vue_de(ctx: &NodeContext) -> Option<Arc<crate::read_view::ReadView>> {
    let vue = ctx.service::<Arc<crate::read_view::ReadViewCell>>(crate::read_view::READ_VIEW_SERVICE)?.current()?;
    match ctx.service::<crate::scope::Scope>("scope") {
        Some(cellule) if *cellule != *vue.scope() => None,
        _ => Some(vue),
    }
}

pub(crate) fn moteur_de_recherche(ctx: &NodeContext, conn: &Arc<dyn crate::connection::DbConnection>) -> Arc<dyn crate::search_backend::SearchBackend> {
    // Par la vue : son moteur extérieur s'il y en a un, sinon celui du
    // catalogue sur la connexion de l'appel (celle de lecture), sans le mutex.
    if let Some(v) = vue_de(ctx) {
        return v
            .search_backend_externe
            .clone()
            .unwrap_or_else(|| Arc::new(crate::rag3db_search_backend::Rag3dbSearchBackend::new(conn.clone())));
    }
    ctx.service::<Arc<Mutex<Catalog>>>("catalog")
        .and_then(|c| c.lock().ok().and_then(|c| c.search_backend())) // L4 : repli sans vue
        .unwrap_or_else(|| Arc::new(crate::rag3db_search_backend::Rag3dbSearchBackend::new(conn.clone())))
}

/// Résout les occurrences publiques dans la même Forme/L6 que les candidats : `None` quand ni
/// filtre ni cellule ne les restreint.
fn occurrence_roots_for(
    ctx: &NodeContext, target: &SearchTarget, options: &SearchOptions,
    conn: &Arc<dyn crate::connection::DbConnection>,
) -> Result<Option<HashSet<String>>, String> {
    let projection = target.occurrence_projection.as_ref().ok_or("projection absente")?;
    if vue_de(ctx).is_none() && ctx.service::<Arc<Mutex<Catalog>>>("catalog").is_none() {
        return Err("projection : Forme de lecture absente".into());
    }
    let mut public = target.clone();
    public.parent_table = projection.entity.clone();
    public.filter_indirection = None;
    public.occurrence_projection = None;
    admitted_parent_uuids_for(ctx, &public, options, conn)
}

/// **Le masque des versions** d'un signal sur une cible à occurrences : les versions des occurrences
/// admises, passées en filtre `_uuid`, et les occurrences admises pour la remontée.
///
/// **Sans filtre ni cellule qui restreigne, et sans version orpheline, rien ne se masque** (ticket
/// `2026-11-14-la-recherche-a-versions-masque-toutes-les-occurrences-sans-filtre`) : toute version a
/// alors au moins une occurrence, et toute occurrence est admise. Le masque d'avant lisait toutes les
/// occurrences, puis passait `_uuid IN [toutes les versions]` à chaque signal : 7,5 s par recherche sur
/// la copie migrée de `code-rag3db-depot`. Une version orpheline, elle, entrerait dans le top-k sans
/// occurrence à rendre : avec des orphelines, le masque reste.
fn occurrence_mask_options(
    ctx: &NodeContext, target: &SearchTarget, mut options: SearchOptions,
    conn: &Arc<dyn crate::connection::DbConnection>,
) -> Result<(SearchOptions, Option<crate::search::Admission>), String> {
    let Some(projection) = &target.occurrence_projection else { return Ok((options, None)) };
    let dialect = ctx.service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect").ok_or("projection : dialecte absent")?;
    // Les racines admises restent un ensemble côté Rust : la projection des k résultats s'en sert.
    // Sans filtre ni vue (le court-circuit d'arbre principal), rien à masquer tant qu'aucune version
    // n'est orpheline.
    let roots = match occurrence_roots_for(ctx, target, &options, conn)? {
        Some(roots) => roots,
        None => {
            let orphelines = conn
                .execute(&dialect.count_derived_without_reference(&target.parent_table, &projection.entity, &projection.relation))
                .map_err(|e| format!("projection : versions orphelines non comptées : {e}"))?
                .rows
                .first()
                .and_then(|r| r.first())
                .and_then(|v| v.as_i64())
                .ok_or("projection : compte des versions orphelines illisible")?;
            if orphelines == 0 {
                return Ok((options, Some(crate::search::Admission::Toutes)));
            }
            let query = dialect.select_all(&projection.entity, &["_uuid"], None);
            let rows = conn.execute(&query).map_err(|e| format!("projection : origines non résolues : {e}"))?;
            rows.rows.into_iter().filter_map(|r| r.first().and_then(|v| v.as_str()).map(str::to_string)).collect()
        }
    };
    // **Le masque en prédicat** (2a′-2, page 05) : une version est admise si une de ses occurrences est
    // visible et passe le filtre. Une requête courte, sans liste ; le repli sur la liste ne vaut que
    // pour une forme que le prédicat ne sait pas dire.
    let (predicat, visibilite) = {
        let construire = |forme: crate::read_view::Forme<'_>, cell: &crate::scope::Scope| {
            (masque_en_predicat(&forme, cell, target, projection, options.filter_condition.as_ref()), forme.generations.clone())
        };
        match vue_de(ctx) {
            Some(v) => {
                let cell = ctx.service::<crate::scope::Scope>("scope").cloned().unwrap_or_else(|| v.scope().clone());
                construire(v.forme(), &cell)
            }
            None => match ctx.service::<Arc<Mutex<Catalog>>>("catalog") {
                Some(c) => {
                    let cat = c.lock().map_err(|_| "projection : catalogue indisponible")?; // L4 : repli sans vue
                    let cell = ctx.service::<crate::scope::Scope>("scope").cloned().unwrap_or_else(|| cat.scope().clone());
                    construire(cat.forme(), &cell)
                }
                None => (None, None),
            },
        }
    };
    if let Some(condition) = predicat {
        options.filter_condition = Some(condition);
        return Ok((options, Some(crate::search::Admission::Parmi(roots))));
    }
    // Le repli : la liste des versions. Compté, pour qu'un témoin voie qu'il ne sert plus.
    if let Some(v) = &visibilite {
        v.ensembles.compter_une_resolution();
    }
    // La relation canonique est imposée par le contrat, jamais choisie parmi
    // d'autres liens entre les mêmes entités (ticket des occurrences partagées).
    let query = dialect.derived_references(&target.parent_table, &projection.entity, &projection.relation);
    let mut root_ids: Vec<_> = roots.iter().cloned().collect(); root_ids.sort();
    let mut versions = HashSet::new();
    for batch in root_ids.chunks(5_000) {
        let rows = conn.execute_with_params(&query, &[crate::connection::QueryParam::new("uuids",
            crate::connection::CypherValue::List(batch.iter().cloned().map(crate::connection::CypherValue::String).collect()))])
            .map_err(|e| format!("projection : masque des versions non résolu : {e}"))?;
        for row in rows.rows {
            if let Some(id) = row.get(1).and_then(|v| v.as_str()) { versions.insert(id.to_string()); }
        }
    }
    let mut ids: Vec<_> = versions.into_iter().collect(); ids.sort();
    options.filter_condition = Some(crate::filter::FilterCondition::Field {
        key: "_uuid".into(),
        value: crate::filter::FilterValue::List(ids.into_iter().map(crate::connection::CypherValue::String).collect()),
    });
    Ok((options, Some(crate::search::Admission::Parmi(roots))))
}

/// **Le masque des versions en prédicat** (2a′-2) : « une occurrence de la version, reliée par la
/// relation canonique, est visible au rang lu, est de la cellule de l'appel, et passe le filtre de
/// l'utilisateur ». Les champs de l'occurrence s'écrivent `<entité>.<champ>` : le parseur de filtres
/// les joint par un seul alias, donc par une seule occurrence qui les vérifie tous.
///
/// `None` quand le prédicat ne saurait pas le dire, et c'est alors le repli sur la liste :
/// - plus d'une relation entre la version et l'occurrence (le parseur prendrait la première) ;
/// - un filtre qui porte déjà une jointure (`a.b`), ou un chemin d'objet (`Path`, `Nested`).
fn masque_en_predicat(
    forme: &crate::read_view::Forme<'_>,
    cell: &crate::scope::Scope,
    target: &SearchTarget,
    projection: &crate::search::OccurrenceProjection,
    utilisateur: Option<&crate::filter::FilterCondition>,
) -> Option<crate::filter::FilterCondition> {
    use crate::connection::CypherValue;
    use crate::filter::{FilterCondition, FilterOp, FilterValue};
    let e = projection.entity.as_str();
    let entre: Vec<&String> = forme
        .relations
        .iter()
        .filter(|(_, d)| (d.from == target.parent_table && d.to == e) || (d.from == e && d.to == target.parent_table))
        .map(|(n, _)| n)
        .collect();
    if entre != [&projection.relation] {
        return None;
    }
    fn prefixer(c: &FilterCondition, e: &str) -> Option<FilterCondition> {
        Some(match c {
            FilterCondition::Field { key, value } if !key.contains('.') => FilterCondition::Field { key: format!("{e}.{key}"), value: value.clone() },
            FilterCondition::Must(v) => FilterCondition::Must(v.iter().map(|c| prefixer(c, e)).collect::<Option<_>>()?),
            FilterCondition::Should(v) => FilterCondition::Should(v.iter().map(|c| prefixer(c, e)).collect::<Option<_>>()?),
            FilterCondition::MustNot(v) => FilterCondition::MustNot(v.iter().map(|c| prefixer(c, e)).collect::<Option<_>>()?),
            _ => return None,
        })
    }
    let champ = |nom: &str, valeur: FilterValue| FilterCondition::Field { key: format!("{e}.{nom}"), value: valeur };
    let mut conditions = Vec::new();
    if let Some(u) = utilisateur {
        conditions.push(prefixer(u, e)?);
    }
    if forme.multi_cell {
        conditions.push(champ(crate::scope::ORG_COLUMN, FilterValue::Direct(CypherValue::String(cell.org.clone()))));
        conditions.push(champ(crate::scope::PROJECT_COLUMN, FilterValue::Direct(CypherValue::String(cell.project.clone()))));
    }
    if let Some(v) = forme.generations.as_ref().filter(|v| !v.tout_visible && v.tables.contains(e)) {
        // La pile de la vue (2b′) : un étage seul donne les trois conditions d'avant.
        conditions.extend(v.filter_conditions(e, e));
    }
    // Sans autre condition, la jointure seule dit « a au moins une occurrence » : une version orpheline
    // n'est pas admise.
    conditions.push(champ("_uuid", FilterValue::Ops(vec![FilterOp::IsNotNull])));
    Some(FilterCondition::Must(conditions))
}

/// Les parents admis dans la forme et la cellule de l'appel. Le préfiltre des
/// morceaux reste en amont du top-k ; cette sélection empêche qu'un morceau
/// partagé rende aussi un parent qui n'a jamais été admis.
fn admitted_parent_uuids_for(
    ctx: &NodeContext,
    target: &SearchTarget,
    options: &SearchOptions,
    conn: &Arc<dyn crate::connection::DbConnection>,
) -> Result<Option<HashSet<String>>, String> {
    admitted_parent_uuids_among(ctx, target, options, conn, None)
}

/// **Les parents admis, parmi des uuids donnés** : le même prédicat que les signaux (le filtre de l'appelant, la
/// portée, `exclude`/`must`/`phrase`, la cellule et la visibilité), borné à `among` par la clé primaire — une
/// lecture de ces lignes, pas de la table. Ce qu'un nœud ajoute après les signaux (les appelants du saut d'appel)
/// passe par lui. `None` : tout est admis (aucune condition, tout visible).
pub(crate) fn admitted_parent_uuids_among(
    ctx: &NodeContext,
    target: &SearchTarget,
    options: &SearchOptions,
    conn: &Arc<dyn crate::connection::DbConnection>,
    among: Option<&[String]>,
) -> Result<Option<HashSet<String>>, String> {
    use crate::filter::{FilterCondition, FilterOp, FilterValue};
    let resolve = |forme: crate::read_view::Forme<'_>, cell: &crate::scope::Scope| {
        let mut conditions: Vec<_> = options.filter_condition.iter().cloned().collect();
        if forme.multi_cell {
            for (key, value) in [
                (crate::scope::ORG_COLUMN, &cell.org),
                (crate::scope::PROJECT_COLUMN, &cell.project),
            ] {
                conditions.push(FilterCondition::Field {
                    key: key.into(),
                    value: FilterValue::Direct(crate::connection::CypherValue::String(value.clone())),
                });
            }
        }
        // Sans condition, « aucun filtre » admet toutes les lignes : juste tant qu'elles sont
        // toutes visibles (2a′). Sinon, la visibilité que `resoudre_le_filtre` impose admet seule.
        let toutes_visibles = forme.generations.as_ref().map_or(true, |v| v.tout_visible);
        if conditions.is_empty() && toutes_visibles {
            return Ok(None);
        }
        if let Some(uuids) = among {
            conditions.push(FilterCondition::Field {
                key: "_uuid".into(),
                value: FilterValue::Ops(vec![FilterOp::In(uuids.iter().map(|u| crate::connection::CypherValue::String(u.clone())).collect())]),
            });
        }
        forme.resolve_filter_to_ids(&target.parent_table, &FilterCondition::Must(conditions), target)
    };
    let ids = if let Some(v) = vue_de(ctx) {
        let cell = ctx.service::<crate::scope::Scope>("scope").unwrap_or_else(|| v.scope());
        resolve(v.forme(), cell)
    } else if let Some(catalog) = ctx.service::<Arc<Mutex<Catalog>>>("catalog") {
        let cat = catalog.lock().map_err(|_| "projection des occurrences : catalogue indisponible")?; // L4 : repli sans vue, la forme est lue sous le mutex
        let cell = ctx.service::<crate::scope::Scope>("scope").unwrap_or_else(|| cat.scope());
        resolve(cat.forme(), cell)
    } else {
        if options.filter_condition.is_some() || options.scope.is_some() {
            return Err("projection des occurrences : filtre demandé sans catalogue ni vue de lecture".into());
        }
        return Ok(None);
    }.map_err(|e| format!("projection des occurrences : filtre non résolu : {e}"))?;
    let Some(ids) = ids else { return Ok(None) };
    if ids.is_empty() {
        return Ok(Some(HashSet::new()));
    }
    let rows = moteur_de_recherche(ctx, conn)
        .resolve_offsets(&target.parent_table, &ids, &[])
        .map_err(|e| format!("projection des occurrences : identités non résolues : {e}"))?;
    Ok(Some(rows.into_iter().map(|r| r.uuid).collect()))
}

fn allowed_ids_for(
    ctx: &mut NodeContext,
    node_type: &str,
    target: &SearchTarget,
    options: &crate::search::SearchOptions,
) -> Result<Option<Vec<u64>>, String> {
    allowed_ids_in(ctx, node_type, target, options, None)
}

/// **Le même filtre, en offsets des morceaux** : pour un index rangé par
/// morceaux (le creux, la poignée de `chunk_table`). Les offsets des parents
/// n'y désignent rien de juste (ticket du 7 novembre 2026, relevé par 73).
fn allowed_chunk_ids_for(
    ctx: &mut NodeContext,
    node_type: &str,
    target: &SearchTarget,
    options: &crate::search::SearchOptions,
) -> Result<Option<Vec<u64>>, String> {
    let chunks = target.chunk_table.clone();
    allowed_ids_in(ctx, node_type, target, options, Some(&chunks))
}

fn allowed_ids_in(
    ctx: &mut NodeContext,
    node_type: &str,
    target: &SearchTarget,
    options: &crate::search::SearchOptions,
    chunk_table: Option<&str>,
) -> Result<Option<Vec<u64>>, String> {
    let Some(condition) = options.filter_condition.as_ref() else { return Ok(None) };
    let Some(catalog) = ctx.service::<Arc<Mutex<Catalog>>>("catalog").cloned() else {
        ctx.warn(&format!("{node_type}: un filtre est demandé mais le service 'catalog' manque — la recherche n'est pas restreinte"));
        if target.occurrence_projection.is_some() { return Err("masque des occurrences : catalogue absent".into()); }
        return Ok(None);
    };
    // `parent_table` : la table qui porte les lignes, `MaKB_Index` pour une
    // base de connaissances — voir `ResolveParentNode`.
    let resolved = match (vue_de(ctx), chunk_table) {
        (Some(v), None) => v.forme().resolve_filter_to_ids(&target.parent_table, condition, target),
        (Some(v), Some(chunks)) => v.forme().resolve_filter_to_chunk_ids(&target.parent_table, chunks, condition, target),
        (None, None) => catalog.lock().unwrap().resolve_filter_to_ids(&target.parent_table, condition, target), // L4 : repli sans vue
        (None, Some(chunks)) => catalog.lock().unwrap().resolve_filter_to_chunk_ids(&target.parent_table, chunks, condition, target), // L4 : repli sans vue
    };
    match resolved {
        Ok(ids) => {
            if target.occurrence_projection.is_some() && ids.is_none() { return Err("masque des occurrences non résolu".into()); }
            Ok(ids)
        },
        Err(e) => {
            if target.occurrence_projection.is_some() { return Err(format!("masque des occurrences non résolu : {e}")); }
            ctx.warn(&format!("{node_type}: filtre non résolu ({e}) — la recherche n'est pas restreinte"));
            Ok(None)
        }
    }
}

/// Le **domaine de travail** rendu en SQL, pour le chemin texte natif.
///
/// Jumeau de [`allowed_ids_for`] : là-bas le filtre devient des offsets lucivy,
/// ici il devient une jointure et une condition que la base applique
/// elle-même. Même règle dans les deux cas — si le filtre ne peut pas
/// descendre, on l'annonce plutôt que de rendre des lignes que l'appelant
/// croyait exclues.
fn filtre_utilisateur_for(
    ctx: &mut NodeContext,
    node_type: &str,
    target: &SearchTarget,
    options: &crate::search::SearchOptions,
) -> Option<(String, String, Vec<crate::connection::QueryParam>)> {
    let condition = options.filter_condition.as_ref()?;
    let Some(catalog) = ctx.service::<Arc<Mutex<Catalog>>>("catalog").cloned() else {
        ctx.warn(&format!(
            "{node_type}: un filtre est demandé mais le service 'catalog' manque — \
             la recherche n'est pas restreinte"
        ));
        return None;
    };
    let compile = match vue_de(ctx) {
        Some(v) => v.forme().compile_filter_utilisateur(target.occurrence_projection.as_ref().map(|p| p.entity.as_str()).unwrap_or(&target.parent_table), Some(condition)),
        None => catalog.lock().unwrap().compile_filter_utilisateur(target.occurrence_projection.as_ref().map(|p| p.entity.as_str()).unwrap_or(&target.parent_table), Some(condition)), // L4 : repli sans vue
    };
    match compile {
        Ok((Some(w), params, Some(j))) => Some((j, w, params)),
        Ok(_) => None,
        Err(e) => {
            ctx.warn(&format!(
                "{node_type}: filtre non compilé ({e}) — la recherche n'est pas restreinte"
            ));
            None
        }
    }
}

/// **Combien un signal va chercher.** La limite du nœud si le gabarit l'a
/// posée ; sinon le **sur-fetch** du monolithe — `(limit + offset) × 2`,
/// relevé au pool du rerank — pour que la fusion et le cross-encoder aient
/// de quoi travailler avant la pagination. B3 de la réconciliation du
/// 6 septembre 2026 : sans ça, `offset` était inerte et le pool appauvri.
pub(crate) fn budget_de_recherche(limite_du_noeud: Option<usize>, options: &SearchOptions) -> usize {
    if let Some(l) = limite_du_noeud {
        return l;
    }
    let base = (options.limit + options.offset).saturating_mul(2).max(1);
    match options.rerank {
        Some(ref rk) => base.max(rk.candidates),
        None => base,
    }
}

/// Take optional Results from a port, defaulting to empty vec.
fn take_results(ctx: &mut NodeContext, port: &str) -> Vec<UnifiedResult> {
    ctx.take_input(port)
        .and_then(|pv| take_or_clone::<Vec<UnifiedResult>>(pv))
        .unwrap_or_default()
}

/// **Ce que la cible déclare**, options du tour comprises.
///
/// `SearchOptions.signals` prime sur `SearchTarget.default_signals` — l'appelant
/// a le dernier mot, le schéma a le mot par défaut.
fn declares(target: &SearchTarget, options: &SearchOptions, signal: &str) -> bool {
    let signals = options.signals.unwrap_or(target.default_signals);
    match signal {
        "vector" => signals.vector(),
        "sparse" => signals.sparse(),
        _ => signals.bm25(),
    }
}

/// Finition commune des nœuds de signal : résolution vers l'entité source si
/// `SourceResolved` sur une cible qui a des références source (KB), puis
/// étiquetage. C'est la résolution vers la source qui rend deux KB fusionnables
/// — leurs lignes d'index diffèrent, leurs entités sont les mêmes.
fn finish_signal(
    ctx: &mut NodeContext,
    _node_type: &str,
    target: &SearchTarget,
    results: Vec<SearchResult>,
    result_mode: ResultMode,
    admitted_occurrences: Option<&crate::search::Admission>,
    label: &str,
) -> Result<Vec<UnifiedResult>, String> {
    let results = if target.occurrence_projection.is_some() {
        let conn = ctx.service::<ConnService>("conn").ok_or("projection : connexion absente")?.0.clone();
        let dialect = ctx.service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect").ok_or("projection : dialecte absent")?;
        let roots = admitted_occurrences.ok_or("projection : masque des occurrences absent")?;
        crate::search::project_occurrence_results(conn.as_ref(), dialect.as_ref(), target, results, roots).map_err(|e| e.to_string())?
    } else { results };

    // La résolution vers l'entité **source** ne se fait plus ici, par signal
    // et avant la fusion : elle se fait dans `ResolveParentNode`, après la
    // page, comme le monolithe — sinon la déduplication par source n'était
    // pas celle de la liste rendue (B11 de la réconciliation).
    let _ = (result_mode, target, ctx);
    let mut unified: Vec<UnifiedResult> = results.into_iter().map(UnifiedResult::from).collect();
    retag(&mut unified, label);
    Ok(unified)
}

fn retag(results: &mut [UnifiedResult], label: &str) {
    for r in results {
        r.signal = Some(label.to_string());
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {

    /// **A `Strict` search says « occupé » instead of waiting behind an index** (ticket « un appel d'outil attend
    /// derrière un index sans le dire », 19 November 2026): a thread holds the catalog's lock for 2 s, as an index
    /// does; `garde_strict` answers within its wait, saying the catalog is busy and what to do; the lock free, it
    /// takes it.
    #[test]
    fn a_strict_search_says_busy_instead_of_waiting_behind_an_index() {
        use std::time::{Duration, Instant};
        let conn = crate::connection::CallbackConnection::new(|_, _| Ok(crate::connection::QueryResult::default()));
        let mut cat = Catalog::new(
            Box::new(conn),
            Box::new(crate::embedder::HashEmbedder::new(8)),
            crate::CatalogConfig { allow_mock_embedder: true, embedding_dim: 8, ..Default::default() },
        );
        cat.initialize().unwrap();
        let catalog = Arc::new(Mutex::new(cat));
        let (pret, attendre) = std::sync::mpsc::channel();
        let ecrivain = {
            let c = catalog.clone();
            std::thread::spawn(move || {
                let _tenu = c.lock().unwrap(); // L4 : écriture (le témoin joue l'index qui tient le catalogue)
                pret.send(()).unwrap();
                std::thread::sleep(Duration::from_secs(2));
            })
        };
        attendre.recv().unwrap();
        let t = Instant::now();
        let rendu = garde_strict(&catalog, Duration::from_millis(300)).map(|_| ());
        let attendu = t.elapsed();
        assert!(attendu < Duration::from_millis(1500), "Strict waited {attendu:?} behind the lock, beyond its bound");
        let refus = rendu.expect_err("Strict took a lock held by an index");
        assert!(refus.contains("occupé") && refus.contains("Strict"), "the refusal does not say busy and what to do: {refus}");
        ecrivain.join().unwrap();
        assert!(garde_strict(&catalog, Duration::from_millis(300)).is_ok(), "the lock free, Strict does not take it");
    }

    use super::super::port::PortType;
    use super::*;
    use std::collections::BTreeMap;

    /// **La décision du mode auto, cas par cas.** Pure : l'état lu décide,
    /// et la ligne d'état n'existe que quand elle apprend quelque chose.
    #[test]
    fn la_decision_du_mode_auto() {
        use crate::catalog::{IndexState, Level};
        let etat = |text, vectors, pct| {
            Some(IndexState {
                text,
                vectors,
                relations: Level::Ready,
                vectors_percent: pct,
                vectors_seconds_left: None,
                sparse: None,
                text_percent: None,
                updated_ms: 0,
            })
        };
        // Sans vecteurs déclarés, le plein texte prêt suffit : rien à dire.
        assert_eq!(adaptive_search_decision(etat(Level::Ready, Level::NotDeclared, 0), true), (false, None));
        // Jamais indexé, une source : balayage, et la ligne dit quoi faire.
        let (scan, ligne) = adaptive_search_decision(etat(Level::Never, Level::Never, 0), true);
        assert!(scan);
        let l = ligne.unwrap();
        assert!(l.contains("jamais construit") && l.contains("index"), "{l}");
        // État illisible (le verrou est tenu) : balayage — on n'attend jamais.
        let (scan, ligne) = adaptive_search_decision(None, true);
        assert!(scan && ligne.unwrap().contains("occupé"));
        // Partiel : l'index répond, la ligne avoue où en sont les vecteurs.
        let (scan, ligne) = adaptive_search_decision(etat(Level::Ready, Level::Running, 40), true);
        assert!(!scan);
        let l = ligne.unwrap();
        assert!(l.contains("40 %") && l.contains("plein texte prêt"), "{l}");
        // Tout prêt : l'index, en silence — la ligne rendrait sous « ⚠ ».
        let (scan, ligne) = adaptive_search_decision(etat(Level::Ready, Level::Ready, 100), true);
        assert!(!scan && ligne.is_none());
        // Sans source de fichiers, jamais de balayage, quel que soit l'état.
        let (scan, _) = adaptive_search_decision(etat(Level::Never, Level::Never, 0), false);
        assert!(!scan);
        let (scan, _) = adaptive_search_decision(None, false);
        assert!(!scan);
    }

    use crate::connection::CypherValue;
    use crate::search::SearchOptions;

    // ── Port tests ───────────────────────────────────────────────────────

    #[cfg(feature = "code")]
    #[test]
    fn projected_search_never_falls_back_to_unmasked_files() {
        let cache = tempfile::tempdir().unwrap();
        let mut cat = Catalog::new(Box::new(crate::connection::MockConnection::new()),
            Box::new(crate::embedder::MockEmbedder::new(4)), crate::CatalogConfig {
                embedding_dim: 4, allow_mock_embedder: true, ..Default::default()
            });
        cat.set_cache_base(cache.path().join("indexes"));
        cat.initialize().unwrap();
        let fields = HashMap::from([("body".to_string(), crate::SimpleFieldDef {
            field_type: crate::config::FieldType::Text, is_content: true, ..Default::default()
        })]);
        cat.register_entity("Origin", crate::EntityConfig {
            fields: fields.clone(), search_index: Some("Storage".into()),
            signals: crate::search::SearchSignals::VECTOR, ..Default::default()
        }).unwrap();
        cat.register_entity("Storage", crate::EntityConfig {
            fields, signals: crate::search::SearchSignals::VECTOR,
            derived: Some(crate::config::DerivedConfig {
                from: "Origin".into(), identity: crate::config::DerivedIdentity::Content { format: "scan-guard".into() },
                gather: vec![], render: BTreeMap::from([("body".into(), "{{ root.body }}".into())]),
            }), ..Default::default()
        }).unwrap();
        let mut services = crate::dataflow::ServiceRegistry::new();
        cat.register_search_services(&mut services);
        services.register(crate::read_view::READ_VIEW_SERVICE, cat.read_view_cell());
        services.register("catalog", Arc::new(Mutex::new(cat)));
        let files: Arc<dyn crate::code_tools::FileSource> = Arc::new(crate::code_tools::Snapshot::new("scan", Vec::<(String, String)>::new()));
        services.register(crate::code_tools::FILE_SOURCE_SERVICE, files);
        // Under an explicit view (Lucie, 18 November 2026): without one, a never-indexed base scans.
        services.register(crate::views::REQUESTED_VIEW_SERVICE, crate::views::ViewRequest { layer: "backend".into(), rank: None });
        let services = Arc::new(services);
        let mut ctx = NodeContext::with_services(services.clone());
        SearchSourceNode::new("source", "Origin", "needle", SearchOptions::default()).execute(&mut ctx).unwrap();
        let outputs = ctx.drain_outputs();
        let query = outputs["query"].downcast::<QueryPayload>().unwrap();
        assert!(!query.scan, "under an explicit view, auto must preserve the occurrence admission mask even for an empty index");
        assert!(query.target.as_ref().unwrap().occurrence_projection.is_some());
        let mut ctx = NodeContext::with_services(services);
        let error = SearchSourceNode::new("source", "Origin", "needle", SearchOptions::default())
            .with_mode(SearchMode::Scan).execute(&mut ctx).unwrap_err();
        assert!(error.contains("projection"), "{error}");
    }

    #[test]
    fn search_source_node_ports() {
        let node = SearchSourceNode::new("src", "Product", "test", SearchOptions::default());
        // Une entrée depuis le 18 septembre 2026 (pas B du doc 02) :
        // optionnelle — non câblée, la fiche décide et la source reste une
        // source.
        assert_eq!(node.inputs().len(), 1);
        assert_eq!(node.inputs()[0].name, "query");
        assert!(!node.inputs()[0].required);
        assert_eq!(node.outputs().len(), 2);
        assert_eq!(node.outputs()[0].name, "query");
        assert_eq!(node.outputs()[0].port_type, PortType::Query);
        // Le second port dit ce que la consigne de cohérence a trouvé. Sans
        // lui, un agent ne peut pas distinguer « rien à trouver » de « des
        // écritures sont encore en file ».
        assert_eq!(node.outputs()[1].name, "meta");
        assert_eq!(node.outputs()[1].port_type, PortType::Meta);
        assert_eq!(node.node_type(), "SearchSourceNode");
    }

    #[test]
    fn vector_search_node_ports() {
        let node = VectorSearchNode::new("vec", 10);
        assert_eq!(node.inputs().len(), 1);
        assert_eq!(node.inputs()[0].name, "query");
        assert_eq!(node.outputs().len(), 3);
        assert_eq!(node.outputs()[0].name, "results");
        assert_eq!(node.outputs()[0].port_type, PortType::Results);
        // Le canal des avertissements, comme sur BM25 : sans lui, « les
        // résultats ne sont PAS restreints » restait dans le journal du nœud.
        assert_eq!(node.outputs()[1].name, "meta");
        assert_eq!(node.outputs()[1].port_type, PortType::Meta);
        // Le statut de la branche (repli par branche, 5 octobre 2026) :
        // émis toujours, lu par la fusion en fan-in.
        assert_eq!(node.outputs()[2].name, "status");
        assert_eq!(node.node_type(), "VectorSearchNode");
    }

    #[test]
    fn bm25_search_node_ports() {
        let node = BM25SearchNode::new("bm25", 10);
        assert_eq!(node.inputs().len(), 1);
        assert_eq!(node.inputs()[0].name, "query");
        // Quatre sorties : les résultats, ce que le moteur a dit d'eux, le
        // statut de la branche (repli par branche, 5 octobre 2026), et ce que
        // la requête entière a trouvé (`exact`, 25 octobre 2026).
        assert_eq!(node.outputs().len(), 4);
        assert_eq!(node.outputs()[0].name, "results");
        assert_eq!(node.outputs()[1].name, "meta");
        assert_eq!(node.outputs()[2].name, "status");
        assert_eq!(node.outputs()[3].name, "exact");
        assert_eq!(node.node_type(), "BM25SearchNode");
    }

    #[test]
    fn sparse_search_node_ports() {
        let node = SparseSearchNode::new("sparse", 10);
        assert_eq!(node.inputs().len(), 1);
        assert_eq!(node.outputs().len(), 3);
        assert_eq!(node.outputs()[0].name, "results");
        // Le canal des avertissements, comme sur le vecteur et BM25. C'est
        // par lui qu'un zéro sparse dit s'il est une dette d'embarquement ou
        // une absence — le troisième signal était le seul à ne pas le dire.
        assert_eq!(node.outputs()[1].name, "meta");
        assert_eq!(node.outputs()[1].port_type, PortType::Meta);
        assert_eq!(node.outputs()[2].name, "status");
        assert_eq!(node.node_type(), "SparseSearchNode");
    }

    #[test]
    fn fuse_results_node_ports() {
        let node = FuseResultsNode::new("fuse");
        assert_eq!(node.inputs().len(), 6);
        assert_eq!(node.inputs()[0].name, "vector");
        assert_eq!(node.inputs()[1].name, "bm25");
        assert_eq!(node.inputs()[2].name, "sparse");
        assert_eq!(node.inputs()[3].name, "signals");
        // Les statuts des branches, en fan-in : toutes tombées = une erreur.
        assert_eq!(node.inputs()[4].name, "status");
        // La requête, facultative : d'où viennent les poids (B4).
        assert_eq!(node.inputs()[5].name, "query");
        assert!(node.inputs().iter().all(|p| !p.required));
        assert_eq!(node.outputs().len(), 1);
        assert_eq!(node.outputs()[0].name, "results");
        assert_eq!(node.node_type(), "FuseResultsNode");
    }

    #[test]
    fn resolve_parent_node_ports() {
        let node = ResolveParentNode::new("resolve");
        assert_eq!(node.inputs().len(), 2);
        assert_eq!(node.inputs()[0].name, "results");
        assert_eq!(node.inputs()[0].port_type, PortType::Results);
        assert_eq!(node.inputs()[1].name, "query");
        assert_eq!(node.inputs()[1].port_type, PortType::Query);
        assert!(!node.inputs()[1].required);
        assert_eq!(node.outputs().len(), 1);
        assert_eq!(node.node_type(), "ResolveParentNode");
    }

    // ── Functional tests ─────────────────────────────────────────────────

    fn make_unified_result(uuid: &str, score: f64) -> UnifiedResult {
        UnifiedResult { sans_vecteur: false,
            signal: None,
            uuid: uuid.into(),
            score,
            entity: Some("TestEntity".into()),
            data: Some(BTreeMap::from([(
                "_offset".into(),
                CypherValue::Int(1),
            )])),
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
    fn fuse_empty_inputs_returns_empty() {
        let mut node = FuseResultsNode::new("fuse");
        let mut ctx = NodeContext::new();
        // No inputs set — all empty

        node.execute(&mut ctx).unwrap();

        let outputs = ctx.drain_outputs();
        let results = outputs.get("results")
            .and_then(|pv| pv.downcast::<Vec<UnifiedResult>>())
            .expect("expected Results output");
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn fuse_single_input_passthrough() {
        let mut node = FuseResultsNode::new("fuse");
        let mut ctx = NodeContext::new();

        ctx.set_input(
            "bm25",
            PortValue::new(vec![
                make_unified_result("a", 0.9),
                make_unified_result("b", 0.7),
            ]),
        );

        node.execute(&mut ctx).unwrap();

        let outputs = ctx.drain_outputs();
        let results = outputs.get("results")
            .and_then(|pv| pv.downcast::<Vec<UnifiedResult>>())
            .expect("expected Results output");
        assert_eq!(results.len(), 2);
        // Single input → passthrough, scores re-ranked by RRF
        assert_eq!(results[0].uuid, "a");
        assert_eq!(results[1].uuid, "b");
    }

    #[test]
    fn fuse_two_inputs_merges() {
        let mut node = FuseResultsNode::new("fuse");
        let mut ctx = NodeContext::new();

        ctx.set_input(
            "vector",
            PortValue::new(vec![
                make_unified_result("a", 0.9),
                make_unified_result("c", 0.5),
            ]),
        );
        ctx.set_input(
            "bm25",
            PortValue::new(vec![
                make_unified_result("b", 0.8),
                make_unified_result("a", 0.6),
            ]),
        );

        node.execute(&mut ctx).unwrap();

        let outputs = ctx.drain_outputs();
        let results = outputs.get("results")
            .and_then(|pv| pv.downcast::<Vec<UnifiedResult>>())
            .expect("expected Results output");
        // "a" appears in both → highest fused score
        assert!(results.len() >= 2);
        // "a" should be first (appears in both signals)
        assert_eq!(results[0].uuid, "a");
    }

    /// **A name typed exactly gives its declaration first** (c7's decision (B), 20 November 2026; the bench: `research`
    /// fell from rank 1 to 7 once its short vector was gone, its full-text rank being 7). `research` is seventh by the
    /// full text, behind rivals that cite its name and have both signals; the query is its name: it comes first.
    #[test]
    fn a_name_typed_exactly_gives_its_declaration_first() {
        let nomme = |uuid: &str, name: &str, score: f64| {
            let mut r = make_unified_result(uuid, score);
            r.data = Some(std::collections::BTreeMap::from([
                ("name".to_string(), CypherValue::String(name.into())),
                ("scope_type".to_string(), CypherValue::String("variable".into())),
            ]));
            r
        };
        let replie = |uuid: &str, name: &str, plis: &str, score: f64| {
            let mut r = nomme(uuid, name, score);
            r.data.as_mut().unwrap().insert("folds".to_string(), CypherValue::String(plis.into()));
            r
        };
        let mut ctx = NodeContext::new();
        let mut bm25: Vec<UnifiedResult> = (0..6).map(|i| nomme(&format!("r{i}"), &format!("build_research_{i}"), 9.0 - i as f64)).collect();
        bm25.push(UnifiedResult { sans_vecteur: true, ..nomme("d", "research", 2.0) });
        // Named like the query: a folded container (it folds children) is not brought first (the bench on (B):
        // `namespace rag3db {`, `impl PortDef {`); a function that folds nothing is, after the declaration (c7: the
        // definition that carries the name is what a user expects).
        bm25.push(replie("n", "research", "2:3-9", 1.5));
        bm25.push(replie("f", "research", "", 1.0));
        ctx.set_input("bm25", PortValue::new(bm25));
        ctx.set_input("vector", PortValue::new((0..6).map(|i| nomme(&format!("r{i}"), &format!("build_research_{i}"), 0.9)).collect::<Vec<_>>()));
        ctx.set_input("query", PortValue::new(QueryPayload {
            target_name: "Scope".into(),
            query: "research".into(),
            options: SearchOptions::default(),
            target: None,
            embedding: None,
            sparse: None,
            scan: false,
        }));
        FuseResultsNode::new("fuse").with_dominant("bm25_exact").with_exact_name("name").with_exact_name_leaf("folds").execute(&mut ctx).unwrap();
        let ordre: Vec<String> = results_of(&mut ctx).iter().map(|r| r.uuid.clone()).collect();
        assert_eq!(ordre.first().map(String::as_str), Some("d"), "the declaration named by the query comes first: {ordre:?}");
        let rang = |u: &str| ordre.iter().position(|x| x == u).unwrap();
        assert!(rang("f") < rang("r0"), "a function that carries the name comes first too: {ordre:?}");
        assert!(rang("n") > rang("r5"), "a folded container of the same name keeps the fusion's order: {ordre:?}");
        // Another query, no exact name: the fusion's order stands.
        let mut ctx = NodeContext::new();
        ctx.set_input("bm25", PortValue::new(vec![nomme("a", "alpha", 2.0), nomme("b", "beta", 1.0)]));
        ctx.set_input("query", PortValue::new(QueryPayload {
            target_name: "Scope".into(),
            query: "Beta".into(),
            options: SearchOptions::default(),
            target: None,
            embedding: None,
            sparse: None,
            scan: false,
        }));
        FuseResultsNode::new("fuse").with_exact_name("name").execute(&mut ctx).unwrap();
        let ordre: Vec<String> = results_of(&mut ctx).iter().map(|r| r.uuid.clone()).collect();
        assert_eq!(ordre, vec!["a".to_string(), "b".to_string()], "the case counts: « Beta » is not « beta »");
    }

    /// **A row without a vector never passes the best row with a vector, dominant signal included, unless the query
    /// is its name** (c7, 20 November 2026; the bench on (A'): « parse a json manifest » still gave `manifest`, a
    /// variable of 51 characters, and « read_text » `s = index.read_text()`, first: the dominant `bm25_exact` brought
    /// them before everything). `d` is first by `bm25_exact`, without a vector; `f` has a vector: `f` comes first.
    /// Typed exactly, `d`'s name gives `d` first.
    #[test]
    fn a_row_without_a_vector_does_not_pass_the_best_vector_row_even_when_dominant() {
        let nomme = |uuid: &str, name: &str, score: f64| {
            let mut r = make_unified_result(uuid, score);
            r.data = Some(std::collections::BTreeMap::from([("name".to_string(), CypherValue::String(name.into()))]));
            r
        };
        let sans = |uuid: &str, name: &str, score: f64| UnifiedResult { sans_vecteur: true, ..nomme(uuid, name, score) };
        let jouer = |requete: &str| -> Vec<String> {
            let mut ctx = NodeContext::new();
            let mut exact = sans("d", "manifest", 5.0);
            exact.signal = Some("bm25_exact".into());
            ctx.set_input("signals", PortValue::new(vec![exact]));
            ctx.set_input("bm25", PortValue::new(vec![sans("d", "manifest", 9.0), nomme("f", "parse_declaration", 8.0), nomme("m", "load", 7.0)]));
            ctx.set_input("vector", PortValue::new(vec![nomme("f", "parse_declaration", 0.9), nomme("g", "read_manifest", 0.8)]));
            ctx.set_input("query", PortValue::new(QueryPayload {
                target_name: "Scope".into(),
                query: requete.into(),
                options: SearchOptions::default(),
                target: None,
                embedding: None,
                sparse: None,
                scan: false,
            }));
            FuseResultsNode::new("fuse").with_dominant("bm25_exact").with_exact_name("name").execute(&mut ctx).unwrap();
            results_of(&mut ctx).iter().map(|r| r.uuid.clone()).collect()
        };
        let ordre = jouer("parse a json manifest");
        assert_eq!(ordre.first().map(String::as_str), Some("f"), "a row without a vector leads by a word: {ordre:?}");
        assert_eq!(ordre.get(1).map(String::as_str), Some("d"), "it comes right after the best row with a vector: {ordre:?}");
        let ordre = jouer("manifest");
        assert_eq!(ordre.first().map(String::as_str), Some("d"), "its name typed exactly gives it first: {ordre:?}");
    }

    /// **A row without a vector is counted last by the dense signal, not at zero, and never leads by a sense it has
    /// not** (c7's decision (A'), 20 November 2026; the bench on (A): « parse a json manifest » gave first `manifest`, a
    /// variable of 51 characters without a vector, and « rebuild the vector index » four variables `index` — a word of
    /// the query was their name, and (A)'s rescale, × total weight ÷ BM25 weight, made a first in BM25 beat every row
    /// with both signals). `d` is first by BM25 and has no vector: `f`, found by the sense and the BM25, passes it; `d`
    /// passes `m`, a row merely absent from the dense signal (the dense signal it cannot have is not a zero).
    #[test]
    fn a_short_declaration_named_by_a_word_does_not_lead_by_a_sense_it_has_not() {
        let mut node = FuseResultsNode::new("fuse");
        let mut ctx = NodeContext::new();
        let sans = |uuid: &str, score: f64| UnifiedResult { sans_vecteur: true, ..make_unified_result(uuid, score) };
        ctx.set_input("bm25", PortValue::new(vec![sans("d", 9.0), make_unified_result("f", 8.0), make_unified_result("m", 7.0)]));
        ctx.set_input("vector", PortValue::new(vec![make_unified_result("f", 0.9), make_unified_result("g", 0.8), make_unified_result("h", 0.7)]));
        node.execute(&mut ctx).unwrap();
        let ordre: Vec<String> = results_of(&mut ctx).iter().map(|r| r.uuid.clone()).collect();
        let rang = |u: &str| ordre.iter().position(|x| x == u).unwrap();
        assert!(rang("f") < rang("d"), "a row found by the sense and the BM25 passes the declaration named by a word: {ordre:?}");
        assert!(rang("d") < rang("m"), "the declaration is not counted at zero by the dense signal: {ordre:?}");
    }

    /// **Chaque signal dit le sien** (pièce 1 de la recherche de l'IDE) : le
    /// résultat fusionné porte le score brut et le rang de chaque signal qui
    /// l'a trouvé, à côté du score fusionné.
    #[test]
    fn fuse_keeps_each_signal_score_and_rank() {
        let mut node = FuseResultsNode::new("fuse");
        let mut ctx = NodeContext::new();
        ctx.set_input("vector", PortValue::new(vec![make_unified_result("a", 0.9), make_unified_result("c", 0.5)]));
        ctx.set_input("bm25", PortValue::new(vec![make_unified_result("b", 0.8), make_unified_result("a", 0.6)]));
        node.execute(&mut ctx).unwrap();
        let results = results_of(&mut ctx);
        let dits = |uuid: &str| {
            let mut v: Vec<(String, f64, usize)> = results
                .iter()
                .find(|r| r.uuid == uuid)
                .unwrap()
                .signals
                .iter()
                .map(|s| (s.label.clone(), s.score, s.rank))
                .collect();
            v.sort_by(|x, y| x.0.cmp(&y.0));
            v
        };
        assert_eq!(dits("a"), vec![("bm25".to_string(), 0.6, 2), ("vector".to_string(), 0.9, 1)]);
        assert_eq!(dits("b"), vec![("bm25".to_string(), 0.8, 1)]);
        assert_eq!(dits("c"), vec![("vector".to_string(), 0.5, 2)]);
    }

    /// **Le morceau d'une ligne se choisit par le rang, pas par l'échelle du
    /// score** (8 novembre 2026, ticket « le score d'une ligne n'est pas
    /// comparable d'un signal à l'autre ») : `x` est troisième chez bm25 avec
    /// un morceau à 1,6 (score brut, sans borne) et premier chez vector avec un
    /// autre morceau à 0,4 (similarité). Le dense pèse plus dans le rang de `x`
    /// (1/61 contre 1/63) : son morceau est gardé, `chunk.signal` dit l'échelle
    /// de `chunk.score`, `bestSignal` dit le signal qui a porté la ligne. Et le
    /// choix du morceau ne promeut rien : l'ordre reste celui des rangs.
    #[test]
    fn le_morceau_d_une_ligne_suit_le_rang_pas_l_echelle_du_score() {
        fn morceau(uuid: &str, score: f64) -> crate::search::ChunkInfo {
            serde_json::from_value(serde_json::json!({
                "uuid": uuid, "text": uuid, "index": 0, "score": score,
                "startLine": 1, "endLine": 1, "startChar": 0, "endChar": 1,
            }))
            .unwrap()
        }
        let avec = |uuid: &str, score: f64, c: Option<crate::search::ChunkInfo>| {
            let mut r = make_unified_result(uuid, score);
            r.chunk = c;
            r
        };
        let mut ctx = NodeContext::new();
        ctx.set_input(
            "bm25",
            PortValue::new(vec![
                avec("y", 2.4, None),
                avec("z", 2.0, None),
                avec("x", 1.6, Some(morceau("x-bm25", 1.6))),
            ]),
        );
        ctx.set_input(
            "vector",
            PortValue::new(vec![avec("x", 0.4, Some(morceau("x-vector", 0.4))), avec("y", 0.38, None)]),
        );
        FuseResultsNode::new("fuse").execute(&mut ctx).unwrap();
        let results = results_of(&mut ctx);
        let ordre: Vec<&str> = results.iter().map(|r| r.uuid.as_str()).collect();
        // Les rangs seuls : y (bm25 1, vector 2) devant x (bm25 3, vector 1),
        // devant z (bm25 2) — aux poids du moteur.
        let attendu = {
            let (base, source) = FuseResultsNode::base_de_fusion(None);
            let w = |l: &str| FuseResultsNode::new("fuse").signal_config(l, &base, source).weight;
            let rrf = |rang: f64| 1.0 / (base.rrf_k + rang);
            let mut v = vec![
                ("y", w("bm25") * rrf(1.0) + w("vector") * rrf(2.0)),
                ("x", w("bm25") * rrf(3.0) + w("vector") * rrf(1.0)),
                ("z", w("bm25") * rrf(2.0)),
            ];
            v.sort_by(|a, b| b.1.total_cmp(&a.1));
            v.into_iter().map(|(u, _)| u).collect::<Vec<_>>()
        };
        assert_eq!(ordre, attendu, "le choix du morceau ne change pas l'ordre des rangs");
        let x = serde_json::to_value(results.iter().find(|r| r.uuid == "x").unwrap()).unwrap();
        assert_eq!(x["chunk"]["uuid"], "x-vector", "le morceau du signal qui pèse le plus dans le rang : {x}");
        assert_eq!(x["chunk"]["score"], 0.4);
        assert_eq!(x["chunk"]["signal"], "vector", "chunk.signal dit l'échelle de chunk.score : {x}");
        assert_eq!(
            x["bestSignal"],
            serde_json::json!({"label": "vector", "score": 0.4, "rank": 1}),
            "bestSignal : le signal qui a porté la ligne, {x}"
        );
        let z = serde_json::to_value(results.iter().find(|r| r.uuid == "z").unwrap()).unwrap();
        assert_eq!(z["bestSignal"], serde_json::json!({"label": "bm25", "score": 2.0, "rank": 2}));
    }

    /// **Une étiquette dominante passe devant** (25 octobre 2026) : `c` et `d`,
    /// trouvés par la seule requête entière, passent devant `b`, que deux
    /// signaux voient, dans leur rang ; puis l'ordre de la fusion.
    #[test]
    fn a_dominant_label_goes_first() {
        let mut ctx = NodeContext::new();
        ctx.set_input("vector", PortValue::new(vec![make_unified_result("b", 0.9), make_unified_result("a", 0.8)]));
        ctx.set_input("bm25", PortValue::new(vec![make_unified_result("b", 3.0)]));
        ctx.set_input("signals", PortValue::new(vec![tagged("c", 5.0, "bm25_exact"), tagged("d", 4.0, "bm25_exact")]));
        FuseResultsNode::new("fuse").with_dominant("bm25_exact").execute(&mut ctx).unwrap();
        let ordre: Vec<String> = results_of(&mut ctx).into_iter().map(|r| r.uuid).collect();
        assert_eq!(ordre, vec!["c", "d", "b", "a"]);

    }

    fn tagged(uuid: &str, score: f64, signal: &str) -> UnifiedResult {
        let mut r = make_unified_result(uuid, score);
        r.signal = Some(signal.into());
        r
    }

    fn results_of(ctx: &mut NodeContext) -> Vec<UnifiedResult> {
        ctx.drain_outputs()
            .get("results")
            .and_then(|pv| pv.downcast::<Vec<UnifiedResult>>())
            .expect("expected Results output")
            .clone()
    }

    /// **Le cross-encoder éteint est un passe-plat exact.**
    ///
    /// C'est ce qui permet à `search` — un graphe figé, sans conditionnelle —
    /// de porter un `RerankNode` que l'appelant allume au coup par coup avec
    /// `rerank=N`. Éteint, il ne consulte pas le service, ne ré-étiquette
    /// rien, et n'écrit pas dans les journaux : une absence voulue n'est pas
    /// un incident.
    #[test]
    fn a_cross_encoder_at_zero_changes_nothing_at_all() {
        let mut ctx = NodeContext::new();
        ctx.set_input("results", PortValue::new(vec![tagged("a", 0.9, "bm25+vector"), tagged("b", 0.5, "vector")]));
        ctx.set_input("query", PortValue::new(QueryPayload {
            target_name: "Product".into(),
            query: "comment un nœud signale son échec".into(),
            options: SearchOptions::default(),
            target: None,
            embedding: None,
            sparse: None,
            scan: false,
        }));
        let mut node = RerankNode::new("rerank").with_candidates(0);
        node.execute(&mut ctx).unwrap();
        let out = results_of(&mut ctx);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].uuid, "a");
        // La provenance traverse : elle n'est pas remplacée par « rerank ».
        assert_eq!(out[0].signal.as_deref(), Some("bm25+vector"));
        assert_eq!(out[1].signal.as_deref(), Some("vector"));
    }

    /// Sans service de rerank, l'ordre est conservé — et `keep_signal` décide
    /// si la provenance l'est aussi. C'est ce que `search` demande : le rerank
    /// y est la dernière étape, donc « qui a trouvé ça » vaut mieux que « quel
    /// nœud est passé en dernier ».
    #[test]
    fn keep_signal_decides_whether_provenance_survives_the_reranker() {
        let payload = || QueryPayload {
            target_name: "Product".into(),
            query: "une vraie question".into(),
            options: SearchOptions::default(),
            target: None,
            embedding: None,
            sparse: None,
            scan: false,
        };

        let mut ctx = NodeContext::new();
        ctx.set_input("results", PortValue::new(vec![tagged("a", 0.9, "bm25+vector")]));
        ctx.set_input("query", PortValue::new(payload()));
        RerankNode::new("rerank").with_candidates(20).with_keep_signal(true).execute(&mut ctx).unwrap();
        assert_eq!(results_of(&mut ctx)[0].signal.as_deref(), Some("bm25+vector"));

        // Le défaut ré-étiquette : c'est ce qui permet à une fusion en aval de
        // reconnaître le rerank par son nom et de s'en servir en `boost`.
        let mut ctx = NodeContext::new();
        ctx.set_input("results", PortValue::new(vec![tagged("a", 0.9, "bm25+vector")]));
        ctx.set_input("query", PortValue::new(payload()));
        RerankNode::new("rerank").with_candidates(20).execute(&mut ctx).unwrap();
        assert_eq!(results_of(&mut ctx)[0].signal.as_deref(), Some("rerank"));
    }

    /// Le port `signals` regroupe par étiquette : deux branches BM25 arrivent
    /// concaténées et sont pesées séparément. Poids 0 sur une branche = elle
    /// ne compte plus.
    #[test]
    fn fusion_duplicate_policy_preserves_typed_identity_and_evidence() {
        let mut a = tagged("same", 0.9, "ability");
        a.entity = Some("Card".into());
        a.matched_children = Some(vec![tagged("proof_a", 0.9, "ability")]);
        let mut b = tagged("same", 0.7, "text");
        b.entity = Some("Card".into());
        b.matched_children = Some(vec![tagged("proof_b", 0.7, "text")]);
        let mut other = b.clone(); other.entity = Some("Deck".into());
        let run = |policy| {
            let mut ctx = NodeContext::new();
            ctx.set_input("signals", PortValue::new(vec![a.clone(), a.clone(), b.clone(), other.clone()]));
            FuseResultsNode::new("fusion").with_duplicates(policy)
                .with_weight("ability", 2.0).with_weight("text", 1.0)
                .execute(&mut ctx).unwrap();
            results_of(&mut ctx)
        };
        let merged = run(DuplicatePolicy::Merge);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].entity.as_deref(), Some("Card"));
        assert_eq!(merged[0].uuid, "same");
        assert_eq!(merged[0].matched_children.as_ref().unwrap().len(), 2);
        assert_eq!(merged[0].signal.as_deref(), Some("ability+text"));
        assert!((merged[0].score - 3.0 / (DEFAULT_RRF_K + 1.0)).abs() < 1e-12);
        let kept = run(DuplicatePolicy::Keep);
        assert_eq!(kept.len(), 4);
        assert_eq!(kept.iter().filter(|r|r.signal.as_deref()==Some("ability")).count(), 2);
        assert!(kept.iter().filter(|r|r.entity.as_deref()==Some("Card")).all(|r|r.score==merged[0].score));
        // One active branch must also deduplicate, without rank inflation.
        let mut ctx = NodeContext::new();
        ctx.set_input("signals", PortValue::new(vec![a.clone(),a]));
        FuseResultsNode::new("fusion").execute(&mut ctx).unwrap();
        assert_eq!(results_of(&mut ctx).len(),1);
        // Truncated occurrences are not reported as contributing evidence.
        let mut ctx = NodeContext::new();
        ctx.set_input("signals", PortValue::new(vec![b, other]));
        FuseResultsNode::new("fusion").with_top_k(1).with_duplicates(DuplicatePolicy::Keep).execute(&mut ctx).unwrap();
        assert_eq!(results_of(&mut ctx).len(),1);
    }

    #[test]
    fn fuse_signals_port_groups_by_label_and_weights_apply() {
        let mut ctx = NodeContext::new();
        // Fan-in simulé : `title` puis `body`, concaténés sur un seul port.
        let mut fanned = vec![tagged("a", 0.9, "title"), tagged("b", 0.8, "title")];
        fanned.extend([tagged("c", 0.9, "body"), tagged("d", 0.8, "body")]);
        ctx.set_input("signals", PortValue::new(fanned));

        let mut node = FuseResultsNode::new("fuse")
            .with_weight("title", 1.0)
            .with_weight("body", 0.0);
        node.execute(&mut ctx).unwrap();
        let out = results_of(&mut ctx);

        assert_eq!(out.len(), 4);
        assert_eq!(out[0].uuid, "a");
        assert_eq!(out[1].uuid, "b");
        assert!(out[2].score == 0.0 && out[3].score == 0.0, "body branch weighs nothing");
        // **La provenance survit à la fusion.** Sans étiquette explicite sur le
        // nœud, un résultat sort en disant quels signaux l'ont trouvé, pas le
        // nom du nœud qui les a mêlés — sinon une trace ne peut plus répondre
        // à « est-ce le plein texte ou le vecteur qui a vu ça ? ».
        assert_eq!(out[0].signal.as_deref(), Some("title"));
        assert_eq!(out[2].signal.as_deref(), Some("body"));

        // Un même document trouvé des deux côtés les porte tous les deux.
        let mut ctx = NodeContext::new();
        ctx.set_input("bm25", PortValue::new(vec![tagged("a", 0.9, "bm25")]));
        ctx.set_input("vector", PortValue::new(vec![tagged("a", 0.7, "vector")]));
        let mut node = FuseResultsNode::new("fuse");
        node.execute(&mut ctx).unwrap();
        assert_eq!(results_of(&mut ctx)[0].signal.as_deref(), Some("vector+bm25"));

        // Une étiquette demandée reste un choix de l'appelant et prime.
        let mut ctx = NodeContext::new();
        ctx.set_input("bm25", PortValue::new(vec![tagged("a", 0.9, "bm25")]));
        let mut node = FuseResultsNode::new("fuse").with_signal("hybride");
        node.execute(&mut ctx).unwrap();
        assert_eq!(results_of(&mut ctx)[0].signal.as_deref(), Some("hybride"));
    }

    /// **Les poids de l'appelant priment sur ceux du gabarit.** Le gabarit
    /// pèse tout sur `bm25` ; la requête porte une fusion qui pèse tout sur
    /// `vector` : c'est la requête qui décide. Sans requête câblée, le gabarit.
    #[test]
    fn la_fusion_prend_les_poids_de_l_appelant_avant_ceux_du_gabarit() {
        use crate::search::{FusionConfig, SignalConfig};
        let monter = |avec_requete: bool| -> Vec<String> {
            let mut ctx = NodeContext::new();
            ctx.set_input("bm25", PortValue::new(vec![tagged("b", 0.9, "bm25")]));
            ctx.set_input("vector", PortValue::new(vec![tagged("v", 0.9, "vector")]));
            if avec_requete {
                let mut qp = query_payload("q");
                qp.options.fusion = Some(FusionConfig {
                    bm25: SignalConfig { weight: 0.0, ..SignalConfig::default() },
                    vector: SignalConfig { weight: 1.0, ..SignalConfig::default() },
                    ..FusionConfig::default()
                });
                ctx.set_input("query", PortValue::new(qp));
            }
            let mut node = FuseResultsNode::new("fuse")
                .with_weight("bm25", 1.0)
                .with_weight("vector", 0.0);
            node.execute(&mut ctx).unwrap();
            results_of(&mut ctx).into_iter().map(|r| r.uuid).collect()
        };
        assert_eq!(monter(false), vec!["b", "v"], "sans requête, le gabarit décide");
        assert_eq!(monter(true), vec!["v", "b"], "avec, l'appelant décide");
    }

    fn test_target(fusion: Option<FusionConfig>) -> crate::search::SearchTarget {
        crate::search::SearchTarget {
            occurrence_projection: None,
            name: "T".into(),
            parent_table: "T".into(),
            chunk_table: "T_Chunk".into(),
            chunk_rel: "T_CHUNKED_FROM".into(),
            chunk_rel_fwd: false,
            bm25_fields: vec![],
            enrich_fields: vec![],
            default_signals: crate::search::SearchSignals::HYBRID,
            default_fusion: fusion,
            has_source_refs: false,
            filter_indirection: None,
            title_field: None,
            title_boost: 1.0,
            field_weights: vec![],
        }
    }

    fn fusion_all_on_vector() -> FusionConfig {
        FusionConfig {
            bm25: SignalConfig { weight: 0.0, ..SignalConfig::default() },
            vector: SignalConfig { weight: 1.0, ..SignalConfig::default() },
            ..FusionConfig::default()
        }
    }

    /// **L'échelle du 2 octobre** (pas C) : `default_weights` est le défaut
    /// du gabarit — il pèse quand personne ne déclare.
    #[test]
    fn fuse_default_weights_apply_without_declaration() {
        let mut ctx = NodeContext::new();
        ctx.set_input("bm25", PortValue::new(vec![tagged("b", 0.9, "bm25")]));
        ctx.set_input("vector", PortValue::new(vec![tagged("v", 0.9, "vector")]));
        let mut node = FuseResultsNode::new("fuse")
            .with_default_weight("bm25", 1.0)
            .with_default_weight("vector", 0.0);
        node.execute(&mut ctx).unwrap();
        let out: Vec<String> = results_of(&mut ctx).into_iter().map(|r| r.uuid).collect();
        assert_eq!(out, vec!["b", "v"], "sans déclaration, le défaut du gabarit pèse");
    }

    /// Une entité qui déclare sa fusion bat le **défaut** du gabarit —
    /// `search_base` porte ses 0,6/0,4 en `default_weights`, et une entité
    /// déclarante reste entendue par l'outil des agents.
    #[test]
    fn fuse_entity_beats_template_default() {
        let mut ctx = NodeContext::new();
        ctx.set_input("bm25", PortValue::new(vec![tagged("b", 0.9, "bm25")]));
        ctx.set_input("vector", PortValue::new(vec![tagged("v", 0.9, "vector")]));
        let mut qp = query_payload("q");
        qp.target = Some(test_target(Some(fusion_all_on_vector())));
        ctx.set_input("query", PortValue::new(qp));
        let mut node = FuseResultsNode::new("fuse")
            .with_default_weight("bm25", 1.0)
            .with_default_weight("vector", 0.0);
        node.execute(&mut ctx).unwrap();
        let out: Vec<String> = results_of(&mut ctx).into_iter().map(|r| r.uuid).collect();
        assert_eq!(out, vec!["v", "b"], "l'entité déclarante bat le défaut du gabarit");
    }

    /// … mais le **choix** du graphe (`weights`) bat l'entité : c'est
    /// l'exigence de Lucie — les pondérations se règlent dans les graphes.
    #[test]
    fn fuse_graph_choice_beats_entity() {
        let mut ctx = NodeContext::new();
        ctx.set_input("bm25", PortValue::new(vec![tagged("b", 0.9, "bm25")]));
        ctx.set_input("vector", PortValue::new(vec![tagged("v", 0.9, "vector")]));
        let mut qp = query_payload("q");
        qp.target = Some(test_target(Some(fusion_all_on_vector())));
        ctx.set_input("query", PortValue::new(qp));
        let mut node = FuseResultsNode::new("fuse")
            .with_weight("bm25", 1.0)
            .with_weight("vector", 0.0);
        node.execute(&mut ctx).unwrap();
        let out: Vec<String> = results_of(&mut ctx).into_iter().map(|r| r.uuid).collect();
        assert_eq!(out, vec!["b", "v"], "le choix du graphe bat l'entité");
    }

    /// Et l'appelant bat tout : le choix du graphe comme l'entité.
    #[test]
    fn fuse_caller_beats_graph_choice_and_entity() {
        let mut ctx = NodeContext::new();
        ctx.set_input("bm25", PortValue::new(vec![tagged("b", 0.9, "bm25")]));
        ctx.set_input("vector", PortValue::new(vec![tagged("v", 0.9, "vector")]));
        let mut qp = query_payload("q");
        qp.options.fusion = Some(fusion_all_on_vector());
        qp.target = Some(test_target(Some(FusionConfig {
            bm25: SignalConfig { weight: 1.0, ..SignalConfig::default() },
            vector: SignalConfig { weight: 0.0, ..SignalConfig::default() },
            ..FusionConfig::default()
        })));
        ctx.set_input("query", PortValue::new(qp));
        let mut node = FuseResultsNode::new("fuse")
            .with_weight("bm25", 1.0)
            .with_weight("vector", 0.0);
        node.execute(&mut ctx).unwrap();
        let out: Vec<String> = results_of(&mut ctx).into_iter().map(|r| r.uuid).collect();
        assert_eq!(out, vec!["v", "b"], "l'appelant bat le choix du graphe et l'entité");
    }

    /// Une étiquette en `boost` ne participe pas à la fusion : elle module.
    /// Ici un « reranker » qui préfère `b` fait passer `b` devant `a`.
    #[test]
    fn fuse_boost_label_modulates_instead_of_fusing() {
        let mut ctx = NodeContext::new();
        ctx.set_input("bm25", PortValue::new(vec![tagged("a", 0.9, "bm25"), tagged("b", 0.5, "bm25")]));
        ctx.set_input("vector", PortValue::new(vec![tagged("a", 0.9, "vector"), tagged("b", 0.5, "vector")]));
        ctx.set_input("signals", PortValue::new(vec![tagged("b", 1.0, "rerank"), tagged("a", 0.0, "rerank")]));

        let mut node = FuseResultsNode::new("fuse").with_boost("rerank").with_weight("rerank", 5.0);
        node.execute(&mut ctx).unwrap();
        let out = results_of(&mut ctx);
        assert_eq!(out[0].uuid, "b", "boosted b overtakes a: {:?}", out.iter().map(|r| (&r.uuid, r.score)).collect::<Vec<_>>());
    }

    #[test]
    fn rerank_node_ports() {
        let node = RerankNode::new("rerank");
        assert_eq!(node.inputs().len(), 2);
        assert_eq!(node.inputs()[0].name, "results");
        assert!(node.inputs()[0].required);
        assert_eq!(node.inputs()[1].name, "query");
        assert_eq!(node.outputs()[0].name, "results");
        assert_eq!(node.node_type(), "RerankNode");
    }

    fn with_text(uuid: &str, score: f64, text: &str) -> UnifiedResult {
        let mut r = make_unified_result(uuid, score);
        r.chunk = Some(crate::search::ChunkInfo {
            uuid: format!("{uuid}-chunk"),
            text: text.into(),
            index: 0,
            score,
            start_line: 0,
            end_line: 0,
            start_char: 0,
            end_char: 0,
            highlights: Vec::new(),
            signal: None,
        });
        r
    }

    fn query_payload(q: &str) -> QueryPayload {
        QueryPayload { target_name: "T".into(), query: q.into(), options: SearchOptions::default(), target: None, embedding: None, sparse: None, scan: false }
    }

    /// **Le budget d'un signal** : la limite du nœud si le gabarit l'a
    /// posée, sinon le sur-fetch du monolithe — `(limit + offset) × 2`,
    /// relevé au pool du rerank.
    #[test]
    fn le_budget_de_recherche_suit_la_requete_sauf_si_le_gabarit_decide() {
        let mut o = SearchOptions::default(); // limit 10, offset 0
        assert_eq!(budget_de_recherche(Some(7), &o), 7, "le gabarit décide");
        assert_eq!(budget_de_recherche(None, &o), 20, "(10 + 0) × 2");
        o.offset = 5;
        assert_eq!(budget_de_recherche(None, &o), 30, "(10 + 5) × 2");
        o.rerank = Some(crate::search::RerankOptions { candidates: 50 });
        assert_eq!(budget_de_recherche(None, &o), 50, "relevé au pool du rerank");
    }

    /// **La page, et rien de plus** : `offset` puis `limit`, lus dans la
    /// requête. Un `offset` au-delà de la liste rend vide, pas une erreur.
    #[test]
    fn paginate_node_coupe_la_page_demandee() {
        let liste = || vec![
            with_text("a", 0.9, "a"), with_text("b", 0.8, "b"),
            with_text("c", 0.7, "c"), with_text("d", 0.6, "d"),
        ];
        let page = |offset: usize, limit: usize| -> Vec<String> {
            let mut ctx = NodeContext::with_services(Arc::new(super::super::services::ServiceRegistry::new()));
            ctx.set_input("results", PortValue::new(liste()));
            let mut qp = query_payload("q");
            qp.options.offset = offset;
            qp.options.limit = limit;
            ctx.set_input("query", PortValue::new(qp));
            PaginateNode::new("page").execute(&mut ctx).unwrap();
            results_of(&mut ctx).into_iter().map(|r| r.uuid).collect()
        };
        assert_eq!(page(0, 2), vec!["a", "b"]);
        assert_eq!(page(1, 2), vec!["b", "c"]);
        assert_eq!(page(3, 10), vec!["d"]);
        assert!(page(4, 10).is_empty(), "au-delà de la liste : vide, sans erreur");
    }

    /// **« Aucun reranker configuré » atteint l'agent** : par la méta, pas
    /// par le journal du nœud. Et le pool vient de la requête quand le
    /// gabarit ne le fixe pas.
    #[test]
    fn le_rerank_dit_dans_sa_meta_qu_il_n_a_pas_de_reranker() {
        let mut ctx = NodeContext::with_services(Arc::new(super::super::services::ServiceRegistry::new()));
        ctx.set_input("results", PortValue::new(vec![with_text("a", 0.9, "x"), with_text("b", 0.8, "y")]));
        let mut qp = query_payload("q");
        qp.options.rerank = Some(crate::search::RerankOptions { candidates: 5 });
        ctx.set_input("query", PortValue::new(qp));
        RerankNode::new("rerank").execute(&mut ctx).unwrap();
        let sorties = ctx.drain_outputs();
        let meta = sorties
            .get("meta")
            .and_then(|pv| pv.downcast::<crate::search::SearchMeta>())
            .cloned()
            .expect("une méta");
        assert_eq!(meta.reranked_count, 0);
        assert!(
            meta.warnings.iter().any(|w| w.contains("aucun reranker")),
            "{:?}", meta.warnings
        );
        let n = sorties.get("results").and_then(|pv| pv.downcast::<Vec<UnifiedResult>>()).map(|v| v.len());
        assert_eq!(n, Some(2), "l'ordre d'entrée est conservé, rien n'est perdu");
    }

    /// Sans pool — ni dans le gabarit, ni dans la requête — le rerank est un
    /// passe-plat exact : pas de méta, pas de mot.
    #[test]
    fn le_rerank_sans_pool_est_un_passe_plat() {
        let mut ctx = NodeContext::with_services(Arc::new(super::super::services::ServiceRegistry::new()));
        ctx.set_input("results", PortValue::new(vec![with_text("a", 0.9, "x")]));
        ctx.set_input("query", PortValue::new(query_payload("q")));
        RerankNode::new("rerank").execute(&mut ctx).unwrap();
        let sorties = ctx.drain_outputs();
        assert!(sorties.get("meta").is_none(), "un passe-plat ne dit rien");
        let n = sorties.get("results").and_then(|pv| pv.downcast::<Vec<UnifiedResult>>()).map(|v| v.len());
        assert_eq!(n, Some(1));
    }

    /// Le reranker re-score la tête (`candidates`) et laisse la queue en place.
    #[test]
    fn rerank_node_rescores_head_keeps_tail() {
        let mut services = super::super::services::ServiceRegistry::new();
        services.register::<Arc<dyn Reranker>>("reranker", Arc::new(crate::reranker::MockReranker));
        let mut ctx = NodeContext::with_services(Arc::new(services));
        ctx.set_input("results", PortValue::new(vec![
            with_text("a", 0.9, "nothing relevant"),
            with_text("b", 0.8, "rust memory safety"),
            with_text("c", 0.7, "rust"),
            with_text("d", 0.1, "rust memory safety too"), // hors pool
        ]));
        // **Le pool a un plancher** : au moins `limit + offset`, pour que la
        // pagination ne coupe pas dans des résultats que le cross-encoder n'a
        // pas vus. Avec le `limit` par défaut (10), les quatre seraient dans
        // le pool ; ici la page fait deux, et `candidates` (3) l'emporte.
        let mut qp = query_payload("rust memory safety");
        qp.options.limit = 2;
        ctx.set_input("query", PortValue::new(qp));

        let mut node = RerankNode::new("rerank").with_candidates(3);
        node.execute(&mut ctx).unwrap();
        let out = results_of(&mut ctx);
        let order: Vec<&str> = out.iter().map(|r| r.uuid.as_str()).collect();
        assert_eq!(order, vec!["b", "c", "a", "d"], "head reordered, d stays last");
        assert!((out[0].score - 1.0).abs() < 1e-6, "score replaced by the reranker's");
        assert_eq!(out[0].signal.as_deref(), Some("rerank"));
    }

    /// **Le relecteur ajoute sa ligne** (pièce 2 de la recherche de l'IDE) : ce
    /// que chaque signal a dit reste, et le score et le rang du relecteur s'y
    /// ajoutent ; la provenance (`keep_signal`) ne change pas.
    #[test]
    fn the_reranker_adds_its_line_to_what_each_signal_said() {
        use crate::dataflow::resultat::SignalScore;
        let mut services = super::super::services::ServiceRegistry::new();
        services.register::<Arc<dyn Reranker>>("reranker", Arc::new(crate::reranker::MockReranker));
        let mut ctx = NodeContext::with_services(Arc::new(services));
        let mut a = with_text("a", 0.9, "nothing relevant");
        a.signal = Some("bm25".into());
        a.signals = vec![SignalScore { label: "bm25".into(), score: 3.2, rank: 1 }];
        let mut b = with_text("b", 0.8, "rust memory safety");
        b.signal = Some("bm25".into());
        b.signals = vec![SignalScore { label: "bm25".into(), score: 2.1, rank: 2 }];
        ctx.set_input("results", PortValue::new(vec![a, b]));
        ctx.set_input("query", PortValue::new(query_payload("rust memory safety")));
        RerankNode::new("rerank").with_candidates(2).with_keep_signal(true).execute(&mut ctx).unwrap();
        let out = results_of(&mut ctx);
        assert_eq!(out[0].uuid, "b", "le relecteur remonte b");
        assert_eq!(out[0].signal.as_deref(), Some("bm25"), "la provenance reste");
        assert_eq!(
            out[0].signals,
            vec![
                SignalScore { label: "bm25".into(), score: 2.1, rank: 2 },
                SignalScore { label: "rerank".into(), score: 1.0, rank: 1 },
            ]
        );
        assert_eq!(out[1].signals.last().map(|s| (s.label.as_str(), s.rank)), Some(("rerank", 2)));
    }

    /// Sans service reranker : avertissement, ordre conservé, jamais d'échec.
    #[test]
    fn rerank_node_without_service_passes_through() {
        let mut ctx = NodeContext::new();
        ctx.set_input("results", PortValue::new(vec![with_text("a", 0.9, "x"), with_text("b", 0.8, "y")]));
        ctx.set_input("query", PortValue::new(query_payload("q")));
        let mut node = RerankNode::new("rerank");
        node.execute(&mut ctx).unwrap();
        let out = results_of(&mut ctx);
        assert_eq!(out.iter().map(|r| r.uuid.as_str()).collect::<Vec<_>>(), vec!["a", "b"]);
    }

    #[test]
    fn bm25_node_builder_methods() {
        let node = BM25SearchNode::new("bm25", 20)
            .with_fuzzy(2)
            .with_result_mode(ResultMode::Detailed);
        assert_eq!(node.limit, Some(20));
        assert_eq!(node.fuzzy_distance, Some(2));
        assert!(matches!(node.result_mode, Some(ResultMode::Detailed)));
    }

    #[test]
    fn resolve_parent_with_return_fields() {
        let node = ResolveParentNode::new("resolve")
            .with_return_fields(vec!["name".into(), "description".into()]);
        assert_eq!(node.return_fields, vec!["name", "description"]);
    }
}
