#![cfg(all(feature = "code", feature = "rag3db-native"))]
//! Fixture stock.xlsx is copied byte-for-byte from TTY pin 22cc3a4795.
//! No format inference from FileSource's lossy text is performed by this witness.
use std::sync::Arc;
use rag3weaver::code_tools::{FileSource, WorkingTree};
use rag3weaver::dataflow::{Node, NodeContext};
use rag3weaver::dataflow::code_nodes::ReadFileNode;
use rag3weaver::dataflow::services::ServiceRegistry;

fn execute(source: Arc<dyn FileSource>, path: &str) -> Result<(), String> {
    let mut services = ServiceRegistry::new();
    services.register("file_source", source);
    let mut context = NodeContext::with_services(Arc::new(services));
    ReadFileNode::new("read-attachment", path).execute(&mut context)
}

#[test]
fn ordinary_text_is_still_read_by_the_node() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("note.txt"), "texte ordinaire\nune seconde ligne\n").unwrap();
    execute(Arc::new(WorkingTree::new(directory.path())), "note.txt").unwrap();
}

#[test]
fn an_xlsx_fixture_is_not_read_as_text_but_answered_with_its_reference() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("stock.xlsx"), include_bytes!("fixtures/read_file_attachment/stock.xlsx")).unwrap();
    let source = WorkingTree::new(directory.path());
    let read = rag3weaver::code_tools::read_file_checked(&source, None, &rag3weaver::code_tools::RootPolicy::closed(), "stock.xlsx", 1, 2000)
        .expect("a verified format is the read's answer, not an error");
    let document = read.expect_err("this XLSX container must not be read as text, not returned as a lossy ZIP dump");
    assert_eq!(document.format, "xlsx");
    assert!(document.summary.starts_with("stock.xlsx") && !document.summary.contains('\n'), "{}", document.summary);
    assert!(document.reference.starts_with("file:") && document.reference.contains("/stock.xlsx@"), "{}", document.reference);
    // The node answers with the document as its result (its exact shape in the agent's tool turn: backend witness
    // read_file_refusal), it does not fail the graph.
    execute(Arc::new(source), "stock.xlsx").expect("the verified document is the node's result");
}

#[test]
fn a_file_outside_the_authorized_source_is_refused() {
    let source = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("stock.xlsx"), include_bytes!("fixtures/read_file_attachment/stock.xlsx")).unwrap();
    let result = execute(Arc::new(WorkingTree::new(source.path())), outside.path().join("stock.xlsx").to_str().unwrap());
    assert!(result.is_err(), "outside source, closed RootPolicy must refuse: {result:?}");
}

#[test]
fn authorized_bytes_are_not_reopened_as_text() {
    use rag3weaver::code_tools::ByteRead;
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct Source(Arc<AtomicUsize>);
    impl FileSource for Source {
        fn cursor(&self) -> String { "remote:authorized".into() }
        fn list(&self) -> Result<Vec<String>, String> { Ok(vec!["note.txt".into()]) }
        fn read(&self, _: &str) -> Result<Option<String>, String> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(Some("a different version through the text API".into()))
        }
        fn open_bytes(&self, _: &str) -> Result<ByteRead, String> {
            Ok(ByteRead::Stream(Box::new(std::io::Cursor::new(b"authorized bytes\n".to_vec()))))
        }
    }
    let calls = Arc::new(AtomicUsize::new(0));
    execute(Arc::new(Source(calls.clone())), "note.txt").unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 0, "the authorized byte stream must be reused, not replaced by a second text read");
}

#[test]
fn an_incomplete_zip_is_a_technical_refusal() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("broken.xlsx"), b"PK\x03\x04truncated package").unwrap();
    assert!(execute(Arc::new(WorkingTree::new(directory.path())), "broken.xlsx").is_err());
}

#[test]
fn a_mutated_byte_occurrence_is_refused_as_changed() {
    use rag3weaver::code_tools::{ByteRead, ByteStream};
    use std::sync::Mutex;
    struct Source(Mutex<Option<Box<dyn ByteStream>>>);
    impl FileSource for Source {
        fn cursor(&self) -> String { "fixture:stale".into() }
        fn list(&self) -> Result<Vec<String>, String> { Ok(vec!["note.txt".into()]) }
        fn read(&self, _: &str) -> Result<Option<String>, String> { panic!("no text fallback") }
        fn open_bytes(&self, _: &str) -> Result<ByteRead, String> {
            Ok(ByteRead::Stream(self.0.lock().unwrap().take().unwrap()))
        }
    }
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("note.txt"), b"initial").unwrap();
    let stream = match WorkingTree::new(directory.path()).open_bytes("note.txt").unwrap() {
        ByteRead::Stream(stream) => stream,
        _ => panic!("authorized bytes unavailable"),
    };
    std::fs::write(directory.path().join("note.txt"), b"changed and longer").unwrap();
    let error = execute(Arc::new(Source(Mutex::new(Some(stream)))), "note.txt").unwrap_err();
    assert!(error.contains("Changed"), "{error}");
}

#[test]
fn a_text_only_source_never_claims_verified_bytes() {
    use rag3weaver::code_tools::{ByteRead, Snapshot};
    let source = Snapshot::new("text-only", [("not-a-workbook.xlsx".into(), "ordinary UTF-8 text".into())]);
    assert!(matches!(source.open_bytes("not-a-workbook.xlsx").unwrap(), ByteRead::Unavailable));
    execute(Arc::new(source), "not-a-workbook.xlsx").unwrap();
}

#[test]
fn text_bytes_are_bounded_without_truncated_success() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("large.txt"), vec![b'x'; rag3weaver::code_tools::BYTE_TEXT_MAX_BYTES as usize + 1]).unwrap();
    let error = execute(Arc::new(WorkingTree::new(directory.path())), "large.txt").unwrap_err();
    assert!(error.contains("exceeds"), "{error}");
}

#[test]
fn unrecognized_binary_bytes_are_not_lossy_text() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("unknown.bin"), [0xff, 0x00, 0x80]).unwrap();
    let error = execute(Arc::new(WorkingTree::new(directory.path())), "unknown.bin").unwrap_err();
    assert!(error.contains("not UTF-8"), "{error}");
}

#[test]
fn a_missing_file_is_distinct_from_an_unavailable_byte_capability() {
    use rag3weaver::code_tools::ByteRead;
    let directory = tempfile::tempdir().unwrap();
    assert!(matches!(WorkingTree::new(directory.path()).open_bytes("missing.txt").unwrap(), ByteRead::Missing));
}

#[cfg(unix)]
#[test]
fn an_escaping_symlink_has_no_authorized_byte_stream() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("stock.xlsx"), include_bytes!("fixtures/read_file_attachment/stock.xlsx")).unwrap();
    std::os::unix::fs::symlink(outside.path().join("stock.xlsx"), root.path().join("alias.xlsx")).unwrap();
    assert!(WorkingTree::new(root.path()).open_bytes("alias.xlsx").is_err());
}

#[test]
fn an_authorized_byte_source_refuses_probable_secret_paths() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join(".env"), "TEST_ONLY=not-a-secret").unwrap();
    assert!(WorkingTree::new(root.path()).open_bytes(".env").is_err());
}

// Exercise the exact TTY probe witness in the consumer's locked dependency graph.
#[path = "../docparsers/tests/format_probe.rs"]
mod composed_probe;
