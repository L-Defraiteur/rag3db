//! Witnesses of `RenderPdfNode`: a declared graph writes the PDF under the boundary, an output outside it is refused, a
//! template error is said at its line; the factory declares a write; the dry detail renders and writes nothing.

use serde_json::json;

use super::*;
use crate::dataflow::document_nodes::tests::run;

const BOOK: &str = "#let data = json(\"data.json\")\n= #data.title\n#for r in data.entries [\n  #pagebreak()\n  == #r.name\n]\n";
const DATA: &str = "d[\"ValueNode(type='Map', value={\"title\": \"A book\", \"entries\": [{\"name\": \"one\"}, {\"name\": \"two\"}]})\"]";

fn graph(template: &Path, output: &Path) -> String {
    format!("    {DATA}\n    p[\"RenderPdfNode(template='{}', output='{}')\"]\n    d -->|value:data| p\n", template.display(), output.display())
}

#[test]
fn a_graph_writes_the_pdf_under_the_boundary_with_its_pages() {
    let d = tempfile::tempdir().unwrap();
    let template = d.path().join("book.typ");
    std::fs::write(&template, BOOK).unwrap();
    std::fs::create_dir(d.path().join("out")).unwrap();
    let output = d.path().join("out/book.pdf");
    let out = run(&graph(&template, &output), "p.pdf", Some(d.path())).expect("the graph runs");
    assert_eq!(out["pages"], json!(3), "the cover and one page per entry: {out}");
    let written = std::fs::read(&output).expect("the PDF is written");
    assert!(written.starts_with(b"%PDF"), "a PDF");
    assert_eq!(out["bytes"], json!(written.len()), "{out}");
    assert!(out["path"].as_str().is_some_and(|p| p.ends_with("out/book.pdf")), "{out}");
}

#[test]
fn an_output_outside_the_boundary_is_refused() {
    let d = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let template = d.path().join("book.typ");
    std::fs::write(&template, BOOK).unwrap();
    let output = elsewhere.path().join("book.pdf");
    let e = run(&graph(&template, &output), "p.pdf", Some(d.path())).expect_err("outside the boundary");
    assert!(!output.exists(), "nothing written outside");
    assert!(e.contains("book.pdf") || e.contains(&elsewhere.path().display().to_string()), "{e}");
}

#[test]
fn a_template_error_is_said_at_its_line() {
    let d = tempfile::tempdir().unwrap();
    let template = d.path().join("book.typ");
    std::fs::write(&template, BOOK.replace("r.name", "r.label")).unwrap();
    let e = run(&graph(&template, &d.path().join("book.pdf")), "p.pdf", Some(d.path())).expect_err("no label");
    assert!(e.contains("book.typ:5:"), "the template line: {e}");
}

#[test]
fn the_factory_declares_a_write_for_a_dry_run() {
    assert_eq!(RenderPdfNodeFactory.dry_run(&json!({})), DryRun::Effect("write"));
}

#[test]
fn the_dry_detail_renders_and_writes_nothing() {
    let d = tempfile::tempdir().unwrap();
    let template = d.path().join("book.typ");
    std::fs::write(&template, BOOK).unwrap();
    let output = d.path().join("book.pdf");
    let config = json!({"template": template.display().to_string(), "output": output.display().to_string()});
    let data = json!({"title": "A book", "entries": [{"name": "one"}, {"name": "two"}]});
    let detail = dry_detail(&RootPolicy::under([d.path().to_path_buf()]), &config, Some(&data));
    assert_eq!(detail["pages"], json!(3), "{detail}");
    assert!(detail["bytes"].as_u64().is_some_and(|b| b > 0), "{detail}");
    assert!(detail["would_write"].as_str().is_some_and(|p| p.ends_with("book.pdf")), "{detail}");
    assert!(!output.exists(), "a dry run writes nothing");
}

#[test]
fn a_dry_detail_says_a_template_error_as_a_refusal() {
    let d = tempfile::tempdir().unwrap();
    let template = d.path().join("book.typ");
    std::fs::write(&template, BOOK.replace("r.name", "r.label")).unwrap();
    let config = json!({"template": template.display().to_string(), "output": d.path().join("book.pdf").display().to_string()});
    let data = json!({"title": "A book", "entries": [{"name": "one"}]});
    let detail = dry_detail(&RootPolicy::under([d.path().to_path_buf()]), &config, Some(&data));
    assert!(detail["refusals"].to_string().contains("book.typ:5:"), "{detail}");
}

/// `with_text: true` gives the text of each page on the port `pdf`; without it, no text.
#[test]
fn with_text_gives_the_text_of_each_page() {
    let d = tempfile::tempdir().unwrap();
    let template = d.path().join("book.typ");
    std::fs::write(&template, BOOK).unwrap();
    let output = d.path().join("book.pdf");
    let g = format!("    {DATA}\n    p[\"RenderPdfNode(template='{}', output='{}', with_text=true)\"]\n    d -->|value:data| p\n", template.display(), output.display());
    let out = run(&g, "p.pdf", Some(d.path())).expect("the graph runs");
    assert!(out["pages_text"][0].as_str().is_some_and(|p| p.contains("A book")), "{out}");
    let out = run(&graph(&template, &output), "p.pdf", Some(d.path())).expect("the graph runs");
    assert!(out.get("pages_text").is_none(), "{out}");
}
