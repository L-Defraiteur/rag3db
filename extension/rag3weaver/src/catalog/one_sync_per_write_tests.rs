//! **One synchronisation per write** (lucivy's measure of 30 November 2026: a write of one small file by the agent
//! made about 250 fsyncs, in as many synchronisation phases as full-text entities, one after the other). A flush
//! commits every full-text index that has writes, then syncs all their files together, then marks them.

use super::*;

use crate::config::{EntityConfig, FieldType, SimpleFieldDef};
use crate::connection::CypherValue;

const ENTITIES: [&str; 3] = ["Alpha", "Beta", "Gamma"];

fn catalog(root: &std::path::Path) -> Catalog {
    let config = CatalogConfig { name: Some("one-sync-per-write".into()), embedding_dim: 4, ..Default::default() };
    let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
    let mut catalog = Catalog::without_embedding_model(Box::new(conn), config);
    catalog.set_fts_storage(crate::fts_handle::FtsStorage::Files { base_path: root.to_string_lossy().into_owned() });
    catalog.initialize().unwrap();
    for e in ENTITIES {
        let body = SimpleFieldDef { field_type: FieldType::Text, is_content: true, ..Default::default() };
        let config = EntityConfig { fields: HashMap::from([("body".to_string(), body)]), signals: crate::search::SearchSignals::BM25, ..Default::default() };
        catalog.register_entity(e, config).unwrap();
    }
    catalog
}

/// One record in each entity, queued, then drained: one write that touches the three.
fn write_all(catalog: &mut Catalog, word: &str) {
    for e in ENTITIES {
        let data = BTreeMap::from([("body".to_string(), CypherValue::String(format!("{e} {word}")))]);
        catalog.mettre_en_file_la_creation(e, data).unwrap();
    }
    let r = catalog.drain();
    assert_eq!(r.failed, 0, "the write goes through: {:?}", r.warnings);
}

/// **A write that touches three full-text entities syncs their files in one phase**, and each of the three gets its
/// new generation.
#[test]
fn a_write_on_three_entities_syncs_their_files_in_one_phase() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("fts");
    let mut catalog = catalog(&root);
    // The indexes are born, with a first record each.
    write_all(&mut catalog, "first");
    assert!(catalog.fts_files.len() >= ENTITIES.len(), "a folder per entity: {}", catalog.fts_files.len());
    let before: HashMap<String, u64> = catalog.fts_files.iter().map(|s| (s.key(), s.next_generation())).collect();

    crate::fts_directory::phases::watch(&root);
    write_all(&mut catalog, "second");
    let advanced = catalog.fts_files.iter().filter(|s| before.get(&s.key()).is_some_and(|g| s.next_generation() > *g)).count();
    assert!(advanced >= ENTITIES.len(), "each entity written gets its generation: {advanced} of {}", catalog.fts_files.len());
    assert_eq!(
        crate::fts_directory::phases::count(&root),
        1,
        "the files of the {advanced} entities written are synced in one phase, not one per entity"
    );
}
