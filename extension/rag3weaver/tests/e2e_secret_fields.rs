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
