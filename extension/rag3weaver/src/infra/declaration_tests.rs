use serde_json::{json, Value};

use super::{load_declarations, InfraDeclaration};

fn example() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/infra/example.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn the_shipped_example_declaration_reads_with_its_services() {
    let d = InfraDeclaration::parse(&example().to_string()).expect("the example reads");
    assert_eq!(d.host, "example-host");
    assert_eq!(d.services.keys().map(String::as_str).collect::<Vec<_>>(), ["host", "nightly-cleanup", "pusher"]);
    assert_eq!(d.services["host"].binary.as_ref().unwrap().sha256, "0".repeat(64));
    assert_eq!(d.services["pusher"].secrets["GOOGLE_APPLICATION_CREDENTIALS"], "secret://vault/pusher/prod/VERTEX_SA");
    assert_eq!(d.unmanaged[0].port, "127.0.0.1:7001");
}

#[test]
fn an_environment_value_has_no_place_in_a_declaration() {
    let mut v = example();
    v["services"]["host"]["environment"] = json!({"API_KEY": "fake-sk-0123456789"});
    let e = InfraDeclaration::parse(&v.to_string()).unwrap_err();
    assert!(e.contains("environment"), "{e}");
}

#[test]
fn a_secret_that_is_not_a_vault_handle_is_refused() {
    for value in ["fake-sk-0123456789", "secret://fields/a/b", "secret://vault/pusher"] {
        let mut v = example();
        v["services"]["pusher"]["secrets"]["GOOGLE_APPLICATION_CREDENTIALS"] = json!(value);
        let e = InfraDeclaration::parse(&v.to_string()).unwrap_err();
        assert!(e.contains("not a vault handle") && e.contains("pusher"), "{value}: {e}");
        assert!(!e.contains("fake-sk"), "a refusal never repeats the value: {e}");
    }
}

#[test]
fn a_bad_digest_unit_or_version_is_refused_and_named() {
    let cases: [(&str, fn(&mut Value)); 3] = [
        ("64 hexadecimal", |v| v["services"]["host"]["binary"]["sha256"] = json!("abc")),
        ("not a unit name", |v| v["services"]["host"]["units"] = json!(["host; rm -rf /"])),
        ("version 2", |v| v["version"] = json!(2)),
    ];
    for (said, edit) in cases {
        let mut v = example();
        edit(&mut v);
        let e = InfraDeclaration::parse(&v.to_string()).unwrap_err();
        assert!(e.contains(said), "« {said} » expected: {e}");
    }
}

#[test]
fn declarations_are_read_from_the_declared_directory_and_a_refused_file_is_named() {
    let dir = tempfile::tempdir().unwrap();
    let mut second = example();
    second["host"] = json!("other-host");
    std::fs::write(dir.path().join("b-other.json"), second.to_string()).unwrap();
    std::fs::write(dir.path().join("a-example.json"), example().to_string()).unwrap();
    std::fs::write(dir.path().join("README.md"), "not a declaration").unwrap();
    let read = load_declarations(dir.path()).unwrap();
    assert_eq!(read.iter().map(|(_, d)| d.host.as_str()).collect::<Vec<_>>(), ["example-host", "other-host"]);
    let mut bad = example();
    bad["version"] = json!(3);
    std::fs::write(dir.path().join("c-bad.json"), bad.to_string()).unwrap();
    let e = load_declarations(dir.path()).unwrap_err();
    assert!(e.contains("c-bad.json"), "{e}");
}
