//! Record-based ingestion nodes (Phase B — doc 23).
//!
//! These replace the op-based batch nodes with typed record inputs.
//! The graph topology encodes the execution plan — records carry only data.
//! All nodes are **idempotent** — safe to re-run after crash or partial execution.
//!
//! - [`InsertRecordNode`] — UNWIND MERGE on `_uuid` from `Vec<EntityRecord>`
//! - [`LinkRecordNode`] — UNWIND MATCH+MERGE from `Vec<RelationRecord>`
//! - [`ChunkRecordNode`] — parallel chunking for entities (entity_configs)
//! - [`MarquerDecoupeNode`] — marks `_chunked_hash` once the chunks are linked
//! - [`EmbedNode`] — embedding with `_embed_hash` skip (configurable columns)
//! - [`FlushNode`] / [`SparseCommitNode`] — commit the FTS and sparse indexes
//! - [`DeleteRecordNode`] — batch cascade-delete entities + chunks from Vec<DeleteRecord>
//! - [`UpdateRecordNode`] — batch field update + change detection from Vec<UpdateRecord>
//! - [`RechunkDeleteNode`] — delete old chunks before re-chunking (pass-through)

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex, RwLock};


use crate::chunker::{Chunker, ChunkerConfig};
use crate::config::CatalogConfig;
use crate::connection::{CypherValue, DbConnection, QueryParam};
use crate::burst::{self, Batches, BurstGate, BurstPacer};
use crate::embedder::souffler;
use crate::embedder::{DualEmbedder, Embedder, SparseEmbedder};
use crate::hash::content_hash;
use crate::node_id_cache::{InternalNodeId, NodeIdCache};
use crate::disponibilite::Disponibilites;
use crate::records::{
    DeleteRecord, DeleteResult, EchecDeGroupe, EntityRecord, RefOrUuid, RelationRecord,
    UpdateRecord, UpdateResult, UpdateStatus, SERVICE_ECHECS,
};
use crate::refs::{EntityRef, RelationRef};
use crate::search;
use crate::sparse_index::SparseVector;
use crate::uuid::chunk_uuid;

use std::any::Any;

use super::node::{Node, NodeContext};
use super::port::{BatchPayload, PortDef, PortType, PortValue};

// ─── InsertRecordNode ───────────────────────────────────────────────────────

/// Batch INSERT from `Vec<EntityRecord>`: UNWIND MERGE on `_uuid` grouped by
/// `(entity_name, column_set)`, resolves EntityRefs, caches node IDs.
/// Idempotent: re-running with the same `_uuid` updates instead of duplicating.
///
/// **Input**: `entities` — `BatchPayload<EntityRecord>` (PortType::Entities)
/// **Output**: `done` — Empty signal, `inserted` — entities with resolved refs
/// **Services**: `conn` (DbConnection), `node_id_cache` (RwLock<NodeIdCache>)
pub struct InsertRecordNode {
    name: String,
    mode: InsertMode,
    undo_data: Option<serde_json::Value>,
    // Stored during execute() for undo()
    conn: Option<Arc<dyn DbConnection>>,
    dialect: Option<Arc<dyn crate::dialect::SchemaDialect>>,
    proven_present: Option<ProvenPresent>,
    /// The chunk tables that share their texts, for the undo (lot L2b).
    shared_text_tables: Option<crate::shared_text::SharedTextTables>,
}

/// **Les uuids posés par une synchronisation, par table** — la preuve
/// d'existence que le COPY des liens peut prendre au lieu de la demander au
/// moteur ([`Catalog::begin_proving_presence`](crate::Catalog::begin_proving_presence)).
/// Le service n'existe que pendant ce temps.
pub type ProvenPresent = Arc<Mutex<HashMap<String, HashSet<String>>>>;

/// Le nom du service [`ProvenPresent`].
pub const PROVEN_PRESENT: &str = "proven_present";

/// Une suppression retire ses uuids de la preuve.
fn oublier_les_prouves(prouves: Option<&ProvenPresent>, table: &str, uuids: impl IntoIterator<Item = impl AsRef<str>>) {
    if let Some(p) = prouves {
        let mut g = p.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(set) = g.get_mut(table) {
            for u in uuids {
                set.remove(u.as_ref());
            }
        }
    }
}

/// Une suppression par parent (les morceaux) : les uuids supprimés ne sont
/// pas connus, toute la table perd sa preuve.
fn oublier_la_table(prouves: Option<&ProvenPresent>, table: &str) {
    if let Some(p) = prouves {
        p.lock().unwrap_or_else(|e| e.into_inner()).remove(table);
    }
}

/// **Le chemin d'écriture d'`InsertRecordNode`.**
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InsertMode {
    /// `UNWIND … MERGE` : idempotent, rend les identifiants. Le défaut.
    #[default]
    Upsert,
    /// `COPY … FROM` : le chargement en masse du moteur, réservé à une
    /// première ingestion — la table est vide, aucune clé ne peut heurter.
    /// Mesuré le 6 septembre 2026 sur le cœur C++ de rag3db : 18 140 scopes
    /// par MERGE en 2,5 s, 20 132 chunks avec leur vecteur posés après en
    /// 2 + 7,7 s. Un moteur sans chemin de masse retombe sur `Upsert`.
    Copy,
}

impl InsertRecordNode {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), mode: InsertMode::Upsert, undo_data: None, conn: None, dialect: None, proven_present: None, shared_text_tables: None }
    }

    pub fn with_mode(mut self, mode: InsertMode) -> Self {
        self.mode = mode;
        self
    }
}

/// La table `uuid → identifiant interne` rendue par un `batch_upsert`
/// (`RETURN ID(n), item._uuid`) ou par [`SchemaDialect::select_node_ids`]
/// (`RETURN n._uuid, ID(n)`) — l'ordre des colonnes diffère, on lit par type.
fn identifiants_par_uuid(rows: &[Vec<CypherValue>], uuid_en_premier: bool) -> HashMap<String, String> {
    let mut table = HashMap::with_capacity(rows.len());
    for row in rows {
        let (Some(a), Some(b)) = (row.first(), row.get(1)) else { continue };
        // **L'identifiant n'a pas le même type selon le backend.**
        // `node_id_expr` rend `ID(n)` sur rag3db — une chaîne
        // `"table:offset"` — et `_row_id` sur PostgreSQL, un entier.
        // Ne lire que la chaîne laissait cette table **vide** sur
        // tout backend SQL, et avec elle le cache d'identifiants et
        // l'indexation lucivy : un index se créait, se commitait, et
        // ne contenait aucun document. `MoteurTexte::Lucivy` était
        // donc inutilisable sur PostgreSQL, sans une erreur nulle part.
        let lire = |v: &CypherValue| v.as_str().map(|s| s.to_string()).or_else(|| v.as_i64().map(|n| n.to_string()));
        let (uuid, id) = if uuid_en_premier { (a, b) } else { (b, a) };
        if let (Some(uuid), Some(id)) = (uuid.as_str(), lire(id)) {
            table.insert(uuid.to_string(), id);
        }
    }
    table
}


/// **Les tables qu'on écrit sans l'index plein texte qu'elles réclament.**
///
/// `Catalog::open_fts_handles_for` porte depuis longtemps le commentaire qui
/// décrit ce défaut sans pouvoir l'empêcher : sans handle ouvert, l'indexation
/// est sautée, la recherche rend zéro, et rien ne le signale. Un commentaire
/// n'est pas un contrat — voici la règle, et elle est appelée par le nœud
/// qui écrit les entités (`InsertRecordNode`).
///
/// Elle est **exacte**, donc sans fausse alerte :
///
/// - sur le chemin **natif** il n'y a aucun handle à ouvrir — l'index vit avec
///   les données — donc jamais d'alarme ;
/// - `reclamees` ne contient que ce qui déclare le signal BM25 ; une table de
///   chunks n'y est pas (son index vit sur la table parente), une entité sans
///   plein texte non plus.
///
/// Le résultat est trié et dédoublonné : une alarme par table, pas par ligne.
pub(crate) fn tables_sans_index_plein_texte<T>(
    natif: bool,
    reclamees: impl IntoIterator<Item = String>,
    ouvertes: &HashMap<String, T>,
) -> Vec<String> {
    if natif {
        return Vec::new();
    }
    let mut manquantes: Vec<String> = reclamees
        .into_iter()
        .filter(|t| !ouvertes.contains_key(t))
        .collect();
    manquantes.sort();
    manquantes.dedup();
    manquantes
}

/// **Consigne un groupe qui n'a pas abouti**, sans faire tomber le graphe.
///
/// Le canal est le service [`SERVICE_ECHECS`], ouvert par l'appelant du
/// graphe et relu par lui. Sans le service — un montage de test, un graphe
/// monté à la main — l'échec va au journal du nœud, pour ne jamais se taire.
pub(crate) fn consigner_l_echec(
    ctx: &mut NodeContext,
    noeud: &str,
    table: &str,
    operations: usize,
    perdu: Disponibilites,
    cause: String,
) {
    match ctx.service::<Arc<Mutex<Vec<EchecDeGroupe>>>>(SERVICE_ECHECS).cloned() {
        Some(canal) => {
            if let Ok(mut v) = canal.lock() {
                v.push(EchecDeGroupe {
                    noeud: noeud.to_string(),
                    table: table.to_string(),
                    operations,
                    perdu,
                    cause,
                });
                return;
            }
            ctx.warn(&format!("{noeud} : « {table} » — {operations} opération(s) en échec : {cause}"));
        }
        None => ctx.warn(&format!(
            "{noeud} : « {table} » — {operations} opération(s) en échec : {cause} \
             (aucun canal d'échecs monté : ceci n'est pas compté)"
        )),
    }
}

impl Node for InsertRecordNode {
    fn name(&self) -> &str {
        &self.name
    }
    fn node_type(&self) -> &'static str {
        "InsertRecordNode"
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::InsertRecordNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::InsertRecordNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let mut items: Vec<EntityRecord> = ctx.take_input("entities")
            .and_then(|pv| pv.take::<BatchPayload>())
            .and_then(|bp| bp.take::<EntityRecord>())
            .ok_or("InsertRecordNode: missing 'entities' input")?;

        // Multi-tenant (doc 37) : toute ligne écrite ici — entité, chunk, ligne
        // d'index — porte la cellule courante. Un seul point de choc.
        let scope = ctx.service::<crate::scope::Scope>("scope").cloned().unwrap_or_default();
        for rec in &mut items {
            scope.stamp(&mut rec.data);
            if let Some(config)=ctx.service::<HashMap<String,crate::config::EntityConfig>>("entity_configs").and_then(|c|c.get(&rec.entity_name)).filter(|c|c.fields.values().any(|f| f.field_type==crate::config::FieldType::Secret)) {
                let uuid=rec.data.get("_uuid").and_then(|v|v.as_str()).ok_or("Secret sink: missing uuid")?.to_string();
                crate::secret_fields::protect_row(config,&rec.entity_name,&uuid,&scope,&mut rec.data,crate::secret_fields::WriteInput::Internal).map_err(|e|e.to_string())?;
            }
        }

        let conn = ctx.service::<Arc<dyn DbConnection>>("conn").cloned()
            .ok_or("InsertRecordNode: 'conn' service not registered")?;
        let node_id_cache = ctx.service::<Arc<RwLock<NodeIdCache>>>("node_id_cache").cloned()
            .ok_or("InsertRecordNode: 'node_id_cache' service not registered")?;
        // Index FTS : présent seulement si des handles ont été ouverts. Absent
        // pour les tables de chunks (l'index vit sur la table parente).
        let fts_handles = ctx
            .service::<HashMap<String, Arc<lucivy_core::sharded_handle::ShardedHandle>>>("fts_handles")
            .cloned();
        // Dans un lot en transaction (L3) : le plein texte en tampon, appliqué
        // après le COMMIT, aux décalages relus.
        let fts_tampon = ctx.service::<Arc<crate::fts_tampon::TamponPleinTexte>>(crate::fts_tampon::FTS_TAMPON_SERVICE).cloned();

        // **Le chemin de masse dédoublonne d'abord.** `COPY` refuse tout le
        // fichier sur une clé en double là où `MERGE` mettait à jour : la
        // dernière occurrence d'un uuid gagne, les autres sont résolues sans
        // être écrites.
        let mut ecartes: HashSet<usize> = HashSet::new();
        if self.mode == InsertMode::Copy {
            let mut vus: HashSet<String> = HashSet::with_capacity(items.len());
            for i in (0..items.len()).rev() {
                let uuid = items[i].data.get("_uuid").and_then(|v| v.as_str()).unwrap_or("").to_string();
                if !vus.insert(uuid.clone()) {
                    ecartes.insert(i);
                    if let Some(r) = items[i].take_resolver() {
                        r.resolve(uuid);
                    }
                }
            }
        }

        // Group by (entity_name, sorted column_set) for UNWIND batching. En
        // masse, la colonne du vecteur dense fait partie de la clé du groupe :
        // elle est une colonne du CSV comme les autres.
        let mut groups: HashMap<(String, Vec<String>), Vec<usize>> = HashMap::new();
        for (i, rec) in items.iter().enumerate() {
            if ecartes.contains(&i) {
                continue;
            }
            let mut columns: Vec<String> = rec.data.keys().cloned().collect();
            if let Some(dense) = rec.vectors.as_ref().and_then(|v| v.dense.as_ref()) {
                if !rec.data.contains_key(&dense.column) {
                    columns.push(dense.column.clone());
                }
            }
            columns.sort();
            groups
                .entry((rec.entity_name.clone(), columns))
                .or_default()
                .push(i);
        }

        // **L'indexation sautée en silence.** `Catalog::open_fts_handles_for`
        // porte depuis longtemps le commentaire qui décrit ce défaut sans
        // pouvoir l'empêcher : sans handle ouvert, l'indexation est sautée, la
        // recherche rend zéro, et rien ne le signale. Un commentaire n'est pas
        // un contrat — voici l'alarme. Elle atteint désormais l'appelant :
        // `drain` et `ingest_entities` ramassent les avertissements des nœuds
        // dans leur `FlushResult`.
        //
        // La règle est exacte, donc sans fausse alerte : on ne se plaint que si
        // le moteur n'est **pas** natif (sur le chemin natif il n'y a aucun
        // handle à ouvrir, l'index vit avec les données) **et** que l'entité
        // déclare le signal BM25. Une table de chunks n'est pas dans
        // `entity_configs`, elle ne déclenche donc rien — c'est voulu, son index
        // vit sur la table parente.
        let natif = ctx.service::<bool>("plein_texte_natif").copied().unwrap_or(false);
        {
            let configs = ctx
                .service::<HashMap<String, crate::config::EntityConfig>>("entity_configs")
                .cloned();
            if let (Some(handles), Some(configs)) = (fts_handles.as_ref(), configs) {
                let reclamees = groups
                    .keys()
                    .map(|(nom, _)| nom.clone())
                    .filter(|nom| configs.get(nom).is_some_and(|c| c.signals.bm25()));
                for nom in tables_sans_index_plein_texte(natif, reclamees, handles) {
                    ctx.warn(&format!(
                        "aucun index plein texte ouvert pour « {nom} », qui déclare \
                         pourtant le signal BM25 : ses champs texte ne sont pas indexés \
                         et une recherche rendra zéro sans autre explication. Il manque \
                         un open_fts_handles_for() sur ce point d'entrée d'ingestion."
                    ));
                }
            }
        }

        ctx.metric("items", items.len() as f64);
        ctx.metric("groups", groups.len() as f64);
        ctx.info(&format!("group_summary: {}", groups.iter()
            .map(|((name, _), idxs)| format!("{}×{}", name, idxs.len()))
            .collect::<Vec<_>>().join(", ")));

        let dialect = ctx.service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect").cloned()
            .ok_or("InsertRecordNode: 'dialect' service not registered")?;
        let sparse_handles = ctx
            .service::<HashMap<String, Arc<sparse_vector::handle::SparseHandle>>>("sparse_handles")
            .cloned();
        let mut copied = 0usize;

        // **La faute injectée des témoins** (11 octobre 2026, forme A de
        // l'enveloppe d'un outil d'écriture) : faire échouer le n-ième groupe
        // d'une table, comme si le moteur avait refusé l'insertion. Armée par le
        // témoin sur son catalogue (`Catalog::injecter_faute_d_insertion`).
        let faute = fautes_de_test(ctx).insertion;
        // Le journal du drain (« le catalogue dit tout ») : ce qui est
        // réellement posé, lu par le catalogue au succès.
        let ecritures = ctx.service::<crate::ecritures::Ecritures>(crate::ecritures::SERVICE).cloned();
        let mut rang_dans_la_table: HashMap<&str, usize> = HashMap::new();
        for ((entity_name, columns), indices) in &groups {
            let rang = {
                let r = rang_dans_la_table.entry(entity_name.as_str()).or_insert(0);
                *r += 1;
                *r
            };
            if faute.as_ref().is_some_and(|(t, n)| t == entity_name && *n == rang) {
                let cause = format!("faute injectée par le témoin (groupe {rang} de « {entity_name} »)");
                for &i in indices {
                    if let Some(r) = items[i].take_resolver() {
                        r.fail(format!("insertion dans « {entity_name} » échouée : {cause}"));
                    }
                }
                consigner_l_echec(ctx, "InsertRecordNode", entity_name, indices.len(), Disponibilites::TOUT, cause);
                continue;
            }
            let col_refs: Vec<&str> = columns.iter().map(|s| s.as_str()).collect();
            // Ce que la relecture des identifiants doit servir : le cache et
            // lucivy (par table), le handle sparse (par enregistrement).
            let a_indexer = fts_handles.as_ref().is_some_and(|h| h.contains_key(entity_name.as_str()));
            let porte_du_sparse = indices.iter().any(|&i| items[i].vectors.as_ref().is_some_and(|v| v.sparse.is_some()));

            // **En masse, par COPY**, sur une première ingestion : le moteur
            // charge le fichier d'un bloc, sans MERGE ligne à ligne. Refusé,
            // le groupe repasse par le chemin de toujours.
            let mut uuid_to_node_id: Option<HashMap<String, String>> = None;
            let mut par_copy = false;
            if self.mode == InsertMode::Copy {
                match copier_les_noeuds(conn.as_ref(), dialect.as_ref(), entity_name, &col_refs, indices, &items, a_indexer || porte_du_sparse) {
                    Ok(Some(ids)) => {
                        copied += indices.len();
                        par_copy = true;
                        uuid_to_node_id = Some(ids);
                    }
                    Ok(None) => {}
                    // Une base à rouvrir (tampon plein, point de reprise
                    // échoué) ne se replie pas : le MERGE écrirait dans une
                    // table que la mémoire du moteur a peut-être faussée.
                    Err(cause) if conn.must_reopen().is_some() => {
                        return Err(format!("insertion dans « {entity_name} » : {cause}"));
                    }
                    Err(cause) => {
                        ctx.warn(&format!("insertion dans « {entity_name} » : {REPLI_EN_MASSE} ({cause}), retour au MERGE"));
                    }
                }
            }

            let uuid_to_node_id = match uuid_to_node_id {
                Some(ids) => ids,
                None => {
                    // Build batch upsert via dialect (idempotent MERGE/INSERT ON CONFLICT)
                    let cypher = dialect
                        .write(&rag3weaver_ir::Write::Upsert { table: entity_name.to_string(), columns: col_refs.iter().map(|c| c.to_string()).collect() })
                        .map_err(|e| e.to_string())?;

                    // Build items list param. Un vecteur porté par
                    // l'enregistrement se pose avec la ligne, ici aussi.
                    let items_param = CypherValue::List(
                        indices
                            .iter()
                            .map(|&i| {
                                let rec = &items[i];
                                let mut map = BTreeMap::new();
                                for col in &col_refs {
                                    let valeur = rec.data.get(*col).cloned().or_else(|| {
                                        rec.vectors.as_ref().and_then(|v| v.dense.as_ref())
                                            .filter(|d| d.column == *col)
                                            .map(|d| CypherValue::List(d.values.iter().map(|&f| CypherValue::Float(f as f64)).collect()))
                                    });
                                    let value = valeur.unwrap_or(CypherValue::Null);
                                    let ty = ctx.service::<CatalogConfig>("config").and_then(|c| c.entities.get(entity_name)).and_then(|e| e.fields.get(*col)).map(|f| &f.field_type);
                                    map.insert(col.to_string(), typed_payload_param(value, ty));
                                }
                                CypherValue::Map(map)
                            })
                            .collect(),
                    );

                    // **Un groupe qui échoue ne tue plus le graphe.** Il se compte,
                    // ses refs sont résolus en échec — un lien vers une de ces lignes
                    // échouera tout de suite et se comptera, au lieu d'attendre
                    // trente secondes — et les autres groupes passent.
                    let result = match conn.execute_with_params(
                        &cypher,
                        &[QueryParam { name: "items".to_string(), value: items_param }],
                    ) {
                        Ok(r) => r,
                        Err(e) => {
                            let cause = e.to_string();
                            for &i in indices {
                                if let Some(r) = items[i].take_resolver() {
                                    r.fail(format!("insertion dans « {entity_name} » échouée : {cause}"));
                                }
                            }
                            consigner_l_echec(
                                ctx, "InsertRecordNode", entity_name, indices.len(), Disponibilites::TOUT, cause,
                            );
                            continue;
                        }
                    };
                    identifiants_par_uuid(&result.rows, false)
                }
            };

            // **La preuve d'existence** : un COPY réussi a posé toutes ses
            // lignes ; un MERGE, celles qu'il a rendues.
            if let Some(p) = ctx.service::<ProvenPresent>(PROVEN_PRESENT) {
                let mut g = p.lock().unwrap_or_else(|e| e.into_inner());
                let set = g.entry(entity_name.clone()).or_default();
                for &i in indices {
                    if let Some(u) = items[i].data.get("_uuid").and_then(|v| v.as_str()) {
                        if par_copy || uuid_to_node_id.contains_key(u) {
                            set.insert(u.to_string());
                        }
                    }
                }
            }

            // **The text of each chunk** (lot L2a, `crate::shared_text`) : in a chunk table that
            // shares its texts, each chunk written is attached to its text, merged by its
            // fingerprint, in one statement ; a vector the row carries (the mass path computes
            // it before the insertion) goes to its text too, where the text has none.
            if let Some(tables) = ctx.service::<crate::shared_text::SharedTextTables>(crate::shared_text::SERVICE_SHARED_TEXT_TABLES).cloned() {
                if tables.contains(entity_name.as_str()) {
                    let text_of = |i: usize| items[i].data.get("_text_hash").and_then(|v| v.as_str()).filter(|h| !h.is_empty()).map(str::to_string);
                    let pairs: Vec<(String, String)> = indices
                        .iter()
                        .filter_map(|&i| Some((items[i].data.get("_uuid")?.as_str()?.to_string(), text_of(i)?)))
                        .collect();
                    crate::shared_text::attach_chunks_to_texts(conn.as_ref(), dialect.as_ref(), entity_name, &pairs)
                        .map_err(|e| format!("textes partagés de « {entity_name} » : {e}"))?;
                    let entry = ctx
                        .service::<Vec<crate::embedding_storage::EmbeddingModelEntry>>("embedding_models")
                        .zip(ctx.service::<String>("embedding_slug"))
                        .and_then(|(m, s)| m.iter().find(|e| e.slug() == *s).cloned());
                    if let Some(entry) = entry {
                        let chunk_column = crate::embedding_storage::VectorStorage::resolve(entity_name, &entry).column;
                        let carried: Vec<CypherValue> = indices
                            .iter()
                            .filter_map(|&i| {
                                let d = items[i].vectors.as_ref()?.dense.as_ref().filter(|d| d.column == chunk_column)?;
                                Some(CypherValue::Map(BTreeMap::from([
                                    ("hash".to_string(), CypherValue::String(text_of(i)?)),
                                    ("emb".to_string(), CypherValue::List(d.values.iter().map(|&f| CypherValue::Float(f as f64)).collect())),
                                ])))
                            })
                            .collect();
                        crate::shared_text::set_text_vectors(conn.as_ref(), dialect.as_ref(), entity_name, &crate::shared_text::text_storage(entity_name, &entry).column, carried)
                            .map_err(|e| format!("textes partagés de « {entity_name} » : {e}"))?;
                    }
                }
            }

            // Resolve refs + cache node IDs
            for &i in indices {
                let rec = &mut items[i];
                let uuid = rec
                    .data
                    .get("_uuid")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                if let Some(id_str) = uuid_to_node_id.get(&uuid) {
                    // **Un identifiant illisible n'est pas une absence.** Tout
                    // ce qui suit en dépend — le cache d'identifiants et
                    // l'indexation lucivy — et le sauter sans le dire donne un
                    // index vide qui se commite sans erreur.
                    if InternalNodeId::parse(id_str).is_none() {
                        ctx.warn(&format!(
                            "InsertRecordNode: identifiant « {id_str} » illisible pour \
                             {entity_name} — ni cache d'identifiants ni index FTS pour \
                             cette ligne"
                        ));
                    }
                    if let Some(node_id) = InternalNodeId::parse(id_str) {
                        if let Ok(mut cache) = node_id_cache.write() {
                            cache.insert(&uuid, node_id);
                        }

                        // Indexation FTS par offset, à l'identique du sparse.
                        //
                        // On passe TOUTES les valeurs texte du record :
                        // `index_document` ne retient que les champs présents au
                        // schéma, qui est donc l'unique source de vérité sur ce
                        // qui est indexé. Et c'est exactement la valeur écrite en
                        // base, donc celle que le chunker verra — condition
                        // nécessaire pour que les offsets de highlight s'alignent
                        // sur les spans de chunk.
                        // A row that is not a search candidate (2.12) gets no full-text document.
                        let candidate = ctx
                            .service::<HashMap<String, crate::config::EntityConfig>>("entity_configs")
                            .and_then(|c| c.get(entity_name))
                            .is_none_or(|c| !c.chunking.excludes_full_text(&rec.data));
                        if let Some(ref handles) = fts_handles.as_ref().filter(|_| candidate) {
                            if let Some(handle) = handles.get(entity_name) {
                                let text_fields: Vec<(String, String)> = rec
                                    .data
                                    .iter()
                                    .filter_map(|(k, v)| {
                                        v.as_str().map(|s| (k.clone(), s.to_string()))
                                    })
                                    .collect();
                                // Une ligne posée mais non indexée : la donnée
                                // est là, le plein texte non. Ça se dit comme une
                                // disponibilité perdue, pas comme une opération.
                                if let Some(tampon) = &fts_tampon {
                                    tampon.ecrire(entity_name, &uuid, text_fields);
                                } else if let Err(e) = crate::fts_handle::upsert_document(
                                    handle,
                                    &text_fields,
                                    node_id.offset,
                                ) {
                                    consigner_l_echec(
                                        ctx, "InsertRecordNode", entity_name, 0,
                                        Disponibilites::PLEIN_TEXTE,
                                        format!("indexation FTS de la ligne {uuid} : {e}"),
                                    );
                                }
                            }
                        }

                        // Le vecteur sparse porté par l'enregistrement, dans le
                        // handle, au décalage de la ligne — ce qu'`EmbedNode`
                        // fait après coup quand la ligne le précède.
                        if let Some(sv) = rec.vectors.as_mut().and_then(|v| v.sparse.take()) {
                            if let Some(handle) = sparse_handles.as_ref().and_then(|h| h.get(entity_name.as_str())) {
                                let sv_idx = sparse_vector::index::SparseVector::new(sv.indices, sv.values);
                                if let Err(e) = handle.insert(node_id.offset, &sv_idx) {
                                    consigner_l_echec(
                                        ctx, "InsertRecordNode", entity_name, 0,
                                        Disponibilites::SPARSE,
                                        format!("vecteur sparse de la ligne {uuid} : {e}"),
                                    );
                                }
                            }
                        }
                    }
                }

                if let Some(e) = &ecritures {
                    e.noter_posee(entity_name, &*uuid);
                }
                if let Some(resolver) = rec.take_resolver() {
                    resolver.resolve(uuid);
                }
            }
        }
        if copied > 0 {
            ctx.metric("copied", copied as f64);
        }

        // Capture undo data: entity_name → [uuid] for DELETE
        let mut undo_groups: HashMap<String, Vec<String>> = HashMap::new();
        for rec in &items {
            if let Some(uuid) = rec.data.get("_uuid").and_then(|v| v.as_str()) {
                undo_groups.entry(rec.entity_name.clone()).or_default().push(uuid.to_string());
            }
        }
        self.undo_data = Some(serde_json::json!(undo_groups));

        // Store services for undo
        self.conn = Some(conn.clone());
        let dialect = ctx.service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect").cloned()
            .ok_or("InsertRecordNode: 'dialect' service not registered")?;
        self.dialect = Some(dialect.clone());
        self.proven_present = ctx.service::<ProvenPresent>(PROVEN_PRESENT).cloned();
        self.shared_text_tables = ctx.service::<crate::shared_text::SharedTextTables>(crate::shared_text::SERVICE_SHARED_TEXT_TABLES).cloned();

        ctx.trigger("done");
        ctx.set_output("inserted", PortValue::new(
            BatchPayload::new(PortType::Entities, items),
        ));
        Ok(())
    }

    fn can_undo(&self) -> bool { true }

    fn undo_context(&self) -> Option<Box<dyn Any + Send>> {
        self.undo_data.clone().map(|v| Box::new(v) as Box<dyn Any + Send>)
    }

    fn undo(&mut self, undo_ctx: Box<dyn Any + Send>) -> Result<(), String> {
        let undo_ctx = *undo_ctx.downcast::<serde_json::Value>().map_err(|_| "bad undo ctx")?;
        let conn = self.conn.as_ref()
            .ok_or("InsertRecordNode undo: 'conn' not stored")?;
        let dialect = self.dialect.as_ref()
            .ok_or("InsertRecordNode undo: 'dialect' not stored")?;

        let groups = undo_ctx.as_object()
            .ok_or("InsertRecordNode undo: expected object")?;

        for (entity_name, uuids) in groups {
            let uuid_list: Vec<&str> = uuids.as_array()
                .ok_or("InsertRecordNode undo: expected array of uuids")?
                .iter()
                .filter_map(|v| v.as_str())
                .collect();

            if uuid_list.is_empty() { continue; }

            let uuid_params = CypherValue::List(
                uuid_list.iter().map(|u| CypherValue::String(u.to_string())).collect()
            );
            // **The texts the undone chunks leave orphan go with them** (lot L2b, the same
            // bounded removal as the four ways chunks are deleted).
            let shared_hashes = match &self.shared_text_tables {
                Some(t) if t.contains(entity_name.as_str()) => {
                    let uuids: Vec<String> = uuid_list.iter().map(|u| u.to_string()).collect();
                    crate::shared_text::hashes_of_chunks(conn.as_ref(), dialect.as_ref(), entity_name, &uuids)
                        .map_err(|e| format!("InsertRecordNode undo: {e}"))?
                }
                _ => Vec::new(),
            };
            let cypher = crate::dialect::ecriture(&**dialect, &rag3weaver_ir::Write::Delete { table: entity_name.to_string(), by: "_uuid".into(), cascade: true, count: false });
            conn.execute_with_params(
                &cypher,
                &[QueryParam { name: "uuids".into(), value: uuid_params }],
            ).map_err(|e| format!("InsertRecordNode undo failed: {e}"))?;
            crate::shared_text::remove_orphan_texts(conn.as_ref(), dialect.as_ref(), entity_name, &shared_hashes)
                .map_err(|e| format!("InsertRecordNode undo: {e}"))?;
            oublier_les_prouves(self.proven_present.as_ref(), entity_name, &uuid_list);
        }
        Ok(())
    }
}

// ─── LinkRecordNode ─────────────────────────────────────────────────────────

/// Batch LINK from `Vec<RelationRecord>`: resolves from/to refs,
/// UNWIND MATCH+MERGE grouped by `(rel_name, property_keys)`.
/// Idempotent: re-running with the same from/to/rel_name skips existing relations.
///
/// **Input**: `relations` — `BatchPayload<RelationRecord>` (PortType::Relations)
/// **Output**: `done` — Empty signal
/// **Services**: `conn` (DbConnection)
pub struct LinkRecordNode {
    name: String,
    undo_data: Option<serde_json::Value>,
    conn: Option<Arc<dyn DbConnection>>,
    dialect: Option<Arc<dyn crate::dialect::SchemaDialect>>,
}

impl LinkRecordNode {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), undo_data: None, conn: None, dialect: None }
    }
}


/// Un lien dont les deux bouts sont résolus, et son rang dans le lot.
struct ResolvedLink {
    from_uuid: String,
    to_uuid: String,
    index: usize,
}

