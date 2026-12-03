//! E2E integration tests: checkpoint persistence and crash recovery.
//!
//! Tests the full checkpoint lifecycle:
//! - drain with checkpoint → execution completed, no pending checkpoints
//! - fail injection via RAG3WEAVER_FAIL_NODE → checkpoint preserved → resume → success
//! - verify checkpoint tables in real DB
//!
//! Uses a config WITHOUT knowledge bases (no vector/FTS extensions needed).
//!
//! Run with:
//! ```bash
//! ./run_e2e.sh --test e2e_checkpoint
//! ```

#![cfg(feature = "rag3db-native")]

use std::collections::{BTreeMap, HashMap};

use rag3weaver::config::{EntityDef, FieldDef, FieldType, RelationDef};
use rag3weaver::connection::CypherValue;
use rag3weaver::embedder::MockEmbedder;
use rag3weaver::{Catalog, CatalogConfig, Rag3dbConnection};
use rag3weaver::disponibilite::RegimeEcriture;

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn make_field(ft: FieldType) -> FieldDef {
    FieldDef { currency: None, scale: None,
        field_type: ft,
        title_for: None,
        content_for: None,
        boost: None,
        default_value: None,
    }
}

fn make_config() -> CatalogConfig {
    let mut doc_fields = HashMap::new();
    doc_fields.insert("title".to_string(), make_field(FieldType::String));
    doc_fields.insert("body".to_string(), make_field(FieldType::Text));

    let mut author_fields = HashMap::new();
    author_fields.insert("name".to_string(), make_field(FieldType::String));

    let mut entities = HashMap::new();
    entities.insert(
        "Document".to_string(),
        EntityDef {
            fields: doc_fields,
            hashsafe: Some(vec!["title".to_string()]),
            derived_from: None,
        },
    );
    entities.insert(
        "Author".to_string(),
        EntityDef {
            fields: author_fields,
            hashsafe: Some(vec!["name".to_string()]),
            derived_from: None,
        },
    );

    let mut relations = HashMap::new();
    relations.insert(
        "WRITTEN_BY".to_string(),
        RelationDef {
            from: "Document".to_string(),
            to: "Author".to_string(),
            properties: None,
            key: Vec::new(),
        },
    );

    CatalogConfig {
        name: Some("e2e-checkpoint".to_string()),
        entities,
        relations,
        embedding_dim: 4,
        ..Default::default()
    }
}

fn make_doc(title: &str) -> BTreeMap<String, CypherValue> {
    let mut data = BTreeMap::new();
    data.insert("title".to_string(), CypherValue::String(title.to_string()));
    data.insert(
        "body".to_string(),
        CypherValue::String("Some body text".to_string()),
    );
    data
}

fn make_author(name: &str) -> BTreeMap<String, CypherValue> {
    let mut data = BTreeMap::new();
    data.insert("name".to_string(), CypherValue::String(name.to_string()));
    data
}

fn make_catalog() -> Catalog {
    let conn = Rag3dbConnection::in_memory().expect("failed to create in-memory DB");
    Catalog::new(
        Box::new(conn),
        Box::new(MockEmbedder::new(4)),
        make_config(),
    )
    .avec_regime(RegimeEcriture::ParLot)
}

// ─── Tests ───────────────────────────────────────────────────────────────────

/// Normal drain → checkpoint completed → no pending checkpoints → DB tables exist.
#[test]
#[ignore]
fn checkpoint_drain_completed() {
    let mut catalog = make_catalog();
    catalog.initialize().unwrap();

    // Create entities + link
    let doc_ref = catalog.create("Document", make_doc("Test Doc")).unwrap();
    let author_ref = catalog.create("Author", make_author("Alice")).unwrap();
    catalog
        .link("WRITTEN_BY", doc_ref.clone(), author_ref.clone(), BTreeMap::new())
        .unwrap();

    // Drain with checkpoint
    let result = catalog.drain();
    assert_eq!(result.failed, 0);
    assert!(result.processed > 0);

    // Entities resolved
    assert!(doc_ref.is_ready());
    assert!(author_ref.is_ready());

    // No pending checkpoints
    let pending = catalog.check_pending_checkpoints().unwrap();
    assert!(pending.is_empty(), "no pending checkpoints after successful drain");

    // Verify _DataflowExecution table has a completed row
    let exec_rows = catalog
        .conn()
        .execute("MATCH (n:_DataflowExecution) RETURN n.status")
        
        .unwrap();
    assert!(
        !exec_rows.rows.is_empty(),
        "checkpoint execution row should exist in DB"
    );
    let status = exec_rows.rows[0][0].as_str().unwrap();
    assert_eq!(status, "completed");
}

