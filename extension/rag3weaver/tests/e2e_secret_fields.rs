//! M1: declared writes and reads, with synthetic keys only. No host handle resolution (M2).
#![cfg(all(feature = "rag3db-native", unix))]

use rag3weaver::{
    backend::{Backend, PreparedBackend},
    Rag3dbConnection,
};
use serde_json::{json, Value};
use std::{
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

fn manifest(dir: &Path) -> PathBuf {
    std::fs::write(
        dir.join("schema.json"),
        json!({
            "type":"object", "additionalProperties":false, "required":["name","value"],
            "properties":{"name":{"type":"string"}, "value":{"type":"string","minLength":8}}
        })
        .to_string(),
    )
    .unwrap();
    for action in ["put", "get"] {
        std::fs::write(dir.join(format!("{action}.mmd")), format!(
            "%% tool: {action}_secret\n%% description: Synthetic Secret field witness\n%% param: record json! -- Record identity or value\n%% result: record.record\ngraph LR\n record[\"EntityRecordNode(entity='Credential', action='{action}', record=$record)\"]\n"
        )).unwrap();
    }
    let m = json!({"version":1,"name":"synthetic-secrets","database":"private.rag3db",
        "embeddings":{"address":"127.0.0.1:9","model":"none","dimensions":8},
        "vector_extension":crate::common::vector_extension(),
        "entities":{"Credential":{"schema":"schema.json","config":{
            "hashsafe":["name"],"signals":[],"fields":{
                "name":{"type":"string","isContent":true},"value":{"type":"secret"}
            }}}},
        "tools":{"put_secret":{"graph":"put.mmd"},"get_secret":{"graph":"get.mmd"}}
    });
    let path = dir.join("backend.json");
    std::fs::write(&path, m.to_string()).unwrap();
    path
}

fn open(path: &Path) -> Backend {
    let p = PreparedBackend::load(path).expect("the declared Secret field loads");
    let db = p.path(&p.manifest.database);
    p.open(Box::new(Rag3dbConnection::new(&db).unwrap()), None)
        .unwrap()
}

static KEY_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

// Only this suite reads this variable; run_e2e gives each suite its own process.
// Restore the path, without opening any pre-existing key file.
struct KeyPath(Option<std::ffi::OsString>);
impl Drop for KeyPath {
    fn drop(&mut self) {
        match self.0.take() {
            Some(p) => std::env::set_var("RAG3WEAVER_MASTER_KEY_FILE", p),
            None => std::env::remove_var("RAG3WEAVER_MASTER_KEY_FILE"),
        }
    }
}

#[test]
#[ignore]
fn a_declared_secret_is_encrypted_and_read_as_a_handle_and_refuses_writes_without_a_key() {
    let _environment = KEY_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _restore = KeyPath(std::env::var_os("RAG3WEAVER_MASTER_KEY_FILE"));
    std::env::remove_var("RAG3WEAVER_MASTER_KEY_FILE");
    let keys = tempfile::tempdir().unwrap();
    let key = keys.path().join("synthetic.key");
    std::fs::write(&key, [0x57u8; 32]).unwrap();
    std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o600)).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let backend = open(&manifest(dir.path()));
    let secret = "synthetic-M1-only-78ab";
    let invalid = backend
        .call(
            "put_secret",
            json!({"record":{"name":"invalid","value":"qZ9"}}),
        )
        .unwrap_err();
    assert!(
        !invalid.contains("qZ9"),
        "validation must not echo a Secret input"
    );
    let error = backend
        .call(
            "put_secret",
            json!({"record":{"name":"absent","value":secret}}),
        )
        .unwrap_err();
    assert!(
        error.contains("RAG3WEAVER_MASTER_KEY_FILE"),
        "explicit missing-key refusal: {error}"
    );
    assert!(!error.contains(secret));
    let absent = backend
        .call("get_secret", json!({"record":{"name":"absent"}}))
        .unwrap();
    assert!(
        absent["result"]["data"].is_null(),
        "no partial write: {absent}"
    );
    std::env::set_var("RAG3WEAVER_MASTER_KEY_FILE", &key);
    let put = backend
        .call(
            "put_secret",
            json!({"record":{"name":"example","value":secret}}),
        )
        .unwrap();
    let get = backend
        .call("get_secret", json!({"record":{"name":"example"}}))
        .unwrap();
    for response in [&put, &get] {
        assert!(
            !response.to_string().contains(secret),
            "no plaintext response"
        );
        let value = &response["result"]["data"]["value"];
        assert!(
            value["handle"]
                .as_str()
                .is_some_and(|s| s.starts_with("secret://")),
            "{response}"
        );
        assert_eq!(value["last4"], "78ab");
    }
    assert_eq!(
        put["result"]["data"]["value"],
        get["result"]["data"]["value"]
    );
    let raw = backend
        .catalog
        .lock()
        .unwrap()
        .conn()
        .execute("MATCH (n:Credential) RETURN n.value")
        .unwrap();
    assert_eq!(raw.rows.len(), 1);
    let stored = raw.rows[0][0].as_str().expect("serialized envelope");
    assert!(!stored.contains(secret));
    let envelope: Value = serde_json::from_str(stored).expect("envelope, never plaintext");
    for field in ["v", "key_id", "nonce", "dek_wrapped", "ciphertext"] {
        assert!(!envelope[field].is_null(), "missing {field}");
    }
    std::env::remove_var("RAG3WEAVER_MASTER_KEY_FILE");
    let reread = backend
        .call("get_secret", json!({"record":{"name":"example"}}))
        .unwrap();
    assert_eq!(
        get["result"]["data"]["value"], reread["result"]["data"]["value"],
        "handles need no key"
    );
    let error = backend
        .call(
            "put_secret",
            json!({"record":{"name":"example","value":"synthetic-replacement"}}),
        )
        .unwrap_err();
    assert!(error.contains("RAG3WEAVER_MASTER_KEY_FILE"), "{error}");
    let raw_after = backend
        .catalog
        .lock()
        .unwrap()
        .conn()
        .execute("MATCH (n:Credential) RETURN n.value")
        .unwrap();
    assert_eq!(
        raw.rows, raw_after.rows,
        "a refused update preserves the envelope"
    );
    // Decode the physical envelope independently of the field projection.
    let core = serde_json::from_value::<rag3weaver::secret_fields::Envelope>(json!({
        "v":envelope["v"],"key_id":envelope["key_id"],"nonce":envelope["nonce"],
        "dek_wrapped":envelope["dek_wrapped"],"ciphertext":envelope["ciphertext"]
    }))
    .unwrap();
    let aad = serde_json::to_vec(&json!([
        "rag3weaver.Secret.field",
        envelope["v"],
        envelope["address"],
        envelope["generation"],
        envelope["last4"]
    ]))
    .unwrap();
    let wrapper = rag3weaver::secret_fields::FileKeyWrapper::load(&key).unwrap();
    assert_eq!(
        core.open_wrapped(&aad, &wrapper).unwrap(),
        secret.as_bytes()
    );
    let mut wrong_aad = aad;
    wrong_aad.push(1);
    assert!(core.open_wrapped(&wrong_aad, &wrapper).is_err());
    {
        let cat = backend.catalog.lock().unwrap();
        let uuid = put["result"]["uuid"].as_str().unwrap().to_string();
        assert_eq!(
            serde_json::to_value(&cat.get_many("Credential", &[uuid]).unwrap()[0]["value"])
                .unwrap(),
            get["result"]["data"]["value"]
        );
        let rows = cat
            .find_by_field(
                "Credential",
                "name",
                rag3weaver::connection::CypherValue::String("example".into()),
                &["value"],
            )
            .unwrap();
        assert_eq!(
            serde_json::to_value(
                rows[0]
                    .iter()
                    .find(|(k, _)| k.rsplit('.').next() == Some("value"))
                    .map(|(_, v)| v)
                    .expect("selected Secret column")
            )
            .unwrap(),
            get["result"]["data"]["value"]
        );
    }
    std::env::set_var("RAG3WEAVER_MASTER_KEY_FILE", &key);
    {
        use rag3weaver::connection::CypherValue as V;
        let mut cat = backend.catalog.lock().unwrap();
        let entity = cat
            .create(
                "Credential",
                std::collections::BTreeMap::from([
                    ("name".into(), V::String("direct".into())),
                    (
                        "value".into(),
                        V::String("synthetic-catalog-create-44fe".into()),
                    ),
                ]),
            )
            .unwrap();
        let uuid = entity.uuid().expect("resolved create");
        cat.update(
            "Credential",
            &uuid,
            std::collections::BTreeMap::from([(
                "value".into(),
                V::String("synthetic-catalog-update-55ac".into()),
            )]),
        )
        .unwrap();
        let row = cat.get("Credential", &uuid).unwrap().unwrap();
        assert_eq!(
            serde_json::to_value(&row["value"]).unwrap()["last4"],
            "55ac"
        );
        let short = cat
            .create(
                "Credential",
                std::collections::BTreeMap::from([
                    ("name".into(), V::String("short".into())),
                    ("value".into(), V::String("ƛ⚡".into())),
                ]),
            )
            .unwrap();
        let row = cat
            .get("Credential", &short.uuid().unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(
            serde_json::to_value(&row["value"]).unwrap()["last4"],
            "",
            "short secrets are never fully disclosed"
        );
    }
    drop(backend);
    assert_no_plaintext(
        dir.path(),
        &[
            secret,
            "synthetic-catalog-create-44fe",
            "synthetic-catalog-update-55ac",
            "ƛ⚡",
        ],
    );
}