/// Au-delà de ce nombre d'arêtes dans une relation, le lot part par COPY.
/// Le catalogue le règle ([`crate::Catalog::set_link_copy_threshold`]), et
/// `RAG3WEAVER_LINK_COPY_THRESHOLD` en est le défaut, pour mesurer.
///
/// **200, pas 2 000** (3 octobre 2026). Mesuré sur `src/` du moteur (1 643
/// fichiers, paquets de 64), dans la même série : 48 s avec 200, 92 s avec
/// 2 000 (sous une charge plus basse), et une durée par paquet presque plate
/// au lieu de croître — chaque paquet ne porte que quelques centaines
/// d'arêtes par relation, qui partaient par MERGE, dont le coût grandit avec
/// la base. La vérification d'existence du COPY reste de quelques dizaines de
/// millisecondes. À 50, rien de mieux.
const COPY_SEUIL: usize = 200;

/// Le fragment stable de l'avertissement d'un chargement en masse refusé,
/// repris par le chemin lent : le catalogue le compte
/// ([`crate::catalog::Catalog::take_bulk_load_refusals`]).
pub(crate) const REPLI_EN_MASSE: &str = "chargement en masse refusé";

/// Les fautes armées par un témoin sur le catalogue de ce drain
/// ([`crate::fautes_de_test`]) : jamais lues dans l'environnement du processus.
fn fautes_de_test(ctx: &NodeContext) -> crate::fautes_de_test::FautesDeTest {
    ctx.service::<crate::fautes_de_test::FautesDeTest>(crate::fautes_de_test::SERVICE).cloned().unwrap_or_default()
}

/// La clé du service qui porte le seuil réglé sur le catalogue
/// ([`crate::Catalog::set_link_copy_threshold`]).
pub(crate) const LINK_COPY_THRESHOLD_SERVICE: &str = "link_copy_threshold";
/// The catalogue's count of the links dropped for lack of an end (`Arc<AtomicUsize>`, `Catalog::take_dangling_links`).
pub(crate) const DANGLING_LINKS_SERVICE: &str = "dangling_links";

/// Le seuil du catalogue de ce drain, sinon `RAG3WEAVER_LINK_COPY_THRESHOLD`,
/// sinon [`COPY_SEUIL`].
fn copy_seuil(ctx: &NodeContext) -> usize {
    ctx.service::<usize>(LINK_COPY_THRESHOLD_SERVICE).copied().unwrap_or_else(|| {
        std::env::var("RAG3WEAVER_LINK_COPY_THRESHOLD")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(COPY_SEUIL)
    })
}

/// **Un fichier CSV à nous seuls.** Le processus, un compteur, et l'instant :
/// deux graphes dans le même processus — deux tests, deux fils — qui posent
/// la même table à la même milliseconde se volaient le fichier (6 septembre
/// 2026 : un lot de trois lignes en laissait une).
fn fichier_csv(prefixe: &str, table: &str) -> std::path::PathBuf {
    static COMPTEUR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = COMPTEUR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "rag3weaver-{prefixe}-{}-{n}-{table}-{}.csv",
        std::process::id(),
        crate::dataflow::checkpoint::timestamp_ms()
    ))
}

/// **The COPY files of dead processes, swept** (ticket of 11 November 2026: a process killed during a COPY
/// never removes its CSV, and the temporary folder keeps it). A file of [`fichier_csv`] names its process:
/// `rag3weaver-(lignes|liens)-<pid>-…csv`. It is removed when that process no longer runs; the file of a
/// live process, this one included, is never touched. Linux only (`/proc`); elsewhere nothing is swept.
/// Returns how many files were removed.
pub(crate) fn sweep_dead_copy_files() -> usize {
    if !cfg!(target_os = "linux") {
        return 0;
    }
    let me = std::process::id();
    let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else { return 0 };
    let mut removed = 0;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if !name.ends_with(".csv") {
            continue;
        }
        let Some(rest) = name.strip_prefix("rag3weaver-lignes-").or_else(|| name.strip_prefix("rag3weaver-liens-")) else {
            continue;
        };
        let Some(pid) = rest.split('-').next().and_then(|p| p.parse::<u32>().ok()) else { continue };
        if pid == me || std::path::Path::new(&format!("/proc/{pid}")).exists() {
            continue;
        }
        if std::fs::remove_file(entry.path()).is_ok() {
            removed += 1;
        }
    }
    removed
}

/// Une valeur Cypher dans une cellule CSV, entre guillemets doublés au besoin.
fn cellule_csv(v: &CypherValue) -> String {
    let brut = match v {
        CypherValue::Null => return String::new(),
        // La cellule vide est une chaîne vide, pas un NULL — `_embed_hash` à
        // la naissance d'un chunk en est une, et la lire NULL la ferait
        // réécrire. C'est le `null_strings` du COPY des nœuds qui le garantit.
        CypherValue::String(s) if s.is_empty() => return "\"\"".to_string(),
        CypherValue::String(s) => s.clone(),
        CypherValue::Int(i) => i.to_string(),
        CypherValue::Float(f) => f.to_string(),
        CypherValue::Bool(b) => b.to_string(),
        CypherValue::List(items) => {
            let cases: Vec<String> = items.iter().map(|x| match x {
                CypherValue::Int(i) => i.to_string(),
                CypherValue::Float(f) => f.to_string(),
                CypherValue::Bool(b) => b.to_string(),
                CypherValue::Null => String::new(),
                autre => format!("{autre:?}"),
            }).collect();
            format!("[{}]", cases.join(","))
        }
        autre => format!("{autre:?}"),
    };
    if brut.contains([',', '"', '\n', '\r']) {
        // Entre guillemets : la barre d'abord (sinon celles produites par
        // les deux suivantes seraient redoublées), puis les sauts de ligne
        // en deux caractères — c'est l'option `ESCAPED_NEWLINES` du moteur
        // (7 septembre 2026), qui garde le lecteur CSV **parallèle** là où
        // un saut de ligne physique entre guillemets le refusait.
        let echappee = brut.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r").replace('"', "\"\"");
        format!("\"{echappee}\"")
    } else {
        brut
    }
}

/// **Ajouter une cellule à une ligne CSV, sans allocation dans le cas
/// courant** — une chaîne sans rien à échapper, un nombre, un booléen. Rend
/// exactement ce que rend [`cellule_csv`] ; seuls les cas rares (listes,
/// chaînes à échapper) passent par elle. `cellule_csv` fabriquait une
/// `String` par cellule, et MENTIONS en porte sept par arête : 2,4 s de CSV
/// pour 497 899 arêtes sur le dépôt entier (rag3db-eb, 4 octobre 2026).
fn pousser_cellule(out: &mut String, v: &CypherValue) {
    use std::fmt::Write as _;
    match v {
        CypherValue::Null => {}
        CypherValue::String(s) if s.is_empty() => out.push_str("\"\""),
        CypherValue::String(s) if !s.contains([',', '"', '\n', '\r']) => out.push_str(s),
        CypherValue::Int(i) => {
            let _ = write!(out, "{i}");
        }
        CypherValue::Float(f) => {
            let _ = write!(out, "{f}");
        }
        CypherValue::Bool(b) => {
            let _ = write!(out, "{b}");
        }
        // Les vecteurs denses : une liste de scalaires n'a rien à échapper,
        // seule sa virgule de séparation la met entre guillemets.
        CypherValue::List(items)
            if items.iter().all(|x| matches!(x, CypherValue::Int(_) | CypherValue::Float(_) | CypherValue::Bool(_) | CypherValue::Null)) =>
        {
            let entre_guillemets = items.len() > 1;
            if entre_guillemets {
                out.push('"');
            }
            out.push('[');
            for (i, x) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = match x {
                    CypherValue::Int(n) => write!(out, "{n}"),
                    CypherValue::Float(f) => write!(out, "{f}"),
                    CypherValue::Bool(b) => write!(out, "{b}"),
                    _ => Ok(()),
                };
            }
            out.push(']');
            if entre_guillemets {
                out.push('"');
            }
        }
        autre => out.push_str(&cellule_csv(autre)),
    }
}

/// [`pousser_cellule`] pour une chaîne empruntée (les uuids des bouts).
fn pousser_texte(out: &mut String, texte: &str) {
    if texte.is_empty() || texte.contains([',', '"', '\n', '\r']) {
        out.push_str(&cellule_csv(&CypherValue::String(texte.to_string())));
    } else {
        out.push_str(texte);
    }
}

/// Une valeur qu'on sait écrire en CSV pour le moteur : les scalaires, et
/// les listes de nombres. Une liste de chaînes ou une carte a une syntaxe
/// qu'on n'a pas éprouvée, et un NULL se lit différemment selon le type de
/// la colonne, que l'écrivain ne connaît pas — leur groupe reste sur le MERGE.
fn csv_sait_ecrire(v: &CypherValue) -> bool {
    match v {
        CypherValue::String(_) | CypherValue::Int(_) | CypherValue::Float(_) | CypherValue::Bool(_) => true,
        CypherValue::List(items) => items.iter().all(|x| matches!(x, CypherValue::Int(_) | CypherValue::Float(_) | CypherValue::Bool(_) | CypherValue::Null)),
        _ => false,
    }
}

/// **Un COPY que le moteur a refusé rend la base à rouvrir** (5 octobre
/// 2026, décision de l'orchestration). Le refus arrive après que le COPY a
/// réservé, voire écrit, ses lignes ; quelle qu'en soit la raison (une clé
/// déjà en base, un bout absent, la mémoire), l'état du moteur peut rester
/// faux en mémoire, et un point de reprise qui suit ne finit pas (le banc :
/// COPY refusé ou annulé, même COPY validé, point de reprise). Pas de repli
/// sur MERGE dans la même session : la base est empoisonnée et se fermera
/// sans point de reprise ; la cause est dite. Les refus d'avant le moteur
/// (une valeur qui ne s'écrit pas en CSV, le fichier) gardent le repli. **À
/// retirer** quand le correctif du moteur sera prouvé sur la recette du
/// banc (ticket `2026-10-05-copy-refuse-pour-memoire-table-faussee-en-memoire`).
fn refus_du_copy(conn: &dyn crate::connection::DbConnection, table: &str, e: crate::connection::DbError) -> String {
    let message = e.to_string();
    if conn.must_reopen().is_none() {
        conn.poison(&format!(
            "{message} — le moteur a refusé le COPY de « {table} » après l'avoir commencé : son état peut être faux en \
             mémoire, la base doit être rouverte (ce qui n'était pas validé est perdu, la reprise le refait)"
        ));
    }
    conn.close_without_checkpoint();
    message
}

/// **Poser un groupe de lignes par COPY.** `Ok(None)` : pas de chemin de
/// masse ici (moteur sans COPY) — l'appelant reste sur le MERGE. Une valeur
/// qu'on ne sait pas écrire en CSV est une `Err` : un repli qui se dit. `Ok(Some(ids))` : posé ; la table
/// `uuid → identifiant` est relue seulement si `relire_les_identifiants`,
/// c'est-à-dire quand lucivy ou le handle sparse en ont besoin. Vide sinon.
fn copier_les_noeuds(
    conn: &dyn crate::connection::DbConnection,
    dialect: &dyn crate::dialect::SchemaDialect,
    table: &str,
    columns: &[&str],
    indices: &[usize],
    items: &[EntityRecord],
    relire_les_identifiants: bool,
) -> Result<Option<HashMap<String, String>>, String> {
    let chemin = fichier_csv("lignes", table);
    // Un dialecte sans chargement en masse le refuse en le nommant : le
    // groupe repasse par l'upsert, comme avant.
    let charge = rag3weaver_ir::Write::Load {
        target: rag3weaver_ir::LoadTarget::Nodes { table: table.to_string(), columns: columns.iter().map(|c| c.to_string()).collect() },
        path: chemin.to_string_lossy().to_string(),
    };
    let Ok(copie) = dialect.write(&charge) else {
        return Ok(None);
    };
    // Une valeur que le CSV ne sait pas porter : le groupe repasse par le
    // MERGE, et ça se dit (un repli compté) — c'était un repli muet, et sous
    // une transaction par paquet la table devait le savoir pour ne pas
    // reprendre le COPY avant sa validation.
    if indices.iter().any(|&i| items[i].data.values().any(|v| !csv_sait_ecrire(v))) {
        return Err("une valeur ne s'écrit pas en CSV".to_string());
    }
    let profil = std::env::var_os("RAG3WEAVER_INGEST_PROFILE").is_some();
    let t0 = std::time::Instant::now();

    {
        use std::io::Write;
        let fichier = std::fs::File::create(&chemin).map_err(|e| format!("{} : {e}", chemin.display()))?;
        let mut w = std::io::BufWriter::with_capacity(1 << 20, fichier);
        let mut ligne = String::new();
        for &i in indices {
            let rec = &items[i];
            ligne.clear();
            for (k, col) in columns.iter().enumerate() {
                if k > 0 {
                    ligne.push(',');
                }
                match rec.data.get(*col) {
                    Some(v) => pousser_cellule(&mut ligne, v),
                    None => {
                        // La colonne du vecteur dense : `[f1,f2,…]` entre
                        // guillemets, écrit depuis le `f32` sans passer par
                        // une liste de `CypherValue`.
                        if let Some(d) = rec.vectors.as_ref().and_then(|v| v.dense.as_ref()).filter(|d| d.column == *col) {
                            ligne.push_str("\"[");
                            for (j, f) in d.values.iter().enumerate() {
                                if j > 0 {
                                    ligne.push(',');
                                }
                                use std::fmt::Write as _;
                                let _ = write!(ligne, "{f}");
                            }
                            ligne.push_str("]\"");
                        }
                    }
                }
            }
            ligne.push('\n');
            w.write_all(ligne.as_bytes()).map_err(|e| e.to_string())?;
        }
        w.flush().map_err(|e| e.to_string())?;
    }

    let t_csv = t0.elapsed().as_millis();
    let t1 = std::time::Instant::now();
    let resultat = conn.execute(&copie).map_err(|e| refus_du_copy(conn, table, e));
    let _ = std::fs::remove_file(&chemin);
    let t_copy = t1.elapsed().as_millis();
    let t2 = std::time::Instant::now();
    if profil {
        eprintln!(
            "[copy-profile] {table} : {} lignes, csv {t_csv} ms, COPY {t_copy} ms{}",
            indices.len(),
            resultat.as_ref().err().map(|e| format!(" — refusé : {e}")).unwrap_or_default()
        );
    }
    resultat?;

    let mut ids = HashMap::new();
    if relire_les_identifiants {
        let uuids: Vec<&str> = indices.iter().filter_map(|&i| items[i].data.get("_uuid").and_then(|v| v.as_str())).collect();
        for tranche in uuids.chunks(5_000) {
            let param = CypherValue::List(tranche.iter().map(|u| CypherValue::String(u.to_string())).collect());
            let lu = conn
                .execute_with_params(&dialect.select_node_ids(table), &[QueryParam { name: "uuids".into(), value: param }])
                .map_err(|e| e.to_string())?;
            ids.extend(identifiants_par_uuid(&lu.rows, true));
        }
        if profil {
            eprintln!("[copy-profile] {table} : identifiants relus en {} ms", t2.elapsed().as_millis());
        }
    }
    Ok(Some(ids))
}

/// La clé, dans le contexte d'annulation de `LinkRecordNode`, des déliaisons
/// faites (à reposer). Aucune relation ne peut porter ce nom.
const UNDO_RETIRES: &str = "__retires";
/// Under this name in an undo context, the key of each keyed relation the node wrote (`{relation: [key…]}`): the undo
/// has no configuration, and a keyed link is undone, or put back, by its pair and its key values.
const UNDO_KEYS: &str = "__keys";

/// The key of a relation (`RelationDef::key`), empty when it has none or is not declared.
fn relation_key(ctx: &NodeContext, rel_name: &str) -> Vec<String> {
    ctx.service::<crate::config::CatalogConfig>("config").and_then(|c| c.relations.get(rel_name)).map(|d| d.key.clone()).unwrap_or_default()
}

/// **The identity of a link beyond its pair**, as one comparable text: the values of the key's properties, in the
/// key's order (empty without key). A value written by the drain and the same value read back from the base give the
/// same text.
fn key_text<'v>(key: &[String], value: impl Fn(&str) -> Option<&'v CypherValue>) -> String {
    key.iter().map(|k| format!("{:?}", value(k).unwrap_or(&CypherValue::Null))).collect::<Vec<_>>().join("\u{1f}")
}

/// The key's values of a link, by name, for an undo context.
fn key_values(key: &[String], props: &BTreeMap<String, CypherValue>) -> BTreeMap<String, CypherValue> {
    key.iter().map(|k| (k.clone(), props.get(k).cloned().unwrap_or(CypherValue::Null))).collect()
}

/// Les paires `(from, to)` posées pour ces départs, avec leurs propriétés
/// `props` non nulles — ce que relit une déliaison avant de délier. Une
/// relation sans bouts déclarés n'est pas lue.
fn paires_et_proprietes(
    conn: &dyn crate::connection::DbConnection,
    dialect: &dyn crate::dialect::SchemaDialect,
    rel_name: &str,
    ends: Option<&(String, String)>,
    froms: &[&str],
    props: &[String],
) -> Result<Vec<((String, String), BTreeMap<String, CypherValue>)>, String> {
    let mut paires = Vec::new();
    let Some((de, vers)) = ends else { return Ok(paires) };
    let noms: Vec<&str> = props.iter().map(String::as_str).collect();
    let requete = dialect.existing_links_with(rel_name, (de, vers), &noms);
    for tranche in froms.chunks(5_000) {
        let param = CypherValue::List(tranche.iter().map(|f| CypherValue::String(f.to_string())).collect());
        let lu = conn
            .execute_with_params(&requete, &[QueryParam { name: "froms".into(), value: param }])
            .map_err(|e| e.to_string())?;
        for row in &lu.rows {
            let (Some(a), Some(b)) = (row.first().and_then(|v| v.as_str()), row.get(1).and_then(|v| v.as_str())) else {
                continue;
            };
            let valeurs: BTreeMap<String, CypherValue> = props
                .iter()
                .zip(row.iter().skip(2))
                .filter(|(_, v)| !matches!(v, CypherValue::Null))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            paires.push(((a.to_string(), b.to_string()), valeurs));
        }
    }
    Ok(paires)
}

/// Les paires `(from, to)` posées pour ces départs — ce qu'un lien relit avant
/// et après sa tranche pour savoir ce qu'il a créé. Une relation sans bouts
/// déclarés (un lien de morceau) n'est pas lue.
fn paires_posees(
    conn: &dyn crate::connection::DbConnection,
    dialect: &dyn crate::dialect::SchemaDialect,
    rel_name: &str,
    ends: Option<&(String, String)>,
    froms: &[&str],
    key: &[String],
) -> Result<HashSet<(String, String, String)>, String> {
    let mut paires = HashSet::new();
    let Some((de, vers)) = ends else { return Ok(paires) };
    let cles: Vec<&str> = key.iter().map(String::as_str).collect();
    let requete = if key.is_empty() { dialect.existing_links(rel_name, (de, vers)) } else { dialect.existing_links_with(rel_name, (de, vers), &cles) };
    for tranche in froms.chunks(5_000) {
        let param = CypherValue::List(tranche.iter().map(|f| CypherValue::String(f.to_string())).collect());
        let lu = conn
            .execute_with_params(&requete, &[QueryParam { name: "froms".into(), value: param }])
            .map_err(|e| e.to_string())?;
        for row in &lu.rows {
            if let (Some(a), Some(b)) = (row.first().and_then(|v| v.as_str()), row.get(1).and_then(|v| v.as_str())) {
                let texte = key_text(key, |k| key.iter().position(|x| x == k).and_then(|i| row.get(2 + i)));
                paires.insert((a.to_string(), b.to_string(), texte));
            }
        }
    }
    Ok(paires)
}

/// **Say the links dropped for lack of an end** (21 November 2026, c7): they were dropped without a word — a
/// rewrite of 419 files lost 26 544 `MENTIONS` while its report said `failed: 0`. The count goes to the catalogue
/// (`Catalog::take_dangling_links`) and the drain's warnings say it, with one example.
fn say_the_dangling_links(ctx: &mut NodeContext, rel_name: &str, n: usize, detail: &str, example: Option<(&str, &str)>) {
    if n == 0 {
        return;
    }
    if let Some(c) = ctx.service::<Arc<std::sync::atomic::AtomicUsize>>(DANGLING_LINKS_SERVICE) {
        c.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
    }
    let exemple = example.map(|(de, vers)| format!(" — exemple : {de} → {vers}")).unwrap_or_default();
    ctx.warn(&format!("lien « {rel_name} » : {n} lien(s) sans bout écarté(s){detail}{exemple}"));
}

/// **Poser un lot d'arêtes par COPY.** Rend `Ok(Some(écrites))` si le lot est
/// posé — les indices des paires réellement écrites, sans les doublons, les
/// paires déjà là ni celles dont un bout manque —, `Ok(None)` si le moteur n'a
/// pas de chemin de masse.
#[allow(clippy::too_many_arguments)]
fn copier_les_liens(
    ctx: &mut NodeContext,
    conn: &dyn crate::connection::DbConnection,
    dialect: &dyn crate::dialect::SchemaDialect,
    rel_name: &str,
    ends: (&str, &str),
    prop_keys: &[String],
    indices: &[usize],
    resolved: &[ResolvedLink],
    items: &[RelationRecord],
    presents_connus: &mut HashMap<String, HashSet<String>>,
    key: &[String],
) -> Result<Option<(Vec<usize>, Vec<usize>)>, String> {
    // **Les colonnes du COPY** : celles que le groupe fournit, puis les autres
    // propriétés déclarées de la relation, au mot NULL convenu. Sans liste, le
    // moteur attend toutes les colonnes de la table (« expected 12 values per
    // row, but got 2 », puis la base à rouvrir : `copie_liens_tests`,
    // 19 octobre 2026) ; nommer chaque colonne garde le COPY pour tous les
    // groupes, et laisse à NULL ce que le groupe ne porte pas, comme MERGE.
    // Le moteur lit le mot NULL dans toute colonne depuis dcbaef7b1 (plancher
    // de la lib) ; avant, une colonne entière le refusait, et un filet ne
    // nommait qu'une colonne texte (19 octobre 2026, retiré le 25).
    let mut colonnes: Vec<String> = prop_keys.to_vec();
    if let Some(declarees) = ctx
        .service::<crate::config::CatalogConfig>("config")
        .and_then(|c| c.relations.get(rel_name))
        .and_then(|d| d.properties.as_ref())
    {
        let mut autres: Vec<&String> = declarees.keys().filter(|k| !prop_keys.contains(k)).collect();
        autres.sort();
        colonnes.extend(autres.into_iter().cloned());
    }
    let chemin = fichier_csv("liens", rel_name);
    let charge = rag3weaver_ir::Write::Load {
        target: rag3weaver_ir::LoadTarget::Links {
            relation: rel_name.to_string(),
            ends: (ends.0.to_string(), ends.1.to_string()),
            props: colonnes.clone(),
        },
        path: chemin.to_string_lossy().to_string(),
    };
    let Ok(copie) = dialect.write(&charge) else {
        return Ok(None);
    };
    let profil = std::env::var_os("RAG3WEAVER_INGEST_PROFILE").is_some();
    let t0 = std::time::Instant::now();
    // Les paires déjà posées, seulement si la table a quelque chose.
    // Par départ, les arrivées déjà posées : une recherche par `&str`, sans
    // les deux `String` qu'un couple demandait à chaque ligne. **Sous une clé**, l'arrivée porte aussi le texte de
    // la clé (`key_text`) : un lien est sa paire et ses valeurs de clé.
    let identite = |to: &str, texte: &str| -> String { if key.is_empty() { to.to_string() } else { format!("{to}\u{1e}{texte}") } };
    let cles: Vec<&str> = key.iter().map(String::as_str).collect();
    let mut deja: HashMap<String, HashSet<String>> = HashMap::new();
    let compte = conn.execute(&dialect.count_links(rel_name)).map_err(|e| e.to_string())?;
    let vide = matches!(compte.rows.first().and_then(|r| r.first()), Some(CypherValue::Int(0)));
    if !vide {
        let mut froms: Vec<String> = indices.iter().map(|&ri| resolved[ri].from_uuid.clone()).collect();
        froms.sort_unstable();
        froms.dedup();
        for tranche in froms.chunks(5_000) {
            let param = CypherValue::List(tranche.iter().map(|f| CypherValue::String(f.clone())).collect());
            let requete = if key.is_empty() { dialect.existing_links(rel_name, ends) } else { dialect.existing_links_with(rel_name, ends, &cles) };
            let lu = conn
                .execute_with_params(&requete, &[QueryParam { name: "froms".into(), value: param }])
                .map_err(|e| e.to_string())?;
            for row in &lu.rows {
                if let (Some(a), Some(b)) = (row.first().and_then(|v| v.as_str()), row.get(1).and_then(|v| v.as_str())) {
                    let texte = key_text(key, |k| key.iter().position(|x| x == k).and_then(|i| row.get(2 + i)));
                    deja.entry(a.to_string()).or_default().insert(identite(b, &texte));
                }
            }
        }
    }
    // **Les bouts qui existent.** COPY refuse tout le fichier dès qu'une
    // clé manque (« Unable to find primary key value ») là où MERGE sautait
    // la paire en silence : un PARENT_OF vers une fermeture repliée, un
    // MENTIONS vers un symbole absent. On vérifie les uuids par table, en
    // une requête par tranche, et on n'écrit que les paires dont les deux
    // bouts sont là ; les autres sont comptées, pas perdues en silence.
    // **Chaque uuid n'est vérifié qu'une fois par drain** : six relations
    // sur les mêmes scopes demandaient six fois la même liste.
    // **Un bout prouvé ne se demande pas** : posé par cette synchronisation
    // (`ProvenPresent`), il est là. Les autres se vérifient comme avant, et
    // une paire dont un bout manque se compte toujours.
    let prouves = ctx.service::<ProvenPresent>(PROVEN_PRESENT).cloned();
    let mut bouts_prouves = 0usize;
    let mut verifier = |table: &str, uuids: &mut Vec<&str>| -> Result<(), String> {
        let connus = presents_connus.entry(table.to_string()).or_default();
        uuids.retain(|u| !connus.contains(*u));
        if let Some(p) = &prouves {
            let g = p.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(set) = g.get(table) {
                uuids.retain(|u| {
                    if set.contains(*u) {
                        connus.insert(u.to_string());
                        bouts_prouves += 1;
                        false
                    } else {
                        true
                    }
                });
            }
        }
        for tranche in uuids.chunks(5_000) {
            let param = CypherValue::List(tranche.iter().map(|u| CypherValue::String(u.to_string())).collect());
            let lu = conn
                .execute_with_params(&dialect.select_by_uuids(table, &["_uuid"]), &[QueryParam { name: "uuids".into(), value: param }])
                .map_err(|e| e.to_string())?;
            for row in &lu.rows {
                if let Some(u) = row.first().and_then(|v| v.as_str()) {
                    connus.insert(u.to_string());
                }
            }
        }
        Ok(())
    };
    let mut froms_tous: Vec<&str> = indices.iter().map(|&ri| resolved[ri].from_uuid.as_str()).collect();
    froms_tous.sort_unstable();
    froms_tous.dedup();
    let mut tos_tous: Vec<&str> = indices.iter().map(|&ri| resolved[ri].to_uuid.as_str()).collect();
    tos_tous.sort_unstable();
    tos_tous.dedup();
    verifier(ends.0, &mut froms_tous)?;
    verifier(ends.1, &mut tos_tous)?;
    let vide_connus = HashSet::new();
    let froms_presents = presents_connus.get(ends.0).unwrap_or(&vide_connus);
    let tos_presents = presents_connus.get(ends.1).unwrap_or(&vide_connus);
    let t_existence = t0.elapsed();
    let t_csv0 = std::time::Instant::now();
    let mut absents = 0usize;
    let (mut sans_depart, mut sans_arrivee) = (0usize, 0usize);
    let mut exemple_sans_bout: Option<(String, String)> = None;

    // **La sémantique du chemin par lots** (ticket
    // `2026-10-18-les-relations-d-un-index-dependent-du-chemin-d-ecriture`) :
    // il pose chaque paire par `MERGE … SET`, si bien qu'une paire déjà en base
    // reçoit les propriétés du lot, et qu'une paire en double dans le lot garde
    // celles de sa **dernière** occurrence. Le COPY gardait la première, et
    // sautait la paire déjà là : une mention `CONSUMES` puis `INHERITS_FROM`
    // (la clause d'héritage, poussée après la référence) restait `CONSUMES`, et
    // la résolution posait `CONSUMES` au lieu de l'héritage. Une paire déjà là
    // avec des propriétés à écrire va donc au chemin par lots ; et le
    // dédoublonnage parcourt le groupe à rebours.
    // **Seules ces paires-là** (18 novembre 2026, ticket
    // `2026-11-18-la-pose-des-liens-de-la-resolution-repasse-par-merge`) : une seule paire déjà en
    // base renvoyait tout le groupe au MERGE, 64 979 paires et 4,4 s sur rag3weaver/src. Les paires
    // neuves partent par COPY ; celles qui sont déjà en base, toutes leurs occurrences, sont rendues
    // à l'appelant pour le chemin par lots, qui leur donne la valeur de leur dernière occurrence.
    let identite_de = |ri: usize| -> String {
        let rl = &resolved[ri];
        let props = &items[rl.index].properties;
        identite(&rl.to_uuid, &key_text(key, |k| props.get(k)))
    };
    let a_merger: Vec<usize> = if prop_keys.is_empty() {
        Vec::new()
    } else {
        indices.iter().copied().filter(|&ri| deja.get(resolved[ri].from_uuid.as_str()).is_some_and(|tos| tos.contains(&identite_de(ri)))).collect()
    };
    let mut vues: HashSet<(&str, String)> = HashSet::with_capacity(indices.len());
    let mut ecrites = 0usize;
    let mut ecrites_indices: Vec<usize> = Vec::new();
    {
        use std::io::Write;
        let f = std::fs::File::create(&chemin).map_err(|e| format!("{} : {e}", chemin.display()))?;
        let mut w = std::io::BufWriter::with_capacity(1 << 20, f);
        let mut ligne = String::with_capacity(256);
        // À rebours : la dernière occurrence d'une paire gagne, comme sous MERGE … SET.
        for &ri in indices.iter().rev() {
            let rl = &resolved[ri];
            let paire = (rl.from_uuid.as_str(), rl.to_uuid.as_str());
            if !froms_presents.contains(paire.0) || !tos_presents.contains(paire.1) {
                absents += 1;
                if !froms_presents.contains(paire.0) {
                    sans_depart += 1;
                }
                if !tos_presents.contains(paire.1) {
                    sans_arrivee += 1;
                }
                if exemple_sans_bout.is_none() {
                    exemple_sans_bout = Some((paire.0.to_string(), paire.1.to_string()));
                }
                continue;
            }
            let arrivee = identite_de(ri);
            if deja.get(paire.0).is_some_and(|tos| tos.contains(&arrivee)) || !vues.insert((paire.0, arrivee)) {
                continue;
            }
            let rel = &items[rl.index];
            ligne.clear();
            pousser_texte(&mut ligne, &rl.from_uuid);
            ligne.push(',');
            pousser_texte(&mut ligne, &rl.to_uuid);
            for key in &colonnes {
                ligne.push(',');
                // Une colonne que la paire ne porte pas est NULL : le mot
                // convenu du COPY, jamais la cellule vide (une chaîne vide).
                match rel.properties.get(key) {
                    Some(v) if !matches!(v, CypherValue::Null) => pousser_cellule(&mut ligne, v),
                    _ => ligne.push_str(crate::dialect::csv_null()),
                }
            }
            ligne.push('\n');
            w.write_all(ligne.as_bytes()).map_err(|e| e.to_string())?;
            ecrites += 1;
            ecrites_indices.push(ri);
        }
        w.flush().map_err(|e| e.to_string())?;
    }
    let t_csv = t_csv0.elapsed();
    let t1 = std::time::Instant::now();
    let resultat = if ecrites > 0 { conn.execute(&copie).map(|_| ()).map_err(|e| refus_du_copy(conn, rel_name, e)) } else { Ok(()) };
    let _ = std::fs::remove_file(&chemin);
    if profil {
        eprintln!(
            "[link-profile] {rel_name} : {} arêtes, {} déjà là ou en double, {} déjà là à mettre à jour par lots, {absents} sans bout, {bouts_prouves} bouts prouvés, existence {} ms, csv {} ms, COPY {} ms{}",
            ecrites,
            indices.len() - ecrites - absents - a_merger.len(),
            a_merger.len(),
            t_existence.as_millis(),
            t_csv.as_millis(),
            t1.elapsed().as_millis(),
            resultat.as_ref().err().map(|e| format!(" — refusé : {e}")).unwrap_or_default()
        );
    }
    resultat?;
    ctx.metric("copied", ecrites as f64);
    ctx.metric("already_linked", (indices.len() - ecrites - absents - a_merger.len()) as f64);
    ctx.metric("to_update_by_batch", a_merger.len() as f64);
    ctx.metric("dangling", absents as f64);
    say_the_dangling_links(
        ctx,
        rel_name,
        absents,
        &format!(" ({sans_depart} sans départ dans {}, {sans_arrivee} sans arrivée dans {})", ends.0, ends.1),
        exemple_sans_bout.as_ref().map(|(a, b)| (a.as_str(), b.as_str())),
    );
    ctx.metric("proven_ends", bouts_prouves as f64);
    Ok(Some((ecrites_indices, a_merger)))
}