/// Fail injection → checkpoint preserved → resume → success.
///
/// Graph: inserts → links (via trigger edge).
/// First drain: RAG3WEAVER_FAIL_NODE=links → inserts completes, links fails.
/// Resume: links executes normally → checkpoint completed.
#[test]
#[ignore]
fn checkpoint_fail_and_resume() {
    let mut catalog = make_catalog();
    catalog.initialize().unwrap();

    // Create entities + link (graph = inserts → links)
    let doc_ref = catalog.create("Document", make_doc("Resume Doc")).unwrap();
    let author_ref = catalog.create("Author", make_author("Bob")).unwrap();
    catalog
        .link("WRITTEN_BY", doc_ref.clone(), author_ref.clone(), BTreeMap::new())
        .unwrap();

    // Inject failure on "links" node
    catalog.set_fail_node(Some("links"));
    let result = catalog.drain();
    catalog.set_fail_node(None);

    // Drain failed
    assert!(result.failed > 0, "drain should have failed");

    // Checkpoint is pending (failed)
    let pending = catalog.check_pending_checkpoints().unwrap();
    assert_eq!(pending.len(), 1, "one failed checkpoint should be pending");
    let exec_id = pending[0].clone();

    // Verify execution status is 'failed' in DB
    let exec_rows = catalog
        .conn()
        .execute("MATCH (n:_DataflowExecution) RETURN n.status")
        
        .unwrap();
    assert_eq!(exec_rows.rows[0][0].as_str().unwrap(), "failed");

    // Verify "inserts" node was completed in the checkpoint
    let node_rows = catalog
        .conn()
        .execute(
            "MATCH (n:_DataflowNodeState) \
             WHERE n.status = 'completed' \
             RETURN n.node_name",
        )
        
        .unwrap();
    let completed_nodes: Vec<&str> = node_rows
        .rows
        .iter()
        .filter_map(|r| r[0].as_str())
        .collect();
    assert!(
        completed_nodes.contains(&"inserts"),
        "inserts should be completed in checkpoint, got: {:?}",
        completed_nodes
    );

    // Resume without fail injection → links should execute normally
    let resume_result = catalog.drain_resume(&exec_id).unwrap();
    assert_eq!(
        resume_result.failed, 0,
        "resume should succeed after removing fail injection"
    );

    // No more pending checkpoints
    let pending = catalog.check_pending_checkpoints().unwrap();
    assert!(pending.is_empty(), "checkpoint should be completed after resume");

    // Data is in the DB
    let doc_count = catalog.count("Document").unwrap();
    let author_count = catalog.count("Author").unwrap();
    assert_eq!(doc_count, 1);
    assert_eq!(author_count, 1);
}

/// After successful drain, checkpoint tables are cleaned up (status=completed).
/// A second drain creates a new independent checkpoint.
#[test]
#[ignore]
fn checkpoint_independent_per_drain() {
    let mut catalog = make_catalog();
    catalog.initialize().unwrap();

    // First drain
    catalog.create("Document", make_doc("Doc 1")).unwrap();
    let r1 = catalog.drain();
    assert_eq!(r1.failed, 0);

    // Second drain
    catalog.create("Document", make_doc("Doc 2")).unwrap();
    let r2 = catalog.drain();
    assert_eq!(r2.failed, 0);

    // Both executions should be completed
    let exec_rows = catalog
        .conn()
        .execute(
            "MATCH (n:_DataflowExecution) \
             RETURN n.status ORDER BY n.created_at",
        )
        
        .unwrap();
    assert_eq!(exec_rows.rows.len(), 2, "should have 2 checkpoint executions");
    for row in &exec_rows.rows {
        assert_eq!(row[0].as_str().unwrap(), "completed");
    }

    // No pending
    let pending = catalog.check_pending_checkpoints().unwrap();
    assert!(pending.is_empty());

    // Both documents in DB
    assert_eq!(catalog.count("Document").unwrap(), 2);
}

// ═══ La conformité, jouée contre le magasin Cypher ══════════════════════════

/// **La même suite que sur PostgreSQL** (`e2e_postgres::la_reprise_apres_incident_tient_sur_postgres`).
///
/// Deux implémentations d'un même trait, tenues à la main, divergent — le
/// 3 septembre 2026 l'a montré trois fois : les schémas de nœuds, le miroir
/// Rust de `search_base`, les registres de services des tests. La garde n'est
/// pas la bonne volonté, c'est **une** suite jouée contre les deux.
#[test]
#[ignore]
fn le_magasin_cypher_tient_le_contrat() {
    use std::sync::Arc;
    let conn = Rag3dbConnection::in_memory().expect("base en mémoire");
    let conn: Arc<dyn rag3weaver::connection::DbConnection> = Arc::new(conn);
    let store = rag3weaver::dataflow::checkpoint_store::CypherCheckpointStore::new(conn);
    rag3weaver::dataflow::checkpoint_store::verifier_conformite(&store, "cypher")
        .unwrap_or_else(|e| panic!("{e}"));
}

/// **Une reprise garde les liens vers les lignes nées dans le même drain**
/// (19 octobre 2026). Le point de reprise enregistre les entrées avant
/// qu'aucun nœud ne tourne : le lien `WRITTEN_BY` entre deux créations du lot
/// n'y a que les clés de corrélation de ses bouts. La reprise les rendait en
/// uuid vide, et le lien disparaissait sans un mot (`checkpoint_fail_and_resume`
/// comptait les lignes, jamais le lien). Elle les retrouve maintenant par les
/// lignes du même point de reprise.
#[test]
#[ignore]
fn une_reprise_garde_les_liens_vers_les_lignes_nees_dans_le_drain() {
    let mut catalog = make_catalog();
    catalog.initialize().unwrap();
    let doc_ref = catalog.create("Document", make_doc("Le lien survit")).unwrap();
    let author_ref = catalog.create("Author", make_author("Alma")).unwrap();
    catalog.link("WRITTEN_BY", doc_ref, author_ref, BTreeMap::new()).unwrap();
    catalog.set_fail_node(Some("links"));
    let tombe = catalog.drain();
    catalog.set_fail_node(None);
    assert!(tombe.failed > 0, "le drain tombe sur ses liens");
    let execution = catalog.check_pending_checkpoints().unwrap()[0].clone();
    let reprise = catalog.drain_resume(&execution).unwrap();
    assert_eq!(reprise.failed, 0, "{reprise:?}");
    let liens = catalog.execute_raw("MATCH (:Document)-[r:WRITTEN_BY]->(:Author) RETURN count(r)").unwrap();
    assert_eq!(liens.rows[0][0], CypherValue::Int(1), "le lien entre deux lignes nées dans le drain est posé par la reprise");
}