#[test]
#[ignore]
fn a_secret_cannot_be_an_identity_indexed_text_an_original_copy_or_a_file_mirror() {
    let dir = tempfile::tempdir().unwrap();
    let path = manifest(dir.path());
    PreparedBackend::load(&path).expect("positive control: a valid Secret declaration");
    let original: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    for (property, value) in [
        ("isContent", json!(true)),
        ("isTitle", json!(true)),
        ("contentFor", json!(["Knowledge"])),
        ("rawOf", json!("name")),
    ] {
        let mut m = original.clone();
        m["entities"]["Credential"]["config"]["fields"]["value"][property] = value;
        std::fs::write(&path, m.to_string()).unwrap();
        let error = PreparedBackend::load(&path)
            .err()
            .expect("unsafe Secret declaration refused");
        assert!(error.contains("Secret"), "{property}: {error}");
    }
    let mut m = original.clone();
    m["entities"]["Credential"]["config"]["hashsafe"] = json!(["value"]);
    std::fs::write(&path, m.to_string()).unwrap();
    assert!(PreparedBackend::load(&path)
        .err()
        .expect("no secret identity")
        .contains("Secret"));
    let mut m = original;
    m["files_root"] = json!("mirror");
    m["entities"]["Credential"]["files"] =
        json!({"dir":"records","name":"{uuid}.md","header":["name"],"body":"value"});
    std::fs::write(&path, m.to_string()).unwrap();
    assert!(PreparedBackend::load(&path)
        .err()
        .expect("no plaintext mirror")
        .contains("Secret"));
    assert!(
        !dir.path().join("mirror").exists(),
        "rejected before writing any file"
    );
}

