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
