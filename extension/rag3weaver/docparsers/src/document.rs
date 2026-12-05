//! Content extraction from caller-authorized bytes. No network, macros or link execution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Txt,
    Md,
    Csv,
    Pdf,
    Docx,
    Odt,
    Pptx,
    Xlsx,
    Xlsm,
    Xls,
    Xlsb,
    Ods,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Unsupported(&'static str),
    Invalid(String),
    Limit(&'static str),
    NonExtractible(&'static str),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
impl TryFrom<&str> for Kind {
    type Error = Error;
    fn try_from(s: &str) -> Result<Self, Error> {
        Ok(
            match s.trim_start_matches('.').to_ascii_lowercase().as_str() {
                "txt" => Self::Txt,
                "md" => Self::Md,
                "csv" => Self::Csv,
                "pdf" => Self::Pdf,
                "docx" => Self::Docx,
                "odt" => Self::Odt,
                "pptx" => Self::Pptx,
                "xlsx" => Self::Xlsx,
                "xlsm" => Self::Xlsm,
                "xls" => Self::Xls,
                "xlsb" => Self::Xlsb,
                "ods" => Self::Ods,
                _ => return Err(Error::Unsupported("format")),
            },
        )
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub input_bytes: usize,
    pub expanded_bytes: usize,
    pub archive_entries: usize,
    pub segments: usize,
    pub text_bytes: usize,
    pub pages: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            input_bytes: 8 * 1024 * 1024,
            expanded_bytes: 32 * 1024 * 1024,
            archive_entries: 256,
            segments: 100_000,
            text_bytes: 4 * 1024 * 1024,
            pages: 512,
        }
    }
}
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub enum Anchor {
    Line {
        line: usize,
    },
    Cell {
        sheet: String,
        row: u32,
        col: u32,
    },
    Paragraph {
        part: String,
        index: usize,
    },
    Slide {
        slide: usize,
        part: String,
        paragraph: usize,
    },
    Page {
        page: u32,
    },
}
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct Segment {
    pub text: String,
    pub source: Anchor,
}
#[derive(Debug, serde::Serialize)]
pub struct Document {
    /// Extraction coverage, not a claim that images, notes or layout were read.
    pub scope: &'static str,
    pub segments: Vec<Segment>,
    pub warnings: Vec<Unavailable>,
}
#[derive(Debug, serde::Serialize)]
pub struct Unavailable {
    pub source: Anchor,
    pub reason: &'static str,
}
use calamine::Reader;
use std::io::Cursor;
fn invalid(e: impl std::fmt::Display) -> Error {
    Error::Invalid(e.to_string())
}
fn archive_error(e: crate::archive::Error) -> Error {
    match e {
        crate::archive::Error::Limit => Error::Limit("archive"),
        crate::archive::Error::Unsupported => Error::Unsupported("archive feature"),
        e => invalid(format!("{e:?}")),
    }
}
struct Output {
    warnings: Vec<Unavailable>,
    limits: Limits,
    bytes: usize,
    segments: Vec<Segment>,
}
impl Output {
    fn push(&mut self, text: String, source: Anchor) -> Result<(), Error> {
        if text.is_empty() {
            return Ok(());
        }
        let anchor_bytes = match &source {
            Anchor::Cell { sheet, .. } => sheet.len() + 32,
            Anchor::Paragraph { part, .. } | Anchor::Slide { part, .. } => part.len() + 64,
            _ => 32,
        };
        let cost = text
            .len()
            .checked_add(anchor_bytes)
            .ok_or(Error::Limit("output"))?;
        if self.segments.len() >= self.limits.segments
            || cost > self.limits.text_bytes.saturating_sub(self.bytes)
        {
            return Err(Error::Limit("output"));
        }
        self.bytes += cost;
        self.segments.push(Segment { text, source });
        Ok(())
    }
}
/// Extract without file/network access. Formulas use cached values only; no OCR.
/// Hosts handling hostile inputs must additionally impose process CPU/memory limits.
pub fn read_document(kind: Kind, bytes: &[u8], limits: Limits) -> Result<Document, Error> {
    if bytes.len() > limits.input_bytes {
        return Err(Error::Limit("input"));
    }
    if limits.segments == 0 || limits.text_bytes == 0 || limits.expanded_bytes == 0 {
        return Err(Error::Limit("zero budget"));
    }
    let mut out = Output {
        warnings: Vec::new(),
        limits,
        bytes: 0,
        segments: Vec::new(),
    };
    match kind {
        Kind::Txt | Kind::Md => {
            let text = std::str::from_utf8(bytes).map_err(invalid)?;
            if text.contains('\0') {
                return Err(invalid("NUL in text"));
            }
            for (i, line) in text.lines().enumerate() {
                out.push(line.to_owned(), Anchor::Line { line: i + 1 })?;
            }
        }
        Kind::Csv => {
            let text = std::str::from_utf8(bytes).map_err(invalid)?;
            let mut quoted = false;
            let mut counts = [0usize; 3];
            for b in text.bytes() {
                if b == b'"' {
                    quoted = !quoted;
                } else if !quoted {
                    if b == b'\n' || b == b'\r' {
                        break;
                    }
                    for (i, d) in [b'\t', b';', b','].into_iter().enumerate() {
                        if b == d {
                            counts[i] += 1;
                        }
                    }
                }
            }
            let delimiter =
                [b'\t', b';', b','][counts.iter().enumerate().max_by_key(|(_, n)| *n).unwrap().0];
            let mut reader = csv::ReaderBuilder::new()
                .delimiter(delimiter)
                .has_headers(false)
                .flexible(true)
                .from_reader(bytes);
            for (row, record) in reader.records().enumerate() {
                for (col, field) in record.map_err(invalid)?.iter().enumerate() {
                    out.push(
                        field.to_owned(),
                        Anchor::Cell {
                            sheet: "csv".into(),
                            row: row as u32,
                            col: col as u32,
                        },
                    )?;
                }
            }
        }
        Kind::Xls => {
            let book = calamine::Xls::new(Cursor::new(bytes)).map_err(invalid)?;
            cells(book, &mut out)?;
        }
        Kind::Xlsx | Kind::Xlsm | Kind::Xlsb | Kind::Ods => {
            let parts = parts(bytes, limits)?;
            if kind == Kind::Ods {
                if parts.get("mimetype").map(Vec::as_slice)
                    != Some(b"application/vnd.oasis.opendocument.spreadsheet")
                {
                    return Err(invalid("not an ODS package"));
                }
            } else {
                let ct = parts
                    .get("[Content_Types].xml")
                    .ok_or_else(|| invalid("missing content types"))?;
                let types = crate::xml::elements(ct).map_err(archive_error)?;
                let expected = match kind {
                    Kind::Xlsm => "application/vnd.ms-excel.sheet.macroEnabled.main+xml",
                    Kind::Xlsb => "application/vnd.ms-excel.sheet.binary.macroEnabled.main",
                    _ => {
                        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"
                    }
                };
                if !types
                    .iter()
                    .any(|e| e.attrs.get("ContentType").is_some_and(|s| s == expected))
                {
                    return Err(invalid("wrong spreadsheet package type"));
                }
            }
            match kind {
                Kind::Xlsx | Kind::Xlsm => cells(
                    calamine::Xlsx::new(Cursor::new(bytes)).map_err(invalid)?,
                    &mut out,
                )?,
                Kind::Xlsb => cells(
                    calamine::Xlsb::new(Cursor::new(bytes)).map_err(invalid)?,
                    &mut out,
                )?,
                Kind::Ods => cells(
                    calamine::Ods::new(Cursor::new(bytes)).map_err(invalid)?,
                    &mut out,
                )?,
                _ => unreachable!(),
            }
        }
        Kind::Pdf => pdf(bytes, &mut out)?,
        Kind::Docx | Kind::Odt | Kind::Pptx => office(kind, bytes, &mut out)?,
    }
    if out.segments.is_empty() {
        return Err(Error::NonExtractible(if kind == Kind::Pdf {
            "PDF has no extractible text; OCR is separate and was not run"
        } else {
            "empty document"
        }));
    }
    Ok(Document {
        scope: match kind {
            Kind::Txt | Kind::Md => "literal_utf8_lines",
            Kind::Csv => "csv_fields",
            Kind::Pdf => "pdf_text_layer_without_ocr",
            Kind::Docx => "docx_main_body_paragraphs",
            Kind::Odt => "odt_content_paragraphs",
            Kind::Pptx => "pptx_slide_text_without_speaker_notes",
            _ => "spreadsheet_cached_values_without_macro_or_formula_execution",
        },
        segments: out.segments,
        warnings: out.warnings,
    })
}
fn cells<RS: std::io::Read + std::io::Seek, R: Reader<RS>>(
    mut book: R,
    out: &mut Output,
) -> Result<(), Error> {
    let names = book.sheet_names().to_vec();
    if names.len() > out.limits.pages {
        return Err(Error::Limit("sheets"));
    }
    for name in names {
        let range = book
            .worksheet_range(&name)
            .map_err(|e| invalid(format!("{e:?}")))?;
        if range
            .height()
            .checked_mul(range.width())
            .is_none_or(|n| n > out.limits.segments)
        {
            return Err(Error::Limit("cell range"));
        }
        let (r0, c0) = range.start().unwrap_or((0, 0));
        for (r, c, v) in range.used_cells() {
            out.push(
                v.to_string(),
                Anchor::Cell {
                    sheet: name.clone(),
                    row: r0 + r as u32,
                    col: c0 + c as u32,
                },
            )?;
        }
    }
    Ok(())
}
fn parts(
    bytes: &[u8],
    limits: Limits,
) -> Result<std::collections::BTreeMap<String, Vec<u8>>, Error> {
    let mut r = Cursor::new(bytes);
    let entries = crate::archive::directory(&mut r, limits.archive_entries, limits.input_bytes)
        .map_err(archive_error)?;
    let mut left = limits.expanded_bytes;
    let mut parts = std::collections::BTreeMap::new();
    for e in entries {
        if e.name.ends_with('/') {
            continue;
        }
        let b =
            crate::archive::part(&mut r, &e, limits.input_bytes, left).map_err(archive_error)?;
        left -= b.len();
        // Validate XML structure and expansion counts before handing it to a reader.
        if e.name.ends_with(".xml") {
            let elements = crate::xml::elements(&b).map_err(archive_error)?;
            let mut expansion = 1usize;
            check_cell_bounds(&elements, limits.segments)?;
            for element in elements {
                for (k, v) in element.attrs {
                    if !k.starts_with('{')
                        && (k.ends_with("number-rows-repeated")
                            || k.ends_with("number-columns-repeated"))
                    {
                        expansion = expansion
                            .checked_mul(v.parse::<usize>().map_err(invalid)?)
                            .ok_or(Error::Limit("repetitions"))?;
                        if expansion > limits.segments {
                            return Err(Error::Limit("repetitions"));
                        }
                    }
                }
            }
        }
        parts.insert(e.name, b);
    }
    Ok(parts)
}

fn check_cell_bounds(elements: &[crate::xml::Element], max: usize) -> Result<(), Error> {
    fn cell(s: &str) -> Result<(u64, u64), Error> {
        let mut col = 0u64;
        let mut split = 0;
        for b in s.bytes() {
            if !b.is_ascii_alphabetic() {
                break;
            }
            col = col
                .checked_mul(26)
                .and_then(|n| n.checked_add((b.to_ascii_uppercase() - b'A' + 1) as u64))
                .ok_or(Error::Limit("cell coordinate"))?;
            split += 1;
        }
        let row = s[split..].parse::<u64>().map_err(invalid)?;
        if row == 0 || col == 0 {
            return Err(invalid("cell coordinate"));
        }
        Ok((row, col))
    }
    let mut lo = (u64::MAX, u64::MAX);
    let mut hi = (0u64, 0u64);
    for e in elements
        .iter()
        .filter(|e| e.ns == "http://schemas.openxmlformats.org/spreadsheetml/2006/main")
    {
        if e.name == "c" {
            if let Some(r) = e.attrs.get("r") {
                let (r, c) = cell(r)?;
                lo = (lo.0.min(r), lo.1.min(c));
                hi = (hi.0.max(r), hi.1.max(c));
            }
        }
        if e.name == "dimension" {
            if let Some(r) = e.attrs.get("ref") {
                let (a, b) = r.split_once(':').unwrap_or((r, r));
                let (a, b) = (cell(a)?, cell(b)?);
                if b.0 < a.0
                    || b.1 < a.1
                    || (b.0 - a.0 + 1)
                        .checked_mul(b.1 - a.1 + 1)
                        .is_none_or(|n| n > max as u64)
                {
                    return Err(Error::Limit("cell range"));
                }
            }
        }
    }
    if hi.0 != 0
        && (hi.0 - lo.0 + 1)
            .checked_mul(hi.1 - lo.1 + 1)
            .is_none_or(|n| n > max as u64)
    {
        return Err(Error::Limit("cell range"));
    }
    Ok(())
}

fn pdf(bytes: &[u8], out: &mut Output) -> Result<(), Error> {
    if !bytes.starts_with(b"%PDF-") {
        return Err(invalid("not PDF"));
    }
    let options = lopdf::LoadOptions {
        strict: true,
        max_decompressed_size: Some(out.limits.expanded_bytes),
        ..Default::default()
    };
    let doc = lopdf::Document::load_mem_with_options(bytes, options).map_err(invalid)?;
    if doc.is_encrypted() {
        return Err(Error::NonExtractible("encrypted PDF"));
    }
    if doc.objects.len() > out.limits.segments {
        return Err(Error::Limit("PDF objects"));
    }
    let pages = doc.get_pages();
    if pages.len() > out.limits.pages {
        return Err(Error::Limit("PDF pages"));
    }
    let mut left = out.limits.expanded_bytes;
    for (number, id) in pages {
        let content = doc.get_page_content_with_limit(id, left).map_err(invalid)?;
        left = left
            .checked_sub(content.len())
            .ok_or(Error::Limit("PDF content"))?;
        let text = doc
            .extract_text_with_limit(&[number], out.limits.expanded_bytes)
            .map_err(invalid)?;
        if text.trim().is_empty() {
            if out.warnings.len() >= out.limits.segments
                || 64 > out.limits.text_bytes.saturating_sub(out.bytes)
            {
                return Err(Error::Limit("page warnings"));
            }
            out.bytes += 64;
            out.warnings.push(Unavailable {
                source: Anchor::Page { page: number },
                reason: "no text layer extracted; OCR not run",
            });
        } else {
            out.push(text, Anchor::Page { page: number })?;
        }
    }
    Ok(())
}
const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const O: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";
const T: &str = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";
fn normalize_part(base: &str, target: &str) -> Result<String, Error> {
    if target.contains('\\') || target.contains(':') {
        return Err(invalid("external or invalid part"));
    }
    let mut path: Vec<&str> = if target.starts_with('/') {
        Vec::new()
    } else {
        base.split('/').filter(|s| !s.is_empty()).collect()
    };
    for component in target.split('/') {
        match component {
            "" | "." => {}
            ".." => {
                path.pop().ok_or_else(|| invalid("part escapes package"))?;
            }
            s => path.push(s),
        }
    }
    let name = path.join("/");
    if !crate::archive::safe_part(&name) {
        return Err(invalid("part path"));
    }
    Ok(name)
}
fn office(kind: Kind, bytes: &[u8], out: &mut Output) -> Result<(), Error> {
    let parts = parts(bytes, out.limits)?;
    if kind == Kind::Odt {
        if parts.get("mimetype").map(Vec::as_slice)
            != Some(b"application/vnd.oasis.opendocument.text")
        {
            return Err(invalid("not ODT"));
        }
        let b = parts
            .get("content.xml")
            .ok_or_else(|| invalid("missing content.xml"))?;
        paragraphs(b, O, "document-content", T, out, |index| {
            Anchor::Paragraph {
                part: "content.xml".into(),
                index,
            }
        })?;
        return Ok(());
    }
    let rels = crate::xml::elements(
        parts
            .get("_rels/.rels")
            .ok_or_else(|| invalid("missing root relationships"))?,
    )
    .map_err(archive_error)?;
    let main=rels.iter().filter(|e|e.ns=="http://schemas.openxmlformats.org/package/2006/relationships"&&e.name=="Relationship"&&e.attrs.get("Type").is_some_and(|s|s=="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument")).collect::<Vec<_>>();
    if main.len() != 1
        || main[0]
            .attrs
            .get("TargetMode")
            .is_some_and(|s| s != "Internal")
    {
        return Err(invalid("ambiguous or external main part"));
    }
    let main = normalize_part(
        "",
        main[0]
            .attrs
            .get("Target")
            .ok_or_else(|| invalid("missing target"))?,
    )?;
    let types = crate::xml::elements(
        parts
            .get("[Content_Types].xml")
            .ok_or_else(|| invalid("missing content types"))?,
    )
    .map_err(archive_error)?;
    let expected = if kind == Kind::Docx {
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"
    } else {
        "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"
    };
    if types.first().is_none_or(|e| {
        e.ns != "http://schemas.openxmlformats.org/package/2006/content-types" || e.name != "Types"
    }) || !types.iter().any(|e| {
        e.name == "Override"
            && e.attrs
                .get("PartName")
                .is_some_and(|p| p.trim_start_matches('/') == main)
            && e.attrs.get("ContentType").is_some_and(|t| t == expected)
    }) {
        return Err(invalid("wrong main content type"));
    }
    let b = parts
        .get(&main)
        .ok_or_else(|| invalid("missing main part"))?;
    if kind == Kind::Docx {
        paragraphs(b, W, "document", W, out, |index| Anchor::Paragraph {
            part: main.clone(),
            index,
        })?;
        return Ok(());
    }
    let presentation = crate::xml::elements(b).map_err(archive_error)?;
    if presentation
        .first()
        .is_none_or(|e| e.ns != P || e.name != "presentation")
    {
        return Err(invalid("not PPTX"));
    }
    let (base, file) = main.rsplit_once('/').unwrap_or(("", main.as_str()));
    let relpath = format!("{base}/_rels/{file}.rels");
    let links = crate::xml::elements(
        parts
            .get(&relpath)
            .ok_or_else(|| invalid("missing slide relationships"))?,
    )
    .map_err(archive_error)?;
    let mut slide = 0;
    for entry in presentation
        .iter()
        .filter(|e| e.ns == P && e.name == "sldId")
    {
        slide += 1;
        if slide > out.limits.pages {
            return Err(Error::Limit("slides"));
        }
        let id = entry
            .attrs
            .get("{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id")
            .ok_or_else(|| invalid("missing slide id"))?;
        let matching = links
            .iter()
            .filter(|e| {
                e.ns == "http://schemas.openxmlformats.org/package/2006/relationships"
                    && e.attrs.get("Id") == Some(id)
            })
            .collect::<Vec<_>>();
        if matching.len() != 1
            || matching[0]
                .attrs
                .get("TargetMode")
                .is_some_and(|s| s != "Internal")
            || matching[0].attrs.get("Type").is_none_or(|s| {
                s != "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide"
            })
        {
            return Err(invalid("external/ambiguous slide"));
        }
        let target = normalize_part(
            base,
            matching[0]
                .attrs
                .get("Target")
                .ok_or_else(|| invalid("missing slide target"))?,
        )?;
        let b = parts.get(&target).ok_or_else(|| invalid("missing slide"))?;
        paragraphs(b, P, "sld", A, out, |paragraph| Anchor::Slide {
            slide,
            part: target.clone(),
            paragraph,
        })?;
    }
    Ok(())
}
fn paragraphs<F: Fn(usize) -> Anchor>(
    bytes: &[u8],
    root_ns: &str,
    root_name: &str,
    text_ns: &str,
    out: &mut Output,
    anchor: F,
) -> Result<(), Error> {
    use quick_xml::{events::Event, name::ResolveResult, reader::NsReader, XmlVersion};
    let mut reader = NsReader::from_reader(bytes);
    let mut buf = Vec::new();
    let mut stack: Vec<(String, String)> = Vec::new();
    let mut current: Option<String> = None;
    let mut para_depth = 0;
    let mut index = 0;
    loop {
        let (ns, event) = reader.read_resolved_event_into(&mut buf).map_err(invalid)?;
        let ns = match ns {
            ResolveResult::Bound(n) => n.0.to_owned(),
            ResolveResult::Unbound => String::new(),
            _ => return Err(invalid("unknown namespace")),
        };
        match event {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let name = e.local_name().as_ref().to_owned();
                if stack.is_empty() && (ns != root_ns || name != root_name) {
                    return Err(invalid("wrong document root"));
                }
                let empty = matches!(event, Event::Empty(_));
                if ns == text_ns && ["p", "h"].contains(&name.as_str()) {
                    if current.is_some() {
                        return Err(invalid("nested paragraphs"));
                    }
                    index += 1;
                    current = Some(String::new());
                    para_depth = stack.len() + 1;
                }
                if let Some(text) = current.as_mut() {
                    let special = if ns == T && name == "s" {
                        let mut n = 1;
                        for a in e.attributes() {
                            let a = a.map_err(invalid)?;
                            let (resolved, local) = reader.resolver().resolve_attribute(a.key);
                            if matches!(resolved,ResolveResult::Bound(n)if n.0==T)
                                && local.as_ref() == "c"
                            {
                                n = a
                                    .normalized_value(XmlVersion::Implicit1_0)
                                    .map_err(invalid)?
                                    .parse::<usize>()
                                    .map_err(invalid)?;
                            }
                        }
                        Some((' ', n))
                    } else if ns == text_ns && name == "tab" {
                        Some(('\t', 1))
                    } else if ns == text_ns && ["br", "line-break"].contains(&name.as_str()) {
                        Some(('\n', 1))
                    } else {
                        None
                    };
                    if let Some((c, n)) = special {
                        if n > out.limits.text_bytes.saturating_sub(text.len()) {
                            return Err(Error::Limit("paragraph"));
                        }
                        text.extend(std::iter::repeat_n(c, n));
                    }
                }
                if !empty {
                    stack.push((ns, name));
                } else if current.is_some() && para_depth == stack.len() + 1 {
                    out.push(current.take().unwrap(), anchor(index))?;
                }
            }
            Event::End(_) => {
                if current.is_some() && para_depth == stack.len() {
                    out.push(current.take().unwrap(), anchor(index))?;
                }
                stack.pop().ok_or_else(|| invalid("unbalanced XML"))?;
            }
            Event::Text(e) => {
                if let Some(text) = current.as_mut() {
                    if text_ns == T || stack.iter().any(|(ns, n)| ns == text_ns && n == "t") {
                        let t = e.xml_content(XmlVersion::Implicit1_0);
                        if t.len() > out.limits.text_bytes.saturating_sub(text.len()) {
                            return Err(Error::Limit("paragraph"));
                        }
                        text.push_str(&t);
                    }
                }
            }
            Event::GeneralRef(e) => {
                if let Some(text) = current.as_mut() {
                    if text_ns == T || stack.iter().any(|(ns, n)| ns == text_ns && n == "t") {
                        let value = if let Some(c) = e.resolve_char_ref().map_err(invalid)? {
                            c.to_string()
                        } else {
                            quick_xml::escape::resolve_predefined_entity(e.as_ref())
                                .ok_or_else(|| invalid("external entity"))?
                                .to_owned()
                        };
                        text.push_str(&value);
                        if text.len() > out.limits.text_bytes {
                            return Err(Error::Limit("paragraph"));
                        }
                    }
                }
            }
            Event::DocType(_) => return Err(Error::Unsupported("DTD")),
            Event::Eof => {
                if !stack.is_empty() || current.is_some() {
                    return Err(invalid("incomplete XML"));
                }
                break;
            }
            _ => {}
        }
        buf.clear();
    }
    Ok(())
}
