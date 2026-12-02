//! Witnesses of the PDF world: a PDF with its pages, an error at its template line, no package, nothing outside the root,
//! a bound on the pages.
use super::*;
use serde_json::json;

fn request<'a>(template: &'a str, data: &'a Value, root: &'a Path, max_pages: usize) -> PdfRequest<'a> {
    PdfRequest { template_name: "book.typ", template, data, root, fonts: root, max_pages }
}

const BOOK: &str = "#let data = json(\"data.json\")\n= #data.title\n#for r in data.entries [\n  #pagebreak()\n  == #r.name\n]\n";

#[test]
fn two_entries_make_a_pdf_with_a_page_each_after_the_cover() {
    let d = tempfile::tempdir().unwrap();
    let data = json!({"title": "A book", "entries": [{"name": "one"}, {"name": "two"}]});
    let r = render(&request(BOOK, &data, d.path(), 100)).expect("rendered");
    assert!(r.pdf.starts_with(b"%PDF"), "a PDF");
    assert_eq!(r.pages, 3, "the cover and one page per entry");
}

#[test]
fn a_missing_key_is_said_at_its_template_line() {
    let d = tempfile::tempdir().unwrap();
    let data = json!({"title": "A book", "entries": [{"label": "one"}]});
    let e = render(&request(BOOK, &data, d.path(), 100)).expect_err("name is missing");
    assert!(e.contains("book.typ:5:"), "the template line that reads the key: {e}");
    assert!(e.contains("name"), "the missing key: {e}");
}

#[test]
fn a_package_import_is_refused() {
    let d = tempfile::tempdir().unwrap();
    let t = "#import \"@preview/cetz:0.3.0\": *\nHello\n";
    let e = render(&request(t, &json!({}), d.path(), 100)).expect_err("no package");
    assert!(e.contains("book.typ:1:"), "said at its line: {e}");
}

#[test]
fn a_file_outside_the_root_is_refused() {
    let outer = tempfile::tempdir().unwrap();
    let root = outer.path().join("root");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(outer.path().join("secret.txt"), "TOPSECRET-42").unwrap();
    let t = "#read(\"../secret.txt\")\n";
    let e = render(&request(t, &json!({}), &root, 100)).expect_err("outside the root");
    assert!(!e.contains("TOPSECRET"), "the content never shows: {e}");
    assert!(e.contains("book.typ:1:"), "said at its line: {e}");
}

#[test]
fn more_pages_than_the_bound_are_refused() {
    let d = tempfile::tempdir().unwrap();
    let data = json!({"title": "A book", "entries": [{"name": "one"}, {"name": "two"}]});
    let e = render(&request(BOOK, &data, d.path(), 2)).expect_err("3 pages for a bound of 2");
    assert!(e.contains("3") && e.contains("2"), "the pages and the bound: {e}");
}

#[test]
fn without_a_font_folder_the_shipped_fonts_serve() {
    let d = tempfile::tempdir().unwrap();
    let data = json!({});
    let world = PdfWorld::new(&request("Hello\n", &data, d.path(), 10)).expect("a world");
    let families: std::collections::BTreeSet<String> = world.fonts.iter().map(|f| f.info().family.clone()).collect();
    for family in ["Noto Serif", "Noto Sans", "Noto Sans Mono"] {
        assert!(families.contains(family), "{family} is shipped: {families:?}");
    }
    let r = render(&request("= A title\nSome text, `some code`.\n", &data, d.path(), 10)).expect("rendered");
    assert_eq!(r.pages, 1);
}

#[test]
fn every_shipped_font_is_named_in_the_notice_under_the_ofl() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let notice = std::fs::read_to_string(crate_dir.join("NOTICE.md")).expect("the crate has a NOTICE.md");
    let ofl = std::fs::read_to_string(crate_dir.join("fonts/pdf/OFL.txt")).expect("the licence beside the fonts");
    assert!(ofl.contains("SIL OPEN FONT LICENSE Version 1.1"), "the OFL text");
    let mut shipped: Vec<String> = std::fs::read_dir(crate_dir.join("fonts/pdf"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".ttf") || n.ends_with(".otf"))
        .collect();
    shipped.sort();
    assert!(!shipped.is_empty(), "fonts are shipped");
    for f in &shipped {
        assert!(notice.contains(f.as_str()), "{f} is named in NOTICE.md");
    }
    assert!(notice.contains("SIL Open Font License"), "the fonts' licence is said");
    assert_eq!(shipped.len(), SHIPPED_FONTS.len(), "every font of the folder is embedded, and only those");
}

/// A 1×1 PNG, for the witnesses that put an image in a book.
const PIXEL_PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41,
    0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0, 0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x89, 0x99, 0x3d, 0x1d, 0x00, 0x00,
    0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

fn shipped_book() -> String {
    String::from_utf8(crate::builtin_templates::get("pdf/book.typ").expect("the book template is shipped").to_vec()).unwrap()
}

