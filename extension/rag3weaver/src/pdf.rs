//! **A PDF from a Typst template and JSON data** (the PDF brick, 30 November 2026; study
//! `docs/optimiseur/30-11-2026/01-une-brique-pdf-typst-ou-html.md`). A world of its own: the template in memory, the data
//! served as a virtual `data.json`, the files (images) under one root, the fonts of one folder; no package and no
//! network, ever. The graph node that writes the PDF is built on [`render`].

use std::path::{Path, PathBuf};

use serde_json::Value;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{DiagSpan, FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World, WorldExt};
use typst_layout::PagedDocument;

/// What a render needs.
pub struct PdfRequest<'a> {
    /// The template's name, as errors say it (`book.typ:12:3`).
    pub template_name: &'a str,
    /// The template's Typst source.
    pub template: &'a str,
    /// The data, which the template reads by `json("data.json")`.
    pub data: &'a Value,
    /// The folder the template's files (images) are read under; nothing outside it.
    pub root: &'a Path,
    /// A folder of fonts added to the shipped ones (`fonts/pdf`, OFL); no font of the system is looked for.
    pub fonts: &'a Path,
    /// A bound on the pages of the document.
    pub max_pages: usize,
}

/// A rendered PDF.
#[derive(Debug)]
pub struct Rendered {
    pub pdf: Vec<u8>,
    pub pages: usize,
    /// The text of each page as the layout set it (2 December 2026): the text runs of its frames, in their order.
    pub pages_text: Vec<String>,
}

/// Renders the template with the data into a PDF.
pub fn render(request: &PdfRequest) -> Result<Rendered, String> {
    let world = PdfWorld::new(request)?;
    let warned = typst::compile::<PagedDocument>(&world);
    let doc = warned.output.map_err(|errors| {
        errors.iter().map(|d| world.locate(&d.span, &d.message)).collect::<Vec<_>>().join("\n")
    })?;
    let pages = doc.pages().len();
    if pages > request.max_pages {
        return Err(format!("{}: {pages} pages, over the bound of {}", request.template_name, request.max_pages));
    }
    let pdf = typst_pdf::pdf(&doc, &typst_pdf::PdfOptions::default()).map_err(|errors| {
        errors.iter().map(|d| world.locate(&d.span, &d.message)).collect::<Vec<_>>().join("\n")
    })?;
    let pages_text = doc.pages().iter().map(|p| frame_text(&p.frame)).collect();
    Ok(Rendered { pdf, pages, pages_text })
}

/// The text runs of a frame and its groups, in their order, a space between runs.
fn frame_text(frame: &typst::layout::Frame) -> String {
    let mut out = String::new();
    for (_, item) in frame.items() {
        match item {
            typst::layout::FrameItem::Group(g) => {
                let inner = frame_text(&g.frame);
                if !inner.is_empty() {
                    out.push_str(&inner);
                    out.push(' ');
                }
            }
            typst::layout::FrameItem::Text(t) => {
                out.push_str(&t.text);
                out.push(' ');
            }
            _ => {}
        }
    }
    out.trim_end().to_string()
}

/// **The text of each page, read back from the bytes of a PDF** (witnesses only): what a reader copies, by the fonts'
/// `ToUnicode` maps. One string per page.
#[cfg(test)]
pub(crate) fn text_of(bytes: &[u8]) -> Vec<String> {
    let doc = lopdf::Document::load_mem(bytes).expect("a PDF lopdf reads");
    doc.get_pages().keys().map(|n| doc.extract_text(&[*n]).unwrap_or_else(|e| panic!("page {n} of the PDF does not read back: {e}"))).collect()
}

/// The fill of each page, as a hex colour (`None`: none declared), for the witnesses of a theme.
#[cfg(test)]
pub(crate) fn page_fills(request: &PdfRequest) -> Vec<Option<String>> {
    use typst::foundations::Smart;
    use typst::visualize::Paint;
    let world = PdfWorld::new(request).expect("a world");
    let doc = typst::compile::<PagedDocument>(&world).output.expect("it compiles");
    doc.pages()
        .iter()
        .map(|p| match &p.fill {
            Smart::Custom(Some(Paint::Solid(c))) => Some(c.to_hex().to_string()),
            _ => None,
        })
        .collect()
}

