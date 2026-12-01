//! **A tagged commit that fails brings the index back** (ticket of 30 November 2026, « un commit_tagged en erreur
//! laisse un document servi après la fermeture »). `commit_tagged(g)` fails after lucivy committed the fragments
//! (injected by [`super::FAIL_AFTER_TAGGED_COMMIT`]); the host then closes normally and opens again. The document of
//! the failed commit is not served, and the folder is at the generation the base validated.

use super::*;

use crate::config::{EntityConfig, FieldType, SimpleFieldDef};
use crate::connection::CypherValue;

const ENTITY: &str = "Alpha";

fn open(base: &std::path::Path, root: &std::path::Path) -> Catalog {
    let config = CatalogConfig { name: Some("failed-tagged-commit".into()), embedding_dim: 4, ..Default::default() };
    let conn = crate::Rag3dbConnection::new(base).expect("the base on disk");
    let mut catalog = Catalog::without_embedding_model(Box::new(conn), config);
    catalog.set_fts_storage(crate::fts_handle::FtsStorage::Files { base_path: root.to_string_lossy().into_owned() });
    catalog.initialize().unwrap();
    let body = SimpleFieldDef { field_type: FieldType::Text, is_content: true, ..Default::default() };
    let config = EntityConfig { fields: HashMap::from([("body".to_string(), body)]), signals: crate::search::SearchSignals::BM25, ..Default::default() };
    catalog.register_entity(ENTITY, config).unwrap();
    catalog
}

fn write(catalog: &mut Catalog, word: &str) -> FlushResult {
    let data = BTreeMap::from([("body".to_string(), CypherValue::String(format!("{ENTITY} {word}")))]);
    catalog.mettre_en_file_la_creation(ENTITY, data).unwrap();
    catalog.drain()
}

/// The documents of the full-text index of the entity that contain `word`.
fn served(catalog: &mut Catalog, word: &str) -> usize {
    let handle = catalog.fts_handle_nomme(ENTITY).unwrap_or_else(|e| panic!("the full-text index of {ENTITY} opens: {e}"));
    assert!(handle.field("body").is_some(), "the index has the field body");
    let query = lucivy_core::query::QueryConfig {
        query_type: "contains".into(),
        field: Some("body".into()),
        value: Some(word.to_string()),
        ..Default::default()
    };
    handle.search(&query, 100, None).unwrap_or_else(|e| panic!("search {word}: {e}")).len()
}

/// **The document of a failed tagged commit is not served after a normal close.** Before the fix, lucivy's `close()`
/// committed the fragment that carried it under the current generation, and the closing mark named that state.
#[test]
fn a_failed_tagged_commit_does_not_serve_its_document_after_a_normal_close() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().join("base.rag3db");
    let root = tmp.path().join("fts");
    let folder = {
        let mut catalog = open(&base, &root);
        let r = write(&mut catalog, "orchidea");
        assert_eq!(r.failed, 0, "the first write goes through: {:?}", r.warnings);
        assert_eq!(served(&mut catalog, "orchidea"), 1, "the first document is served");
        let storage = catalog.fts_files.iter().find(|s| s.path().starts_with(&root)).expect("the folder of the entity").clone();
        let folder = storage.path().to_path_buf();
        let validated = catalog.read_meta_key(&format!("fts_generation:{}", storage.key())).unwrap();
        assert!(validated.is_some(), "the base validated a generation of {}", folder.display());

        FAIL_AFTER_TAGGED_COMMIT.lock().unwrap().push(folder.clone());
        let r = write(&mut catalog, "quokkaline");
        assert!(
            !FAIL_AFTER_TAGGED_COMMIT.lock().unwrap().contains(&folder),
            "the injected failure was reached by the write: {:?}",
            r.warnings
        );
        // The revert succeeded: the entity is not marked to rebuild, the next opening serves the folder as it is.
        assert!(
            !catalog.fts_pending_entities().unwrap().contains(&ENTITY.to_string()),
            "the index went back to the validated generation, with no rebuild: {:?}",
            r.warnings
        );
        // The normal close of the host.
        let _ = catalog.shutdown();
        folder
    };

    let mut catalog = open(&base, &root);
    assert_eq!(served(&mut catalog, "orchidea"), 1, "the validated document is still served");
    assert_eq!(served(&mut catalog, "quokkaline"), 0, "the document of the failed tagged commit is not served after the close");
    let key = folder.file_name().unwrap().to_string_lossy().to_string();
    let base_generation = catalog.read_meta_key(&format!("fts_generation:{key}")).unwrap().and_then(|v| v.parse::<u64>().ok());
    assert_eq!(
        crate::fts_directory::generation_on_disk(&folder),
        base_generation,
        "the folder is at the generation the base validated"
    );
}
