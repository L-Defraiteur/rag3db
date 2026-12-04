use docparsers::document::{read_document, Anchor, Error, Kind, Limits};
fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name),
    )
    .unwrap()
}
#[test]
fn text_and_markdown_are_real_content_with_lines_not_active_links() {
    let d = read_document(Kind::Txt, &fixture("words.txt"), Limits::default()).unwrap();
    assert_eq!(d.segments[0].text, "Texte discriminant 583");
    assert_eq!(d.segments[0].source, Anchor::Line { line: 1 });
    let d = read_document(Kind::Md, &fixture("words.md"), Limits::default()).unwrap();
    assert!(d
        .segments
        .iter()
        .any(|s| s.text.contains("network.invalid")));
    assert!(matches!(
        d.segments.last().unwrap().source,
        Anchor::Line { line: 3 }
    ));
    assert!(matches!(
        read_document(Kind::Txt, &[0xff, 0], Limits::default()),
        Err(Error::Invalid(_))
    ));
}
#[test]
fn office_paragraphs_and_slide_order_have_source_anchors() {
    for (kind, name, text) in [
        (Kind::Docx, "words.docx", "Paragraphe DOCX 739 & preuve"),
        (Kind::Odt, "words.odt", "Paragraphe ODT 941  fin"),
    ] {
        let d = read_document(kind, &fixture(name), Limits::default()).unwrap();
        assert_eq!(d.segments[0].text, text);
        assert!(matches!(
            d.segments[0].source,
            Anchor::Paragraph { index: 1, .. }
        ));
    }
    let d = read_document(Kind::Pptx, &fixture("slides.pptx"), Limits::default()).unwrap();
    assert_eq!(d.segments[0].text, "Diapo logique un 907");
    assert!(matches!(
        d.segments[0].source,
        Anchor::Slide { slide: 1, .. }
    ));
    assert_eq!(d.segments[1].text, "Diapo logique deux 218");
}
#[test]
fn pdf_text_is_page_anchored_and_image_pdf_never_silently_becomes_text() {
    let d = read_document(Kind::Pdf, &fixture("words.pdf"), Limits::default()).unwrap();
    assert!(d.segments[0].text.contains("PDF discriminant 483"));
    assert_eq!(d.segments[0].source, Anchor::Page { page: 1 });
    assert!(matches!(
        read_document(Kind::Pdf, &fixture("image.pdf"), Limits::default()),
        Err(Error::NonExtractible(_))
    ));
}
#[test]
fn spreadsheet_families_extract_values_and_absolute_cells() {
    for (kind, name, expected) in [
        (Kind::Csv, "words.csv", "CSV ; discriminant"),
        (Kind::Xlsx, "stock.xlsx", "Réf"),
        (Kind::Xlsm, "stock.xlsm", "Réf"),
        (Kind::Ods, "words.ods", "ODS discriminant 652"),
        (Kind::Xls, "types.xls", "Types"),
        (Kind::Xlsb, "issues.xlsb", "XLSB"),
    ] {
        let d = read_document(kind, &fixture(name), Limits::default())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(!d.segments.is_empty());
        assert!(!d.scope.is_empty());
        assert!(d
            .segments
            .iter()
            .all(|s| matches!(s.source, Anchor::Cell { .. })));
        let (text, row, col, sheet) = match kind {
            Kind::Csv => ("CSV ; discriminant", 1, 0, "csv"),
            Kind::Xls => ("Places", 0, 0, "Types"),
            Kind::Xlsb => ("ab", 2, 0, "datatypes"),
            Kind::Ods => (expected, 0, 0, "Mesures"),
            _ => (expected, 2, 0, "Stock VO"),
        };
        assert!(
            d.segments.iter().any(|s| s.text == text
                && s.source
                    == Anchor::Cell {
                        sheet: sheet.into(),
                        row,
                        col
                    }),
            "{name}: discriminant and exact cell missing"
        );
    }
}
#[test]
fn limits_unknown_formats_and_wrong_containers_are_explicit() {
    assert!(matches!(Kind::try_from("exe"), Err(Error::Unsupported(_))));
    assert!(matches!(
        read_document(
            Kind::Txt,
            b"longer",
            Limits {
                text_bytes: 2,
                ..Limits::default()
            }
        ),
        Err(Error::Limit(_))
    ));
    assert!(matches!(
        read_document(
            Kind::Docx,
            &fixture("words.docx"),
            Limits {
                expanded_bytes: 3,
                ..Limits::default()
            }
        ),
        Err(Error::Limit(_))
    ));
    assert!(read_document(Kind::Docx, &fixture("stock.xlsx"), Limits::default()).is_err());
    assert!(read_document(Kind::Pdf, b"not a PDF", Limits::default()).is_err());
}