#[test]
fn the_book_template_makes_a_cover_the_contents_a_chapter_per_entry_and_the_sources() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("img")).unwrap();
    std::fs::write(d.path().join("img/one.png"), PIXEL_PNG).unwrap();
    let data = json!({
        "title": "A book", "author": "A witness", "cover_image": "img/one.png",
        "entries": [
            {"title": "One", "image": "img/one.png", "image_caption": "A pixel", "summary": "First.",
             "facts": [{"label": "Serves", "value": 4}],
             "sections": [{"heading": "Steps", "numbered": true, "items": ["Cut.", "Cook."]}], "attribution": "A source"},
            {"title": "Two", "sections": [{"heading": "Text", "text": "A paragraph.\n\nAnother."}]}
        ]
    });
    let t = shipped_book();
    let r = render(&PdfRequest { template_name: "book.typ", template: &t, data: &data, root: d.path(), fonts: d.path(), max_pages: 100 })
        .expect("the book renders");
    assert_eq!(r.pages, 5, "the cover, the contents, one page per entry, the sources");
}

#[test]
fn a_book_entry_without_its_title_is_said_at_its_template_line() {
    let d = tempfile::tempdir().unwrap();
    let data = json!({"title": "A book", "entries": [{"summary": "no title"}]});
    let t = shipped_book();
    let e = render(&PdfRequest { template_name: "book.typ", template: &t, data: &data, root: d.path(), fonts: d.path(), max_pages: 100 })
        .expect_err("an entry needs its title");
    assert!(e.starts_with("book.typ:") && e.contains("title"), "said at its line, with the key: {e}");
}

#[test]
fn the_example_of_the_book_notice_renders() {
    let notice = std::str::from_utf8(crate::builtin_templates::get("pdf/book.md").expect("the notice is shipped")).unwrap();
    let block = notice.split("```json\n").nth(1).and_then(|b| b.split("\n```").next()).expect("the notice has a JSON example");
    let data: Value = serde_json::from_str(block).expect("the example is JSON");
    let d = tempfile::tempdir().unwrap();
    let t = shipped_book();
    let r = render(&PdfRequest { template_name: "book.typ", template: &t, data: &data, root: d.path(), fonts: d.path(), max_pages: 100 })
        .expect("the notice's example renders");
    assert!(r.pages >= 4, "a cover, the contents, an intro and the entries: {}", r.pages);
}

/// A book whose title holds the ligatures fi and ffl, two chapters.
fn ligature_book() -> Value {
    json!({"title": "Les fines herbes du souffle", "subtitle": "Un soufflé au fromage", "language": "fr",
           "entries": [{"title": "Potiron rôti", "sections": [{"heading": "Ingredients", "items": ["un potiron", "du sel"]}]},
                       {"title": "Velouté de courge", "sections": [{"heading": "Ingredients", "items": ["une courge", "du lait"]}]}]})
}

fn render_book(data: &Value, d: &Path) -> Result<Rendered, String> {
    let t = String::from_utf8(crate::builtin_templates::get("pdf/book.typ").unwrap().to_vec()).unwrap();
    render(&PdfRequest { template_name: "book.typ", template: &t, data, root: d, fonts: d, max_pages: 100 })
}

/// **The text of each page, as the layout set it and as the PDF's bytes give it back** (2 December 2026, the third demo
/// of banc): the title page holds the book's title, a chapter its recipe and ingredients; read back from the bytes by
/// `text_of`, the same words, ligatures included (« fines », « soufflé »).
#[test]
fn the_text_of_each_page_is_said_and_read_back_from_the_pdf() {
    let d = tempfile::tempdir().unwrap();
    let r = render_book(&ligature_book(), d.path()).expect("rendered");
    assert_eq!(r.pages_text.len(), r.pages, "one text per page");
    assert!(r.pages_text[0].contains("Les fines herbes du souffle"), "the title page: {:?}", r.pages_text.first());
    let chapter = r.pages_text.iter().find(|p| p.contains("Velouté de courge") && p.contains("du lait")).expect("a chapter with its recipe and ingredients");
    assert!(!chapter.contains("Potiron rôti") || chapter.contains("Sommaire"), "a chapter of its own");
    let bytes_text = text_of(&r.pdf);
    assert_eq!(bytes_text.len(), r.pages, "the PDF's pages");
    let squeeze = |s: &str| s.split_whitespace().collect::<String>();
    for word in ["Lesfinesherbesdusouffle", "Unsoufflé"] {
        assert!(squeeze(&bytes_text[0]).contains(word), "« {word} » read back from the bytes, ligatures included: {:?}", bytes_text[0]);
    }
}

/// **A theme is data** (2 December 2026): `theme: {paper, ink, accent, heading}` colours the pages; without it the book
/// is as it was; a colour that is not one is said at its template line.
#[test]
fn a_declared_theme_colours_the_pages_and_a_wrong_colour_is_said_at_its_line() {
    let d = tempfile::tempdir().unwrap();
    let t = String::from_utf8(crate::builtin_templates::get("pdf/book.typ").unwrap().to_vec()).unwrap();
    let mut data = ligature_book();
    let plain = page_fills(&PdfRequest { template_name: "book.typ", template: &t, data: &data, root: d.path(), fonts: d.path(), max_pages: 100 });
    assert!(plain.iter().all(Option::is_none), "no theme, no fill: {plain:?}");
    data["theme"] = json!({"paper": "#1b1b1b", "ink": "#f5f0e6", "accent": "#ff7518", "heading": "#ff7518"});
    let fills = page_fills(&PdfRequest { template_name: "book.typ", template: &t, data: &data, root: d.path(), fonts: d.path(), max_pages: 100 });
    assert!(!fills.is_empty() && fills.iter().all(|f| f.as_deref() == Some("#1b1b1b")), "every page on the paper: {fills:?}");
    data["theme"]["paper"] = json!("#citrouille");
    let e = render_book(&data, d.path()).expect_err("not a colour");
    assert!(e.starts_with("book.typ:"), "said at its line: {e}");
}