impl Node for LinkRecordNode {
    fn name(&self) -> &str {
        &self.name
    }
    fn node_type(&self) -> &'static str {
        "LinkRecordNode"
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::LinkRecordNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::LinkRecordNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let mut items: Vec<RelationRecord> = ctx.take_input("relations")
            .and_then(|pv| pv.take::<BatchPayload>())
            .and_then(|bp| bp.take::<RelationRecord>())
            .ok_or("LinkRecordNode: missing 'relations' input")?;

        let conn = ctx.service::<Arc<dyn DbConnection>>("conn").cloned()
            .ok_or("LinkRecordNode: 'conn' service not registered")?;

        // Resolve all refs first (should be instant — InsertRecordNode already completed)
        let t_resolution = std::time::Instant::now();
        let mut resolved: Vec<ResolvedLink> = Vec::with_capacity(items.len());
        for (i, rel) in items.iter_mut().enumerate() {
            // Un bout qui ne se résout pas — l'insertion de sa ligne a échoué —
            // ne fait plus tomber tous les liens du lot : celui-ci se compte,
            // son ref est résolu en échec, les autres partent.
            let bouts = rel
                .from
                .resolve()
                .map_err(|e| format!("bout source : {e}"))
                .and_then(|de| {
                    rel.to
                        .resolve()
                        .map(|vers| (de, vers))
                        .map_err(|e| format!("bout cible : {e}"))
                });
            match bouts {
                Ok((from_uuid, to_uuid)) => resolved.push(ResolvedLink { from_uuid, to_uuid, index: i }),
                Err(cause) => {
                    let nom = rel.rel_name.clone();
                    if let Some(r) = rel.take_resolver() {
                        r.fail(format!("lien « {nom} » : {cause}"));
                    }
                    consigner_l_echec(ctx, "LinkRecordNode", &nom, 1, Disponibilites::TOUT, cause);
                }
            }
        }

        // Group by (rel_name, sorted property keys) for UNWIND batching.
        // **Seules les propriétés non nulles comptent.** Un NULL dans la liste
        // de paramètres n'a pas de type : le moteur le lit en STRING, et quand
        // il ouvre la liste, toute la colonne prend ce type et une colonne
        // typée la refuse. Le 4 octobre 2026, deux rendez-vous `HAS_PARENT`
        // sans ligne, en tête d'un lot de `MENTIONS` dont les autres en
        // avaient une, faisaient tomber les cinq
        // (`STRUCT_EXTRACT(item,line) has data type STRING but expected
        // INT64`) : une définition hors de sa classe ne se reliait jamais. Un
        // lien neuf garde NULL sur la colonne omise.
        // **By relation, then by properties** (21 November 2026, c7): the groups were walked in the order of a
        // HashMap, whose seed changes with every map. A pair that comes in two groups took the value of the group
        // written last, which changed from one drain to the next: two rewrites of the same files did not write the
        // same links (`e2e_drain_order`).
        let mut groups: BTreeMap<(String, Vec<String>), Vec<usize>> = BTreeMap::new();
        // Les déliaisons, à part : elles passent après les liens du lot.
        let mut a_retirer: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (ri, rl) in resolved.iter().enumerate() {
            let rel = &items[rl.index];
            if rel.retirer {
                a_retirer.entry(rel.rel_name.clone()).or_default().push(ri);
                continue;
            }
            let mut prop_keys: Vec<String> =
                rel.properties.iter().filter(|(_, v)| !matches!(v, CypherValue::Null)).map(|(k, _)| k.clone()).collect();
            // A keyed relation's key is always written, NULL included: it is the link's identity.
            for k in relation_key(ctx, &rel.rel_name) {
                if !prop_keys.contains(&k) {
                    prop_keys.push(k);
                }
            }
            prop_keys.sort();
            groups
                .entry((rel.rel_name.clone(), prop_keys))
                .or_default()
                .push(ri);
        }

        ctx.metric("items", items.len() as f64);
        ctx.metric("groups", groups.len() as f64);
        ctx.metric("resolve_ms", t_resolution.elapsed().as_millis() as f64);
        ctx.info(&format!("group_summary: {}", groups.iter()
            .map(|((name, _), idxs)| format!("{}×{}", name, idxs.len()))
            .collect::<Vec<_>>().join(", ")));
        // Les uuids dont l'existence est acquise, par table, pour tout ce drain.
        let mut presents_connus: HashMap<String, HashSet<String>> = HashMap::new();

        // **Le point d'injection de faute des témoins** (11 octobre 2026) : faire
        // échouer le n-ième groupe d'une relation donnée, comme si le moteur
        // avait refusé son instruction. Armée par le témoin sur son catalogue
        // (`Catalog::injecter_faute_de_lien`). Sert à éprouver qu'un lot de
        // liens en plusieurs instructions est atomique.
        let faute = fautes_de_test(ctx).lien;
        let ecritures = ctx.service::<crate::ecritures::Ecritures>(crate::ecritures::SERVICE).cloned();
        let mut rang_dans_la_relation: HashMap<&str, usize> = HashMap::new();
        // Les paires créées par ce nœud, pour les relations déclarées (les
        // seules dont il sait ce qu'il a créé), et ces relations.
        let mut crees: HashMap<String, Vec<(String, String, BTreeMap<String, CypherValue>)>> = HashMap::new();
        // The key of each relation of this drain (empty: a link is its pair).
        let mut cles_des_relations: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let exactes: HashSet<String> = {
            let config = ctx.service::<crate::config::CatalogConfig>("config");
            groups
                .keys()
                .map(|(r, _)| r.clone())
                .chain(a_retirer.keys().cloned())
                .filter(|r| config.is_some_and(|c| c.relations.contains_key(r.as_str())))
                .collect()
        };
        for ((rel_name, prop_keys), indices) in &groups {
            let rang = {
                let r = rang_dans_la_relation.entry(rel_name.as_str()).or_insert(0);
                *r += 1;
                *r
            };
            if faute.as_ref().is_some_and(|(r, n)| r == rel_name && *n == rang) {
                let cause = format!("faute injectée par le témoin (groupe {rang} de « {rel_name} »)");
                for &ri in indices {
                    if let Some(r) = items[resolved[ri].index].take_resolver() {
                        r.fail(format!("lien « {rel_name} » : {cause}"));
                    }
                }
                consigner_l_echec(ctx, "LinkRecordNode", rel_name, indices.len(), Disponibilites::TOUT, cause);
                continue;
            }
            // Build batch link via dialect (idempotent — skip if relation already exists)
            let dialect = ctx.service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect")
                .cloned()
                .ok_or("LinkRecordNode: 'dialect' service not registered")?;
            let prop_refs: Vec<&str> = prop_keys.iter().map(|s| s.as_str()).collect();
            // Les bouts déclarés de la relation, pour un MATCH étiqueté — et
            // ceux d'un lien de chunk, que le nom porte : `X_CHUNKED_FROM`
            // va de `X_Chunk` à `X`.
            let ends = ctx
                .service::<crate::config::CatalogConfig>("config")
                .and_then(|c| c.relations.get(rel_name.as_str()).map(|d| (d.from.clone(), d.to.clone())))
                .or_else(|| {
                    rel_name
                        .strip_suffix("_CHUNKED_FROM")
                        .map(|entity| (format!("{entity}_Chunk"), entity.to_string()))
                });
            let key = relation_key(ctx, rel_name);
            if !key.is_empty() {
                cles_des_relations.insert(rel_name.clone(), key.clone());
            }
            let cypher = dialect
                .write(&rag3weaver_ir::Write::Link {
                    relation: rel_name.to_string(),
                    ends: ends.clone(),
                    props: prop_refs.iter().map(|p| p.to_string()).collect(),
                    key: key.clone(),
                })
                .map_err(|e| e.to_string())?;
            // **Le journal ne note que les liens neufs** (« le catalogue dit
            // tout », réserve de c7 du 19 octobre) : une paire reposée, ou dont
            // un bout manque, n'est pas un lien posé. Seules les relations
            // déclarées s'annoncent ; les liens des morceaux ne coûtent rien.
            // Ce que le nœud sait exactement d'une relation déclarée sert aussi
            // à son annulation : elle ne défait que ce qu'il a créé (ticket
            // « l'annulation d'un lot de liens retire aussi les paires qui
            // existaient », 19 octobre 2026).
            let journalisee = ctx
                .service::<crate::config::CatalogConfig>("config")
                .is_some_and(|c| c.relations.contains_key(rel_name.as_str()));

            // **En masse, par COPY**, quand le lot est gros, que la relation
            // a ses deux étiquettes et que le moteur sait le faire : 200 000
            // arêtes en 47 ms au lieu de 158 s (6 septembre 2026). La
            // sémantique de MERGE est gardée : dédoublonnage dans le lot, et
            // les paires déjà posées écartées quand la table n'est pas vide.
            // L'état d'une référence doit aussi être mis à jour sur les paires
            // existantes ; le COPY écarte ces paires, le MERGE les met à jour.
            // Les paires que le COPY rend au chemin par lots (déjà en base, des propriétés à écrire).
            let mut reste_par_lots: Option<Vec<usize>> = None;
            let reference_state = prop_keys.iter().any(|p| p == crate::config::DerivedConfig::RENDER_HASH);
            if indices.len() >= copy_seuil(ctx) && !reference_state {
                if let Some((from, to)) = ends.as_ref() {
                    match copier_les_liens(ctx, conn.as_ref(), dialect.as_ref(), rel_name, (from, to), prop_keys, indices, &resolved, &items, &mut presents_connus, &key) {
                        Ok(Some((ecrites_ici, a_merger))) => {
                            // Le journal ne note que les paires écrites : une
                            // paire reposée n'est pas un lien neuf.
                            if journalisee {
                                for &ri in &ecrites_ici {
                                    let (de, vers) = (&resolved[ri].from_uuid, &resolved[ri].to_uuid);
                                    if let Some(e) = &ecritures {
                                        e.noter_liee(rel_name, de, vers);
                                    }
                                    let valeurs = key_values(&key, &items[resolved[ri].index].properties);
                                    crees.entry(rel_name.clone()).or_default().push((de.clone(), vers.clone(), valeurs));
                                }
                            }
                            // Les paires rendues au chemin par lots s'y résolvent.
                            let par_lots: HashSet<usize> = a_merger.iter().copied().collect();
                            for &ri in indices {
                                if par_lots.contains(&ri) {
                                    continue;
                                }
                                let rl = &resolved[ri];
                                if let Some(resolver) = items[rl.index].take_resolver() {
                                    resolver.resolve(rl.from_uuid.clone(), rl.to_uuid.clone());
                                }
                            }
                            if a_merger.is_empty() {
                                continue;
                            }
                            reste_par_lots = Some(a_merger);
                        }
                        Ok(None) => {}
                        Err(cause) if conn.must_reopen().is_some() => {
                            return Err(format!("lien « {rel_name} » : {cause}"));
                        }
                        Err(cause) => {
                            ctx.warn(&format!("lien « {rel_name} » : {REPLI_EN_MASSE} ({cause}), retour au chemin par lots"));
                        }
                    }
                }
            }

            let indices: &Vec<usize> = reste_par_lots.as_ref().unwrap_or(indices);
            // **Par tranches.** Un seul UNWIND de 225 000 éléments prenait
            // 97 s là où 30 000 en prenaient 1,2 s : superlinéaire au-delà de
            // quelques dizaines de milliers (6 septembre 2026, cœur C++ de
            // rag3db). Cinq mille par requête.
            // **Une paire répétée part telle quelle** (21 novembre 2026). Du 4 octobre au 21 novembre, seule sa dernière
            // occurrence partait : le moteur perdait le `SET` de la seconde occurrence d'une paire répétée dans un même
            // `MERGE` quand une autre relation était créée entre les deux (recette du banc, `[a→b x1, a→c w5, a→b y2]`
            // laissait `a→b` à `x1`). Le défaut est corrigé dans le moteur depuis f19977332a (témoin
            // `UpstreamFixes.MergeOfARelationRepeatedInTheBatchKeepsTheLastSet`), et le témoin de ce chemin
            // (`e2e_copy_liens::une_paire_repetee_dans_un_lot_garde_la_derniere_valeur`) passe sans le filtre. Le
            // filtre aurait écarté les liens multiples d'une relation à clé : deux sites d'un même couple.
            // Sous MERGE, le moteur ne dit pas ce qu'il a créé : les paires de
            // la tranche se lisent avant et après, par leurs départs (une
            // recherche par clé), la différence est ce qui est neuf. Pas de
            // compte de la relation pour sauter la lecture d'avant : il la
            // parcourait toute, à chaque groupe.
            for tranche in indices.chunks(5_000) {
            let froms_de_la_tranche: Vec<&str> = if journalisee {
                let mut f: Vec<&str> = tranche.iter().map(|&ri| resolved[ri].from_uuid.as_str()).collect();
                f.sort_unstable();
                f.dedup();
                f
            } else {
                Vec::new()
            };
            let avant = if journalisee {
                paires_posees(conn.as_ref(), dialect.as_ref(), rel_name, ends.as_ref(), &froms_de_la_tranche, &key)?
            } else {
                HashSet::new()
            };
            let items_param = CypherValue::List(
                tranche
                    .iter()
                    .map(|&ri| {
                        let rl = &resolved[ri];
                        let rel = &items[rl.index];
                        let mut map = BTreeMap::new();
                        map.insert(
                            "from_uuid".to_string(),
                            CypherValue::String(rl.from_uuid.clone()),
                        );
                        map.insert(
                            "to_uuid".to_string(),
                            CypherValue::String(rl.to_uuid.clone()),
                        );
                        for key in prop_keys {
                            map.insert(
                                key.clone(),
                                rel.properties.get(key).cloned().unwrap_or(CypherValue::Null),
                            );
                        }
                        CypherValue::Map(map)
                    })
                    .collect(),
            );

            if let Err(e) = conn.execute_with_params(
                &cypher,
                &[QueryParam { name: "items".to_string(), value: items_param }],
            ) {
                let cause = e.to_string();
                for &ri in tranche {
                    if let Some(r) = items[resolved[ri].index].take_resolver() {
                        r.fail(format!("lien « {rel_name} » : {cause}"));
                    }
                }
                consigner_l_echec(ctx, "LinkRecordNode", rel_name, tranche.len(), Disponibilites::TOUT, cause);
                continue;
            }

            if journalisee {
                let apres = paires_posees(conn.as_ref(), dialect.as_ref(), rel_name, ends.as_ref(), &froms_de_la_tranche, &key)?;
                // Each link of the batch by its identity (pair and key text), with its key's values for the undo.
                let de_la_tranche: HashMap<(&str, &str, String), BTreeMap<String, CypherValue>> = tranche
                    .iter()
                    .map(|&ri| {
                        let props = &items[resolved[ri].index].properties;
                        ((resolved[ri].from_uuid.as_str(), resolved[ri].to_uuid.as_str(), key_text(&key, |k| props.get(k))), key_values(&key, props))
                    })
                    .collect();
                // A link of the batch that is not there after the MERGE found no end (its MATCH was empty).
                let mut sans_bout = 0usize;
                let mut exemple: Option<(&str, &str)> = None;
                for (de, vers, texte) in de_la_tranche.keys() {
                    if !apres.contains(&(de.to_string(), vers.to_string(), texte.clone())) {
                        sans_bout += 1;
                        exemple.get_or_insert((de, vers));
                    }
                }
                say_the_dangling_links(ctx, rel_name, sans_bout, "", exemple);
                for (de, vers, texte) in apres.difference(&avant) {
                    if let Some(valeurs) = de_la_tranche.get(&(de.as_str(), vers.as_str(), texte.clone())) {
                        if let Some(e) = &ecritures {
                            e.noter_liee(rel_name, de, vers);
                        }
                        crees.entry(rel_name.clone()).or_default().push((de.clone(), vers.clone(), valeurs.clone()));
                    }
                }
            }

            // Resolve relation refs
            for &ri in tranche {
                let rl = &resolved[ri];
                let rel = &mut items[rl.index];
                if let Some(resolver) = rel.take_resolver() {
                    resolver.resolve(rl.from_uuid.clone(), rl.to_uuid.clone());
                }
            }
            }
        }

        // **Les déliaisons** ([`crate::Catalog::unlink`]), après les liens : une
        // paire n'est retirée — et annoncée — que si elle existait.
        let mut retirees_par_relation: HashMap<String, Vec<serde_json::Value>> = HashMap::new();
        for (rel_name, indices) in &a_retirer {
            let dialect = ctx.service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect")
                .cloned()
                .ok_or("LinkRecordNode: 'dialect' service not registered")?;
            let ends = ctx
                .service::<crate::config::CatalogConfig>("config")
                .and_then(|c| c.relations.get(rel_name.as_str()).map(|d| (d.from.clone(), d.to.clone())));
            let demandees: HashSet<(&str, &str)> =
                indices.iter().map(|&ri| (resolved[ri].from_uuid.as_str(), resolved[ri].to_uuid.as_str())).collect();
            let mut froms: Vec<&str> = demandees.iter().map(|p| p.0).collect();
            froms.sort_unstable();
            froms.dedup();
            // Les propriétés déclarées, lues avec les paires : l'annulation
            // repose une paire telle qu'elle était (un `CONSUMES` garde sa
            // `resolution`).
            let proprietes: Vec<String> = {
                let mut p: Vec<String> = ctx
                    .service::<crate::config::CatalogConfig>("config")
                    .and_then(|c| c.relations.get(rel_name.as_str()))
                    .and_then(|d| d.properties.as_ref())
                    .map(|p| p.keys().cloned().collect())
                    .unwrap_or_default();
                p.sort();
                p
            };
            let lu = paires_et_proprietes(conn.as_ref(), dialect.as_ref(), rel_name, ends.as_ref(), &froms, &proprietes)
                .and_then(|posees| {
                    let existaient: Vec<((String, String), BTreeMap<String, CypherValue>)> = posees
                        .into_iter()
                        .filter(|((de, vers), _)| demandees.contains(&(de.as_str(), vers.as_str())))
                        .collect();
                    if existaient.is_empty() {
                        return Ok(existaient);
                    }
                    let items_param = CypherValue::List(
                        existaient
                            .iter()
                            .map(|((de, vers), _)| {
                                let mut m = BTreeMap::new();
                                m.insert("from".into(), CypherValue::String(de.clone()));
                                m.insert("to".into(), CypherValue::String(vers.clone()));
                                CypherValue::Map(m)
                            })
                            .collect(),
                    );
                    // Un lien délié par le catalogue l'est par sa paire : sous une clé, toutes les arêtes de la paire.
                    let cypher = crate::dialect::ecriture(&*dialect, &rag3weaver_ir::Write::Unlink { relation: rel_name.to_string(), key: Vec::new() });
                    conn.execute_with_params(&cypher, &[QueryParam { name: "items".into(), value: items_param }])
                        .map(|_| existaient)
                        .map_err(|e| e.to_string())
                });
            match lu {
                Ok(existaient) => {
                    for ((de, vers), props) in &existaient {
                        if let Some(e) = &ecritures {
                            e.noter_deliee(rel_name, de, vers);
                        }
                        retirees_par_relation
                            .entry(rel_name.clone())
                            .or_default()
                            .push(serde_json::json!({"from": de, "to": vers, "props": props, "ends": ends}));
                    }
                    for &ri in indices {
                        let rl = &resolved[ri];
                        if let Some(r) = items[rl.index].take_resolver() {
                            r.resolve(rl.from_uuid.clone(), rl.to_uuid.clone());
                        }
                    }
                }
                Err(cause) => {
                    for &ri in indices {
                        if let Some(r) = items[resolved[ri].index].take_resolver() {
                            r.fail(format!("déliaison « {rel_name} » : {cause}"));
                        }
                    }
                    consigner_l_echec(ctx, "LinkRecordNode", rel_name, indices.len(), Disponibilites::TOUT, cause);
                }
            }
        }

        // Capture undo data: rel_name → [{from, to}] ; les déliaisons faites
        // sous `__retires`, reposées par l'undo.
        // Une relation déclarée ne défait que ce que ce nœud a créé : une paire
        // déjà là, reposée, n'est pas à lui. Les autres (les liens des
        // morceaux, vers des morceaux nés dans ce drain) défont tout le lot.
        let mut undo_groups: HashMap<String, Vec<serde_json::Value>> = HashMap::new();
        for (rel_name, paires) in &crees {
            undo_groups.entry(rel_name.clone()).or_default().extend(paires.iter().map(|(de, vers, valeurs)| {
                if valeurs.is_empty() {
                    serde_json::json!({"from": de, "to": vers})
                } else {
                    serde_json::json!({"from": de, "to": vers, "key": valeurs})
                }
            }));
        }
        for rl in &resolved {
            let rel = &items[rl.index];
            if rel.retirer || exactes.contains(&rel.rel_name) {
                continue;
            }
            undo_groups.entry(rel.rel_name.clone()).or_default().push(
                serde_json::json!({"from": rl.from_uuid, "to": rl.to_uuid})
            );
        }
        let mut undo = serde_json::json!(undo_groups);
        if !retirees_par_relation.is_empty() {
            undo[UNDO_RETIRES] = serde_json::json!(retirees_par_relation);
        }
        if !cles_des_relations.is_empty() {
            undo[UNDO_KEYS] = serde_json::json!(cles_des_relations);
        }
        self.undo_data = Some(undo);

        // Store services for undo
        self.conn = Some(conn.clone());
        let dialect = ctx.service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect").cloned()
            .ok_or("LinkRecordNode: 'dialect' service not registered")?;
        self.dialect = Some(dialect.clone());

        ctx.trigger("done");
        Ok(())
    }

    fn can_undo(&self) -> bool { true }

    fn undo_context(&self) -> Option<Box<dyn Any + Send>> {
        self.undo_data.clone().map(|v| Box::new(v) as Box<dyn Any + Send>)
    }

    fn undo(&mut self, undo_ctx: Box<dyn Any + Send>) -> Result<(), String> {
        let undo_ctx = *undo_ctx.downcast::<serde_json::Value>().map_err(|_| "bad undo ctx")?;
        let conn = self.conn.as_ref()
            .ok_or("LinkRecordNode undo: 'conn' not stored")?;
        let dialect = self.dialect.as_ref()
            .ok_or("LinkRecordNode undo: 'dialect' not stored")?;

        let groups = undo_ctx.as_object()
            .ok_or("LinkRecordNode undo: expected object")?;
        let cles_des_relations: BTreeMap<String, Vec<String>> =
            groups.get(UNDO_KEYS).and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
        let cle_de = |rel: &str| -> Vec<String> { cles_des_relations.get(rel).cloned().unwrap_or_default() };

        // Les déliaisons faites, reposées avec leurs propriétés et leurs bouts
        // déclarés. Par jeu de propriétés : un NULL dans la liste des
        // paramètres n'a pas de type, et ferait refuser la colonne.
        if let Some(retires) = groups.get(UNDO_RETIRES).and_then(|v| v.as_object()) {
            for (rel_name, links) in retires {
                let mut par_cles: BTreeMap<Vec<String>, Vec<CypherValue>> = BTreeMap::new();
                let mut bouts: Option<(String, String)> = None;
                for link in links.as_array().into_iter().flatten() {
                    let (Some(de), Some(vers)) = (link["from"].as_str(), link["to"].as_str()) else { continue };
                    if bouts.is_none() {
                        bouts = serde_json::from_value(link["ends"].clone()).ok().flatten();
                    }
                    let props: BTreeMap<String, CypherValue> = serde_json::from_value(link["props"].clone()).unwrap_or_default();
                    let mut m = BTreeMap::new();
                    m.insert("from_uuid".into(), CypherValue::String(de.to_string()));
                    m.insert("to_uuid".into(), CypherValue::String(vers.to_string()));
                    let cles: Vec<String> = props.keys().cloned().collect();
                    m.extend(props);
                    par_cles.entry(cles).or_default().push(CypherValue::Map(m));
                }
                for (cles, items) in par_cles {
                    let cypher = crate::dialect::ecriture(
                        &**dialect,
                        &rag3weaver_ir::Write::Link { relation: rel_name.to_string(), ends: bouts.clone(), props: cles, key: cle_de(rel_name) },
                    );
                    conn.execute_with_params(&cypher, &[QueryParam { name: "items".into(), value: CypherValue::List(items) }])
                        .map_err(|e| format!("LinkRecordNode undo (reposer « {rel_name} ») failed: {e}"))?;
                }
            }
        }

        for (rel_name, links) in groups {
            if rel_name == UNDO_RETIRES || rel_name == UNDO_KEYS {
                continue;
            }
            let link_list = links.as_array()
                .ok_or("LinkRecordNode undo: expected array of links")?;

            let items_param = CypherValue::List(
                link_list.iter().filter_map(|link| {
                    let from = link["from"].as_str()?;
                    let to = link["to"].as_str()?;
                    let mut m = BTreeMap::new();
                    m.insert("from".into(), CypherValue::String(from.to_string()));
                    m.insert("to".into(), CypherValue::String(to.to_string()));
                    let valeurs: BTreeMap<String, CypherValue> = serde_json::from_value(link["key"].clone()).unwrap_or_default();
                    m.extend(valeurs);
                    Some(CypherValue::Map(m))
                }).collect()
            );

            let cypher = crate::dialect::ecriture(&**dialect, &rag3weaver_ir::Write::Unlink { relation: rel_name.to_string(), key: cle_de(rel_name) });
            conn.execute_with_params(
                &cypher,
                &[QueryParam { name: "items".into(), value: items_param }],
            ).map_err(|e| format!("LinkRecordNode undo failed: {e}"))?;
        }
        Ok(())
    }
}

// ─── ChunkRecordNode (simple entities) ──────────────────────────────────────

/// Parallel chunking for simple entities (registerEntity API).
/// Uses `entity_configs` to find content fields.
///
/// **Input**: `entities` — `BatchPayload<EntityRecord>` (PortType::Entities)
/// **Output**: `done` — Empty, `chunks` — chunk entities, `chunk_links` — CHUNKED_FROM relations
/// **Services**: `config`, `entity_configs`, `chunker_cache`
pub struct ChunkRecordNode {
    name: String,
}

impl ChunkRecordNode {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    /// Compute chunks for one simple entity, producing EntityRecords (chunks) and
    /// RelationRecords (CHUNKED_FROM links). Pure CPU work — no DB queries.
    fn compute_chunks(
        entity_name: &str,
        parent_uuid: &str,
        entity_ref: &EntityRef,
        data: &BTreeMap<String, CypherValue>,
        entity_configs: &HashMap<String, crate::config::EntityConfig>,
        chunker_cache: &HashMap<ChunkerConfig, Chunker>,
    ) -> (Vec<EntityRecord>, Vec<RelationRecord>) {
        let entity_config = match entity_configs.get(entity_name) {
            Some(cfg) => cfg,
            None => return (vec![], vec![]),
        };

        // Entité déclarée sans chunks : rien à découper, rien à lier. Elle
        // reste écrite et indexée en plein texte — cet index vit sur la
        // table parente. `EntityConfig::validate` a déjà refusé cette
        // déclaration si un signal vecteur ou sparse était demandé.
        if entity_config.chunked == Some(false) {
            return (vec![], vec![]);
        }
        // A row that is not a search candidate (2.12): no chunks, hence no vectors owed.
        if entity_config.chunking.excludes_chunks(data) {
            return (vec![], vec![]);
        }

        let content_fields = entity_config.content_fields();
        if content_fields.is_empty() {
            return (vec![], vec![]);
        }

        // Get chunker from cache
        let chunker_key = ChunkerConfig::from(&entity_config.chunking);
        let chunker = match chunker_cache.get(&chunker_key) {
            Some(c) => c,
            None => return (vec![], vec![]),
        };

        // Get title from parent entity
        let title = entity_config.title_field()
            .and_then(|f| data.get(f))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let chunk_table = format!("{entity_name}_Chunk");
        let rel_name = format!("{entity_name}_CHUNKED_FROM");

        let mut chunk_entities: Vec<EntityRecord> = Vec::new();
        let mut chunk_relations: Vec<RelationRecord> = Vec::new();

        // Track _content_offset: offset of each field in the concatenation of all content fields
        // Concatenation order = content_fields (sorted alphabetically)
        // Separator = "\n\n" (2 chars) between fields
        let mut content_offset: i64 = 0;

        for (field_idx, field_name) in content_fields.iter().enumerate() {
            let field_text = match data.get(*field_name).and_then(|v| v.as_str()) {
                Some(s) if !s.is_empty() => s,
                _ => {
                    // Empty field still advances offset (0 chars + separator)
                    if field_idx > 0 {
                        content_offset += 2; // "\n\n" separator
                    }
                    continue;
                },
            };

            // Add separator offset for fields after the first
            if field_idx > 0 {
                content_offset += 2; // "\n\n" separator
            }

            let chunks = chunker.chunk(field_text);
            if chunks.is_empty() {
                content_offset += field_text.len() as i64;
                continue;
            }

            for chunk in &chunks {
                let c_uuid = chunk_uuid(parent_uuid, field_name, chunk.index);

                let mut chunk_data = BTreeMap::new();
                chunk_data.insert("_uuid".into(), CypherValue::String(c_uuid.clone()));
                chunk_data.insert("_parent_uuid".into(), CypherValue::String(parent_uuid.to_string()));
                chunk_data.insert("_parent_field".into(), CypherValue::String(field_name.to_string()));
                chunk_data.insert("_text".into(), CypherValue::String(chunk.text.clone()));
                chunk_data.insert("_title".into(), CypherValue::String(title.clone()));
                chunk_data.insert("_text_hash".into(), CypherValue::String(content_hash(&chunk.text)));
                chunk_data.insert("_embed_hash".into(), CypherValue::String(String::new()));
                // Le pendant sparse, vide comme lui : deux marqueurs, deux
                // disponibilités, et aucun des deux n'est acquis à la naissance.
                chunk_data.insert("_sparse_hash".into(), CypherValue::String(String::new()));
                chunk_data.insert("_index".into(), CypherValue::Int(chunk.index as i64));
                chunk_data.insert("_start_char".into(), CypherValue::Int(chunk.start_byte as i64));
                chunk_data.insert("_end_char".into(), CypherValue::Int(chunk.end_byte as i64));
                chunk_data.insert("_start_line".into(), CypherValue::Int(chunk.start_line as i64));
                chunk_data.insert("_end_line".into(), CypherValue::Int(chunk.end_line as i64));
                chunk_data.insert("_core_start_char".into(), CypherValue::Int(chunk.core_start_byte as i64));
                chunk_data.insert("_core_end_char".into(), CypherValue::Int(chunk.core_end_byte as i64));
                chunk_data.insert("_core_start_line".into(), CypherValue::Int(chunk.core_start_line as i64));
                chunk_data.insert("_core_end_line".into(), CypherValue::Int(chunk.core_end_line as i64));
                chunk_data.insert("_content_offset".into(), CypherValue::Int(content_offset));
                // Une ligne dérivée passe sa source à ses chunks (doc du 7 septembre 2026).
                for cle in [crate::config::DerivedConfig::SOURCE_ENTITY, crate::config::DerivedConfig::SOURCE_UUID] {
                    if let Some(v) = data.get(cle) {
                        chunk_data.insert(cle.into(), v.clone());
                    }
                }

                let (chunk_ref, chunk_resolver) = EntityRef::new(&chunk_table);
                chunk_resolver.resolve(c_uuid.clone());

                chunk_entities.push(EntityRecord {
                    entity_name: chunk_table.clone(),
                    data: chunk_data,
                    entity_ref: chunk_ref,
                    resolver: None,
                    vectors: None,
                });

                let (link_ref, link_resolver) = RelationRef::new(&rel_name);
                chunk_relations.push(RelationRecord {
                    rel_name: rel_name.clone(),
                    from: RefOrUuid::Uuid(c_uuid),
                    to: RefOrUuid::Ref(entity_ref.clone()),
                    properties: BTreeMap::new(),
                    relation_ref: link_ref,
                    resolver: Some(link_resolver),
                    retirer: false,
                });
            }

            content_offset += field_text.len() as i64;
        }

        (chunk_entities, chunk_relations)
    }
}


impl Node for ChunkRecordNode {
    fn name(&self) -> &str {
        &self.name
    }
    fn node_type(&self) -> &'static str {
        "ChunkRecordNode"
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::ChunkRecordNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::ChunkRecordNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        use rayon::prelude::*;

        let items: Vec<EntityRecord> = ctx.take_input("entities")
            .and_then(|pv| pv.take::<BatchPayload>())
            .and_then(|bp| bp.take::<EntityRecord>())
            .ok_or("ChunkRecordNode: missing 'entities' input")?;

        let entity_configs = ctx.service::<HashMap<String, crate::config::EntityConfig>>("entity_configs").cloned()
            .ok_or("ChunkRecordNode: 'entity_configs' service not registered")?;
        let chunker_cache = ctx.service::<Arc<HashMap<ChunkerConfig, Chunker>>>("chunker_cache").cloned()
            .ok_or("ChunkRecordNode: 'chunker_cache' service not registered")?;

