use super::*;
fn files(d: &std::path::Path, key: &str) -> TeammateFiles {
    std::fs::create_dir_all(d.join("workspace")).unwrap();
    TeammateFiles::new(d.to_path_buf(), key)
}
const B: &[u8] = b"\x00\xffopaque\r\n\x80exact\x00";
#[test]
fn exact_opaque_bytes_survive_close_and_reopen_of_the_real_task_backend() {
    use std::sync::Arc;
    let d = tempfile::tempdir().unwrap();
    let (_, m) = super::super::chat_qui_code::depot_inscrit(d.path(), false);
    let chat: super::super::chat::ChatModel =
        Arc::new(|_| Err("no model in private storage test".into()));
    let h = Arc::new(super::super::chat_qui_code::hote(d.path(), chat));
    h.se_connaitre();
    let b = h.hosted(&m).unwrap();
    h.with_backend(&b, |_| ()).unwrap();
    h.ouvrir_une_tache(&b.id, "store").unwrap();
    let f = h.teammate_files(&b.id, "store").unwrap();
    let t = h.tache(&b.id, "store").unwrap();
    h.with_backend_id(&t.id, |_| ()).unwrap();
    let workspace = t
        .workspace
        .as_ref()
        .map(|w| w.racine.clone())
        .unwrap_or_else(|| t.arbre.clone());
    let s = Store::open(&f, &workspace, 128).unwrap();
    let r = s.put("opaque.bin", B).unwrap();
    assert_eq!(s.load(&r.handle).unwrap(), B);
    drop(s);
    let t = h.tache(&b.id, "store").unwrap();
    let session = h.open_session("attachment-private-fixture", None, vec![], None);
    let closed = h.close(Some(&session), &t.manifest);
    assert_eq!(closed["result"]["closed"], true, "{closed}");
    h.with_backend_id(&t.id, |_| ()).unwrap();
    let reopened =
        Store::open(&h.teammate_files(&b.id, "store").unwrap(), &workspace, 128).unwrap();
    assert_eq!(reopened.load(&r.handle).unwrap(), B);
    assert_eq!(r.scope, f.key);
    assert_eq!(r.sha256, hash(B));
    let rtext = reopened
        .put(
            "note.txt",
            b"workspace-attachment-read
",
        )
        .unwrap();
    let tool = h
        .with_backend_id(&t.id, |b| {
            use crate::agent::ToolBox;
            let backend = crate::backend_tools::BackendTools { backend: b };
            let declared = crate::declare::DeclarationTools {
                backend: b,
                inner: &backend,
            };
            let tools = super::super::chat::OutilsDuChat::de(b, &declared, true);
            assert!(
                tools.tool_defs().iter().any(|d| d.name == "read_file"),
                "reader is really authorized"
            );
            tools.call(&crate::llm::ToolCall {
                id: "read-received".into(),
                name: "read_file".into(),
                arguments: serde_json::json!({"path":rtext.path,"format":"brut"}).to_string(),
                provider_extra: None,
                at_ms: None,
            })
        })
        .unwrap();
    assert!(
        tool.content.contains("workspace-attachment-read"),
        "real guarded file reader: {}",
        tool.content
    );
    println!(
        "[workspace-received] {}",
        serde_json::json!({"opaque":r,"text":rtext,"workspace":workspace,"reader":"read_file","reader_result":tool.content,"backend_reopened":true})
    );
    h.close_session(&session);
    h.shutdown();
}
#[test]
fn two_equal_names_and_contents_are_distinct_occurrences_without_overwrite() {
    let d = tempfile::tempdir().unwrap();
    let f = files(d.path(), "project/A");
    let s = Store::open(&f, &d.path().join("workspace"), 128).unwrap();
    let a = s.put("same.bin", B).unwrap();
    let b = s.put("same.bin", B).unwrap();
    assert_ne!(
        a.handle, b.handle,
        "content identity is not occurrence identity"
    );
    assert_eq!(s.load(&a.handle).unwrap(), B);
    assert_eq!(s.load(&b.handle).unwrap(), B);
}
#[test]
fn another_task_cannot_resolve_a_handle_even_when_it_knows_the_storage_location() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(
        &files(d.path(), "project/A"),
        &d.path().join("workspace"),
        128,
    )
    .unwrap();
    let r = s.put("a.bin", B).unwrap();
    let other = Store::open(
        &files(d.path(), "project/B"),
        &d.path().join("workspace"),
        128,
    )
    .unwrap();
    assert!(
        other.load(&r.handle).is_err(),
        "handle is not a bearer grant across task scope"
    );
}
#[test]
fn interrupted_write_before_publication_yields_no_usable_reference() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(
        &files(d.path(), "project/A"),
        &d.path().join("workspace"),
        128,
    )
    .unwrap();
    let mut candidate = String::new();
    let result = s.put_before_publish("a.bin", B, |h| {
        candidate = h.into();
        Err("injected interruption before publication".into())
    });
    assert!(result.is_err());
    assert!(
        s.load(&candidate).is_err(),
        "private provisional handle cannot resolve after interruption"
    );
    let reopened = Store::open(
        &files(d.path(), "project/A"),
        &d.path().join("workspace"),
        128,
    )
    .unwrap();
    assert!(reopened.load(&candidate).is_err());
}
#[test]
fn corruption_is_not_returned_as_the_received_version() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(
        &files(d.path(), "project/A"),
        &d.path().join("workspace"),
        128,
    )
    .unwrap();
    let r = s.put("a.bin", B).unwrap();
    let id = r.handle.strip_prefix("attachment:").unwrap();
    std::fs::write(s.root.join(id).join("file-a.bin"), b"corrupted").unwrap();
    assert!(
        s.load(&r.handle).is_err(),
        "hash and size bind the immutable received version"
    );
}
#[test]
fn fixture_bounds_and_traversal_are_refused_without_persisted_reference() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(
        &files(d.path(), "project/A"),
        &d.path().join("workspace"),
        8,
    )
    .unwrap();
    for name in ["../escape", "/absolute", "a\\b", ""] {
        assert!(s.put(name, b"x").is_err());
    }
    assert!(s.put("too-big", B).is_err());
    assert_eq!(std::fs::read_dir(&s.root).unwrap().count(), 0);
    assert!(s.load("attachment:../../escape").is_err());
}
#[cfg(unix)]
#[test]
fn a_symlink_in_place_of_the_storage_root_is_refused() {
    let d = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("workspace")).unwrap();
    std::os::unix::fs::symlink(outside.path(), d.path().join("workspace/pieces")).unwrap();
    assert!(Store::open(
        &files(d.path(), "project/A"),
        &d.path().join("workspace"),
        128
    )
    .is_err());
    assert_eq!(std::fs::read_dir(outside.path()).unwrap().count(), 0);
}