fn assert_no_plaintext(root: &Path, values: &[&str]) {
    for entry in std::fs::read_dir(root).unwrap() {
        let entry = entry.unwrap();
        let kind = entry.file_type().unwrap();
        if kind.is_dir() {
            assert_no_plaintext(&entry.path(), values);
        } else if kind.is_file() {
            let bytes = std::fs::read(entry.path()).unwrap();
            for value in values {
                assert!(
                    !bytes.windows(value.len()).any(|w| w == value.as_bytes()),
                    "plaintext in persisted file {:?}",
                    entry.file_name()
                );
            }
        }
    }
}

#[test]
#[ignore]
fn a_money_and_secret_record_keeps_exact_units_and_refuses_before_mutation() {
    use rag3weaver::connection::CypherValue as V;
    let _environment = KEY_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _restore = KeyPath(std::env::var_os("RAG3WEAVER_MASTER_KEY_FILE"));
    std::env::remove_var("RAG3WEAVER_MASTER_KEY_FILE");
    let keys = tempfile::tempdir().unwrap();
    let key = keys.path().join("synthetic-money.key");
    std::fs::write(&key, [0x39; 32]).unwrap();
    std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o600)).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = manifest(dir.path());
    let mut schema: Value =
        serde_json::from_slice(&std::fs::read(dir.path().join("schema.json")).unwrap()).unwrap();
    schema["properties"]["price"] = json!({"anyOf":[{"type":"object","format":"money","currency":"EUR","scale":6,
        "required":["minor","currency"],"additionalProperties":false,
        "properties":{"minor":{"type":"integer"},"currency":{"type":"string"}}},{"type":"null"}]});
    std::fs::write(dir.path().join("schema.json"), schema.to_string()).unwrap();
    let mut declaration: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    declaration["entities"]["Credential"]["config"]["fields"]["price"] =
        json!({"type":"money","currency":"EUR","scale":6});
    std::fs::write(&path, declaration.to_string()).unwrap();
    let backend = open(&path);
    let secret = "synthetic-secret-money-01ab";
    let price = json!({"minor":9_007_199_254_740_993_i64,"currency":"EUR"});
    let record = json!({"name":"exact","price":price,"value":secret});
    let error = backend
        .call("put_secret", json!({"record":record}))
        .unwrap_err();
    assert!(error.contains("RAG3WEAVER_MASTER_KEY_FILE"), "{error}");
    assert_eq!(
        backend.catalog.lock().unwrap().count("Credential").unwrap(),
        0
    );
    std::env::set_var("RAG3WEAVER_MASTER_KEY_FILE", &key);
    let put = backend
        .call("put_secret", json!({"record":record}))
        .unwrap();
    assert_eq!(put["result"]["data"]["price"], price);
    assert_eq!(put["result"]["data"]["value"]["last4"], "01ab");
    assert!(!put.to_string().contains(secret));
    let uuid = put["result"]["uuid"].as_str().unwrap().to_string();
    let physical = || {
        backend
            .catalog
            .lock()
            .unwrap()
            .conn()
            .execute("MATCH (n:Credential) RETURN n")
            .unwrap()
            .rows
    };
    let before = physical();
    for (i, bad) in [
        json!({"minor":1.5,"currency":"EUR"}),
        json!({"minor":17,"currency":"USD"}),
        json!({"minor":17,"currency":"EUR","scale":6}),
    ]
    .into_iter()
    .enumerate()
    {
        let error = backend
            .call(
                "put_secret",
                json!({"record":{"name":format!("bad-{i}"),"price":bad,"value":secret}}),
            )
            .unwrap_err();
        assert!(!error.contains(secret));
        assert_eq!(
            physical(),
            before,
            "invalid money never writes a secret or a partial row"
        );
    }
    {
        let mut cat = backend.catalog.lock().unwrap();
        let metadata =
            serde_json::to_value(cat.entity_configs().get("Credential").unwrap()).unwrap();
        assert_eq!(metadata["fields"]["price"]["currency"], "EUR");
        assert_eq!(metadata["fields"]["price"]["scale"], 6);
        let batch = vec![
            serde_json::from_value(json!({"name":"batch-valid","price":price,"value":secret}))
                .unwrap(),
            serde_json::from_value(
                json!({"name":"batch-refused","price":{"minor":1,"currency":"USD"},"value":secret}),
            )
            .unwrap(),
        ];
        assert!(cat.ingest_entities("Credential", batch).is_err());
        let updates = vec![
            (
                uuid.clone(),
                serde_json::from_value(json!({"price":price,"value":"synthetic-update-22cd"}))
                    .unwrap(),
            ),
            (
                uuid.clone(),
                serde_json::from_value(
                    json!({"price":{"minor":1,"currency":"USD"},"value":secret}),
                )
                .unwrap(),
            ),
        ];
        assert!(cat.update_many("Credential", updates).is_err());
        std::env::remove_var("RAG3WEAVER_MASTER_KEY_FILE");
        let error = cat
            .update(
                "Credential",
                &uuid,
                serde_json::from_value(
                    json!({"price":{"minor":1,"currency":"USD"},"value":"synthetic-update-22cd"}),
                )
                .unwrap(),
            )
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("money currency"),
            "Money is validated before Secret sealing: {error}"
        );
        let error = cat
            .update(
                "Credential",
                &uuid,
                serde_json::from_value(json!({"price":price,"value":"synthetic-update-22cd"}))
                    .unwrap(),
            )
            .unwrap_err()
            .to_string();
        assert!(error.contains("RAG3WEAVER_MASTER_KEY_FILE"), "{error}");
    }
    assert_eq!(
        physical(),
        before,
        "all refusals preserve exact money and the original ciphertext"
    );
    std::env::set_var("RAG3WEAVER_MASTER_KEY_FILE", &key);
    let null = backend
        .call(
            "put_secret",
            json!({"record":{"name":"null-price","price":null,"value":secret}}),
        )
        .unwrap();
    assert!(null["result"]["data"]["price"].is_null());
    let raw = backend
        .catalog
        .lock()
        .unwrap()
        .conn()
        .execute("MATCH (n:Credential) WHERE n.name='exact' RETURN n.price, n.value")
        .unwrap();
    assert!(
        matches!(raw.rows[0][0], V::Map(_)),
        "Money remains a native Struct, never JSON text"
    );
    assert_eq!(serde_json::to_value(&raw.rows[0][0]).unwrap(), price);
    assert!(raw.rows[0][1].as_str().is_some_and(|s| !s.contains(secret)));
    drop(backend);
    assert_no_plaintext(dir.path(), &[secret, "synthetic-update-22cd"]);
}