        // **A row to chunk without its chunker is refused, never written without its chunks** (c7, 21 November 2026):
        // the cache leaves out a chunking bounded in tokens whose counter this build lacks; the refusal says why.
        for rec in &items {
            let Some(ec) = entity_configs.get(&rec.entity_name) else { continue };
            if ec.content_fields().is_empty() || ec.chunking.excludes_chunks(&rec.data) {
                continue;
            }
            if !chunker_cache.contains_key(&ChunkerConfig::from(&ec.chunking)) {
                return Err(match &ec.chunking.token_bound {
                    Some(b) => crate::tokens::counter(&b.model).err().unwrap_or_else(|| format!("{} : pas de découpeur", rec.entity_name)),
                    None => format!("ChunkRecordNode : pas de découpeur pour {}", rec.entity_name),
                });
            }
        }

        // Parallel chunking via rayon
        let all_results: Vec<(Vec<EntityRecord>, Vec<RelationRecord>)> = items
            .par_iter()
            .map(|rec| {
                let parent_uuid = rec.data
                    .get("_uuid")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                Self::compute_chunks(
                    &rec.entity_name,
                    parent_uuid,
                    &rec.entity_ref,
                    &rec.data,
                    &entity_configs,
                    &chunker_cache,
                )
            })
            .collect();

        let mut all_chunk_entities: Vec<EntityRecord> = Vec::new();
        let mut all_chunk_relations: Vec<RelationRecord> = Vec::new();
        for (entities, relations) in all_results {
            all_chunk_entities.extend(entities);
            all_chunk_relations.extend(relations);
        }

        ctx.metric("entities", items.len() as f64);
        ctx.metric("chunks", all_chunk_entities.len() as f64);
        ctx.metric("chunk_links", all_chunk_relations.len() as f64);

        // L'autre moitié de `UpdateResult` : combien de chunks ont été créés,
        // par parent. Le service n'existe que pendant un drain qui contient
        // des mises à jour ; `drain` n'applique ensuite ces comptes qu'aux
        // uuid qu'il a effectivement mis à jour, donc un autre producteur de
        // chunks ne peut pas les fausser.
        if let Some(compte) = ctx
            .service::<Arc<Mutex<HashMap<String, (usize, usize)>>>>("chunk_counts")
            .cloned()
        {
            let mut c = compte.lock().map_err(|e| format!("chunk_counts lock: {e}"))?;
            for chunk in &all_chunk_entities {
                if let Some(parent) = chunk.data.get("_parent_uuid").and_then(|v| v.as_str()) {
                    c.entry(parent.to_string()).or_default().1 += 1;
                }
            }
        }

        ctx.trigger("done");
        ctx.set_output("chunks", PortValue::new(
            BatchPayload::new(PortType::Entities, all_chunk_entities),
        ));
        ctx.set_output("chunk_links", PortValue::new(
            BatchPayload::new(PortType::Relations, all_chunk_relations),
        ));
        // Les parents, tels quels : c'est ce que `MarquerDecoupeNode` attend
        // pour poser `_chunked_hash` une fois les chunks posés et liés.
        ctx.set_output("parents", PortValue::new(
            BatchPayload::new(PortType::Entities, items),
        ));
        Ok(())
    }

    // Read-only: nothing to undo, but must return true so rollback doesn't fail
    fn can_undo(&self) -> bool { true }
}

// ─── MarquerDecoupeNode ─────────────────────────────────────────────────────

/// **Pose `_chunked_hash = _content_hash`** sur les parents dont les chunks
/// viennent d'être posés et liés — après, jamais avant : marquer avant que
/// les chunks existent serait le mensonge que `_embed_hash` a appris à ne
/// plus dire.
///
/// C'est la dette de découpage qui devient une ligne de base (réconciliation,
/// C5) : une mise à jour posée au niveau donnée laisse `_content_hash` neuf
/// et `_chunked_hash` ancien, et `Catalog::rattraper_le_decoupage` retrouve
/// ces parents par une requête, sans rien avoir gardé en mémoire.
///
/// **Input**: `entities` — les parents (`EntityRecord`, avec `_uuid` et
/// `_content_hash` dans `data`) ; `trigger` — quand les chunks sont liés.
/// **Output**: `done`.
pub struct MarquerDecoupeNode {
    name: String,
}

impl MarquerDecoupeNode {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

impl Node for MarquerDecoupeNode {
    fn name(&self) -> &str {
        &self.name
    }
    fn node_type(&self) -> &'static str {
        "MarquerDecoupeNode"
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::MarquerDecoupeNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::MarquerDecoupeNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let items: Vec<EntityRecord> = ctx.take_input("entities")
            .and_then(|pv| pv.take::<BatchPayload>())
            .and_then(|bp| bp.take::<EntityRecord>())
            .unwrap_or_default();
        let conn = ctx.service::<Arc<dyn DbConnection>>("conn").cloned()
            .ok_or("MarquerDecoupeNode: 'conn' service not registered")?;
        let dialect = ctx.service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect").cloned()
            .ok_or("MarquerDecoupeNode: 'dialect' service not registered")?;

        let mut par_table: HashMap<String, Vec<CypherValue>> = HashMap::new();
        for rec in &items {
            let (Some(uuid), Some(hash)) = (
                rec.data.get("_uuid").and_then(|v| v.as_str()),
                rec.data.get("_content_hash").and_then(|v| v.as_str()),
            ) else {
                continue;
            };
            let mut m = BTreeMap::new();
            m.insert("_uuid".to_string(), CypherValue::String(uuid.to_string()));
            m.insert("_chunked_hash".to_string(), CypherValue::String(hash.to_string()));
            par_table.entry(rec.entity_name.clone()).or_default().push(CypherValue::Map(m));
        }
        let mut marques = 0usize;
        for (table, lignes) in par_table {
            let n = lignes.len();
            let cypher = crate::dialect::ecriture(&*dialect, &rag3weaver_ir::Write::Update { table: table.to_string(), columns: vec!["_chunked_hash".into()] });
            // Un marquage raté laisse la dette visible : ces parents seront
            // redécoupés une fois de trop, jamais une fois de moins. Ce n'est
            // pas une disponibilité perdue, c'est un travail en double.
            if let Err(e) = conn.execute_with_params(
                &cypher,
                &[QueryParam { name: "items".into(), value: CypherValue::List(lignes) }],
            ) {
                ctx.warn(&format!(
                    "MarquerDecoupeNode: « {table} » — {n} parent(s) non marqués ({e}) : ils \
                     seront redécoupés une fois de trop"
                ));
                continue;
            }
            marques += n;
        }
        ctx.metric("marques", marques as f64);
        ctx.trigger("done");
        Ok(())
    }
}

// ─── EmbedNode (simple entities) ────────────────────────────────────────────

/// Embedding node for simple entities (registerEntity API).
/// Configurable column names, signals on the node. No KB dependency.
///
/// **Input**: `entities` — `BatchPayload<EntityRecord>` (PortType::Entities)
/// **Output**: `done` — Empty
/// **Services**: `conn`, `embedder`, `embedding_dim`, optionally `sparse_embedder`, `dual_embedder`
pub struct EmbedNode {
    name: String,
    text_field: String,
    embedding_col: String,
    sparse_col: String,
    signals: search::SearchSignals,
    gpu_batch_size: usize,
    mode: EmbedMode,
    undo_data: Option<serde_json::Value>,
    conn: Option<Arc<dyn DbConnection>>,
    dialect: Option<Arc<dyn crate::dialect::SchemaDialect>>,
}

/// **Ce qu'`EmbedNode` fait de ses vecteurs.**
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EmbedMode {
    /// Les lignes existent : on vérifie leurs marqueurs, on pose les
    /// vecteurs par `SET`, le sparse dans son handle au décalage relu. Le défaut.
    #[default]
    Persist,
    /// Les lignes n'existent pas encore : les vecteurs et leurs marqueurs
    /// s'attachent aux enregistrements (`EntityRecord::vectors`, `_embed_hash`,
    /// `_sparse_hash`), et l'insertion qui suit les pose avec la ligne. Sans
    /// vérification de marqueurs — rien n'est en base — et sans rien à défaire.
    Enrich,
    /// **Le calcul seul, sans la base** : comme `Enrich`, les vecteurs
    /// s'attachent aux enregistrements ; et le nœud ne touche jamais la
    /// connexion, même pour nommer un morceau muet. C'est ce qui permet de
    /// l'exécuter **hors du verrou du catalogue** : la réclamation se fait
    /// avant, sous le verrou, et l'écriture après (`Catalog::poser_les_vecteurs`).
    Compute,
}

impl EmbedNode {
    pub fn new(
        name: impl Into<String>,
        signals: search::SearchSignals,
        gpu_batch_size: usize,
    ) -> Self {
        Self {
            name: name.into(),
            text_field: "_text".into(),
            embedding_col: "embedding".into(),
            sparse_col: "sparse".into(),
            signals,
            gpu_batch_size,
            mode: EmbedMode::Persist,
            undo_data: None,
            conn: None,
            dialect: None,
        }
    }

    pub fn with_mode(mut self, mode: EmbedMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn with_columns(
        mut self,
        text_field: impl Into<String>,
        embedding_col: impl Into<String>,
        sparse_col: impl Into<String>,
    ) -> Self {
        self.text_field = text_field.into();
        self.embedding_col = embedding_col.into();
        self.sparse_col = sparse_col.into();
        self
    }
}

/// Internal work item for simple embedding.
struct SimpleEmbedWork {
    uuid: String,
    text: String,
    text_hash: String,
    entity_name: String,
}


/// **Embarquer en pipeline.** Des fils de fond envoient les lots au modèle,
/// avec au plus deux lots d'avance ; le fil appelant écrit chaque lot rendu,
/// dans l'ordre où il revient. Le modèle ne voit pas les écritures, la base
/// ne voit pas le modèle — sans ça les deux s'attendaient l'un l'autre
/// (6 septembre 2026 : carte à 36 % pendant une ingestion). Une erreur d'un
/// côté arrête l'autre.
///
/// **Deux producteurs par défaut** (`RAG3WEAVER_EMBED_THREADS`) : en local,
/// `embed` tokenise sur le processeur puis calcule sur la carte, l'un après
/// l'autre — avec deux fils, l'un tokenise pendant que l'autre calcule. Par
/// le démon, deux requêtes en vol font la même chose de son côté.
/// Ce que le pipeline a mesuré : le temps passé dans le modèle (cumulé sur
/// les producteurs) et dans les écritures.
#[derive(Debug, Default, Clone)]
struct PipelineStats {
    embed_ms: u64,
    write_ms: u64,
    /// Les positions (dans `works`) des morceaux que le service n'a pas
    /// embarqués dans le délai, même seuls : ils ne sont pas écrits, et
    /// restent dus.
    silent: Vec<usize>,
}

/// Le lot qu'une passe d'embarquement envoie en ce moment : ce que l'état de
/// l'index dit pendant la passe, quand le catalogue est tenu.
#[derive(Debug, Clone, serde::Serialize)]
pub struct EmbedBatchNow {
    /// Combien de morceaux dans l'appel.
    pub chunks: usize,
    /// Le premier, nommé (`fichier:ligne (morceau n)` quand on le sait).
    pub first: String,
    /// Depuis quand (millisecondes Unix).
    pub since_ms: u64,
}

/// **Ce qu'une indexation partage hors du verrou du catalogue** pendant sa
/// passe d'embarquement (ticket du 11 octobre 2026 : un `/embed` muet tenait
/// le fil, l'arrêt l'attendait, et personne ne voyait où). Le service
/// [`SERVICE_EMBED_WATCH`] le donne aux nœuds d'embarquement.
#[derive(Debug, Default)]
pub struct EmbedWatch {
    /// L'arrêt demandé : vérifié avant chaque appel au modèle.
    pub stop: Arc<std::sync::atomic::AtomicBool>,
    /// Le lot en cours.
    pub now: Mutex<Option<EmbedBatchNow>>,
    /// Les morceaux restés sans réponse, même seuls : (uuid, nom).
    pub silent: Mutex<Vec<(String, String)>>,
    /// Les échecs d'une passe entière (une table qu'on n'a pas pu embarquer).
    pub errors: Mutex<Vec<String>>,
    /// Les morceaux reçus sans texte, sautés sans être embarqués.
    pub empty: std::sync::atomic::AtomicUsize,
    /// Ce que l'embarqueur dit de sa provenance (replié, carte pleine sans
    /// repli), noté après chaque passe : lu par l'état d'index hors du verrou.
    pub provenance_state: Mutex<Option<String>>,
    /// Texts cut to the service's cap, already written in the index journal.
    pub char_cuts_reported: std::sync::atomic::AtomicUsize,
    /// Texts truncated by the model (in tokens), already written in the index journal.
    pub token_cuts_reported: std::sync::atomic::AtomicUsize,
    /// The chunks the model truncated, as its provider said : (uuid, name).
    pub truncated: Mutex<Vec<(String, String)>>,
    /// How many of them the index journal has already named.
    pub truncated_reported: std::sync::atomic::AtomicUsize,
    /// **The repass of the analysis in progress** (ticket of 22 November 2026, « une montée des règles n'est vue qu'à
    /// un index entier »): the files passed and the files of the pass, while a full index rewrites files analysed
    /// under another version; `None` once its generation is published. Read outside the catalogue's lock.
    pub analysis_repass: Mutex<Option<(usize, usize)>>,
}

impl EmbedWatch {
    /// Les uuids sans réponse : ce que la réclamation de ce run exclut.
    pub fn silent_uuids(&self) -> HashSet<String> {
        self.silent.lock().unwrap_or_else(|p| p.into_inner()).iter().map(|(u, _)| u.clone()).collect()
    }
}

/// Le service qui porte l'[`EmbedWatch`] d'une indexation.
pub const SERVICE_EMBED_WATCH: &str = "embed_watch";

/// Le début du message d'un appel arrêté entre deux lots.
pub const EMBED_STOPPED: &str = "embarquement arrêté entre deux appels";

/// Ce qu'un échec de délai porte dans son texte ([`crate::embedder::EmbedError::Timeout`]).
fn est_un_delai(erreur: &str) -> bool {
    erreur.contains(&crate::embedder::EmbedError::Timeout.to_string())
}

/// Le suivi d'un pipeline : l'arrêt, le lot en cours, et le nom d'un
/// morceau par sa position. Vide : le pipeline d'avant.
#[derive(Default)]
struct PipelineWatch<'a> {
    stop: Option<&'a std::sync::atomic::AtomicBool>,
    now: Option<&'a Mutex<Option<EmbedBatchNow>>>,
    name: Option<&'a (dyn Fn(usize) -> String + Sync)>,
}

/// **Poser des vecteurs creux sur des lignes qui existent** : relire le
/// décalage de chaque ligne, insérer le vecteur dans le handle de la table à ce
/// décalage, puis poser `_sparse_hash` — le marqueur après son vecteur, jamais
/// l'inverse. `items` : (uuid, empreinte du texte, vecteur). Sans handle ouvert
/// pour la table, rien n'est posé (le marqueur non plus : la dette reste).
pub(crate) fn poser_le_creux(
    conn: &dyn DbConnection,
    dialect: &dyn crate::dialect::SchemaDialect,
    handles: Option<&HashMap<String, Arc<sparse_vector::handle::SparseHandle>>>,
    table: &str,
    items: &[(String, String, &SparseVector)],
) -> Result<(), String> {
    let Some(handle) = handles.and_then(|h| h.get(table)) else {
        return Ok(());
    };
    if items.is_empty() {
        return Ok(());
    }
    let liste = CypherValue::List(
        items
            .iter()
            .map(|(uuid, _, _)| CypherValue::Map(BTreeMap::from([("uuid".to_string(), CypherValue::String(uuid.clone()))])))
            .collect(),
    );
    let decalages = conn
        .execute_with_params(&dialect.embed_get_offset(table), &[QueryParam { name: "items".into(), value: liste }])
        .map_err(|e| e.to_string())?;
    let par_uuid: HashMap<&str, &SparseVector> = items.iter().map(|(u, _, sv)| (u.as_str(), *sv)).collect();
    for row in &decalages.rows {
        if let (Some(uuid), Some(offset)) = (row.first().and_then(|v| v.as_str()), row.get(1).and_then(|v| v.as_i64())) {
            if let Some(sv) = par_uuid.get(uuid) {
                let sv_idx = sparse_vector::index::SparseVector::new(sv.indices.clone(), sv.values.clone());
                handle.insert(offset as u64, &sv_idx).map_err(|e| format!("sparse insert failed: {e}"))?;
            }
        }
    }
    let marques = CypherValue::List(
        items
            .iter()
            .map(|(uuid, hash, _)| {
                CypherValue::Map(BTreeMap::from([
                    ("_uuid".to_string(), CypherValue::String(uuid.clone())),
                    ("_sparse_hash".to_string(), CypherValue::String(hash.clone())),
                ]))
            })
            .collect(),
    );
    let pose = crate::dialect::ecriture(dialect, &rag3weaver_ir::Write::Update { table: table.to_string(), columns: vec!["_sparse_hash".into()] });
    conn.execute_with_params(&pose, &[QueryParam { name: "items".into(), value: marques }]).map_err(|e| e.to_string())?;
    Ok(())
}

/// The fingerprints looked up per query when reusing vectors (21 November 2026).
const REUSE_PACKET: usize = 20_000;