fn shipped(name: &str) -> String {
    String::from_utf8(crate::builtin_templates::get(name).unwrap_or_else(|| panic!("{name} is shipped")).to_vec()).unwrap()
}

/// A report in blocks, every kind once, a page break before its annex.
fn report() -> Value {
    json!({"title": "Rapport du catalogue", "author": "Un témoin", "language": "fr", "blocks": [
        {"type": "heading", "level": 1, "text": "Synthèse"},
        {"type": "paragraph", "text": "Dix véhicules, dont trois électriques.\n\nUn second paragraphe."},
        {"type": "list", "numbered": true, "items": ["Renault", "Kia"]},
        {"type": "table", "columns": [{"key": "brand", "label": "Marque"}, {"key": "price", "label": "Prix"}, {"key": "new", "label": "Neuf"}],
         "rows": [{"brand": "Clio", "price": 12500, "new": true}, {"brand": "Ceed"}]},
        {"type": "image", "path": "img/one.png", "caption": "Un pixel", "width": "20%"},
        {"type": "page_break"},
        {"type": "heading", "level": 2, "text": "Annexe"},
        {"type": "paragraph", "text": "La fin."}
    ]})
}

fn render_document(data: &Value, d: &Path) -> Result<Rendered, String> {
    let t = shipped("pdf/document.typ");
    render(&PdfRequest { template_name: "document.typ", template: &t, data, root: d, fonts: d, max_pages: 100 })
}

/// **The document in blocks, rendered to PDF** (2 December 2026, the office formats, lot 5): the same blocks as
/// WriteDocumentNode writes in docx and ODT — headings, paragraphs, a list, a table, an image, a page break — each set
/// on its page and read back from the PDF's bytes.
#[test]
fn the_document_template_renders_every_block_and_its_text_reads_back() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("img")).unwrap();
    std::fs::write(d.path().join("img/one.png"), PIXEL_PNG).unwrap();
    let r = render_document(&report(), d.path()).expect("the document renders");
    assert_eq!(r.pages, 2, "the page break makes a second page");
    let squeeze = |s: &str| s.split_whitespace().collect::<String>();
    let pages: Vec<String> = text_of(&r.pdf).iter().map(|p| squeeze(p)).collect();
    for words in ["Rapportducatalogue", "Untémoin", "Synthèse", "Dixvéhicules,donttroisélectriques.", "Unsecondparagraphe.",
                  "Renault", "Kia", "Marque", "Prix", "Neuf", "Clio", "12500", "true", "Ceed", "Unpixel"] {
        assert!(pages[0].contains(words), "« {words} » on the first page: {}", pages[0]);
    }
    assert!(!pages[0].contains("Annexe"), "the annex after the break");
    assert!(pages[1].contains("Annexe") && pages[1].contains("Lafin."), "the second page: {}", pages[1]);
}

#[test]
fn an_unknown_block_is_said_at_its_template_line_with_its_type() {
    let d = tempfile::tempdir().unwrap();
    let data = json!({"title": "T", "blocks": [{"type": "chart", "text": "?"}]});
    let e = render_document(&data, d.path()).expect_err("no such block");
    assert!(e.starts_with("document.typ:") && e.contains("chart"), "said at its line, with its type: {e}");
}

/// The schema of the blocks takes the report and the notice's example, refuses an unknown block, and the notice's
/// example renders.
#[test]
fn the_document_schema_takes_the_report_and_the_notice_example_which_renders() {
    let schema: Value = serde_json::from_str(&shipped("documents/document.schema.json")).expect("the schema is JSON");
    let v = jsonschema::validator_for(&schema).expect("a JSON Schema");
    assert!(v.is_valid(&report()), "{:?}", v.iter_errors(&report()).map(|e| e.to_string()).collect::<Vec<_>>());
    let mut bad = report();
    bad["blocks"][0] = json!({"type": "chart", "text": "?"});
    assert!(!v.is_valid(&bad), "an unknown block");
    let notice = shipped("pdf/document.md");
    let block = notice.split("```json\n").nth(1).and_then(|b| b.split("\n```").next()).expect("the notice has a JSON example");
    let example: Value = serde_json::from_str(block).expect("the example is JSON");
    assert!(v.is_valid(&example), "{:?}", v.iter_errors(&example).map(|e| e.to_string()).collect::<Vec<_>>());
    let d = tempfile::tempdir().unwrap();
    render_document(&example, d.path()).expect("the notice's example renders");
}