/// The fonts shipped with the crate (`fonts/pdf`, under the SIL Open Font License, named in NOTICE.md).
const SHIPPED_FONTS: [&[u8]; 6] = [
    include_bytes!("../fonts/pdf/NotoSans-Bold.ttf"),
    include_bytes!("../fonts/pdf/NotoSans-Regular.ttf"),
    include_bytes!("../fonts/pdf/NotoSansMono-Regular.ttf"),
    include_bytes!("../fonts/pdf/NotoSerif-Bold.ttf"),
    include_bytes!("../fonts/pdf/NotoSerif-Italic.ttf"),
    include_bytes!("../fonts/pdf/NotoSerif-Regular.ttf"),
];

/// The world of one render: the template in memory as `/<template_name>`, the data as `/data.json`, every other file read
/// under the root, the shipped fonts and those of one folder. A package is refused: Typst would fetch it from the network.
struct PdfWorld {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    main: FileId,
    main_source: Source,
    data: FileId,
    data_bytes: Bytes,
    root: PathBuf,
    template_name: String,
}

impl PdfWorld {
    fn new(request: &PdfRequest) -> Result<Self, String> {
        let file = |name: &str| -> Result<FileId, String> {
            let vpath = VirtualPath::new(name).map_err(|e| format!("{name}: {e:?}"))?;
            Ok(FileId::new(RootedPath::new(VirtualRoot::Project, vpath)))
        };
        let main = file(request.template_name)?;
        let data = file("data.json")?;
        // The shipped fonts first, then those of the declared folder; no font of the system is looked for.
        let mut fonts: Vec<Font> = SHIPPED_FONTS.iter().flat_map(|b| Font::iter(Bytes::new(*b))).collect();
        if let Ok(entries) = std::fs::read_dir(request.fonts) {
            let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
            paths.sort();
            for p in paths {
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                if !matches!(ext.as_str(), "otf" | "ttf" | "ttc" | "otc") {
                    continue;
                }
                if let Ok(bytes) = std::fs::read(&p) {
                    fonts.extend(Font::iter(Bytes::new(bytes)));
                }
            }
        }
        let book = FontBook::from_fonts(fonts.iter());
        Ok(PdfWorld {
            library: LazyHash::new(Library::default()),
            book: LazyHash::new(book),
            fonts,
            main,
            main_source: Source::new(main, request.template.to_string()),
            data,
            data_bytes: Bytes::new(serde_json::to_vec(request.data).map_err(|e| e.to_string())?),
            root: request.root.to_path_buf(),
            template_name: request.template_name.to_string(),
        })
    }

    /// `book.typ:12:3: message` when the span is in the template, the message alone otherwise.
    fn locate(&self, span: &DiagSpan, message: &str) -> String {
        let at = span.id().filter(|id| *id == self.main).and_then(|_| self.range(span.clone())).and_then(|r| {
            self.main_source.lines().byte_to_line_column(r.start)
        });
        match at {
            Some((line, column)) => format!("{}:{}:{}: {message}", self.template_name, line + 1, column + 1),
            None => format!("{}: {message}", self.template_name),
        }
    }

    fn path(&self, id: FileId) -> FileResult<PathBuf> {
        if matches!(id.root(), VirtualRoot::Package(_)) {
            return Err(FileError::Other(Some("a package is never fetched: no network".into())));
        }
        id.vpath().realize(&self.root).map_err(|_| FileError::AccessDenied)
    }
}

impl World for PdfWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }
    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }
    fn main(&self) -> FileId {
        self.main
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main {
            return Ok(self.main_source.clone());
        }
        let p = self.path(id)?;
        let text = std::fs::read_to_string(&p).map_err(|e| FileError::from_io(e, &p))?;
        Ok(Source::new(id, text))
    }
    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.data {
            return Ok(self.data_bytes.clone());
        }
        let p = self.path(id)?;
        Ok(Bytes::new(std::fs::read(&p).map_err(|e| FileError::from_io(e, &p))?))
    }
    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }
    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        None
    }
}

#[cfg(test)]
#[path = "pdf_tests.rs"]
mod tests;