/// **Poser des vecteurs sur des lignes qui existent** — le seul endroit qui
/// le fait. `items` : des maps `uuid`, `hash`, `emb`.
///
/// **Une seule instruction pour tout le paquet**, qu'une ligne soit née sans
/// vecteur ou qu'elle en porte déjà un. Le contournement du 3 octobre 2026
/// (repasser par NULL ligne à ligne, parce qu'un `SET` qui remplaçait un vecteur
/// perdait des lignes du HNSW) est retiré le 22 novembre 2026 : la session cœur
/// C++ (hotfixs) a rejoué tous les cas de remplacement du moteur, en Release, au
/// code HNSW de la lib épinglée (45 contrôles, 0 ligne perdue, 0 coupure du
/// graphe), plus 20 000 remplacements par lots de 512 sur 127 000 vrais vecteurs
/// (0 injoignable). Le remplacement ligne à ligne coûtait deux instructions de
/// 70 à 80 ms par vecteur ; un lot de 64 lignes ou plus coûte 7 à 10 ms par
/// vecteur. Le juge du remplacement reste `e2e_invariant_des_vecteurs`.
///
/// Un gros rattrapage retire toujours l'index le temps de poser
/// (`Catalog::ajuster_l_index_pour_le_retard`).
pub(crate) fn write_vectors(
    conn: &dyn DbConnection,
    dialect: &dyn crate::dialect::SchemaDialect,
    table: &str,
    column: &str,
    marker: &str,
    items: Vec<CypherValue>,
) -> Result<(), String> {
    if items.is_empty() {
        return Ok(());
    }
    conn.execute_with_params(&dialect.embed_set(table, column, marker), &[QueryParam { name: "items".into(), value: CypherValue::List(items) }])
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// **Le nom d'un morceau, pour un humain** : `fichier:ligne (morceau n)` quand
/// son parent porte un `file_path`, sinon son titre. Lu en base au moment où il
/// faut le dire (le lot qui part, le morceau muet) ; à défaut, la table et
/// l'uuid.
pub(crate) fn nom_du_morceau(
    conn: &dyn DbConnection,
    dialect: &dyn crate::dialect::SchemaDialect,
    configs: Option<&HashMap<String, crate::config::EntityConfig>>,
    table: &str,
    uuid: &str,
) -> String {
    use rag3weaver_ir::{Column, Select};
    // `by_uuids` rend l'uuid demandé en tête, puis les colonnes.
    let lire = |t: &str, u: &str, colonnes: &[&str]| -> Option<Vec<CypherValue>> {
        let q = dialect.select(&Select::by_uuids(t, colonnes.iter().map(|c| Column::Node((*c).into())).collect())).ok()?;
        let r = conn.execute_with_params(&q, &[QueryParam::new("uuids", CypherValue::List(vec![CypherValue::String(u.into())]))]).ok()?;
        r.rows.into_iter().next()
    };
    let Some(ligne) = lire(table, uuid, &["_parent_uuid", "_index", "_start_line", "_title"]) else {
        return format!("{table} {uuid}");
    };
    let parent = ligne.get(1).and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let index = ligne.get(2).and_then(|v| v.as_i64());
    let debut = ligne.get(3).and_then(|v| v.as_i64());
    let titre = ligne.get(4).and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let entite = table.strip_suffix("_Chunk").unwrap_or(table);
    let chemin = configs
        .and_then(|c| c.get(entite))
        .filter(|c| c.fields.contains_key("file_path"))
        .and_then(|_| lire(entite, &parent, &["file_path"]))
        .and_then(|l| l.get(1).and_then(|v| v.as_str()).map(str::to_string))
        .filter(|c| !c.is_empty());
    let ou = chemin.unwrap_or(if titre.is_empty() { format!("{entite} {parent}") } else { titre });
    match (debut, index) {
        (Some(l), Some(i)) => format!("{ou}:{l} (morceau {i})"),
        (None, Some(i)) => format!("{ou} (morceau {i})"),
        _ => ou,
    }
}

/// Le nom d'un morceau quand la base n'est pas là pour le lire (le calcul hors
/// du verrou) : la table et l'uuid. Le catalogue le remplace par
/// [`nom_du_morceau`] quand il reprend le verrou pour écrire.
pub(crate) fn nom_provisoire(table: &str, uuid: &str) -> String {
    format!("{table} {uuid}")
}

/// **Relever les morceaux restés muets** : dans le suivi de l'indexation (son
/// journal les nommera, sa réclamation les exclura pour ce run) et en
/// avertissement du nœud. Ils ne sont pas écrits : ils restent dus.
fn relever_les_muets(
    ctx: &mut NodeContext,
    watch: Option<&EmbedWatch>,
    silent: &[usize],
    delai: &Option<std::time::Duration>,
    morceau: impl Fn(usize) -> (String, String),
) {
    if silent.is_empty() {
        return;
    }
    let secondes = delai.map(|d| format!(" en {} s", d.as_secs())).unwrap_or_default();
    for &i in silent {
        let (uuid, nom) = morceau(i);
        ctx.warn(&format!("embarquement sans réponse{secondes} : {nom} — le morceau reste dû, repris à la prochaine indexation"));
        if let Some(w) = watch {
            w.silent.lock().unwrap_or_else(|p| p.into_inner()).push((uuid, nom));
        }
    }
}

/// Sans suivi : ce qu'employaient les nœuds avant le délai d'embarquement,
/// gardé pour les tests du pipeline.
#[cfg(test)]
fn embed_pipeline<W: Sync, V: Send>(
    works: &[W],
    lots: Batches,
    text_of: impl Fn(&W) -> &str + Sync + Send,
    distant: bool,
    embed: &(dyn Fn(&[String]) -> Result<V, String> + Sync),
    write: impl FnMut(&[W], V) -> Result<(), String>,
) -> Result<PipelineStats, String> {
    embed_pipeline_suivi(works, lots, text_of, distant, embed, write, &PipelineWatch::default())
}

/// **Un appel, suivi** : l'arrêt vérifié avant, le lot en cours noté, et un
/// lot qui dépasse le délai rejoué morceau par morceau — ceux qui répondent
/// s'envoient seuls (une plage d'un morceau, que l'écriture prend comme une
/// autre), celui qui reste muet est relevé dans `silent` et n'est pas écrit.
fn appel_suivi<V>(
    plage: std::ops::Range<usize>,
    texts: &[String],
    embed: &(dyn Fn(&[String]) -> Result<V, String> + Sync),
    suivi: &PipelineWatch<'_>,
    silent: &Mutex<Vec<usize>>,
    mut envoyer: impl FnMut(std::ops::Range<usize>, Result<V, String>) -> bool,
) -> bool {
    let noter = |debut: usize, n: usize| {
        if let Some(now) = suivi.now {
            let first = suivi.name.map(|f| f(debut)).unwrap_or_else(|| format!("morceau {debut}"));
            *now.lock().unwrap_or_else(|p| p.into_inner()) =
                Some(EmbedBatchNow { chunks: n, first, since_ms: crate::catalog::retard::now_ms() });
        }
    };
    let arrete = || suivi.stop.is_some_and(|s| s.load(std::sync::atomic::Ordering::SeqCst));
    if arrete() {
        return envoyer(plage, Err(format!("{EMBED_STOPPED} (arrêt demandé)")));
    }
    noter(plage.start, plage.len());
    match embed(texts) {
        Err(e) if est_un_delai(&e) => {
            // Le lot n'a pas répondu : un par un, pour isoler le muet.
            for (k, texte) in texts.iter().enumerate() {
                if arrete() {
                    return envoyer(plage, Err(format!("{EMBED_STOPPED} (arrêt demandé)")));
                }
                let i = plage.start + k;
                noter(i, 1);
                match embed(std::slice::from_ref(texte)) {
                    Err(e) if est_un_delai(&e) => silent.lock().unwrap_or_else(|p| p.into_inner()).push(i),
                    rendu => {
                        let echec = rendu.is_err();
                        if !envoyer(i..i + 1, rendu) || echec {
                            return false;
                        }
                    }
                }
            }
            true
        }
        rendu => {
            let echec = rendu.is_err();
            envoyer(plage, rendu) && !echec
        }
    }
}

fn embed_pipeline_suivi<W: Sync, V: Send>(
    works: &[W],
    lots: Batches,
    text_of: impl Fn(&W) -> &str + Sync + Send,
    distant: bool,
    embed: &(dyn Fn(&[String]) -> Result<V, String> + Sync),
    mut write: impl FnMut(&[W], V) -> Result<(), String>,
    suivi: &PipelineWatch<'_>,
) -> Result<PipelineStats, String> {
    let silent = Mutex::new(Vec::new());
    let embed_ms = std::sync::atomic::AtomicU64::new(0);
    let mut write_ms = 0u64;
    let (tx, rx) = std::sync::mpsc::sync_channel::<Result<(std::ops::Range<usize>, V), String>>(2);
    let suivant = std::sync::atomic::AtomicUsize::new(0);
    let issue: Result<(u64, u64), String> = std::thread::scope(|s| {
        let text_of = &text_of;
        let lots = &lots;
        let suivant = &suivant;
        let embed_ms = &embed_ms;
        match lots {
            Batches::Fixed(plages) => {
                let producteurs = std::env::var("RAG3WEAVER_EMBED_THREADS")
                    .ok()
                    .and_then(|v| v.trim().parse::<usize>().ok())
                    .filter(|n| *n > 0)
                    .unwrap_or(2)
                    .min(plages.len().max(1));
                for _ in 0..producteurs {
                    let tx = tx.clone();
                    let silent = &silent;
                    s.spawn(move || loop {
                        let i = suivant.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(plage) = plages.get(i).cloned() else { return };
                        let texts: Vec<String> = works[plage.clone()].iter().map(|w| text_of(w).to_string()).collect();
                        let t = std::time::Instant::now();
                        let continuer = appel_suivi(plage, &texts, embed, suivi, silent, |p, rendu| tx.send(rendu.map(|v| (p, v))).is_ok());
                        embed_ms.fetch_add(t.elapsed().as_millis() as u64, std::sync::atomic::Ordering::Relaxed);
                        // **Celui qui touche la carte souffle.** Voir `Embedder::distant`.
                        if !distant {
                            souffler(t.elapsed());
                        }
                        if !continuer {
                            return;
                        }
                    });
                }
            }
            // **Une carte que l'écran partage : un seul producteur.** Deux
            // fils qui soumettent chacun leur lot se recouvrent, et le trou
            // de l'un est la rafale de l'autre. Le lot se taille au moment de
            // partir, sur la durée du précédent (`crate::burst`).
            Batches::Paced { lens, budget, settings } => {
                let tx = tx.clone();
                let silent = &silent;
                s.spawn(move || {
                    let mut gate = BurstGate::new(BurstPacer::new(*settings, budget.max_chars));
                    let mut start = 0usize;
                    while start < lens.len() {
                        let plage = burst::next_paced_batch(lens, start, *budget, gate.budget());
                        start = plage.end;
                        let texts: Vec<String> = works[plage.clone()].iter().map(|w| text_of(w).to_string()).collect();
                        gate.wait();
                        let t = std::time::Instant::now();
                        let continuer = appel_suivi(plage.clone(), &texts, embed, suivi, silent, |p, rendu| tx.send(rendu.map(|v| (p, v))).is_ok());
                        let took = t.elapsed();
                        embed_ms.fetch_add(took.as_millis() as u64, std::sync::atomic::Ordering::Relaxed);
                        gate.done(lens[plage.clone()].iter().sum(), took);
                        if !continuer {
                            return;
                        }
                    }
                });
            }
        }
        drop(tx);
        for message in rx {
            let (plage, v) = message?;
            let t = std::time::Instant::now();
            write(&works[plage], v)?;
            write_ms += t.elapsed().as_millis() as u64;
        }
        if let Some(now) = suivi.now {
            *now.lock().unwrap_or_else(|p| p.into_inner()) = None;
        }
        Ok((embed_ms.load(std::sync::atomic::Ordering::Relaxed), write_ms))
    });
    let (embed_ms, write_ms) = issue?;
    Ok(PipelineStats { embed_ms, write_ms, silent: silent.into_inner().unwrap_or_else(|p| p.into_inner()) })
}

impl Node for EmbedNode {
    fn name(&self) -> &str {
        &self.name
    }
    fn node_type(&self) -> &'static str {
        "EmbedNode"
    }
    fn node_config(&self) -> Option<Box<dyn Any + Send>> {
        Some(Box::new(serde_json::json!({
            "gpu_batch_size": self.gpu_batch_size,
            "text_field": self.text_field,
            "embedding_col": self.embedding_col,
            "sparse_col": self.sparse_col,
        })))
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::EmbedNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::EmbedNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let mut items: Vec<EntityRecord> = ctx.take_input("entities")
            .and_then(|pv| pv.take::<BatchPayload>())
            .and_then(|bp| bp.take::<EntityRecord>())
            .ok_or("EmbedNode: missing 'entities' input")?;

        let conn = ctx.service::<Arc<dyn DbConnection>>("conn").cloned()
            .ok_or("EmbedNode: 'conn' service not registered")?;
        let dialect = ctx.service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect").cloned()
            .ok_or("EmbedNode: 'dialect' service not registered")?;
        let embedder = ctx.service::<Arc<dyn Embedder>>("embedder").cloned()
            .ok_or("EmbedNode: 'embedder' service not registered")?;
        let embedding_dim = ctx.service::<usize>("embedding_dim").copied()
            .ok_or("EmbedNode: 'embedding_dim' service not registered")?;
        // Le suivi d'une indexation, quand elle en donne un : l'arrêt entre deux
        // appels, le lot en cours, les morceaux sans réponse.
        let watch = ctx.service::<Arc<EmbedWatch>>(SERVICE_EMBED_WATCH).cloned();

        // **Le stockage du modèle courant, résolu depuis la méta** (7 septembre
        // 2026). Un index porte plusieurs modèles ; celui-ci écrit dans sa
        // colonne et juge la fraîcheur par son marqueur. Sans catalogue — le
        // montage minimal d'un test — on garde `embedding_col` et `_embed_hash`.
        let models = ctx
            .service::<Vec<crate::embedding_storage::EmbeddingModelEntry>>("embedding_models")
            .cloned();
        let slug = ctx.service::<String>("embedding_slug").cloned();
        let current_entry = match (&models, &slug) {
            (Some(m), Some(s)) => Some(m.iter().find(|e| e.slug() == *s).cloned().ok_or_else(|| {
                format!("EmbedNode: {}", crate::embedding_storage::unavailable_message(s, m))
            })?),
            _ => None,
        };
        // La dimension est celle du modèle, pas d'une config globale.
        let embedding_dim = current_entry.as_ref().map(|e| e.dim).unwrap_or(embedding_dim);
        let default_col = self.embedding_col.clone();
        let storage_for = |chunk_table: &str| -> (String, String) {
            match &current_entry {
                Some(e) => {
                    let s = crate::embedding_storage::VectorStorage::resolve(chunk_table, e);
                    (s.column, s.marker)
                }
                None => (default_col.clone(), "_embed_hash".to_string()),
            }
        };
        // **The shared texts** (lot L2a, `crate::shared_text`) : in a chunk table that shares
        // its texts, every vector written on a chunk goes to its text too, where the text has
        // none ; a text that carries one spares the model ; a text met twice goes once.
        let shared_tables = ctx
            .service::<crate::shared_text::SharedTextTables>(crate::shared_text::SERVICE_SHARED_TEXT_TABLES)
            .cloned()
            .unwrap_or_default();
        let write_all = |table: &str, col: &str, marker: &str, items: Vec<CypherValue>| -> Result<(), String> {
            let for_texts = current_entry
                .as_ref()
                .filter(|_| shared_tables.contains(table))
                .map(|e| (crate::shared_text::text_storage(table, e).column, items.clone()));
            write_vectors(conn.as_ref(), dialect.as_ref(), table, col, marker, items)?;
            if let Some((column, items)) = for_texts {
                crate::shared_text::set_text_vectors(conn.as_ref(), dialect.as_ref(), table, &column, items)?;
            }
            Ok(())
        };
        let has_sparse_svc = ctx.service::<bool>("has_sparse").copied().unwrap_or(false);
        let has_dual_svc = ctx.service::<bool>("has_dual").copied().unwrap_or(false);
        let sparse_embedder = ctx.service::<Arc<dyn SparseEmbedder>>("sparse_embedder").cloned();
        let dual_embedder = ctx.service::<Arc<dyn DualEmbedder>>("dual_embedder").cloned();

        // Per-entity signals: read from entity_configs if available, fallback to self.signals.
        let entity_configs = ctx.service::<HashMap<String, crate::config::EntityConfig>>("entity_configs").cloned();
        let resolve_signals = |entity_name: &str| -> search::SearchSignals {
            entity_configs.as_ref()
                .and_then(|cfgs| cfgs.get(entity_name))
                .map(|ec| ec.signals)
                .unwrap_or(self.signals)
        };

        // Build work items from chunk entities, grouped by per-entity signals
        let mut dense_works: Vec<SimpleEmbedWork> = Vec::new();
        let mut sparse_works: Vec<SimpleEmbedWork> = Vec::new();
        let mut dual_works: Vec<SimpleEmbedWork> = Vec::new();

        for rec in &mut items {
            let uuid = rec
                .entity_ref
                .ready()
                .map_err(|e| format!("embed ref resolution failed: {e}"))?;

            let embed_text = match rec.data.get(&self.text_field).and_then(|v| v.as_str()) {
                Some(t) if !t.is_empty() => t.to_string(),
                _ => {
                    // Rien à embarquer : sauté, et compté pour le journal de
                    // l'indexation (la dette ne le compte plus, voir
                    // `SchemaDialect::reclamer_chunks_sans_marqueur`).
                    if let Some(w) = &watch {
                        w.empty.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }
                    continue;
                }
            };
            let text_hash = rec.data.get("_text_hash")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| content_hash(&embed_text));

            // Resolve signals for the parent entity (chunk entity_name is "{Parent}_Chunk")
            let parent_entity = rec.entity_name.strip_suffix("_Chunk").unwrap_or(&rec.entity_name);
            let signals = resolve_signals(parent_entity);
            let want_vector = signals.vector();
            let want_sparse = signals.sparse() && has_sparse_svc;

            if has_dual_svc && want_vector && want_sparse && dual_embedder.is_some() {
                dual_works.push(SimpleEmbedWork {
                    uuid: uuid.clone(),
                    text: embed_text,
                    text_hash,
                    entity_name: rec.entity_name.clone(),
                });
            } else {
                if want_vector {
                    dense_works.push(SimpleEmbedWork {
                        uuid: uuid.clone(),
                        text: embed_text.clone(),
                        text_hash: text_hash.clone(),
                        entity_name: rec.entity_name.clone(),
                    });
                }
                if want_sparse && sparse_embedder.is_some() {
                    sparse_works.push(SimpleEmbedWork {
                        uuid: uuid.clone(),
                        text: embed_text,
                        text_hash,
                        entity_name: rec.entity_name.clone(),
                    });
                }
            }
        }

        // ── Idempotence: skip chunks whose text hasn't changed ──
        let all_uuids: HashSet<&str> = dense_works.iter()
            .chain(sparse_works.iter())
            .chain(dual_works.iter())
            .map(|w| w.uuid.as_str())
            .collect();

        // Un marqueur par signal : `_embed_hash` pour le dense, `_sparse_hash`
        // pour le sparse. Un chunk peut être à jour pour l'un et devoir l'autre.
        let mut hash_dense: HashMap<String, String> = HashMap::new();
        let mut hash_sparse: HashMap<String, String> = HashMap::new();
        let enrich = matches!(self.mode, EmbedMode::Enrich | EmbedMode::Compute);
        // Hors du verrou : aucun accès à la connexion, pas même pour nommer.
        let sans_base = self.mode == EmbedMode::Compute;
        // En mode Enrich, rien n'est en base : tout est à faire.
        if !enrich && !all_uuids.is_empty() {
            let mut by_entity: HashMap<&str, Vec<&str>> = HashMap::new();
            for w in dense_works.iter().chain(sparse_works.iter()).chain(dual_works.iter()) {
                by_entity.entry(&w.entity_name).or_default().push(&w.uuid);
            }
            for (entity_name, uuids) in &by_entity {
                let unique: HashSet<&&str> = uuids.iter().collect();
                let items_param = CypherValue::List(
                    unique.iter().map(|&&u| {
                        let mut m = BTreeMap::new();
                        m.insert("uuid".into(), CypherValue::String(u.to_string()));
                        CypherValue::Map(m)
                    }).collect()
                );
                let dialect = ctx.service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect")
                    .ok_or("EmbedNode: 'dialect' service not registered")?;
                let (_, marker) = storage_for(entity_name);
                let cypher = dialect.embed_check_hashes(entity_name, &marker);
                if let Ok(result) = conn.execute_with_params(
                    &cypher,
                    &[QueryParam { name: "items".into(), value: items_param }],
                ) {
                    for row in &result.rows {
                        let Some(uuid) = row.first().and_then(|v| v.as_str()) else { continue };
                        // Vide vaut absent : c'est la valeur qu'un chunk neuf
                        // porte à sa naissance. Nul aussi : la colonne d'un
                        // modèle ajouté après coup n'existe pas sur les lignes
                        // d'avant, et un chunk inséré sans elle la laisse nulle.
                        if let Some(h) = row.get(1).and_then(|v| v.as_str()).filter(|h| !h.is_empty()) {
                            hash_dense.insert(uuid.to_string(), h.to_string());
                        }
                        if let Some(h) = row.get(2).and_then(|v| v.as_str()).filter(|h| !h.is_empty()) {
                            hash_sparse.insert(uuid.to_string(), h.to_string());
                        }
                    }
                }
            }
        }

        // **Chaque signal juge par son propre marqueur.** Un seul les jugeait
        // tous les trois : un chunk embarqué en dense était donc réputé fait
        // pour le sparse aussi, et n'y passait jamais. C'est le défaut que la
        // colonne `_sparse_hash` du schéma v3 existe pour supprimer.
        let a_jour = |carte: &HashMap<String, String>, uuid: &str, texte: &str| -> bool {
            carte.get(uuid).is_some_and(|pose| pose == texte)
        };
        let dense_a_faire = |w: &SimpleEmbedWork| !a_jour(&hash_dense, &w.uuid, &w.text_hash);
        let sparse_a_faire = |w: &SimpleEmbedWork| !a_jour(&hash_sparse, &w.uuid, &w.text_hash);

        let pre_filter = dense_works.len() + sparse_works.len() + dual_works.len();
        dense_works.retain(dense_a_faire);
        sparse_works.retain(sparse_a_faire);

        // **Un vecteur connu ne se recalcule pas** : la mise de côté avant
        // purge rend ceux des chunks d'une ligne reparue identique — même
        // modèle, même texte (`_text_hash`), même dimension. Le creux, qui ne
        // se relit pas dans l'index, est recalculé ; le dual aussi, puisqu'il
        // rend les deux d'un coup.
        let mut known_dense: Vec<(String, String, String, Vec<f32>)> = Vec::new();
        if let (Some(known), Some(entry)) = (
            ctx.service::<Arc<crate::catalog::KnownVectors>>(crate::catalog::SERVICE_KNOWN_VECTORS).cloned(),
            current_entry.as_ref(),
        ) {
            if known.slug == entry.slug() {
                dense_works.retain(|w| match known.by_chunk.get(&w.uuid) {
                    Some((hash, vector)) if hash == &w.text_hash && vector.len() == embedding_dim => {
                        known_dense.push((w.uuid.clone(), w.text_hash.clone(), w.entity_name.clone(), vector.clone()));
                        false
                    }
                    _ => true,
                });
            }
        }
        // **A vector already computed for the same text is reused** (21 November 2026) :
        // a chunk whose `_text_hash` another chunk of the same table carries, with a
        // vector valid for this model, takes that vector without the model. A view of a
        // worktree renders new chunks for unchanged files ; a copied or moved file too.
        // One query per table and pass, the fingerprints as a parameter. The vector is
        // still written (the same `SET` as a computed one) : only the model is spared.
        let mut reused_dense: Vec<(String, String, String, Vec<f32>)> = Vec::new();
        if !enrich && !dense_works.is_empty() {
            let mut wanted: HashMap<String, HashSet<String>> = HashMap::new();
            for w in dense_works.iter().filter(|w| !w.text_hash.is_empty()) {
                wanted.entry(w.entity_name.clone()).or_default().insert(w.text_hash.clone());
            }
            let as_vector = |v: &CypherValue| -> Option<Vec<f32>> {
                match v {
                    CypherValue::List(items) => items
                        .iter()
                        .map(|x| match x {
                            CypherValue::Float(f) => Some(*f as f32),
                            CypherValue::Int(i) => Some(*i as f32),
                            _ => None,
                        })
                        .collect(),
                    _ => None,
                }
            };
            let mut found: HashMap<(String, String), Vec<f32>> = HashMap::new();
            for (entity_name, hashes) in &wanted {
                let (col, marker) = storage_for(entity_name);
                let Some(cypher) = dialect.embed_find_by_hash(entity_name, &col, &marker) else { continue };
                // In packets : about a second per 20 000 fingerprints on 161 873 chunks.
                let hashes: Vec<&String> = hashes.iter().collect();
                for packet in hashes.chunks(REUSE_PACKET) {
                    let list = CypherValue::List(packet.iter().map(|h| CypherValue::String((*h).clone())).collect());
                    let Ok(result) = conn.execute_with_params(&cypher, &[QueryParam { name: "hashes".into(), value: list }]) else { continue };
                    for row in &result.rows {
                        let (Some(hash), Some(vector)) = (row.first().and_then(|v| v.as_str()), row.get(1).and_then(as_vector)) else { continue };
                        if vector.len() == embedding_dim {
                            found.entry((entity_name.clone(), hash.to_string())).or_insert(vector);
                        }
                    }
                }
            }
            dense_works.retain(|w| match found.get(&(w.entity_name.clone(), w.text_hash.clone())) {
                Some(vector) => {
                    reused_dense.push((w.uuid.clone(), w.text_hash.clone(), w.entity_name.clone(), vector.clone()));
                    false
                }
                None => true,
            });
        }
        ctx.metric("dense_reused", reused_dense.len() as f64);
        if !reused_dense.is_empty() {
            let mut groups: HashMap<String, Vec<CypherValue>> = HashMap::new();
            for (uuid, hash, entity_name, vector) in reused_dense {
                let mut map = BTreeMap::new();
                map.insert("uuid".into(), CypherValue::String(uuid));
                map.insert("hash".into(), CypherValue::String(hash));
                map.insert("emb".into(), CypherValue::List(vector.iter().map(|&f| CypherValue::Float(f as f64)).collect()));
                groups.entry(entity_name).or_default().push(CypherValue::Map(map));
            }
            for (entity_name, items) in groups {
                let (col, marker) = storage_for(&entity_name);
                write_all(&entity_name, &col, &marker, items)?;
            }
        }
        // **A text that already carries its vector spares the model** (lot L2a) : the chunk
        // takes it like a known vector.
        if !sans_base && !shared_tables.is_empty() && !dense_works.is_empty() {
            if let Some(entry) = current_entry.as_ref() {
                let mut wanted: HashMap<String, Vec<String>> = HashMap::new();
                for w in dense_works.iter().filter(|w| !w.text_hash.is_empty() && shared_tables.contains(w.entity_name.as_str())) {
                    wanted.entry(w.entity_name.clone()).or_default().push(w.text_hash.clone());
                }
                let mut found: HashMap<(String, String), Vec<f32>> = HashMap::new();
                for (table, mut hashes) in wanted {
                    hashes.sort();
                    hashes.dedup();
                    let column = crate::shared_text::text_storage(&table, entry).column;
                    for (hash, vector) in crate::shared_text::text_vectors(conn.as_ref(), dialect.as_ref(), &table, &column, &hashes)? {
                        if vector.len() == embedding_dim {
                            found.insert((table.clone(), hash), vector);
                        }
                    }
                }
                let before = known_dense.len();
                dense_works.retain(|w| match found.get(&(w.entity_name.clone(), w.text_hash.clone())) {
                    Some(vector) => {
                        known_dense.push((w.uuid.clone(), w.text_hash.clone(), w.entity_name.clone(), vector.clone()));
                        false
                    }
                    None => true,
                });
                ctx.metric("dense_from_texts", (known_dense.len() - before) as f64);
            }
        }
        // Le dual produit les deux : il repasse si **l'un des deux** manque.
        dual_works.retain(|w| dense_a_faire(w) || sparse_a_faire(w));
        let skipped = pre_filter - (dense_works.len() + sparse_works.len() + dual_works.len());

        ctx.metric("entities", items.len() as f64);
        ctx.metric("dense", dense_works.len() as f64);
        ctx.metric("sparse", sparse_works.len() as f64);
        ctx.metric("dual", dual_works.len() as f64);
        ctx.metric("skipped_unchanged", skipped as f64);

        // Les vecteurs gardés en mémoire (mode Enrich), par uuid.
        let mut dense_done: HashMap<String, Vec<f32>> = HashMap::new();
        let mut sparse_done: HashMap<String, SparseVector> = HashMap::new();

        // Les vecteurs connus se posent comme des vecteurs calculés : avec la
        // ligne en mode Enrich, par `embed_set` (vecteur et marqueur ensemble)
        // sinon.
        ctx.metric("dense_known", known_dense.len() as f64);
        if enrich {
            for (uuid, _, _, vector) in known_dense {
                dense_done.insert(uuid, vector);
            }
        } else if !known_dense.is_empty() {
            let mut groups: HashMap<String, Vec<CypherValue>> = HashMap::new();
            for (uuid, hash, entity_name, vector) in known_dense {
                let mut map = BTreeMap::new();
                map.insert("uuid".into(), CypherValue::String(uuid));
                map.insert("hash".into(), CypherValue::String(hash));
                map.insert("emb".into(), CypherValue::List(vector.iter().map(|&f| CypherValue::Float(f as f64)).collect()));
                groups.entry(entity_name).or_default().push(CypherValue::Map(map));
            }
            for (entity_name, items) in groups {
                let (col, marker) = storage_for(&entity_name);
                write_all(&entity_name, &col, &marker, items)?;
            }
        }

        // **A text met twice in the pass goes once to the model** (lot L2a) : its twins take the
        // vector computed for the first.
        let mut twins: Vec<(String, String, String)> = Vec::new();
        let mut computed: HashMap<(String, String), Vec<f32>> = HashMap::new();
        if !shared_tables.is_empty() {
            let mut first: HashSet<(String, String)> = HashSet::new();
            dense_works.retain(|w| {
                if w.text_hash.is_empty() || !shared_tables.contains(w.entity_name.as_str()) || first.insert((w.entity_name.clone(), w.text_hash.clone())) {
                    return true;
                }
                twins.push((w.uuid.clone(), w.text_hash.clone(), w.entity_name.clone()));
                false
            });
            ctx.metric("dense_twins", twins.len() as f64);
        }

        // ── Dense embedding (GPU mini-batches) ──
        if !dense_works.is_empty() {
            // **Par longueur, pour que le lot ne rembourre presque rien.** Le
            // tokenizer rembourre au plus long du lot ; dans l'ordre d'arrivée un
            // lot mêle des chunks de 50 et de 1000 caractères et la carte calcule
            // les blancs — mesuré le 6 septembre 2026 sur `src/dataflow`. Stable :
            // les résultats se relisent par position.
            dense_works.sort_by_key(|w| w.text.len());
            let lens: Vec<usize> = dense_works.iter().map(|w| w.text.len()).collect();
            // **En pipeline** : la carte calcule le lot suivant pendant que ce
            // fil écrit le précédent en base. Mesuré le 6 septembre 2026 : la
            // carte était à 36 % en moyenne pendant une ingestion, le reste
            // du temps elle attendait le JSON et les écritures.
            let plages = burst::plan(&lens, embedder.budget_conseille(), self.gpu_batch_size, !embedder.distant());
            let embed_dense = |texts: &[String]| embedder.embed(texts).map_err(|e| format!("dense embedding failed: {e}"));
            let nommer = |i: usize| if sans_base { nom_provisoire(&dense_works[i].entity_name, &dense_works[i].uuid) } else { nom_du_morceau(conn.as_ref(), dialect.as_ref(), entity_configs.as_ref(), &dense_works[i].entity_name, &dense_works[i].uuid) };
            let suivi = PipelineWatch { stop: watch.as_ref().map(|w| &*w.stop), now: watch.as_ref().map(|w| &w.now), name: Some(&nommer) };
            let stats = embed_pipeline_suivi(&dense_works, plages, |w| &w.text, embedder.distant(), &embed_dense, |chunk, vectors| {
                if vectors.len() != chunk.len() {
                    return Err(format!(
                        "embedder returned {} vectors for {} texts",
                        vectors.len(), chunk.len()
                    ));
                }
                if !twins.is_empty() {
                    for (work, vector) in chunk.iter().zip(vectors.iter()) {
                        computed.insert((work.entity_name.clone(), work.text_hash.clone()), vector.clone());
                    }
                }
                if enrich {
                    for (work, vector) in chunk.iter().zip(vectors.into_iter()) {
                        if vector.len() != embedding_dim {
                            return Err(format!("embedding dimension mismatch: expected {}, got {}", embedding_dim, vector.len()));
                        }
                        dense_done.insert(work.uuid.clone(), vector);
                    }
                    return Ok(());
                }

                // Group by entity_name for batch UNWIND
                let mut groups: HashMap<&str, Vec<(&SimpleEmbedWork, &Vec<f32>)>> = HashMap::new();
                for (work, vector) in chunk.iter().zip(vectors.iter()) {
                    if vector.len() != embedding_dim {
                        return Err(format!(
                            "embedding dimension mismatch: expected {}, got {}",
                            embedding_dim, vector.len()
                        ));
                    }
                    groups.entry(&work.entity_name).or_default().push((work, vector));
                }

                for (entity_name, group) in &groups {
                    let items_param = CypherValue::List(
                        group.iter().map(|(work, vec)| {
                            let mut map = BTreeMap::new();
                            map.insert("uuid".into(), CypherValue::String(work.uuid.clone()));
                            map.insert("hash".into(), CypherValue::String(work.text_hash.clone()));
                            map.insert("emb".into(), CypherValue::List(
                                vec.iter().map(|&f| CypherValue::Float(f as f64)).collect(),
                            ));
                            CypherValue::Map(map)
                        }).collect(),
                    );

                    let (col, marker) = storage_for(entity_name);
                    let CypherValue::List(items) = items_param else { unreachable!("bâti comme une liste juste au-dessus") };
                    write_all(entity_name, &col, &marker, items)?;
                }
                Ok(())
            }, &suivi)?;
            relever_les_muets(ctx, watch.as_deref(), &stats.silent, &embedder.timeout(), |i| (dense_works[i].uuid.clone(), nommer(i)));
            // The chunks the model truncated, named for the index journal (19 November 2026).
            if let Some(w) = watch.as_deref() {
                let cut: Vec<(String, String)> = (0..dense_works.len())
                    .filter(|&i| embedder.was_truncated(&dense_works[i].text))
                    .map(|i| (dense_works[i].uuid.clone(), nommer(i)))
                    .collect();
                w.truncated.lock().unwrap_or_else(|p| p.into_inner()).extend(cut);
            }
            ctx.metric("model_ms", stats.embed_ms as f64);
            ctx.metric("write_ms", stats.write_ms as f64);
        }
        if !twins.is_empty() {
            let mut groups: HashMap<String, Vec<CypherValue>> = HashMap::new();
            for (uuid, hash, entity_name) in twins {
                let Some(vector) = computed.get(&(entity_name.clone(), hash.clone())) else { continue };
                if enrich {
                    dense_done.insert(uuid, vector.clone());
                    continue;
                }
                groups.entry(entity_name).or_default().push(CypherValue::Map(BTreeMap::from([
                    ("uuid".to_string(), CypherValue::String(uuid)),
                    ("hash".to_string(), CypherValue::String(hash)),
                    ("emb".to_string(), CypherValue::List(vector.iter().map(|&f| CypherValue::Float(f as f64)).collect())),
                ])));
            }
            for (entity_name, items) in groups {
                let (col, marker) = storage_for(&entity_name);
                write_all(&entity_name, &col, &marker, items)?;
            }
        }

        // ── Sparse embedding (GPU mini-batches) → insert into SparseHandle ──
        let sparse_handles = ctx.service::<HashMap<String, Arc<sparse_vector::handle::SparseHandle>>>("sparse_handles").cloned();
        if !sparse_works.is_empty() {
            if let Some(ref sparse_emb) = sparse_embedder {
                // **Par longueur, pour que le lot ne rembourre presque rien.** Le
                // tokenizer rembourre au plus long du lot ; dans l'ordre d'arrivée un
                // lot mêle des chunks de 50 et de 1000 caractères et la carte calcule
                // les blancs — mesuré le 6 septembre 2026 sur `src/dataflow`. Stable :
                // les résultats se relisent par position.
                sparse_works.sort_by_key(|w| w.text.len());
                let lens: Vec<usize> = sparse_works.iter().map(|w| w.text.len()).collect();
                let plages = burst::plan(&lens, embedder.budget_conseille(), self.gpu_batch_size, !sparse_emb.distant());
                let appel = |texts: &[String]| sparse_emb.embed_sparse(texts).map_err(|e| format!("sparse embedding failed: {e}"));
                let nommer = |i: usize| if sans_base { nom_provisoire(&sparse_works[i].entity_name, &sparse_works[i].uuid) } else { nom_du_morceau(conn.as_ref(), dialect.as_ref(), entity_configs.as_ref(), &sparse_works[i].entity_name, &sparse_works[i].uuid) };
                let suivi = PipelineWatch { stop: watch.as_ref().map(|w| &*w.stop), now: watch.as_ref().map(|w| &w.now), name: Some(&nommer) };
                let stats = embed_pipeline_suivi(&sparse_works, plages, |w| &w.text, sparse_emb.distant(), &appel, |chunk, sparse_vecs| {
                    if sparse_vecs.len() != chunk.len() {
                        return Err(format!(
                            "sparse embedder returned {} vectors for {} texts",
                            sparse_vecs.len(), chunk.len()
                        ));
                    }
                    if enrich {
                        for (work, sv) in chunk.iter().zip(sparse_vecs.into_iter()) {
                            sparse_done.insert(work.uuid.clone(), sv);
                        }
                        return Ok(());
                    }

                    let mut groups: HashMap<&str, Vec<(&SimpleEmbedWork, &SparseVector)>> =
                        HashMap::new();
                    for (work, sv) in chunk.iter().zip(sparse_vecs.iter()) {
                        groups.entry(&work.entity_name).or_default().push((work, sv));
                    }

                    for (entity_name, group) in &groups {
                        // Même inversion qu'au chemin sparse pur, même
                        // correction : on lit le décalage sans rien poser.
                        //
                        // **Mais ici elle ne suffit pas**, et il faut le dire :
                        // sur le chemin dual, l'écriture dense pose le *même*
                        // `_embed_hash` un peu plus bas. Un vecteur sparse
                        // perdu reste donc marqué par le dense. Un marqueur
                        // unique ne peut pas répondre séparément « dense
                        // prêt ? » et « sparse prêt ? » — c'est ce que les
                        // quatre disponibilités vont demander, et ça réclame
                        // une seconde colonne. Migration, donc décision.
                        let items: Vec<(String, String, &SparseVector)> =
                            group.iter().map(|(work, sv)| (work.uuid.clone(), work.text_hash.clone(), *sv)).collect();
                        poser_le_creux(conn.as_ref(), dialect.as_ref(), sparse_handles.as_ref(), entity_name, &items)?;
                    }
                    Ok(())
                }, &suivi)?;
                relever_les_muets(ctx, watch.as_deref(), &stats.silent, &embedder.timeout(), |i| (sparse_works[i].uuid.clone(), nommer(i)));
            ctx.metric("model_ms", stats.embed_ms as f64);
            ctx.metric("write_ms", stats.write_ms as f64);
            }
        }

        // ── Dual embedding (GPU mini-batches) ──
        if !dual_works.is_empty() {
            if let Some(ref dual_emb) = dual_embedder {
                let mut dense_results: Vec<(&SimpleEmbedWork, Vec<f32>)> = Vec::with_capacity(dual_works.len());
                let mut sparse_results: Vec<(&SimpleEmbedWork, SparseVector)> = Vec::with_capacity(dual_works.len());

                // **Par longueur, pour que le lot ne rembourre presque rien.** Le

                // tokenizer rembourre au plus long du lot ; dans l'ordre d'arrivée un

                // lot mêle des chunks de 50 et de 1000 caractères et la carte calcule

                // les blancs — mesuré le 6 septembre 2026 sur `src/dataflow`. Stable :

                // les résultats se relisent par position.

                dual_works.sort_by_key(|w| w.text.len());

                let lens: Vec<usize> = dual_works.iter().map(|w| w.text.len()).collect();
                let plages = burst::plan(&lens, embedder.budget_conseille(), self.gpu_batch_size, !dual_emb.distant());
                let appel = |texts: &[String]| dual_emb.embed_dual(texts).map_err(|e| format!("dual embed failed: {e}"));
                let nommer = |i: usize| if sans_base { nom_provisoire(&dual_works[i].entity_name, &dual_works[i].uuid) } else { nom_du_morceau(conn.as_ref(), dialect.as_ref(), entity_configs.as_ref(), &dual_works[i].entity_name, &dual_works[i].uuid) };
                let suivi = PipelineWatch { stop: watch.as_ref().map(|w| &*w.stop), now: watch.as_ref().map(|w| &w.now), name: Some(&nommer) };
                let stats = embed_pipeline_suivi(&dual_works, plages, |w| &w.text, dual_emb.distant(), &appel, |chunk, (dense_vecs, sparse_vecs)| {
                    if dense_vecs.len() != chunk.len() || sparse_vecs.len() != chunk.len() {
                        return Err(format!(
                            "dual embedder returned {}/{} vectors for {} texts",
                            dense_vecs.len(), sparse_vecs.len(), chunk.len()
                        ));
                    }

                    let base_idx = dense_results.len();
                    for (i, (dense, sparse)) in
                        dense_vecs.into_iter().zip(sparse_vecs.into_iter()).enumerate()
                    {
                        dense_results.push((&dual_works[base_idx + i], dense));
                        sparse_results.push((&dual_works[base_idx + i], sparse));
                    }
                    Ok(())
                }, &suivi)?;
                relever_les_muets(ctx, watch.as_deref(), &stats.silent, &embedder.timeout(), |i| (dual_works[i].uuid.clone(), nommer(i)));
            ctx.metric("model_ms", stats.embed_ms as f64);
            ctx.metric("write_ms", stats.write_ms as f64);

                if enrich {
                    for (work, dense) in dense_results.drain(..) {
                        if dense.len() != embedding_dim {
                            return Err(format!("embedding dimension mismatch: expected {}, got {}", embedding_dim, dense.len()));
                        }
                        dense_done.insert(work.uuid.clone(), dense);
                    }
                    for (work, sparse) in sparse_results.drain(..) {
                        sparse_done.insert(work.uuid.clone(), sparse);
                    }
                }

                // UNWIND dense (sets embedding + _embed_hash)
                {
                    let mut groups: HashMap<&str, Vec<(&SimpleEmbedWork, &Vec<f32>)>> = HashMap::new();
                    for (work, vec) in &dense_results {
                        if vec.len() != embedding_dim {
                            return Err(format!(
                                "embedding dimension mismatch: expected {}, got {}",
                                embedding_dim, vec.len()
                            ));
                        }
                        groups.entry(&work.entity_name).or_default().push((work, vec));
                    }

                    for (entity_name, group) in &groups {
                        let items_param = CypherValue::List(
                            group.iter().map(|(work, vec)| {
                                let mut map = BTreeMap::new();
                                map.insert("uuid".into(), CypherValue::String(work.uuid.clone()));
                                map.insert("hash".into(), CypherValue::String(work.text_hash.clone()));
                                map.insert("emb".into(), CypherValue::List(
                                    vec.iter().map(|&f| CypherValue::Float(f as f64)).collect(),
                                ));
                                CypherValue::Map(map)
                            }).collect(),
                        );

                        let (col, marker) = storage_for(entity_name);
                        let CypherValue::List(items) = items_param else { unreachable!("bâti comme une liste juste au-dessus") };
                        write_all(entity_name, &col, &marker, items)?;
                    }
                }

                // Insert sparse into SparseHandle (offsets resolved via MATCH)
                {
                    let mut groups: HashMap<&str, Vec<(&SimpleEmbedWork, &SparseVector)>> =
                        HashMap::new();
                    for (work, sv) in &sparse_results {
                        groups.entry(&work.entity_name).or_default().push((work, sv));
                    }

                    for (entity_name, group) in &groups {
                        // Get offsets for each uuid
                        // Le même helper que le chemin sparse simple : le marqueur
                        // `_sparse_hash` est posé après le vecteur. Il manquait ici,
                        // et chaque passe recalculait le morceau (12 octobre).
                        let items: Vec<(String, String, &SparseVector)> =
                            group.iter().map(|(work, sv)| (work.uuid.clone(), work.text_hash.clone(), *sv)).collect();
                        poser_le_creux(conn.as_ref(), dialect.as_ref(), sparse_handles.as_ref(), entity_name, &items)?;
                    }
                }
            }
        }

        // **Les vecteurs s'attachent aux enregistrements** (mode Enrich) :
        // le marqueur dans `data`, le vecteur à côté, et l'insertion qui
        // suit pose tout avec la ligne.
        if enrich {
            let mut attaches = 0usize;
            for rec in &mut items {
                let Some(uuid) = rec.data.get("_uuid").and_then(|v| v.as_str()).map(|s| s.to_string()) else { continue };
                // Par `get` et non `remove` : un uuid en double dans le lot
                // (la dernière occurrence gagne à l'insertion) doit être
                // enrichi à chaque occurrence, sinon c'est la nue qui reste.
                let dense = dense_done.get(&uuid).cloned();
                let sparse = sparse_done.get(&uuid).cloned();
                if dense.is_none() && sparse.is_none() {
                    continue;
                }
                let hash = rec.data.get("_text_hash").and_then(|v| v.as_str()).map(|s| s.to_string())
                    .or_else(|| rec.data.get(&self.text_field).and_then(|v| v.as_str()).map(content_hash))
                    .unwrap_or_default();
                let vectors = rec.vectors.get_or_insert_with(Default::default);
                if let Some(values) = dense {
                    let (col, marker) = storage_for(&rec.entity_name);
                    rec.data.insert(marker, CypherValue::String(hash.clone()));
                    vectors.dense = Some(crate::records::DenseVector { column: col, values });
                }
                if let Some(sv) = sparse {
                    rec.data.insert("_sparse_hash".into(), CypherValue::String(hash));
                    vectors.sparse = Some(sv);
                }
                attaches += 1;
            }
            ctx.metric("enriched", attaches as f64);
        } else {
            // Capture undo data
            let mut undo_groups: HashMap<&str, Vec<&str>> = HashMap::new();
            for w in dense_works.iter().chain(sparse_works.iter()).chain(dual_works.iter()) {
                undo_groups.entry(&w.entity_name).or_default().push(&w.uuid);
            }
            // Le marqueur voyage avec les uuids : l'undo n'a pas de contexte
            // pour le résoudre, et remettre `_embed_hash` à nul sur un chunk
            // marqué `_embed_hash__granite_278m` ne défairait rien.
            let undo_map: HashMap<String, serde_json::Value> = undo_groups.into_iter()
                .map(|(k, v)| {
                    let (_, marker) = storage_for(k);
                    (k.to_string(), serde_json::json!({ "marker": marker, "uuids": v }))
                })
                .collect();
            if !undo_map.is_empty() {
                self.undo_data = Some(serde_json::json!(undo_map));
            }
        }

        // Store services for undo
        self.conn = Some(conn.clone());
        self.dialect = Some(dialect.clone());

        ctx.trigger("done");
        ctx.set_output("embedded", PortValue::new(
            BatchPayload::new(PortType::Entities, items),
        ));
        Ok(())
    }

    fn can_undo(&self) -> bool { true }

    fn undo_context(&self) -> Option<Box<dyn Any + Send>> {
        self.undo_data.clone().map(|v| Box::new(v) as Box<dyn Any + Send>)
    }

    fn undo(&mut self, undo_ctx: Box<dyn Any + Send>) -> Result<(), String> {
        let undo_ctx = *undo_ctx.downcast::<serde_json::Value>().map_err(|_| "bad undo ctx")?;
        let conn = self.conn.as_ref()
            .ok_or("EmbedNode undo: 'conn' not stored")?;
        let dialect = self.dialect.as_ref()
            .ok_or("EmbedNode undo: 'dialect' not stored")?;

        let groups = undo_ctx.as_object()
            .ok_or("EmbedNode undo: expected object")?;

        for (entity_name, payload) in groups {
            let marker = payload.get("marker").and_then(|m| m.as_str()).unwrap_or("_embed_hash").to_string();
            let uuid_list: Vec<&str> = payload.get("uuids").and_then(|u| u.as_array())
                .ok_or("EmbedNode undo: expected array of uuids")?
                .iter()
                .filter_map(|v| v.as_str())
                .collect();

            if uuid_list.is_empty() { continue; }

            let uuid_params = CypherValue::List(
                uuid_list.iter().map(|u| CypherValue::String(u.to_string())).collect()
            );
            // **Les deux marqueurs, ou l'undo ment à moitié.** Annuler un
            // embarquement en ne remettant que `_embed_hash` laisserait
            // `_sparse_hash` posé : le chunk serait réembarqué en dense et
            // jamais en sparse, sans que rien ne le signale.
            for colonne in [marker.as_str(), "_sparse_hash"] {
                let cypher = crate::dialect::ecriture(&**dialect, &rag3weaver_ir::Write::Mark { table: entity_name.to_string(), set: vec![(colonne.to_string(), None)] });
                conn.execute_with_params(
                    &cypher,
                    &[QueryParam { name: "uuids".into(), value: uuid_params.clone() }],
                ).map_err(|e| format!("EmbedNode undo failed: {e}"))?;
            }
        }
        Ok(())
    }
}

