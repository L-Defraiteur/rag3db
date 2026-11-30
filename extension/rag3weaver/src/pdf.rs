//! **A PDF from a Typst template and JSON data** (the PDF brick, 30 November 2026; study
//! `docs/optimiseur/30-11-2026/01-une-brique-pdf-typst-ou-html.md`). A world of its own: the template in memory, the data
//! served as a virtual `data.json`, the files (images) under one root, the fonts of one folder; no package and no
//! network, ever. The graph node that writes the PDF is built on [`render`].

use std::path::Path;

use serde_json::Value;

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
    /// The folder of the fonts; no other font is looked for.
    pub fonts: &'a Path,
    /// A bound on the pages of the document.
    pub max_pages: usize,
}

/// A rendered PDF.
#[derive(Debug)]
pub struct Rendered {
    pub pdf: Vec<u8>,
    pub pages: usize,
}

/// Renders the template with the data into a PDF.
pub fn render(_request: &PdfRequest) -> Result<Rendered, String> {
    Err("pdf: not built yet".into())
}

#[cfg(test)]
#[path = "pdf_tests.rs"]
mod tests;
