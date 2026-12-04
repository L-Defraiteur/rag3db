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
fn an_xlsx_fixture_is_refused_by_the_text_node() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("stock.xlsx"), include_bytes!("fixtures/read_file_attachment/stock.xlsx")).unwrap();
    let result = execute(Arc::new(WorkingTree::new(directory.path())), "stock.xlsx");
    assert!(result.is_err(), "ReadFileNode must refuse this XLSX container as text, not return a lossy ZIP dump; got {result:?}");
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