#[test]
fn namespaces_are_semantic_and_spoofed_package_types_are_refused() {
    assert!(
        read_document(Kind::Docx, &fixture("spoofed.docx"), Limits::default()).is_err(),
        "wrong main content type must not become DOCX"
    );
}
#[test]
fn renamed_xml_prefix_preserves_slide_identity() {
    let d = read_document(
        Kind::Pptx,
        &fixture("aliased-slides.pptx"),
        Limits::default(),
    )
    .expect("XML prefix alias must preserve relationship identity");
    assert_eq!(d.segments[0].text, "Diapo logique un 907");
}
#[cfg(target_os = "linux")]
#[test]
fn resource_limited_worker_returns_content_and_refuses_a_hostile_cell_range() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    for (format, name, ok) in [
        ("txt", "words.txt", true),
        ("md", "words.md", true),
        ("csv", "words.csv", true),
        ("pdf", "words.pdf", true),
        ("docx", "words.docx", true),
        ("odt", "words.odt", true),
        ("pptx", "slides.pptx", true),
        ("xlsx", "stock.xlsx", true),
        ("xlsm", "stock.xlsm", true),
        ("xls", "types.xls", true),
        ("xlsb", "issues.xlsb", true),
        ("ods", "words.ods", true),
        ("xlsx", "hostile-range.xlsx", false),
    ] {
        let mut child = Command::new("timeout")
            .args([
                "8s",
                "prlimit",
                "--as=536870912",
                "--cpu=5",
                "--fsize=0",
                "--core=0",
                "--nofile=32",
                "--",
                env!("CARGO_BIN_EXE_docparse"),
                format,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(&fixture(name))
            .unwrap();
        let output = child.wait_with_output().unwrap();
        let response: serde_json::Value =
            serde_json::from_slice(&output.stdout).unwrap_or_else(|_| {
                panic!(
                    "{name}: expected bounded structured refusal, status={:?}, stderr={}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr)
                )
            });
        assert_eq!(output.status.success(), ok, "{name}: {response}");
        if !ok {
            assert!(
                response["error"].as_str().unwrap().contains("Limit"),
                "{response}"
            );
        }
    }
}

#[test]
fn mixed_pdf_reports_nontext_pages_instead_of_silent_omission() {
    let d = read_document(Kind::Pdf, &fixture("mixed.pdf"), Limits::default()).unwrap();
    assert!(d
        .segments
        .iter()
        .any(|s| s.text.contains("PDF discriminant 483")));
    assert_eq!(
        d.warnings.len(),
        1,
        "page 2 must be explicitly unavailable without OCR"
    );
    assert_eq!(d.warnings[0].source, Anchor::Page { page: 2 });
}

#[test]
fn every_family_honors_input_output_and_page_budgets() {
    for (kind, name) in [
        (Kind::Txt, "words.txt"),
        (Kind::Md, "words.md"),
        (Kind::Csv, "words.csv"),
        (Kind::Pdf, "words.pdf"),
        (Kind::Docx, "words.docx"),
        (Kind::Odt, "words.odt"),
        (Kind::Pptx, "slides.pptx"),
        (Kind::Xlsx, "stock.xlsx"),
        (Kind::Xlsm, "stock.xlsm"),
        (Kind::Xls, "types.xls"),
        (Kind::Xlsb, "issues.xlsb"),
        (Kind::Ods, "words.ods"),
    ] {
        let original = fixture(name);
        let bytes = original.clone();
        assert!(
            matches!(
                read_document(
                    kind,
                    &bytes,
                    Limits {
                        input_bytes: 1,
                        ..Limits::default()
                    }
                ),
                Err(Error::Limit(_))
            ),
            "{name}"
        );
        assert!(
            matches!(
                read_document(
                    kind,
                    &bytes,
                    Limits {
                        text_bytes: 1,
                        ..Limits::default()
                    }
                ),
                Err(Error::Limit(_))
            ),
            "{name}"
        );
        assert_eq!(bytes, original);
    }
    assert!(matches!(
        read_document(
            Kind::Pdf,
            &fixture("words.pdf"),
            Limits {
                pages: 0,
                ..Limits::default()
            }
        ),
        Err(Error::Limit(_))
    ));
    assert!(matches!(
        read_document(
            Kind::Pptx,
            &fixture("slides.pptx"),
            Limits {
                pages: 1,
                ..Limits::default()
            }
        ),
        Err(Error::Limit(_))
    ));
}

#[test]
fn external_entities_are_refused_instead_of_resolved() {
    assert!(matches!(
        read_document(Kind::Docx, &fixture("doctype.docx"), Limits::default()),
        Err(Error::Unsupported(_))
    ));
}