// ─── FlushNode ─────────────────────────────────────────────────────────────

/// Flushes Lucivy FTS indexes for configured tables.
///
/// Generic node — works with any table that has a Lucivy index.
/// Runs `CALL FLUSH_LUCIVY_INDEX('{table}')` to commit + reload the reader
/// so subsequent searches don't pay the lazy-flush cost.
///
/// **Config**: `tables` — list of table names to flush
/// **Input**: `trigger` — Empty signal (optional)
/// **Output**: `done` — Empty signal
/// **Services**: `conn` (DbConnection)
pub struct FlushNode {
    name: String,
    tables: Vec<String>,
    undo_data: Option<serde_json::Value>,
    // Les handles Rust, comme le fait déjà `SparseCommitNode`. Auparavant ce
    // nœud gardait la connexion pour rejouer `CALL FLUSH_LUCIVY_INDEX` à l'undo.
    fts_handles: Option<HashMap<String, Arc<lucivy_core::sharded_handle::ShardedHandle>>>,
}

impl FlushNode {
    pub fn new(name: impl Into<String>, tables: Vec<String>) -> Self {
        Self { name: name.into(), tables, undo_data: None, fts_handles: None }
    }
}


impl Node for FlushNode {
    fn name(&self) -> &str {
        &self.name
    }
    fn node_type(&self) -> &'static str {
        "FlushNode"
    }
    fn node_config(&self) -> Option<Box<dyn Any + Send>> {
        Some(Box::new(serde_json::json!({ "tables": self.tables })))
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::FlushNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::FlushNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        // Commit des index FTS Rust. Le repli `CALL FLUSH_LUCIVY_INDEX` est
        // débranché : il rendait un commit manqué indiscernable d'un succès,
        // puisqu'il flushait l'index C++ pendant que le nôtre restait sale.
        let fts_handles = ctx
            .service::<HashMap<String, Arc<lucivy_core::sharded_handle::ShardedHandle>>>("fts_handles")
            .cloned();

        let mut flushed: usize = 0;
        // Dans un lot en transaction : rien à valider, le tampon attend le
        // COMMIT.
        let en_lot = ctx.service::<Arc<crate::fts_tampon::TamponPleinTexte>>(crate::fts_tampon::FTS_TAMPON_SERVICE).cloned().is_some();
        for table in self.tables.iter().filter(|_| !en_lot) {
            let Some(handle) = fts_handles.as_ref().and_then(|h| h.get(table)) else {
                // Une table sans handle n'a pas d'index FTS : rien à committer.
                continue;
            };
            // Le commit est idempotent : il flush et recharge la lecture. Il garde la
            // génération du plein texte (lucivy 4.4) : `commit()` est refusé sur un
            // index étiqueté.
            // Les merges partent en tâche de fond selon la policy.
            match handle.commit_keeping_generation() {
                Ok(()) => flushed += 1,
                // Une table qui ne commite pas ne tue plus les autres : le
                // plein texte de celle-ci est perdu, et ça se dit comme tel.
                Err(e) => consigner_l_echec(
                    ctx, "FlushNode", table, 0, Disponibilites::PLEIN_TEXTE,
                    format!("commit FTS échoué : {e}"),
                ),
            }
        }

        // Capture tables for undo (re-flush)
        self.undo_data = Some(serde_json::json!(self.tables));
        self.fts_handles = fts_handles;

        ctx.metric("table_count", self.tables.len() as f64);
        ctx.metric("flushed", flushed as f64);
        ctx.trigger("done");
        Ok(())
    }

    fn can_undo(&self) -> bool { true }

    fn undo_context(&self) -> Option<Box<dyn Any + Send>> {
        self.undo_data.clone().map(|v| Box::new(v) as Box<dyn Any + Send>)
    }

    fn undo(&mut self, undo_ctx: Box<dyn Any + Send>) -> Result<(), String> {
        let undo_ctx = *undo_ctx.downcast::<serde_json::Value>().map_err(|_| "bad undo ctx")?;
        let handles = self.fts_handles.as_ref()
            .ok_or("FlushNode undo: 'fts_handles' not stored")?;

        let tables = undo_ctx.as_array()
            .ok_or("FlushNode undo: expected array of table names")?;

        // Un commit est idempotent : le rejouer est le seul « undo » qui ait un
        // sens ici (on ne dé-commite pas un index). Best-effort, comme avant,
        // mais un échec se dit : il était avalé par un `let _`.
        for t in tables {
            if let Some((table, handle)) = t.as_str().and_then(|table| handles.get(table).map(|h| (table, h))) {
                if let Err(e) = handle.commit_keeping_generation() {
                    eprintln!("[rag3weaver] FlushNode undo : le commit du plein texte de {table} échoue : {e}");
                }
            }
        }
        Ok(())
    }
}

// ─── SparseCommitNode ─────────────────────────────────────────────────────

/// Commits dirty sparse vector indexes for configured tables.
///
/// Same pattern as [`FlushNode`] for FTS — explicit commit via dataflow node.
/// Calls `handle.commit_inner()` on each configured table's `SparseHandle`.
///
/// **Config**: `tables` — list of table names to commit
/// **Input**: `trigger` — Empty signal (optional)
/// **Output**: `done` — Empty signal
/// **Services**: `sparse_handles` (HashMap<String, Arc<SparseHandle>>)
pub struct SparseCommitNode {
    name: String,
    tables: Vec<String>,
    undo_data: Option<serde_json::Value>,
    sparse_handles: Option<Arc<HashMap<String, Arc<sparse_vector::handle::SparseHandle>>>>,
}

impl SparseCommitNode {
    pub fn new(name: impl Into<String>, tables: Vec<String>) -> Self {
        Self { name: name.into(), tables, undo_data: None, sparse_handles: None }
    }
}


impl Node for SparseCommitNode {
    fn name(&self) -> &str {
        &self.name
    }
    fn node_type(&self) -> &'static str {
        "SparseCommitNode"
    }
    fn node_config(&self) -> Option<Box<dyn Any + Send>> {
        Some(Box::new(serde_json::json!({ "tables": self.tables })))
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::SparseCommitNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::SparseCommitNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let handles = ctx.service::<HashMap<String, Arc<sparse_vector::handle::SparseHandle>>>("sparse_handles").cloned()
            .ok_or("SparseCommitNode: 'sparse_handles' service not registered")?;

        let mut committed: usize = 0;
        for table in &self.tables {
            if let Some(handle) = handles.get(table) {
                handle.commit_inner()
                    .map_err(|e| format!("SparseCommitNode: commit '{table}' failed: {e}"))?;
                committed += 1;
            }
        }

        self.undo_data = Some(serde_json::json!(self.tables));
        self.sparse_handles = Some(Arc::new(handles));
        ctx.metric("table_count", self.tables.len() as f64);
        ctx.metric("committed", committed as f64);
        ctx.trigger("done");
        Ok(())
    }

    fn can_undo(&self) -> bool { true }

    fn undo_context(&self) -> Option<Box<dyn Any + Send>> {
        self.undo_data.clone().map(|v| Box::new(v) as Box<dyn Any + Send>)
    }

    fn undo(&mut self, undo_ctx: Box<dyn Any + Send>) -> Result<(), String> {
        let undo_ctx = *undo_ctx.downcast::<serde_json::Value>().map_err(|_| "bad undo ctx")?;
        let handles = self.sparse_handles.as_ref()
            .ok_or("SparseCommitNode undo: 'sparse_handles' not stored")?;

        let tables = undo_ctx.as_array()
            .ok_or("SparseCommitNode undo: expected array of table names")?;

        for t in tables {
            if let Some(table) = t.as_str() {
                if let Some(handle) = handles.get(table) {
                    handle.commit_inner().ok(); // Best-effort
                }
            }
        }
        Ok(())
    }
}

/// **The fingerprints of the chunks of `parents`**, when `chunk_table` shares its texts (lot
/// L2a, `crate::shared_text`) : read before the chunks go, the texts they leave orphan are
/// removed right after ([`crate::shared_text::remove_orphan_texts`]).
fn shared_text_hashes_before(
    ctx: &NodeContext,
    conn: &Arc<dyn DbConnection>,
    dialect: &Arc<dyn crate::dialect::SchemaDialect>,
    chunk_table: &str,
    parents: &[String],
) -> Result<Vec<String>, String> {
    let shared = ctx
        .service::<crate::shared_text::SharedTextTables>(crate::shared_text::SERVICE_SHARED_TEXT_TABLES)
        .is_some_and(|t| t.contains(chunk_table));
    if !shared || parents.is_empty() {
        return Ok(Vec::new());
    }
    crate::shared_text::hashes_of_chunks_of(conn.as_ref(), dialect.as_ref(), chunk_table, parents)
}

/// **Retirer de l'index creux les chunks des lignes `parents`**, avant de les
/// supprimer en base. Le creux ne vit que dans l'index lucistore, par offset
/// de chunk : une suppression qui ne l'en retire pas y laisse des entrées
/// orphelines (3 octobre 2026, `le_creux_d_une_ligne_retiree_quitte_l_index`),
/// et une ligne revenue y serait comptée deux fois. Rend le nombre retiré.
fn retirer_le_creux_des_chunks(
    ctx: &NodeContext,
    conn: &Arc<dyn DbConnection>,
    dialect: &Arc<dyn crate::dialect::SchemaDialect>,
    chunk_table: &str,
    parents: &[String],
) -> Result<usize, String> {
    let Some(handle) = ctx
        .service::<HashMap<String, Arc<sparse_vector::handle::SparseHandle>>>("sparse_handles")
        .and_then(|h| h.get(chunk_table))
        .cloned()
    else {
        return Ok(0);
    };
    if parents.is_empty() || handle.is_empty() {
        return Ok(0);
    }
    let list = CypherValue::List(parents.iter().map(|u| CypherValue::String(u.clone())).collect());
    let res = conn
        .execute_with_params(&dialect.select_chunk_offsets(chunk_table), &[QueryParam { name: "uuids".into(), value: list }])
        .map_err(|e| e.to_string())?;
    let mut retires = 0usize;
    for row in &res.rows {
        let Some(offset) = row.first().and_then(|v| v.as_i64()) else { continue };
        if handle.remove(offset as u64).map_err(|e| format!("sparse remove failed: {e}"))? {
            retires += 1;
        }
    }
    if retires > 0 {
        handle.commit_inner().map_err(|e| format!("sparse commit failed: {e}"))?;
    }
    Ok(retires)
}

// ─── RechunkDeleteNode ─────────────────────────────────────────────────────

/// Delete old chunks for entities about to be re-chunked.
///
/// Batch-deletes `{Entity}_Chunk` nodes by `_parent_uuid`, then passes the
/// same `Vec<EntityRecord>` through to output for downstream ChunkRecordNode.
///
/// **Input**: `entities` — `BatchPayload<EntityRecord>` (PortType::Entities)
/// **Output**: `entities` — same records (pass-through)
/// **Services**: `conn` (DbConnection)
pub struct RechunkDeleteNode {
    name: String,
}

impl RechunkDeleteNode {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}


impl Node for RechunkDeleteNode {
    fn name(&self) -> &str { &self.name }
    fn node_type(&self) -> &'static str { "RechunkDeleteNode" }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::RechunkDeleteNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::RechunkDeleteNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let items: Vec<EntityRecord> = ctx.take_input("entities")
            .and_then(|pv| pv.take::<BatchPayload>())
            .and_then(|bp| bp.take::<EntityRecord>())
            .ok_or("RechunkDeleteNode: missing 'entities' input")?;

        let conn = ctx.service::<Arc<dyn DbConnection>>("conn").cloned()
            .ok_or("RechunkDeleteNode: 'conn' service not registered")?;

        // Group by entity_name
        let mut groups: HashMap<String, Vec<String>> = HashMap::new();
        for rec in &items {
            let uuid = rec.data.get("_uuid")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            groups.entry(rec.entity_name.clone()).or_default().push(uuid);
        }

        // **Le compte par uuid, pas seulement le total.** La requête rend
        // `uuid, count(c)` : le détail était là et partait dans une somme. Il
        // sert à `UpdateResult.chunks_deleted`, qui était un zéro écrit en dur
        // — un nombre présenté comme une mesure et qui n'en était pas une.
        let par_uuid = ctx
            .service::<Arc<Mutex<HashMap<String, (usize, usize)>>>>("chunk_counts")
            .cloned();

        let mut total_deleted: usize = 0;
        for (entity_name, uuids) in &groups {
            let chunk_table = format!("{entity_name}_Chunk");
            let uuid_list = CypherValue::List(
                uuids.iter().map(|u| CypherValue::String(u.clone())).collect(),
            );
            let dialect = ctx.service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect").cloned()
                .ok_or("RechunkDeleteNode: 'dialect' service not registered")?;
            let creux = retirer_le_creux_des_chunks(ctx, &conn, &dialect, &chunk_table, uuids)?;
            ctx.metric("sparse_removed", creux as f64);
            let shared_hashes = shared_text_hashes_before(ctx, &conn, &dialect, &chunk_table, uuids)?;
            let cypher = crate::dialect::ecriture(&*dialect, &rag3weaver_ir::Write::Delete { table: chunk_table.clone(), by: "_parent_uuid".into(), cascade: true, count: true });
            oublier_la_table(ctx.service::<ProvenPresent>(PROVEN_PRESENT), &chunk_table);
            let result = conn
                .execute_with_params(
                    &cypher,
                    &[QueryParam { name: "uuids".into(), value: uuid_list }],
                )
                .map_err(|e| e.to_string())?;
            crate::shared_text::remove_orphan_texts(conn.as_ref(), dialect.as_ref(), &chunk_table, &shared_hashes)?;
            for row in &result.rows {
                let Some(cnt) = row.get(1).and_then(|v| v.as_i64()) else { continue };
                total_deleted += cnt as usize;
                if let (Some(uuid), Some(compte)) = (row.first().and_then(|v| v.as_str()), &par_uuid) {
                    compte
                        .lock()
                        .map_err(|e| format!("chunk_counts lock: {e}"))?
                        .entry(uuid.to_string())
                        .or_default()
                        .0 += cnt as usize;
                }
            }
        }

        ctx.metric("entities", items.len() as f64);
        ctx.metric("groups", groups.len() as f64);
        ctx.metric("chunks_deleted", total_deleted as f64);

        ctx.set_output("entities", PortValue::new(
            BatchPayload::new(PortType::Entities, items),
        ));
        Ok(())
    }

    // Deletes old chunks before re-chunking; undo is a no-op because
    // re-ingestion will recreate chunks from the restored entity data.
    fn can_undo(&self) -> bool { true }
}

/// **L'entité a-t-elle une table de chunks ?** Seules les entités à pipeline
/// simple et découpées en ont une ; une entité de données seules (que des
/// dérivées rassemblent) ou déclarée `chunked = false` n'en a pas, et lui
/// demander ses chunks fait échouer le groupe entier.
fn a_des_chunks(entity_configs: &HashMap<String, crate::config::EntityConfig>, entity_name: &str) -> bool {
    entity_configs
        .get(entity_name)
        .is_some_and(|c| c.has_simple_pipeline() && c.chunked != Some(false))
}

// ─── DeleteRecordNode ──────────────────────────────────────────────────────

/// Batch cascade-delete entities + their chunks from `Vec<DeleteRecord>`.
///
/// For each entity group, deletes the `{entity}_Chunk` rows, then the
/// entities themselves, removes them from node_id_cache and de-indexes them
/// from the FTS handles.
///
/// **Input**: `deletes` — `BatchPayload<DeleteRecord>` (PortType::Deletes)
/// **Output**: `done` — Empty signal
/// **Services**: `conn`, `node_id_cache`, `config`, `entity_configs`,
///              `delete_results`, optionally `fts_handles`, `event_bus`
pub struct DeleteRecordNode {
    name: String,
    undo_data: Option<serde_json::Value>,
    conn: Option<Arc<dyn DbConnection>>,
    dialect: Option<Arc<dyn crate::dialect::SchemaDialect>>,
}

impl DeleteRecordNode {
    /// Lie une connexion et un dialecte à un nœud frais, pour rejouer `undo`
    /// depuis un checkpoint sans passer par `execute()` (reprise après crash).
    /// Pendant un `execute()`, les deux sont capturés depuis les services.
    pub fn bind_services(
        &mut self,
        conn: Arc<dyn DbConnection>,
        dialect: Arc<dyn crate::dialect::SchemaDialect>,
    ) {
        self.conn = Some(conn);
        self.dialect = Some(dialect);
    }

    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), undo_data: None, conn: None, dialect: None }
    }
}


impl Node for DeleteRecordNode {
    fn name(&self) -> &str { &self.name }
    fn node_type(&self) -> &'static str { "DeleteRecordNode" }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::DeleteRecordNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::DeleteRecordNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let items: Vec<DeleteRecord> = ctx.take_input("deletes")
            .and_then(|pv| pv.take::<BatchPayload>())
            .and_then(|bp| bp.take::<DeleteRecord>())
            .ok_or("DeleteRecordNode: missing 'deletes' input")?;

        let conn = ctx.service::<Arc<dyn DbConnection>>("conn").cloned()
            .ok_or("DeleteRecordNode: 'conn' service not registered")?;
        let node_id_cache = ctx.service::<Arc<RwLock<NodeIdCache>>>("node_id_cache").cloned()
            .ok_or("DeleteRecordNode: 'node_id_cache' service not registered")?;
        let fts_handles = ctx
            .service::<HashMap<String, Arc<lucivy_core::sharded_handle::ShardedHandle>>>("fts_handles")
            .cloned();
        let config = ctx.service::<CatalogConfig>("config").cloned()
            .ok_or("DeleteRecordNode: 'config' service not registered")?;
        let entity_configs = ctx.service::<HashMap<String, crate::config::EntityConfig>>("entity_configs").cloned()
            .ok_or("DeleteRecordNode: 'entity_configs' service not registered")?;
        let results_svc = ctx.service::<Arc<Mutex<Vec<DeleteResult>>>>("delete_results").cloned()
            .ok_or("DeleteRecordNode: 'delete_results' service not registered")?;
        let fts_tampon = ctx.service::<Arc<crate::fts_tampon::TamponPleinTexte>>(crate::fts_tampon::FTS_TAMPON_SERVICE).cloned();
        let ecritures_supp = ctx.service::<crate::ecritures::Ecritures>(crate::ecritures::SERVICE).cloned();

        // Group by entity_name
        let mut groups: HashMap<String, Vec<String>> = HashMap::new();
        for rec in &items {
            groups.entry(rec.entity_name.clone()).or_default().push(rec.uuid.clone());
        }

        let dialect = ctx.service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect").cloned()
            .ok_or("DeleteRecordNode: 'dialect' service not registered")?;

        ctx.metric("items", items.len() as f64);
        ctx.metric("groups", groups.len() as f64);

        let mut all_results: Vec<DeleteResult> = Vec::new();
        let mut undo_groups: HashMap<String, Vec<BTreeMap<String, CypherValue>>> = HashMap::new();

        for (entity_name, uuids) in &groups {
            if !config.entities.contains_key(entity_name) {
                // Un groupe entier disparaissait ici : ni résultat, ni mot.
                let cause = format!("entité « {entity_name} » absente de la configuration");
                consigner_l_echec(
                    ctx, "DeleteRecordNode", entity_name, uuids.len(), Disponibilites::TOUT, cause.clone(),
                );
                for uuid in uuids {
                    all_results.push(DeleteResult {
                        uuid: uuid.clone(),
                        entity: entity_name.clone(),
                        chunks_deleted: 0,
                        relations_deleted: 0,
                        echec: Some(cause.clone()),
                    });
                }
                continue;
            }
            let derivee = config.entities.get(entity_name).is_some_and(|d| d.derived_from.is_some());
            // **Le groupe en fermeture** : un `?` dedans n'abandonne que ce
            // groupe, qui se consigne ; les autres entités du lot passent.
            let issue: Result<(), String> = (|| {
            let mut per_uuid_chunks: HashMap<String, usize> = HashMap::new();

            // Cascade-delete the entity's chunks
            if a_des_chunks(&entity_configs, entity_name) {
                let chunk_table = format!("{entity_name}_Chunk");
                let uuid_list = CypherValue::List(
                    uuids.iter().map(|u| CypherValue::String(u.clone())).collect(),
                );
                let creux = retirer_le_creux_des_chunks(ctx, &conn, &dialect, &chunk_table, uuids)?;
                ctx.metric("sparse_removed", creux as f64);
                let shared_hashes = shared_text_hashes_before(ctx, &conn, &dialect, &chunk_table, uuids)?;
                let del_chunks = crate::dialect::ecriture(&*dialect, &rag3weaver_ir::Write::Delete { table: chunk_table.clone(), by: "_parent_uuid".into(), cascade: true, count: true });
                oublier_la_table(ctx.service::<ProvenPresent>(PROVEN_PRESENT), &chunk_table);
                let result = conn
                    .execute_with_params(
                        &del_chunks,
                        &[QueryParam { name: "uuids".into(), value: uuid_list }],
                    )
                    .map_err(|e| e.to_string())?;
                crate::shared_text::remove_orphan_texts(conn.as_ref(), dialect.as_ref(), &chunk_table, &shared_hashes)?;
                for row in &result.rows {
                    if let (Some(uuid), Some(cnt)) = (
                        row.get(0).and_then(|v| v.as_str()),
                        row.get(1).and_then(|v| v.as_i64()),
                    ) {
                        *per_uuid_chunks.entry(uuid.to_string()).or_default() += cnt as usize;
                    }
                }
            }

            // Read full entity data before delete (for undo + existence check)
            let uuid_list = CypherValue::List(
                uuids.iter().map(|u| CypherValue::String(u.clone())).collect(),
            );
            let existing: HashSet<String> = {
                let read = conn.execute_with_params(
                    &dialect.select_entity_all_by_uuids(entity_name),
                    &[QueryParam { name: "uuids".into(), value: uuid_list.clone() }],
                ).map_err(|e| e.to_string())?;
                let mut found = HashSet::new();
                for row in &read.rows {
                    if let Some(CypherValue::Map(props)) = row.first() {
                        if let Some(uuid) = props.get("_uuid").and_then(|v| v.as_str()) {
                            found.insert(uuid.to_string());
                            // Strip internal rag3db properties (_id, _label)
                            let clean: BTreeMap<String, CypherValue> = props.iter()
                                .filter(|(k, _)| k.as_str() != "_id" && k.as_str() != "_label")
                                .map(|(k, v)| (k.clone(), v.clone()))
                                .collect();
                            // **Une ligne dérivée ne se restaure pas** : elle se
                            // re-rend depuis sa racine à la prochaine écriture de
                            // celle-ci. La restaurer figerait un `_render_hash`
                            // sans chunks ni index derrière (e2e_undo, 18 sept.).
                            if !derivee {
                                undo_groups.entry(entity_name.clone())
                                    .or_default()
                                    .push(clean);
                            }
                        }
                    }
                }
                found
            };

            // Warn for nonexistent UUIDs
            for uuid in uuids.iter().filter(|u| !existing.contains(u.as_str())) {
                ctx.warn(&format!("{entity_name} with uuid '{uuid}' not found, skipping"));
            }

            // **L'offset des lignes que le cache ne connaît pas**, lu avant
            // d'effacer : le cache naît vide à l'ouverture, et une ligne écrite
            // avant le redémarrage laissait son document plein texte vivant,
            // sans ligne derrière (8 809 orphelins sur la base du dépôt, ticket
            // du 14 novembre 2026).
            let indexee = fts_tampon.is_some() || fts_handles.as_ref().is_some_and(|h| h.contains_key(entity_name));
            let inconnues: Vec<CypherValue> = match node_id_cache.read() {
                Ok(cache) if indexee => existing
                    .iter()
                    .filter(|u| cache.get(u.as_str()).is_none())
                    .map(|u| CypherValue::String(u.clone()))
                    .collect(),
                _ => Vec::new(),
            };
            let mut offsets_lus: HashMap<String, u64> = HashMap::new();
            if !inconnues.is_empty() {
                let lues = conn
                    .execute_with_params(
                        &dialect.select_node_ids(entity_name),
                        &[QueryParam { name: "uuids".into(), value: CypherValue::List(inconnues) }],
                    )
                    .map_err(|e| format!("offsets des lignes à effacer de {entity_name} : {e}"))?;
                for row in &lues.rows {
                    // `table:offset` en natif, `_row_id` en SQL (comme le tampon du lot).
                    let offset = row.get(1).and_then(|id| {
                        id.as_i64()
                            .and_then(|n| u64::try_from(n).ok())
                            .or_else(|| id.as_str().and_then(crate::node_id_cache::InternalNodeId::parse).map(|id| id.offset))
                    });
                    if let (Some(u), Some(o)) = (row.first().and_then(|v| v.as_str()), offset) {
                        offsets_lus.insert(u.to_string(), o);
                    }
                }
                ctx.metric("offsets_read_from_db", offsets_lus.len() as f64);
            }

            // Delete entities themselves
            let del_entities = crate::dialect::ecriture(&*dialect, &rag3weaver_ir::Write::Delete { table: entity_name.to_string(), by: "_uuid".into(), cascade: true, count: false });
            oublier_les_prouves(ctx.service::<ProvenPresent>(PROVEN_PRESENT), entity_name, uuids.iter());
            conn.execute_with_params(
                &del_entities,
                &[QueryParam { name: "uuids".into(), value: uuid_list }],
            )
            .map_err(|e| e.to_string())?;

            // Retrait du cache uuid→offset, et désindexation FTS au passage :
            // `remove` rend l'InternalNodeId, donc l'offset, qui est exactement
            // la clé sous laquelle le document a été indexé.
            //
            // Les hooks C++ faisaient ça implicitement sur les mutations Cypher ;
            // en Rust direct, c'est à nous de le faire explicitement, sinon
            // l'index garde des documents fantômes qui ressortiraient en
            // recherche avec des offsets ne résolvant plus vers rien.
            let mut removed_offsets: Vec<u64> = Vec::new();
            if let Ok(mut cache) = node_id_cache.write() {
                for uuid in uuids {
                    let offset = cache.remove(uuid.as_str()).map(|i| i.offset).or_else(|| offsets_lus.get(uuid).copied());
                    if let Some(o) = offset {
                        removed_offsets.push(o);
                    } else if indexee && existing.contains(uuid.as_str()) {
                        // Une ligne effacée dont le document reste : se dit.
                        ctx.warn(&format!("{entity_name} « {uuid} » effacé sans offset connu : son document plein texte reste"));
                    }
                    // Dans un lot : le retrait attend le COMMIT.
                    if let Some(tampon) = &fts_tampon {
                        tampon.retirer(entity_name, uuid, offset);
                    }
                }
            }
            if fts_tampon.is_some() {
                // Rien dans lucivy pendant la transaction.
            } else if let Some(ref handles) = fts_handles {
                if let Some(handle) = handles.get(entity_name) {
                    for offset in &removed_offsets {
                        handle
                            .delete_by_node_id(*offset)
                            .map_err(|e| format!("désindexation FTS de {entity_name}: {e}"))?;
                    }
                }
            }

            // Build DeleteResults + emit EntityDeleted events
            for uuid in uuids {
                let chunks_deleted = per_uuid_chunks.get(uuid).copied().unwrap_or(0);
                all_results.push(DeleteResult {
                    uuid: uuid.clone(),
                    entity: entity_name.clone(),
                    chunks_deleted,
                    relations_deleted: 0,
                    echec: None,
                });
                // Le catalogue publie au succès du drain (au commit d'une
                // transaction), plus le nœud au milieu du graphe : un graphe qui
                // tombe ensuite n'a rien supprimé.
                if existing.contains(uuid.as_str()) {
                    if let Some(e) = &ecritures_supp {
                        e.noter_supprimee(entity_name, uuid);
                    }
                }
            }
            Ok(())
            })();
            if let Err(cause) = issue {
                consigner_l_echec(
                    ctx, "DeleteRecordNode", entity_name, uuids.len(), Disponibilites::TOUT, cause.clone(),
                );
                for uuid in uuids {
                    all_results.push(DeleteResult {
                        uuid: uuid.clone(),
                        entity: entity_name.clone(),
                        chunks_deleted: 0,
                        relations_deleted: 0,
                        echec: Some(cause.clone()),
                    });
                }
            }
        }

        // Push results to shared service
        results_svc.lock().map_err(|e| format!("delete_results lock: {e}"))?
            .extend(all_results);

        // Capture undo data
        if !undo_groups.is_empty() {
            self.undo_data = Some(
                serde_json::to_value(&undo_groups)
                    .map_err(|e| format!("DeleteRecordNode: failed to serialize undo data: {e}"))?
            );
        }

        // Store services for undo
        self.conn = Some(conn.clone());
        self.dialect = Some(dialect.clone());

        ctx.trigger("done");
        Ok(())
    }

    fn can_undo(&self) -> bool { true }

    fn undo_context(&self) -> Option<Box<dyn Any + Send>> {
        self.undo_data.clone().map(|v| Box::new(v) as Box<dyn Any + Send>)
    }

    fn undo(&mut self, undo_ctx: Box<dyn Any + Send>) -> Result<(), String> {
        let undo_ctx = *undo_ctx.downcast::<serde_json::Value>().map_err(|_| "bad undo ctx")?;
        let conn = self.conn.as_ref()
            .ok_or("DeleteRecordNode undo: 'conn' not stored")?;
        let dialect = self.dialect.as_ref()
            .ok_or("DeleteRecordNode undo: 'dialect' not stored")?;

        let groups: HashMap<String, Vec<BTreeMap<String, CypherValue>>> =
            serde_json::from_value(undo_ctx)
                .map_err(|e| format!("DeleteRecordNode undo: failed to deserialize: {e}"))?;

        for (entity_name, items) in &groups {
            if items.is_empty() { continue; }

            // Une colonne nulle partout n'a pas de type dans la liste de
            // paramètres (rag3db la lit en STRING, et refuse de la poser dans
            // une colonne INT64) : la ligne recréée l'a nulle de toute façon.
            let nulles = colonnes_toutes_nulles(items);
            let columns: Vec<&str> = items[0].keys().map(|k| k.as_str()).filter(|k| !nulles.contains(*k)).collect();
            let cypher = dialect
                .write(&rag3weaver_ir::Write::Upsert { table: entity_name.to_string(), columns: columns.iter().map(|c| c.to_string()).collect() })
                .map_err(|e| e.to_string())?;

            let items_param = CypherValue::List(
                items.iter().map(|m| CypherValue::Map(
                    m.iter().filter(|(k, _)| !nulles.contains(k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect()
                )).collect()
            );
            conn.execute_with_params(
                &cypher,
                &[QueryParam { name: "items".into(), value: items_param }],
            ).map_err(|e| format!("DeleteRecordNode undo failed: {e}"))?;
        }
        Ok(())
    }
}

/// Les colonnes nulles dans **tous** les éléments d'un lot d'annulation : la
/// liste de paramètres ne leur donne aucun type (rag3db les lit en STRING),
/// donc elles ne peuvent pas partir dans un `SET n.c = item.c` sur une colonne
/// typée — `_absent_since` (INT64) l'a montré le 3 octobre 2026.
fn colonnes_toutes_nulles(items: &[BTreeMap<String, CypherValue>]) -> std::collections::HashSet<String> {
    let Some(premier) = items.first() else { return Default::default() };
    premier
        .keys()
        .filter(|k| k.as_str() != "_uuid")
        .filter(|k| items.iter().all(|m| matches!(m.get(k.as_str()), None | Some(CypherValue::Null))))
        .cloned()
        .collect()
}

// ─── UpdateRecordNode ──────────────────────────────────────────────────────

/// Batch field update + change detection from `Vec<UpdateRecord>`.
///
/// Groups by (entity_name, sorted_field_keys), batch-reads old hashes,
/// detects content changes, batch SETs all fields. For changed items,
/// reads full data and builds EntityRecords → `rechunk_entities`.
///
/// **Input**: `updates` — `BatchPayload<UpdateRecord>` (PortType::Updates)
/// **Output**: `done` — Empty signal, `rechunk_entities` — EntityRecords to re-chunk
/// **Services**: `conn`, `node_id_cache`, `config`, `entity_configs`, `dialect`,
///              `update_results`, optionally `fts_handles`
pub struct UpdateRecordNode {
    name: String,
    undo_data: Option<serde_json::Value>,
    conn: Option<Arc<dyn DbConnection>>,
    dialect: Option<Arc<dyn crate::dialect::SchemaDialect>>,
    /// Capturés à l'exécution (ou liés par `bind_fts`) : l'undo doit
    /// ré-indexer les colonnes restaurées, sinon la recherche renvoie encore
    /// le contenu annulé.
    fts_handles: Option<HashMap<String, Arc<lucivy_core::sharded_handle::ShardedHandle>>>,
    node_id_cache: Option<Arc<RwLock<NodeIdCache>>>,
    entity_configs: Option<HashMap<String, crate::config::EntityConfig>>,
}

impl UpdateRecordNode {
    /// Lie une connexion et un dialecte à un nœud frais, pour rejouer `undo`
    /// depuis un checkpoint sans passer par `execute()` (reprise après crash).
    /// Pendant un `execute()`, les deux sont capturés depuis les services.
    pub fn bind_services(
        &mut self,
        conn: Arc<dyn DbConnection>,
        dialect: Arc<dyn crate::dialect::SchemaDialect>,
    ) {
        self.conn = Some(conn);
        self.dialect = Some(dialect);
    }

    /// Lie les index FTS et le cache d'identifiants à un nœud frais (reprise),
    /// pour que `undo` ré-indexe les lignes restaurées.
    pub fn bind_fts(
        &mut self,
        fts_handles: HashMap<String, Arc<lucivy_core::sharded_handle::ShardedHandle>>,
        node_id_cache: Arc<RwLock<NodeIdCache>>,
        entity_configs: HashMap<String, crate::config::EntityConfig>,
    ) {
        self.fts_handles = Some(fts_handles);
        self.node_id_cache = Some(node_id_cache);
        self.entity_configs = Some(entity_configs);
    }

    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), undo_data: None, conn: None, dialect: None, fts_handles: None, node_id_cache: None, entity_configs: None }
    }
}