#[test]
fn readonly_absence_never_creates_workspace_or_index_state() {
    let d=tempfile::tempdir().unwrap();
    let f=files(d.path(),"A");let w=d.path().join("workspace");
    assert!(Store::open_readonly(&f,&w,128).is_err());
    assert!(!w.join("pieces").exists());assert!(!d.path().join("attachment-records-private").exists());
    assert!(Store::open_readonly(&f,&d.path().join("missing"),128).is_err());
    assert!(!d.path().join("missing").exists());
}
#[test]
fn readonly_uses_the_same_validated_reference_and_refuses_scope_corruption_or_missing_payload() {
    let d=tempfile::tempdir().unwrap();let f=files(d.path(),"A");let w=d.path().join("workspace");
    let s=Store::open(&f,&w,128).unwrap();let r=s.put("file.bin",B).unwrap();
    let ro=Store::open_readonly(&f,&w,128).unwrap();
    let (observed,bytes)=ro.resolve(&r.handle).unwrap();assert_eq!(observed,r);assert_eq!(bytes,B);
    assert!(ro.resolve("attachment:11111111111111111111111111111111").is_err());
    let other=files(d.path(),"B");assert!(Store::open_readonly(&other,&w,128).unwrap().resolve(&r.handle).is_err());
    std::fs::write(w.join(&r.path),b"changed").unwrap();assert!(ro.resolve(&r.handle).is_err());
    std::fs::remove_file(w.join(&r.path)).unwrap();assert!(ro.resolve(&r.handle).is_err());
    assert!(!w.join(&r.path).exists());
}
#[test]
fn readonly_refuses_a_symlinked_root_without_repairing_it() {
    let d=tempfile::tempdir().unwrap();let f=files(d.path(),"A");let w=d.path().join("workspace");
    let outside=d.path().join("outside");std::fs::create_dir(&outside).unwrap();
    std::os::unix::fs::symlink(&outside,w.join("pieces")).unwrap();
    assert!(Store::open_readonly(&f,&w,128).is_err());
    assert!(std::fs::symlink_metadata(w.join("pieces")).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read_dir(&outside).unwrap().count(),0);
}
