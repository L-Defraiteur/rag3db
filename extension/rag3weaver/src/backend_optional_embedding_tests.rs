//! Missing dense capability is not an absent, fictitious or unreachable model.
use super::*;

fn fixture(signals: Value) -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("item.json"), serde_json::to_vec(&json!({
        "type":"object", "additionalProperties":false, "required":["id","name"],
        "properties":{"id":{"type":"string"},"name":{"type":"string"}}
    })).unwrap()).unwrap();
    let path = root.path().join("backend.json");
    std::fs::write(&path, serde_json::to_vec(&json!({
        "version":1,"name":"lexical","database":"private.rag3db","buffer_pool":134217728,
        "entities":{"Item":{"schema":"item.json","config":{
            "fields":{"id":{"type":"string","isTitle":true},"name":{"type":"string","isContent":true}},
            "hashsafe":["id"],"signals":signals
        }}},"tools":{}
    })).unwrap()).unwrap();
    (root,path)
}

#[test]
fn a_lexical_backend_without_an_embedding_source_loads_without_inventing_a_model() {
    let (root,path) = fixture(json!(["bm25"]));
    let prepared = PreparedBackend::load(&path).unwrap_or_else(|error| panic!("a lexical backend needs no model declaration: {error}"));
    assert!(!prepared.needs_embeddings());
    assert!(prepared.describe()["embeddings"].is_null(), "an undeclared source was invented");
    let (embedder,reason) = prepared.embedder_or_absent();
    assert!(embedder.is_none() && reason.is_none(), "lexical absence became an embedding failure");
    assert!(!root.path().join("private.rag3db").exists(), "loading created storage");
}

#[test]
fn a_dense_backend_still_refuses_a_missing_model_before_storage() {
    let (root,path) = fixture(json!(["vector"]));
    let error = PreparedBackend::load(&path).err().expect("a dense backend without its source was accepted");
    assert!(error.contains("models.embed") || error.contains("embedding"), "{error}");
    assert!(!root.path().join("private.rag3db").exists());
}

#[test]
fn a_lexical_backend_still_validates_an_explicit_embedding_declaration() {
    let (_root,path) = fixture(json!([]));
    let mut manifest: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    manifest["models"] = json!({"embed":{"provider":"openai","model":"declared","address":"http://127.0.0.1:9"}});
    std::fs::write(&path,serde_json::to_vec(&manifest).unwrap()).unwrap();
    assert!(PreparedBackend::load(&path).is_err(), "an explicit malformed source was silently ignored");
}

#[cfg(feature="rag3db-native")]
#[test]
fn a_lexical_backend_opens_and_reopens_private_storage_without_dense_identity_or_debt() {
    use std::collections::BTreeMap;
    use crate::connection::CypherValue;
    let (_root,path) = fixture(json!(["bm25"]));
    {
        let mut backend = PreparedBackend::load(&path).unwrap().open_on_disk().unwrap();
        assert!(backend.avertissements().is_empty(), "{:?}",backend.avertissements());
        {
            let mut catalog = backend.catalog.lock().unwrap();
            assert!(catalog.registered_embedding_models().unwrap().is_empty());
            assert!(catalog.index_progress().unwrap().model.is_none());
            catalog.ingest_entities("Item",vec![BTreeMap::from([
                ("id".into(),CypherValue::String("synthetic".into())),
                ("name".into(),CypherValue::String("private lexical record".into()))
            ])]).unwrap();
        }
        backend.shutdown().unwrap();
    }
    let mut backend = PreparedBackend::load(&path).unwrap().open_on_disk().unwrap();
    {
        let catalog = backend.catalog.lock().unwrap();
        let rows = catalog.execute_raw("MATCH (item:Item) RETURN item.name").unwrap();
        assert_eq!(rows.rows.len(),1);
        assert_eq!(rows.rows[0][0].as_str(),Some("private lexical record"));
        assert!(catalog.registered_embedding_models().unwrap().is_empty());
        assert!(catalog.index_progress().unwrap().model.is_none());
    }
    backend.shutdown().unwrap();
}