impl Node for UpdateRecordNode {
    fn name(&self) -> &str { &self.name }
    fn node_type(&self) -> &'static str { "UpdateRecordNode" }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::UpdateRecordNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::node_factories::UpdateRecordNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let raw_items: Vec<UpdateRecord> = ctx.take_input("updates")
            .and_then(|pv| pv.take::<BatchPayload>())
            .and_then(|bp| bp.take::<UpdateRecord>())
            .ok_or("UpdateRecordNode: missing 'updates' input")?;

        // ─── Merge duplicate updates for same (entity_name, uuid) ───
        let mut items: Vec<UpdateRecord> = {
            let mut seen: HashMap<(String, String), usize> = HashMap::new();
            let mut merged: Vec<UpdateRecord> = Vec::new();
            let mut merge_count = 0usize;
            for update in raw_items {
                let key = (update.entity_name.clone(), update.uuid.clone());
                if let Some(&idx) = seen.get(&key) {
                    merged[idx].data.extend(update.data);
                    merged[idx].new_content_hash = String::new(); // sentinel: force re-chunk
                    merge_count += 1;
                } else {
                    seen.insert(key, merged.len());
                    merged.push(update);
                }
            }
            if merge_count > 0 {
                ctx.info(&format!("merged {merge_count} duplicate update(s) into existing records"));
            }
            merged
        };

        let conn = ctx.service::<Arc<dyn DbConnection>>("conn").cloned()
            .ok_or("UpdateRecordNode: 'conn' service not registered")?;
        let node_id_cache = ctx.service::<Arc<RwLock<NodeIdCache>>>("node_id_cache").cloned()
            .ok_or("UpdateRecordNode: 'node_id_cache' service not registered")?;
        let fts_handles = ctx
            .service::<HashMap<String, Arc<lucivy_core::sharded_handle::ShardedHandle>>>("fts_handles")
            .cloned();
        let config = ctx.service::<CatalogConfig>("config").cloned()
            .ok_or("UpdateRecordNode: 'config' service not registered")?;
        let entity_configs = ctx.service::<HashMap<String, crate::config::EntityConfig>>("entity_configs").cloned()
            .ok_or("UpdateRecordNode: 'entity_configs' service not registered")?;
        let scope=ctx.service::<crate::scope::Scope>("scope").cloned().unwrap_or_default();
        for update in &mut items {
            if let Some(config)=entity_configs.get(&update.entity_name) {
                crate::secret_fields::protect_row(config,&update.entity_name,&update.uuid,&scope,&mut update.data,crate::secret_fields::WriteInput::Internal).map_err(|e|e.to_string())?;
            }
        }
        let results_svc = ctx.service::<Arc<Mutex<Vec<UpdateResult>>>>("update_results").cloned()
            .ok_or("UpdateRecordNode: 'update_results' service not registered")?;
        
        // Group by entity_name
        let mut entity_groups: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, rec) in items.iter().enumerate() {
            entity_groups.entry(rec.entity_name.clone()).or_default().push(i);
        }

        ctx.metric("items", items.len() as f64);
        ctx.metric("entity_groups", entity_groups.len() as f64);

        let mut all_results: Vec<UpdateResult> = Vec::new();
        let mut all_rechunk_entities: Vec<EntityRecord> = Vec::new();
        let mut undo_snapshots: HashMap<String, Vec<BTreeMap<String, CypherValue>>> = HashMap::new();

        for (entity_name, entity_indices) in &entity_groups {
            if !config.entities.contains_key(entity_name) {
                // Un groupe entier disparaissait ici : ni résultat, ni mot, et
                // `drainer` le comptait quand même dans `processed`.
                let cause = format!("entité « {entity_name} » absente de la configuration");
                consigner_l_echec(
                    ctx, "UpdateRecordNode", entity_name, entity_indices.len(), Disponibilites::TOUT,
                    cause.clone(),
                );
                for &i in entity_indices.iter() {
                    all_results.push(UpdateResult {
                        uuid: items[i].uuid.clone(),
                        entity: entity_name.clone(),
                        status: UpdateStatus::Failed(cause.clone()),
                        reembedded: false,
                        chunks_created: 0,
                        chunks_deleted: 0,
                        found: false,
                        transition: None,
                    });
                }
                continue;
            }
            // Les lignes refusées une à une (transition non déclarée) : elles
            // sortent du groupe, se comptent, et les autres passent.
            // La cause voyage avec l'indice refusé : la publier dans le canal
            // d'échecs et la jeter ici obligeait l'appelant à réapparier des
            // chaînes libres avec des lignes, ce qui est faux dès deux entités.
            let mut rejetes: HashMap<usize, String> = HashMap::new();
            // **Le groupe en fermeture** : un `?` dedans n'abandonne que ce
            // groupe, qui se consigne ; les autres entités du lot passent.
            let issue: Result<(), String> = (|| {

            // 1. Batch-read old entity data (for hashes + undo)
            let uuid_list = CypherValue::List(
                entity_indices.iter()
                    .map(|&i| CypherValue::String(items[i].uuid.clone()))
                    .collect(),
            );
            let dialect = ctx.service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect").cloned()
                .ok_or("UpdateRecordNode: 'dialect' service not registered")?;
            let old_read_query = dialect.select_entity_all_by_uuids(entity_name);
            let old_result = conn
                .execute_with_params(
                    &old_read_query,
                    &[QueryParam { name: "uuids".into(), value: uuid_list }],
                )
                .map_err(|e| e.to_string())?;

            let mut old_hashes: HashMap<String, String> = HashMap::new();
            // L'état d'avant, quand l'entité en déclare un. C'est **le seul
            // endroit** où on l'a : vérifier plus tôt demanderait une lecture
            // de plus et mentirait sur les mises à jour du même lot.
            let lifecycle = entity_configs.get(entity_name).and_then(|c| c.lifecycle.as_ref());
            let mut old_states: HashMap<String, String> = HashMap::new();
            for row in &old_result.rows {
                if let Some(CypherValue::Map(props)) = row.first() {
                    if let (Some(uuid), Some(hash)) = (
                        props.get("_uuid").and_then(|v| v.as_str()),
                        props.get("_content_hash").and_then(|v| v.as_str()),
                    ) {
                        if let Some(lc) = lifecycle {
                            if let Some(etat) = props.get(&lc.field).and_then(|v| v.as_str()) {
                                old_states.insert(uuid.to_string(), etat.to_string());
                            }
                        }
                        old_hashes.insert(uuid.to_string(), hash.to_string());
                        // Strip internal rag3db properties (_id, _label)
                        let clean: BTreeMap<String, CypherValue> = props.iter()
                            .filter(|(k, _)| k.as_str() != "_id" && k.as_str() != "_label")
                            .map(|(k, v)| (k.clone(), v.clone()))
                            .collect();
                        undo_snapshots.entry(entity_name.clone())
                            .or_default()
                            .push(clean);
                    }
                }
            }

            // Warn for UUIDs not found in DB
            for &i in entity_indices {
                if !old_hashes.contains_key(&items[i].uuid) {
                    ctx.warn(&format!(
                        "{entity_name} with uuid '{}' not found, update is a no-op",
                        items[i].uuid
                    ));
                }
            }

            // 1 bis. **Une transition non déclarée ne passe pas.**
            //
            // Jusqu'ici `Lifecycle` était vérifié à la déclaration et
            // n'empêchait rien à l'écriture — une déclaration vérifiée mais
            // non appliquée est un piège si on l'oublie.
            //
            // Trois cas laissés passer, chacun pour une raison :
            //
            // - la mise à jour ne touche pas au champ d'état : ce n'est pas
            //   une transition ;
            // - l'état ne change pas : écrire `draft` sur `draft` n'est pas
            //   un passage ;
            // - **on ne connaît pas l'état d'avant** — ligne absente, ou
            //   champ vide parce que la machine a été déclarée après coup.
            //   Refuser bloquerait toutes les lignes existantes le jour où on
            //   ajoute un `Lifecycle` à une entité qui tourne. On le dit, et
            //   on laisse passer.
            if let Some(lc) = lifecycle {
                for &i in entity_indices {
                    let rec = &items[i];
                    let Some(vers) = rec.data.get(&lc.field).and_then(|v| v.as_str()) else {
                        continue;
                    };
                    let Some(depuis) = old_states.get(&rec.uuid) else {
                        if old_hashes.contains_key(&rec.uuid) {
                            ctx.warn(&format!(
                                "{entity_name} '{}' : état d'avant inconnu, transition vers '{vers}' non vérifiée",
                                rec.uuid
                            ));
                        }
                        continue;
                    };
                    if depuis == vers {
                        continue;
                    }
                    if lc.allows(depuis, vers).is_none() {
                        // Dire ce qui **est** permis : sans ça, l'erreur est un
                        // mur, et l'appelant doit aller relire la déclaration.
                        let permis: Vec<String> = lc
                            .next_from(depuis)
                            .iter()
                            .map(|t| format!("{} → {}", t.name, t.to))
                            .collect();
                        let permis = if permis.is_empty() {
                            format!("'{depuis}' est un état terminal")
                            } else {
                            format!("depuis '{depuis}' : {}", permis.join(", "))
                        };
                        // Une ligne refusée ne fait plus tomber l'ingestion :
                        // elle se compte, se dit, et les autres passent. La
                        // cause est dite **une fois** et sert aux deux publics :
                        // le canal d'échecs pour le compte rendu, le résultat
                        // de la ligne pour qui décide quoi reprendre.
                        let cause = format!(
                            "{entity_name} '{}' : transition '{depuis}' → '{vers}' non déclarée ({permis})",
                            rec.uuid
                        );
                        consigner_l_echec(
                            ctx, "UpdateRecordNode", entity_name, 1, Disponibilites::TOUT,
                            cause.clone(),
                        );
                        rejetes.insert(i, cause);
                    }
                }
            }

            // Ce qui reste du groupe une fois les refus retirés.
            let retenus: Vec<usize> =
                entity_indices.iter().copied().filter(|i| !rejetes.contains_key(i)).collect();
            let entity_indices = &retenus;

            // **Une mise à jour qui ne touche aucun champ du contenu ne le change
            // pas** (11 octobre 2026) : le hash est calculé sur les seuls champs
            // fournis, et un `{state}` seul rendait hash("") — contenu jugé
            // changé, ligne relue, redécoupée et réembarquée, et un
            // `_content_hash` faux posé. Elle garde l'ancien hash. La sentinelle
            // vide (des mises à jour fusionnées) force toujours le redécoupage.
            let sources: HashSet<&str> = entity_configs
                .get(entity_name.as_str())
                .map(|c| c.content_source_fields().into_iter().collect())
                .unwrap_or_default();
            let hash_retenu: HashMap<&str, &str> = entity_indices
                .iter()
                .map(|&i| {
                    let rec = &items[i];
                    let garde = !rec.new_content_hash.is_empty()
                        && !sources.is_empty()
                        && !rec.data.keys().any(|k| sources.contains(k.as_str()));
                    let hash = match old_hashes.get(&rec.uuid) {
                        Some(ancien) if garde => ancien.as_str(),
                        _ => rec.new_content_hash.as_str(),
                    };
                    (rec.uuid.as_str(), hash)
                })
                .collect();

            // 2. Detect content changes
            let changed: Vec<bool> = entity_indices.iter()
                .map(|&i| {
                    let rec = &items[i];
                    old_hashes.get(&rec.uuid)
                        .map_or(true, |old| old != hash_retenu[rec.uuid.as_str()])
                })
                .collect();

            // 3. Batch SET via UNWIND — group by sorted field keys
            let mut set_groups: HashMap<Vec<String>, Vec<usize>> = HashMap::new();
            for &i in entity_indices {
                let mut keys: Vec<String> = items[i].data.keys().cloned().collect();
                keys.sort();
                set_groups.entry(keys).or_default().push(i);
            }

            for (field_keys, indices) in &set_groups {
                let items_param = CypherValue::List(
                    indices.iter().map(|&i| {
                        let rec = &items[i];
                        let mut m = BTreeMap::new();
                        m.insert("_uuid".to_string(), CypherValue::String(rec.uuid.clone()));
                        m.insert("_content_hash".to_string(), CypherValue::String(hash_retenu[rec.uuid.as_str()].to_string()));
                        for (k, v) in &rec.data {
                            let ty = config.entities.get(entity_name).and_then(|e| e.fields.get(k)).map(|f| &f.field_type);
                            m.insert(k.clone(), typed_payload_param(v.clone(), ty));
                        }
                        CypherValue::Map(m)
                    }).collect(),
                );

                let mut update_cols: Vec<&str> = field_keys.iter().map(|s| s.as_str()).collect();
                update_cols.push("_content_hash");
                let set_cypher = crate::dialect::ecriture(
                    &*dialect,
                    &rag3weaver_ir::Write::Update { table: entity_name.to_string(), columns: update_cols.iter().map(|c| c.to_string()).collect() },
                );
                conn.execute_with_params(
                    &set_cypher,
                    &[QueryParam { name: "items".into(), value: items_param }],
                )
                .map_err(|e| e.to_string())?;

                // Ré-indexation FTS des entités modifiées.
                //
                // On RELIT la ligne entière plutôt que de réutiliser `rec.data` :
                // celui-ci ne porte que les champs modifiés, or `add_document`
                // n'est pas un merge — ré-indexer un sous-ensemble ferait
                // disparaître silencieusement les champs texte inchangés.
                if let Some(ref handles) = fts_handles {
                    if let Some(handle) = handles.get(entity_name) {
                        // Si aucun champ modifié n'est indexé, l'index est déjà à jour.
                        let touched = crate::fts_handle::indexed_text_fields(handle, field_keys);
                        if !touched.is_empty() {
                            // Candidats = TOUS les champs de l'entité, pas seulement les
                            // modifiés : ré-indexer avec le sous-ensemble modifié effaçait
                            // silencieusement les autres champs texte du document.
                            let schema_fields =
                                entity_indexed_fields(handle, &entity_configs, entity_name, field_keys);
                            let uuids: Vec<CypherValue> = indices
                                .iter()
                                .map(|&i| CypherValue::String(items[i].uuid.clone()))
                                .collect();
                            // Les champs sont posés ; si l'index ne suit pas,
                            // c'est le plein texte qui est perdu, pas la
                            // mise à jour.
                            let tampon = ctx.service::<Arc<crate::fts_tampon::TamponPleinTexte>>(crate::fts_tampon::FTS_TAMPON_SERVICE).cloned();
                            let regle = ctx
                                .service::<HashMap<String, crate::config::EntityConfig>>("entity_configs")
                                .and_then(|c| c.get(entity_name))
                                .map(|c| c.chunking.full_text_rules())
                                .unwrap_or_default();
                            if let Err(e) = reindex_fts_rows(
                                conn.as_ref(),
                                dialect.as_ref(),
                                handle,
                                &node_id_cache,
                                entity_name,
                                uuids,
                                &schema_fields,
                                tampon.as_deref(),
                                &regle,
                            ) {
                                consigner_l_echec(
                                    ctx, "UpdateRecordNode", entity_name, 0,
                                    Disponibilites::PLEIN_TEXTE,
                                    format!("réindexation plein texte : {e}"),
                                );
                            }
                        }
                    }
                }
            }

            // 4. Handle content changes
            let changed_uuids: HashSet<&str> = entity_indices.iter()
                .zip(changed.iter())
                .filter_map(|(&i, &c)| if c { Some(items[i].uuid.as_str()) } else { None })
                .collect();

            if !changed_uuids.is_empty() {
                // Read full data → build EntityRecords for rechunking
                if a_des_chunks(&entity_configs, entity_name) {
                    let uuid_param = CypherValue::List(
                        changed_uuids.iter().map(|u| CypherValue::String(u.to_string())).collect(),
                    );
                    let read_cypher = dialect.select_entity_all_by_uuids(entity_name);
                    let read_result = conn
                        .execute_with_params(
                            &read_cypher,
                            &[QueryParam { name: "uuids".into(), value: uuid_param }],
                        )
                        .map_err(|e| e.to_string())?;

                    for row in &read_result.rows {
                        if let Some(first) = row.first() {
                            let props = match first {
                                CypherValue::Map(m) => m.clone(),
                                _ => continue,
                            };
                            let uuid = match props.get("_uuid").and_then(|v| v.as_str()) {
                                Some(u) => u.to_string(),
                                None => continue,
                            };
                            all_rechunk_entities.push(EntityRecord {
                                entity_name: entity_name.clone(),
                                data: props,
                                entity_ref: EntityRef::pre_resolved(entity_name, &uuid, &uuid),
                                resolver: None,
                                vectors: None,
                            });
                        }
                    }
                }
            }

            // 5. Build UpdateResults + emit EntityUpdated events
            for (idx_in_group, &i) in entity_indices.iter().enumerate() {
                let content_changed = changed[idx_in_group];
                let uuid = &items[i].uuid;
                let found = old_hashes.contains_key(uuid);
                let reembedded = found && content_changed && a_des_chunks(&entity_configs, entity_name);
                let transition = lifecycle.and_then(|lc| {
                    let vers = items[i].data.get(&lc.field)?.as_str()?;
                    let depuis = old_states.get(uuid)?;
                    (depuis != vers).then(|| (depuis.clone(), vers.to_string()))
                });
                let status = if !found {
                    UpdateStatus::Updated // no old hash → considered "changed" (no-op in DB) ; `found` le dit
                } else if content_changed {
                    UpdateStatus::Updated
                } else {
                    UpdateStatus::Unchanged
                };
                // Les deux comptes restent à zéro **ici** et c'est exact : le
                // rechunkage a lieu en aval (`rechunk_delete`, `rechunk_chunk`),
                // ce nœud ne peut pas les connaître. `Catalog::drain` les
                // recolle avant de rendre le résultat, et c'est lui qui émet
                // l'événement — avec les vrais nombres.
                //
                // Avant, ces zéros étaient rendus tels quels et l'événement
                // partait avec : deux champs présentés comme des mesures qui
                // n'en étaient pas.
                all_results.push(UpdateResult {
                    uuid: uuid.clone(),
                    entity: entity_name.clone(),
                    status,
                    reembedded,
                    chunks_created: 0,
                    chunks_deleted: 0,
                    found,
                    transition,
                });
            }
            Ok(())
            })();

            let en_echec = |all_results: &mut Vec<UpdateResult>, i: usize, cause: String| {
                all_results.push(UpdateResult {
                    uuid: items[i].uuid.clone(),
                    entity: entity_name.clone(),
                    status: UpdateStatus::Failed(cause),
                    reembedded: false,
                    chunks_created: 0,
                    chunks_deleted: 0,
                    found: false,
                    transition: None,
                });
            };
            for (&i, cause) in rejetes.iter() {
                en_echec(&mut all_results, i, cause.clone());
            }
            if let Err(cause) = issue {
                // Le groupe s'est arrêté en route. Ce qui a pu être posé avant
                // l'arrêt l'est ; on le compte quand même comme échoué — dire
                // moins que fait est le sens sûr, l'inverse est le mensonge.
                let restants: Vec<usize> =
                    entity_indices.iter().copied().filter(|i| !rejetes.contains_key(i)).collect();
                consigner_l_echec(
                    ctx, "UpdateRecordNode", entity_name, restants.len(), Disponibilites::TOUT,
                    cause.clone(),
                );
                for i in restants {
                    en_echec(&mut all_results, i, cause.clone());
                }
            }
        }

        // Push results to shared service
        results_svc.lock().map_err(|e| format!("update_results lock: {e}"))?
            .extend(all_results);

        // Capture undo data (old entity snapshots)
        if !undo_snapshots.is_empty() {
            self.undo_data = Some(
                serde_json::to_value(&undo_snapshots)
                    .map_err(|e| format!("UpdateRecordNode: failed to serialize undo data: {e}"))?
            );
        }

        // Store services for undo
        self.conn = Some(conn.clone());
        self.fts_handles = fts_handles.clone();
        self.node_id_cache = Some(node_id_cache.clone());
        self.entity_configs = Some(entity_configs.clone());
        let dialect = ctx.service::<Arc<dyn crate::dialect::SchemaDialect>>("dialect").cloned()
            .ok_or("UpdateRecordNode: 'dialect' service not registered")?;
        self.dialect = Some(dialect.clone());

        ctx.metric("rechunk_entities", all_rechunk_entities.len() as f64);

        // Always emit rechunk_entities (even empty) so downstream rechunk pipeline
        // receives its input and doesn't deadlock.
        ctx.set_output("rechunk_entities", PortValue::new(
            BatchPayload::new(PortType::Entities, all_rechunk_entities),
        ));
        ctx.trigger("done");
        Ok(())
    }

    fn can_undo(&self) -> bool { true }

    fn undo_context(&self) -> Option<Box<dyn Any + Send>> {
        self.undo_data.clone().map(|v| Box::new(v) as Box<dyn Any + Send>)
    }

    fn undo(&mut self, undo_ctx: Box<dyn Any + Send>) -> Result<(), String> {
        let undo_ctx = *undo_ctx.downcast::<serde_json::Value>().map_err(|_| "bad undo ctx")?;
        let conn = self.conn.as_ref()
            .ok_or("UpdateRecordNode undo: 'conn' not stored")?;
        let dialect = self.dialect.as_ref()
            .ok_or("UpdateRecordNode undo: 'dialect' not stored")?;

        let groups: HashMap<String, Vec<BTreeMap<String, CypherValue>>> =
            serde_json::from_value(undo_ctx)
                .map_err(|e| format!("UpdateRecordNode undo: failed to deserialize: {e}"))?;

        for (entity_name, items) in &groups {
            if items.is_empty() { continue; }

            let columns: Vec<&str> = items[0].keys().map(|k| k.as_str()).collect();
            // Une colonne nulle partout n'a pas de type dans la liste de
            // paramètres : elle est remise à NULL à part, par uuid.
            let nulles = colonnes_toutes_nulles(items);
            let other_cols: Vec<&str> = columns.iter()
                .filter(|c| **c != "_uuid" && !nulles.contains(**c))
                .copied()
                .collect();
            if !nulles.is_empty() {
                let uuids = CypherValue::List(items.iter().filter_map(|m| m.get("_uuid").cloned()).collect());
                for colonne in &nulles {
                    conn.execute_with_params(
                        &crate::dialect::ecriture(&**dialect, &rag3weaver_ir::Write::Mark { table: entity_name.to_string(), set: vec![(colonne.to_string(), None)] }),
                        &[QueryParam { name: "uuids".into(), value: uuids.clone() }],
                    ).map_err(|e| format!("UpdateRecordNode undo failed: {e}"))?;
                }
            }
            if other_cols.is_empty() { continue; }

            let cypher = crate::dialect::ecriture(
                &**dialect,
                &rag3weaver_ir::Write::Update { table: entity_name.to_string(), columns: other_cols.iter().map(|c| c.to_string()).collect() },
            );

            let items_param = CypherValue::List(
                items.iter().map(|m| CypherValue::Map(m.clone())).collect()
            );
            conn.execute_with_params(
                &cypher,
                &[QueryParam { name: "items".into(), value: items_param }],
            ).map_err(|e| format!("UpdateRecordNode undo failed: {e}"))?;

            // L'index FTS doit suivre les colonnes restaurées.
            if let (Some(handles), Some(cache)) = (self.fts_handles.as_ref(), self.node_id_cache.as_ref()) {
                if let Some(handle) = handles.get(entity_name) {
                    let restored: Vec<String> = other_cols.iter().map(|c| c.to_string()).collect();
                    let touched = crate::fts_handle::indexed_text_fields(handle, &restored);
                    if !touched.is_empty() {
                        let schema_fields = match self.entity_configs.as_ref() {
                            Some(cfgs) => entity_indexed_fields(handle, cfgs, entity_name, &restored),
                            None => touched,
                        };
                        let uuids: Vec<CypherValue> = items
                            .iter()
                            .filter_map(|m| m.get("_uuid").cloned())
                            .collect();
                        let regle = self
                            .entity_configs
                            .as_ref()
                            .and_then(|c| c.get(entity_name))
                            .map(|c| c.chunking.full_text_rules())
                            .unwrap_or_default();
                        reindex_fts_rows(
                            conn.as_ref(),
                            dialect.as_ref(),
                            handle,
                            cache,
                            entity_name,
                            uuids,
                            &schema_fields,
                            None,
                            &regle,
                        )?;
                    }
                }
            }
        }
        Ok(())
    }
}

/// Les champs indexés d'une entité, en partant de sa configuration complète
/// (repli sur `fallback` si l'entité n'est pas configurée).
fn entity_indexed_fields(
    handle: &lucivy_core::sharded_handle::ShardedHandle,
    entity_configs: &HashMap<String, crate::config::EntityConfig>,
    entity_name: &str,
    fallback: &[String],
) -> Vec<String> {
    let mut all: Vec<String> = match entity_configs.get(entity_name) {
        Some(cfg) => cfg.fields.keys().cloned().collect(),
        None => fallback.to_vec(),
    };
    all.sort();
    crate::fts_handle::indexed_text_fields(handle, &all)
}

/// Ré-indexe dans lucivy les documents `uuids` d'`entity_name` en relisant la
/// ligne entière (`add_document` n'est pas un merge : ré-indexer un sous-ensemble
/// ferait disparaître les champs texte inchangés). Partagé par `execute()` et
/// `undo()` d'`UpdateRecordNode`.
fn reindex_fts_rows(
    conn: &dyn DbConnection,
    dialect: &dyn crate::dialect::SchemaDialect,
    handle: &lucivy_core::sharded_handle::ShardedHandle,
    node_id_cache: &Arc<RwLock<NodeIdCache>>,
    entity_name: &str,
    uuids: Vec<CypherValue>,
    schema_fields: &[String],
    tampon: Option<&crate::fts_tampon::TamponPleinTexte>,
    regles: &[crate::config::NotCandidate],
) -> Result<(), String> {
    let mut cols: Vec<&str> = vec!["_uuid"];
    cols.extend(schema_fields.iter().map(|s| s.as_str()));
    // The fields the rules of non-candidates read (2.12), after the indexed ones — their structure and language fields
    // too, or a rule would judge here otherwise than at the insertion.
    let lus_pour_la_regle: Vec<&str> =
        regles.iter().flat_map(|r| r.fields_read()).filter(|f| !schema_fields.iter().any(|s| s == f)).collect();
    let lus_pour_la_regle: Vec<&str> = {
        let mut v = lus_pour_la_regle;
        v.sort_unstable();
        v.dedup();
        v
    };
    cols.extend(lus_pour_la_regle.iter().copied());
    let sel = dialect.select_by_uuids(entity_name, &cols);
    let rows = conn
        .execute_with_params(
            &sel,
            &[QueryParam { name: "uuids".into(), value: CypherValue::List(uuids) }],
        )
        .map_err(|e| e.to_string())?;

    // **Outside a lot, a row absent from the session's cache** (after a restart: a migration rollback replays this
    // `undo()` with an empty cache) has its offset read from the base, as `DeleteRecordNode` does — never skipped
    // without a word (23 November 2026).
    let lus_en_base: HashMap<String, u64> = if tampon.is_none() {
        let inconnues: Vec<CypherValue> = rows
            .rows
            .iter()
            .filter_map(|r| r.first().and_then(|v| v.as_str()))
            .filter(|u| node_id_cache.read().ok().and_then(|c| c.get(u)).is_none())
            .map(|u| CypherValue::String(u.to_string()))
            .collect();
        if inconnues.is_empty() {
            HashMap::new()
        } else {
            let lues = conn
                .execute_with_params(
                    &dialect.select_node_ids(entity_name),
                    &[QueryParam { name: "uuids".into(), value: CypherValue::List(inconnues) }],
                )
                .map_err(|e| format!("offsets des lignes à ré-indexer de {entity_name} : {e}"))?;
            lues.rows
                .iter()
                .filter_map(|row| {
                    let o = row.get(1).and_then(|id| {
                        id.as_i64()
                            .and_then(|n| u64::try_from(n).ok())
                            .or_else(|| id.as_str().and_then(crate::node_id_cache::InternalNodeId::parse).map(|id| id.offset))
                    })?;
                    Some((row.first()?.as_str()?.to_string(), o))
                })
                .collect()
        }
    } else {
        HashMap::new()
    };
    let mut sautees = 0usize;
    for row in &rows.rows {
        let Some(uuid) = row.first().and_then(|v| v.as_str()) else {
            continue;
        };
        let offset = node_id_cache
            .read()
            .ok()
            .and_then(|c| c.get(uuid))
            .map(|id| id.offset)
            .or_else(|| lus_en_base.get(uuid).copied());
        if offset.is_none() && tampon.is_none() {
            sautees += 1;
            continue;
        }
        let values: Vec<(String, String)> = schema_fields
            .iter()
            .enumerate()
            .filter_map(|(i, name)| {
                row.get(i + 1)
                    .and_then(|v| v.as_str())
                    .map(|s| (name.clone(), s.to_string()))
            })
            .collect();
        // **A row that is not a search candidate** (2.12) loses its document instead of being reindexed.
        if !regles.is_empty() {
            let mut jugees = values.clone();
            for (j, f) in lus_pour_la_regle.iter().enumerate() {
                if let Some(s) = row.get(1 + schema_fields.len() + j).and_then(|v| v.as_str()) {
                    jugees.push((f.to_string(), s.to_string()));
                }
            }
            if regles.iter().any(|r| r.excludes_values(&jugees)) {
                if let Some(t) = tampon {
                    t.retirer(entity_name, uuid, offset);
                } else if let Some(o) = offset.filter(|o| handle.shard_for_node_id(*o).is_some()) {
                    handle.delete_by_node_id(o).map_err(|e| format!("retrait FTS de {entity_name}: {e}"))?;
                }
                continue;
            }
        }
        // Dans un lot : par `_uuid`, appliqué après le COMMIT.
        if let Some(t) = tampon {
            t.ecrire(entity_name, uuid, values);
            continue;
        }
        let Some(offset) = offset else { continue };
        crate::fts_handle::reindex_document(handle, &values, offset)
            .map_err(|e| format!("ré-indexation FTS de {entity_name}: {e}"))?;
    }
    if sautees > 0 {
        eprintln!("[fts] {entity_name} : {sautees} ligne(s) sans identifiant ni en cache ni en base, non ré-indexée(s)");
    }
    Ok(())
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {

    /// **Opening a catalogue sweeps the COPY files of a dead process** (ticket
    /// `docs/recherche/tickets/2026-11-11-un-copy-tue-laisse-son-csv-dans-le-dossier-temporaire.md`):
    /// a process killed during a COPY never removes its CSV. The next opening removes the CSV of a
    /// process that no longer runs, and never one of a live process, its own included.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn opening_a_catalog_sweeps_the_copy_files_of_a_dead_process() {
        // A pid above any `pid_max` of Linux (4 194 304 at most): never a live process.
        let dead = std::env::temp_dir().join(format!("rag3weaver-lignes-{}-0-Scope-1.csv", u32::MAX - 1));
        let dead_links = std::env::temp_dir().join(format!("rag3weaver-liens-{}-0-CALLS-1.csv", u32::MAX - 2));
        let mine = super::fichier_csv("lignes", "Scope");
        for f in [&dead, &dead_links, &mine] {
            std::fs::write(f, "x\n").unwrap();
        }
        let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
        let config = crate::CatalogConfig { embedding_dim: 4, ..Default::default() };
        let mut catalog = crate::Catalog::new(Box::new(conn), Box::new(crate::embedder::AbsentEmbedder::new("absent", 4)), config);
        catalog.initialize().unwrap();
        let (dead_left, links_left, mine_left) = (dead.exists(), dead_links.exists(), mine.exists());
        for f in [&dead, &dead_links, &mine] {
            let _ = std::fs::remove_file(f);
        }
        assert!(!dead_left, "the rows CSV of a dead process is swept: {}", dead.display());
        assert!(!links_left, "the links CSV of a dead process is swept: {}", dead_links.display());
        assert!(mine_left, "the CSV of a live process is kept: {}", mine.display());
    }


    /// **L'annulation d'un lot de liens ne retire que ce qu'il a créé, et
    /// repose une déliaison avec ses propriétés** (ticket « l'annulation d'un
    /// lot de liens retire aussi les paires qui existaient avant lui »,
    /// 19 octobre 2026). `a → b1` existe avant le lot, `a → b2` est neuve, et
    /// `a → b3`, qui existe avec `raison = avant`, est déliée par le lot.
    /// L'annulation doit garder `a → b1`, retirer `a → b2`, et reposer `a → b3`
    /// avec sa raison. Avant : elle retirait `a → b1`, et reposait `a → b3`
    /// sans propriété.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn l_annulation_d_un_lot_de_liens_ne_retire_que_ce_qu_il_a_cree() {
        use crate::config::{FieldDef, RelationDef};
        use crate::dataflow::node::{Node, NodeContext};
        use crate::dataflow::services::ServiceRegistry;
        use crate::records::{RefOrUuid, RelationRecord};
        use crate::refs::RelationRef;
        use crate::{Catalog, CatalogConfig, Rag3dbConnection};

        let conn = Rag3dbConnection::in_memory().expect("base en mémoire");
        let mut cat = Catalog::new(
            Box::new(conn),
            Box::new(crate::embedder::MockEmbedder::new(4)),
            CatalogConfig { embedding_dim: 4, ..Default::default() },
        );
        cat.initialize().unwrap();
        let texte = || -> FieldDef { serde_json::from_value(serde_json::json!({"type": "string"})).unwrap() };
        for t in ["A", "B"] {
            cat.execute_raw(&format!("CREATE NODE TABLE {t}(_uuid STRING, PRIMARY KEY(_uuid))")).unwrap();
        }
        cat.execute_raw("CREATE REL TABLE R(FROM A TO B, raison STRING)").unwrap();
        cat.execute_raw("CREATE (:A {_uuid: 'a'})").unwrap();
        for b in ["b1", "b2", "b3"] {
            cat.execute_raw(&format!("CREATE (:B {{_uuid: '{b}'}})")).unwrap();
        }
        cat.execute_raw("MATCH (a:A {_uuid: 'a'}), (b:B {_uuid: 'b1'}) CREATE (a)-[:R]->(b)").unwrap();
        cat.execute_raw("MATCH (a:A {_uuid: 'a'}), (b:B {_uuid: 'b3'}) CREATE (a)-[:R {raison: 'avant'}]->(b)").unwrap();

        let mut config = CatalogConfig::default();
        config.relations.insert(
            "R".into(),
            RelationDef { from: "A".into(), to: "B".into(), properties: Some(HashMap::from([("raison".to_string(), texte())])), key: Vec::new() },
        );
        let mut services = ServiceRegistry::new();
        services.register("conn", cat.conn_arc());
        services.register("dialect", cat.dialect_arc());
        services.register("config", config);
        let mut ctx = NodeContext::with_services(Arc::new(services));
        let paire = |b: &str, retirer: bool| {
            let (r, res) = RelationRef::new("R");
            let mut rec = RelationRecord::new("R".into(), RefOrUuid::Uuid("a".into()), RefOrUuid::Uuid(b.into()), BTreeMap::new(), res, r);
            rec.retirer = retirer;
            rec
        };
        ctx.set_input(
            "relations",
            PortValue::new(BatchPayload::new(PortType::Relations, vec![paire("b1", false), paire("b2", false), paire("b3", true)])),
        );
        let mut node = LinkRecordNode::new("links");
        node.execute(&mut ctx).expect("le lot");
        let compte = |cat: &Catalog| -> Vec<String> {
            let r = cat
                .execute_raw("MATCH (:A)-[r:R]->(b:B) RETURN b._uuid, r.raison ORDER BY b._uuid")
                .unwrap();
            r.rows.iter().map(|l| format!("{}={}", l[0].as_str().unwrap_or("?"), l[1].as_str().unwrap_or("NULL"))).collect()
        };
        assert_eq!(compte(&cat), ["b1=NULL", "b2=NULL"], "le lot pose b2 et délie b3");
        let annulation = node.undo_context().expect("un contexte d'annulation");
        node.undo(annulation).expect("l'annulation");
        assert_eq!(compte(&cat), ["b1=NULL", "b3=avant"], "b1 reste, b2 part, b3 revient avec sa raison");
    }

    /// The edges of the keyed relation `R` of [`keyed_links_by`], as `b=k:v`, sorted.
    #[cfg(feature = "rag3db-native")]
    fn keyed_edges(cat: &crate::Catalog) -> Vec<String> {
        let r = cat.execute_raw("MATCH (:A)-[r:R]->(b:B) RETURN b._uuid, r.k, r.v").unwrap();
        let mut out: Vec<String> = r
            .rows
            .iter()
            .map(|l| format!("{}={}:{}", l[0].as_str().unwrap_or("?"), l[1].as_i64().map_or("NULL".into(), |k| k.to_string()), l[2].as_str().unwrap_or("NULL")))
            .collect();
        out.sort();
        out
    }

    /// **The links of a keyed relation, through `LinkRecordNode`, by batches or by COPY** (`copy_threshold`): a
    /// relation `R` from `A` to `B` whose key is `k` (21 November 2026, the keyed links). Returns the catalogue, and
    /// a function that writes one batch of `(to, k, v)` from `a` and gives back its node.
    #[cfg(feature = "rag3db-native")]
    fn keyed_links_by(copy_threshold: usize) -> (crate::Catalog, impl Fn(&crate::Catalog, &[(&str, i64, &str)]) -> LinkRecordNode) {
        use crate::config::{FieldDef, RelationDef};
        use crate::dataflow::services::ServiceRegistry;
        use crate::records::{RefOrUuid, RelationRecord};
        use crate::refs::RelationRef;
        use crate::{Catalog, CatalogConfig, Rag3dbConnection};

        let conn = Rag3dbConnection::in_memory().expect("in-memory base");
        let mut cat = Catalog::new(Box::new(conn), Box::new(crate::embedder::MockEmbedder::new(4)), CatalogConfig { embedding_dim: 4, ..Default::default() });
        cat.initialize().unwrap();
        for t in ["A", "B"] {
            cat.execute_raw(&format!("CREATE NODE TABLE {t}(_uuid STRING, PRIMARY KEY(_uuid))")).unwrap();
        }
        cat.execute_raw("CREATE REL TABLE R(FROM A TO B, k INT64, v STRING)").unwrap();
        cat.execute_raw("CREATE (:A {_uuid: 'a'}), (:B {_uuid: 'b'}), (:B {_uuid: 'c'})").unwrap();
        let def = |t: &str| -> FieldDef { serde_json::from_value(serde_json::json!({"type": t})).unwrap() };
        let relation = RelationDef {
            from: "A".into(),
            to: "B".into(),
            properties: Some(HashMap::from([("k".to_string(), def("int64")), ("v".to_string(), def("string"))])),
            key: vec!["k".into()],
        };
        let write = move |cat: &Catalog, links: &[(&str, i64, &str)]| -> LinkRecordNode {
            let mut config = CatalogConfig::default();
            config.relations.insert("R".into(), relation.clone());
            let mut services = ServiceRegistry::new();
            services.register("conn", cat.conn_arc());
            services.register("dialect", cat.dialect_arc());
            services.register("config", config);
            services.register(LINK_COPY_THRESHOLD_SERVICE, copy_threshold);
            let mut ctx = NodeContext::with_services(Arc::new(services));
            let records: Vec<RelationRecord> = links
                .iter()
                .map(|(b, k, v)| {
                    let (r, res) = RelationRef::new("R");
                    let props = BTreeMap::from([("k".to_string(), CypherValue::Int(*k)), ("v".to_string(), CypherValue::String((*v).into()))]);
                    RelationRecord::new("R".into(), RefOrUuid::Uuid("a".into()), RefOrUuid::Uuid((*b).into()), props, res, r)
                })
                .collect();
            ctx.set_input("relations", PortValue::new(BatchPayload::new(PortType::Relations, records)));
            let mut node = LinkRecordNode::new("links");
            node.execute(&mut ctx).expect("the batch");
            node
        };
        (cat, write)
    }

    /// **A keyed relation keeps every link, by batches and by COPY** (21 November 2026, the keyed links, Lucie's
    /// choice for the occurrences): several links between `a` and `b` told apart by `k`. A key repeated in a batch keeps
    /// its last value, a second batch finds an existing key and adds a new one, and the undo of the second batch
    /// removes only the link it created. Before the key, the drain held a link for a pair: the sites of a pair merged
    /// (46 % lost on the occurrences of rag3weaver).
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_keyed_relation_keeps_every_link_by_batches_and_by_copy() {
        for (path, threshold) in [("batches", usize::MAX), ("copy", 1)] {
            let (cat, write) = keyed_links_by(threshold);
            write(&cat, &[("b", 1, "x"), ("c", 1, "w"), ("b", 2, "y"), ("b", 1, "x-last")]);
            assert_eq!(keyed_edges(&cat), ["b=1:x-last", "b=2:y", "c=1:w"], "{path}: one link per (pair, key), its last value");
            let mut second = write(&cat, &[("b", 3, "z"), ("b", 2, "y-again")]);
            assert_eq!(keyed_edges(&cat), ["b=1:x-last", "b=2:y-again", "b=3:z", "c=1:w"], "{path}: the second batch finds key 2 and adds key 3");
            let undo = second.undo_context().expect("an undo context");
            second.undo(undo).expect("the undo");
            let left = keyed_edges(&cat);
            assert!(!left.iter().any(|e| e.starts_with("b=3:")), "{path}: the undo removes the link it created, {left:?}");
            assert!(left.iter().any(|e| e.starts_with("b=1:")) && left.iter().any(|e| e.starts_with("b=2:")) && left.contains(&"c=1:w".to_string()), "{path}: and only it, {left:?}");
        }
    }

    /// **A relation that had a key cannot lose it** (21 November 2026, c7): a base already holds several links per
    /// pair, or on PostgreSQL a primary key over the pair and the key. Registering the relation again without its
    /// key is refused by name, even with no pair holding several links.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_relation_that_had_a_key_cannot_lose_it() {
        use crate::config::FieldDef;
        let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
        let mut cat = crate::Catalog::new(Box::new(conn), Box::new(crate::embedder::MockEmbedder::new(4)), crate::CatalogConfig { embedding_dim: 4, ..Default::default() });
        cat.initialize().unwrap();
        let mut fields = HashMap::new();
        fields.insert("nom".to_string(), crate::SimpleFieldDef { field_type: crate::config::FieldType::String, is_title: true, is_content: true, ..Default::default() });
        let entity = crate::EntityConfig { fields, signals: crate::search::SearchSignals::BM25, hashsafe: Some(vec!["nom".into()]), ..Default::default() };
        cat.register_entity("A", entity.clone()).unwrap();
        cat.register_entity("B", entity).unwrap();
        let k = || -> HashMap<String, FieldDef> { HashMap::from([("k".to_string(), serde_json::from_value(serde_json::json!({"type": "int64"})).unwrap())]) };
        cat.register_keyed_relation("R", "A", "B", k(), vec!["k".into()]).unwrap();
        cat.register_keyed_relation("R", "A", "B", k(), vec!["k".into()]).expect("the same key again");
        let refused = cat.register_relation_with("R", "A", "B", k()).expect_err("removing the key is refused");
        let said = refused.to_string();
        assert!(said.contains("R") && said.contains("portait la clé k") && said.contains("pas pris en charge"), "{said}");
        let unknown = cat.register_keyed_relation("S", "A", "B", k(), vec!["absent".into()]).expect_err("a key that is not a property");
        assert!(unknown.to_string().contains("absent"), "{unknown}");
    }

    /// L'écriture sans allocation rend octet pour octet ce que rend
    /// `cellule_csv` — le format du COPY ne change pas.
    #[test]
    fn pousser_cellule_rend_ce_que_rend_cellule_csv() {
        use crate::connection::CypherValue as V;
        let s = |x: &str| V::String(x.into());
        let cas = vec![
            V::Null, s(""), s("abc"), s("a,b"), s("dit \"oui\""), s("l1\nl2"), s("c:\\x\r"), s("é—ü"),
            V::Int(-42), V::Int(0), V::Float(0.1), V::Float(-3.0), V::Float(f64::NAN), V::Float(1e300), V::Bool(true),
            V::List(vec![]), V::List(vec![V::Float(0.5)]), V::List(vec![V::Null]),
            V::List(vec![V::Float(0.5), V::Int(2), V::Null, V::Bool(false)]),
            V::List(vec![s("a"), s("b")]),
        ];
        for v in &cas {
            let mut ligne = String::from("x,");
            pousser_cellule(&mut ligne, v);
            assert_eq!(ligne, format!("x,{}", cellule_csv(v)), "{v:?}");
            if let V::String(t) = v {
                let mut ligne = String::new();
                pousser_texte(&mut ligne, t);
                assert_eq!(ligne, cellule_csv(v), "{v:?}");
            }
        }
    }
    use super::tables_sans_index_plein_texte as sans_index;
    use std::collections::HashMap;

    fn ouvertes(noms: &[&str]) -> HashMap<String, ()> {
        noms.iter().map(|n| ((*n).to_string(), ())).collect()
    }

    fn veut(noms: &[&str]) -> Vec<String> {
        noms.iter().map(|n| (*n).to_string()).collect()
    }

    /// Sur le chemin natif, l'index vit avec les données : il n'y a aucun
    /// handle à ouvrir, donc jamais d'alarme. Sans cette clause, chaque
    /// ingestion native crierait au loup.
    #[test]
    fn le_chemin_natif_ne_crie_jamais() {
        assert!(sans_index(true, veut(&["Doc", "Product"]), &ouvertes(&[])).is_empty());
    }

    /// Le cas qu'on veut attraper : une entité qui réclame le plein texte et
    /// qu'on écrit sans index ouvert. La recherche rendra zéro, et c'était le
    /// seul indice.
    #[test]
    fn une_table_reclamee_sans_handle_est_nommee() {
        let vus = sans_index(false, veut(&["Doc", "Product"]), &ouvertes(&["Product"]));
        assert_eq!(vus, vec!["Doc".to_string()]);
    }

    /// Une alarme par table, pas par ligne : les groupes d'un même lot
    /// répètent le nom autant de fois qu'il y a de jeux de colonnes.
    #[test]
    fn une_alarme_par_table_et_triee() {
        let vus = sans_index(false, veut(&["Zebre", "Doc", "Doc", "Alpha"]), &ouvertes(&[]));
        assert_eq!(vus, vec!["Alpha".to_string(), "Doc".to_string(), "Zebre".to_string()]);
    }

    /// Et rien à dire quand tout est en place — le silence est correct ici.
    #[test]
    fn tout_ouvert_ne_dit_rien() {
        assert!(sans_index(false, veut(&["Doc"]), &ouvertes(&["Doc"])).is_empty());
    }

    use super::*;
    use crate::config::{EntityConfig, SimpleFieldDef, FieldType};
    use crate::chunker::{Chunker, ChunkerConfig};

    fn make_entity_config() -> EntityConfig {
        let mut fields = HashMap::new();
        fields.insert("name".into(), SimpleFieldDef {
            field_type: FieldType::String,
            is_title: true,
            is_content: false,
            ..Default::default()
        });
        fields.insert("description".into(), SimpleFieldDef {
            field_type: FieldType::Text,
            is_title: false,
            is_content: true,
            ..Default::default()
        });
        fields.insert("details".into(), SimpleFieldDef {
            field_type: FieldType::Text,
            is_title: false,
            is_content: true,
            ..Default::default()
        });
        fields.insert("price".into(), SimpleFieldDef {
            field_type: FieldType::Double,
            is_title: false,
            is_content: false,
            ..Default::default()
        });
        EntityConfig {
            fields,
            ..Default::default()
        }
    }

    fn make_entity_configs() -> HashMap<String, EntityConfig> {
        let mut map = HashMap::new();
        map.insert("Product".into(), make_entity_config());
        map
    }

    fn make_chunker_cache(config: &EntityConfig) -> HashMap<ChunkerConfig, Chunker> {
        let key = ChunkerConfig::from(&config.chunking);
        let mut cache = HashMap::new();
        cache.insert(key.clone(), Chunker::new(key));
        cache
    }

    fn make_product_data(name: &str, description: &str, details: &str) -> BTreeMap<String, CypherValue> {
        let mut data = BTreeMap::new();
        data.insert("_uuid".into(), CypherValue::String("test-uuid-123".into()));
        data.insert("name".into(), CypherValue::String(name.into()));
        data.insert("description".into(), CypherValue::String(description.into()));
        data.insert("details".into(), CypherValue::String(details.into()));
        data.insert("price".into(), CypherValue::Float(29.99));
        data
    }

    // ── ChunkRecordNode::compute_chunks tests ──

    #[test]
    fn chunk_simple_entity_produces_chunks() {
        let configs = make_entity_configs();
        let config = configs.get("Product").unwrap();
        let cache = make_chunker_cache(config);
        let (entity_ref, _resolver) = EntityRef::new("Product");

        let data = make_product_data("Red Shoes", "A nice pair of red shoes.", "Made in Italy.");
        let (chunks, links) = ChunkRecordNode::compute_chunks(
            "Product", "test-uuid-123", &entity_ref, &data, &configs, &cache,
        );

        // Should produce chunks for both content fields (description + details)
        assert!(!chunks.is_empty(), "should produce at least one chunk");
        assert_eq!(chunks.len(), links.len(), "each chunk should have a link");
    }

    #[test]
    fn chunk_entity_names_correct() {
        let configs = make_entity_configs();
        let config = configs.get("Product").unwrap();
        let cache = make_chunker_cache(config);
        let (entity_ref, _resolver) = EntityRef::new("Product");

        let data = make_product_data("Shoes", "Description text.", "Details text.");
        let (chunks, links) = ChunkRecordNode::compute_chunks(
            "Product", "uuid-1", &entity_ref, &data, &configs, &cache,
        );

        for chunk in &chunks {
            assert_eq!(chunk.entity_name, "Product_Chunk");
        }
        for link in &links {
            assert_eq!(link.rel_name, "Product_CHUNKED_FROM");
        }
    }

    #[test]
    fn chunk_has_title_from_parent() {
        let configs = make_entity_configs();
        let config = configs.get("Product").unwrap();
        let cache = make_chunker_cache(config);
        let (entity_ref, _resolver) = EntityRef::new("Product");

        let data = make_product_data("Red Shoes", "A product description.", "Some details.");
        let (chunks, _) = ChunkRecordNode::compute_chunks(
            "Product", "uuid-1", &entity_ref, &data, &configs, &cache,
        );

        for chunk in &chunks {
            let title = chunk.data.get("_title").and_then(|v| v.as_str()).unwrap();
            assert_eq!(title, "Red Shoes");
        }
    }

    #[test]
    fn chunk_has_embed_hash_empty() {
        let configs = make_entity_configs();
        let config = configs.get("Product").unwrap();
        let cache = make_chunker_cache(config);
        let (entity_ref, _resolver) = EntityRef::new("Product");

        let data = make_product_data("Shoes", "Description.", "Details.");
        let (chunks, _) = ChunkRecordNode::compute_chunks(
            "Product", "uuid-1", &entity_ref, &data, &configs, &cache,
        );

        for chunk in &chunks {
            let embed_hash = chunk.data.get("_embed_hash").and_then(|v| v.as_str()).unwrap();
            assert_eq!(embed_hash, "", "_embed_hash should be empty initially");
        }
    }

    #[test]
    fn chunk_has_text_hash() {
        let configs = make_entity_configs();
        let config = configs.get("Product").unwrap();
        let cache = make_chunker_cache(config);
        let (entity_ref, _resolver) = EntityRef::new("Product");

        let data = make_product_data("Shoes", "Some description text.", "");
        let (chunks, _) = ChunkRecordNode::compute_chunks(
            "Product", "uuid-1", &entity_ref, &data, &configs, &cache,
        );

        for chunk in &chunks {
            let hash = chunk.data.get("_text_hash").and_then(|v| v.as_str()).unwrap();
            assert!(!hash.is_empty(), "_text_hash should not be empty");
        }
    }

    #[test]
    fn chunk_parent_field_set_correctly() {
        let configs = make_entity_configs();
        let config = configs.get("Product").unwrap();
        let cache = make_chunker_cache(config);
        let (entity_ref, _resolver) = EntityRef::new("Product");

        let data = make_product_data("Shoes", "Description text.", "Details text.");
        let (chunks, _) = ChunkRecordNode::compute_chunks(
            "Product", "uuid-1", &entity_ref, &data, &configs, &cache,
        );

        let fields: HashSet<String> = chunks.iter()
            .filter_map(|c| c.data.get("_parent_field").and_then(|v| v.as_str()).map(|s| s.to_string()))
            .collect();

        // content_fields are sorted: ["description", "details"]
        assert!(fields.contains("description"), "should have description chunks");
        assert!(fields.contains("details"), "should have details chunks");
    }

    #[test]
    fn chunk_content_offset_multi_fields() {
        let configs = make_entity_configs();
        let config = configs.get("Product").unwrap();
        let cache = make_chunker_cache(config);
        let (entity_ref, _resolver) = EntityRef::new("Product");

        // content_fields sorted = ["description", "details"]
        let desc = "A short description.";
        let details = "Some details here.";
        let data = make_product_data("Shoes", desc, details);
        let (chunks, _) = ChunkRecordNode::compute_chunks(
            "Product", "uuid-1", &entity_ref, &data, &configs, &cache,
        );

        // description chunks should have _content_offset = 0
        let desc_chunks: Vec<_> = chunks.iter()
            .filter(|c| c.data.get("_parent_field").and_then(|v| v.as_str()) == Some("description"))
            .collect();
        for c in &desc_chunks {
            let offset = c.data.get("_content_offset").and_then(|v| v.as_i64()).unwrap();
            assert_eq!(offset, 0, "description chunks should have offset 0");
        }

        // details chunks should have _content_offset = len(description) + 2 ("\n\n")
        let expected_details_offset = desc.len() as i64 + 2;
        let details_chunks: Vec<_> = chunks.iter()
            .filter(|c| c.data.get("_parent_field").and_then(|v| v.as_str()) == Some("details"))
            .collect();
        for c in &details_chunks {
            let offset = c.data.get("_content_offset").and_then(|v| v.as_i64()).unwrap();
            assert_eq!(offset, expected_details_offset,
                "details chunks should have offset = {} + 2 = {}", desc.len(), expected_details_offset);
        }
    }

    #[test]
    fn chunk_unknown_entity_returns_empty() {
        let configs = make_entity_configs();
        let config = configs.get("Product").unwrap();
        let cache = make_chunker_cache(config);
        let (entity_ref, _resolver) = EntityRef::new("Unknown");

        let data = make_product_data("X", "text", "text");
        let (chunks, links) = ChunkRecordNode::compute_chunks(
            "Unknown", "uuid-1", &entity_ref, &data, &configs, &cache,
        );

        assert!(chunks.is_empty());
        assert!(links.is_empty());
    }

    #[test]
    fn chunk_empty_content_returns_empty() {
        let configs = make_entity_configs();
        let config = configs.get("Product").unwrap();
        let cache = make_chunker_cache(config);
        let (entity_ref, _resolver) = EntityRef::new("Product");

        let data = make_product_data("Shoes", "", "");
        let (chunks, links) = ChunkRecordNode::compute_chunks(
            "Product", "uuid-1", &entity_ref, &data, &configs, &cache,
        );

        assert!(chunks.is_empty(), "empty content should produce no chunks");
        assert!(links.is_empty());
    }

    #[test]
    fn chunk_uuid_deterministic() {
        let configs = make_entity_configs();
        let config = configs.get("Product").unwrap();
        let cache = make_chunker_cache(config);

        let data = make_product_data("Shoes", "Description.", "Details.");

        let (entity_ref1, _) = EntityRef::new("Product");
        let (chunks1, _) = ChunkRecordNode::compute_chunks(
            "Product", "uuid-1", &entity_ref1, &data, &configs, &cache,
        );

        let (entity_ref2, _) = EntityRef::new("Product");
        let (chunks2, _) = ChunkRecordNode::compute_chunks(
            "Product", "uuid-1", &entity_ref2, &data, &configs, &cache,
        );

        assert_eq!(chunks1.len(), chunks2.len());
        for (c1, c2) in chunks1.iter().zip(chunks2.iter()) {
            let uuid1 = c1.data.get("_uuid").and_then(|v| v.as_str()).unwrap();
            let uuid2 = c2.data.get("_uuid").and_then(|v| v.as_str()).unwrap();
            assert_eq!(uuid1, uuid2, "chunk UUIDs should be deterministic");
        }
    }

    #[test]
    fn chunk_has_all_required_fields() {
        let configs = make_entity_configs();
        let config = configs.get("Product").unwrap();
        let cache = make_chunker_cache(config);
        let (entity_ref, _resolver) = EntityRef::new("Product");

        let data = make_product_data("Shoes", "A product description.", "");
        let (chunks, _) = ChunkRecordNode::compute_chunks(
            "Product", "uuid-1", &entity_ref, &data, &configs, &cache,
        );

        assert!(!chunks.is_empty());
        let chunk = &chunks[0];
        let required = [
            "_uuid", "_parent_uuid", "_parent_field", "_text", "_title",
            "_text_hash", "_embed_hash", "_index", "_start_char", "_end_char",
            "_start_line", "_end_line", "_core_start_char", "_core_end_char",
            "_core_start_line", "_core_end_line", "_content_offset",
        ];
        for field in &required {
            assert!(chunk.data.contains_key(*field), "missing field: {field}");
        }
    }

    // ── EmbedNode construction tests ──

    #[test]
    fn embed_node_default_columns() {
        let node = EmbedNode::new("test", search::SearchSignals::HYBRID, 64);
        assert_eq!(node.node_type(), "EmbedNode");
        assert_eq!(node.name(), "test");

        let config = *node.node_config()
            .and_then(|b| b.downcast::<serde_json::Value>().ok())
            .expect("expected serde_json::Value config");
        assert_eq!(config["text_field"], "_text");
        assert_eq!(config["embedding_col"], "embedding");
        assert_eq!(config["sparse_col"], "sparse");
        assert_eq!(config["gpu_batch_size"], 64);
    }

    #[test]
    fn embed_node_custom_columns() {
        let node = EmbedNode::new("e", search::SearchSignals::VECTOR, 128)
            .with_columns("content", "my_emb", "my_sparse");
        let config = *node.node_config()
            .and_then(|b| b.downcast::<serde_json::Value>().ok())
            .expect("expected serde_json::Value config");
        assert_eq!(config["text_field"], "content");
        assert_eq!(config["embedding_col"], "my_emb");
        assert_eq!(config["sparse_col"], "my_sparse");
    }

    #[test]
    fn embed_node_ports() {
        let node = EmbedNode::new("e", search::SearchSignals::HYBRID, 64);
        assert_eq!(node.inputs().len(), 2); // entities + trigger
        assert_eq!(node.outputs().len(), 2); // done + embedded
        assert_eq!(node.inputs()[0].name, "entities");
        assert_eq!(node.outputs()[0].name, "done");
        assert_eq!(node.outputs()[1].name, "embedded");
    }


    /// The witness of the lot `token-count-only-for-chunking`, in a file of its own (rule of 21 November 2026).
    mod token_bound;

    /// The witness of the lot `vector-replace-batch`, in a file of its own.
    mod vectors_replaced_in_one_batch;
}

// An annotation belongs at the parameter boundary, never in stored records or checkpoints.
fn typed_payload_param(value: CypherValue, ty: Option<&crate::config::FieldType>) -> CypherValue {
    match ty {
        Some(ty) if matches!(value, CypherValue::Null) =>
            CypherValue::Typed { value: Box::new(value), field_type: ty.clone() },
        Some(ty @ (crate::config::FieldType::Money | crate::config::FieldType::List(_) | crate::config::FieldType::Struct(_))) =>
            CypherValue::Typed { value: Box::new(value), field_type: ty.clone() },
        _ => value,
    }
}

#[cfg(test)]
mod tests_rafales {
    use super::*;
    use crate::burst::BurstSettings;
    use std::time::Duration;

    /// Un vecteur qui ne dépend que du texte : ce qu'un modèle rend quand le
    /// lot ne compte pas.
    fn vecteur(texte: &str) -> Vec<f32> {
        let somme: u32 = texte.bytes().map(u32::from).sum();
        vec![texte.len() as f32, somme as f32, (somme % 97) as f32 / 97.0]
    }

    /// Passe `works` par le pipeline ; rend ce qui a été écrit, dans l'ordre
    /// d'écriture, et la taille de chaque lot soumis.
    fn passer(works: &[String], lots: Batches) -> (Vec<(String, Vec<u32>)>, Vec<usize>) {
        let tailles = Mutex::new(Vec::new());
        let embed = |textes: &[String]| -> Result<Vec<Vec<f32>>, String> {
            tailles.lock().unwrap().push(textes.len());
            Ok(textes.iter().map(|t| vecteur(t)).collect())
        };
        let mut ecrits = Vec::new();
        embed_pipeline(works, lots, |w| w.as_str(), false, &embed, |chunk, vecteurs: Vec<Vec<f32>>| {
            assert_eq!(chunk.len(), vecteurs.len());
            for (w, v) in chunk.iter().zip(vecteurs) {
                ecrits.push((w.clone(), v.iter().map(|x| x.to_bits()).collect()));
            }
            Ok(())
        })
        .expect("pipeline");
        (ecrits, tailles.into_inner().unwrap())
    }

    /// **Le régulateur ne change que la taille des lots.** Le même corpus,
    /// découpé d'avance puis cadencé : chaque texte est écrit une fois, avec
    /// le même vecteur au bit près. Cadencé, l'ordre d'écriture est celui du
    /// corpus — un seul producteur.
    ///
    /// Avec un vrai modèle en Flex32, la composition du lot déplace un
    /// vecteur d'au plus quelques 1e-5 (rembourrage au plus long du lot) :
    /// mesuré le 3 octobre 2026 sur granite-278m, 4,4e-5 entre un texte seul
    /// et le même dans un lot — autant qu'entre deux cartes. C'était déjà
    /// vrai de tout changement de budget de lot.
    #[test]
    fn le_regulateur_ne_change_que_la_taille_des_lots() {
        let mut works: Vec<String> = (0..500).map(|i| format!("{}#{i}", "x".repeat(37 * (i % 23) + 5))).collect();
        works.sort_by_key(|w| w.len());
        let lens: Vec<usize> = works.iter().map(|w| w.len()).collect();
        let reglages = BurstSettings { target: Duration::from_millis(5), pause: Duration::ZERO };

        let (mut davance, lots_davance) = passer(&works, Batches::Fixed(crate::embedder::stable_batches(&lens, burst::ceiling(Some((128, 512)), 32))));
        let (cadence, lots_cadences) = passer(&works, burst::plan_with(&lens, Some((128, 512)), 32, Some(reglages)));

        // Cadencé : dans l'ordre du corpus, chacun une fois.
        assert_eq!(cadence.iter().map(|(w, _)| w).collect::<Vec<_>>(), works.iter().collect::<Vec<_>>());
        // D'avance, deux producteurs : l'ordre des lots n'est pas garanti, le contenu si.
        davance.sort_by_key(|(w, _)| works.iter().position(|x| x == w));
        assert_eq!(davance, cadence, "mêmes textes, mêmes vecteurs au bit près");
        // Et le régulateur a bien agi : il n'a pas découpé comme d'avance.
        assert_ne!(lots_davance.len(), lots_cadences.len(), "{lots_davance:?} / {lots_cadences:?}");
        assert_eq!(lots_cadences.iter().sum::<usize>(), 500);
    }
}

