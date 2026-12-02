// The generic document (2 December 2026): a title, then a sequence of blocks — the same blocks WriteDocumentNode writes
// in docx and ODT (schema `documents/document.schema.json`; the keys are described in document.md, beside this file).
#let data = json("data.json")
#let lang = data.at("language", default: "en")
// A table cell or a list item: text as it is, a number as written, anything else as its value.
#let cell(v) = if v == none { [] } else if type(v) == str { v } else if type(v) == int or type(v) == float { str(v) } else { repr(v) }
// Plain text, a blank line starting a new paragraph.
#let paras(s) = for p in str(s).split("\n\n") { par(p) }

#set document(title: data.title, author: data.at("author", default: ()))
#set text(font: "Noto Serif", size: 11pt, lang: lang)
#show heading: set text(font: "Noto Sans")
#set page(paper: data.at("paper", default: "a4"), margin: (x: 2.2cm, y: 2.5cm), numbering: "1")

#text(font: "Noto Sans", size: 20pt, weight: "bold", data.title)
#if data.at("author", default: none) != none [ \ #text(size: 12pt, data.author) ]
#v(1em)

#for b in data.blocks {
  let t = b.at("type", default: none)
  if t == "heading" {
    heading(level: b.at("level", default: 1), b.text)
  } else if t == "paragraph" {
    paras(b.text)
  } else if t == "list" {
    if b.at("numbered", default: false) { enum(..b.items.map(cell)) } else { list(..b.items.map(cell)) }
  } else if t == "table" {
    let keys = b.columns.map(c => c.key)
    table(
      columns: keys.len(),
      table.header(..b.columns.map(c => strong(c.at("label", default: c.key)))),
      ..b.rows.map(r => keys.map(k => cell(r.at(k, default: none)))).flatten(),
    )
  } else if t == "image" {
    let w = b.at("width", default: "100%")
    let img = image(b.path, width: float(w.trim("%", at: end)) * 1%)
    if b.at("caption", default: none) != none { figure(img, caption: b.caption) } else { img }
  } else if t == "page_break" {
    pagebreak()
  } else {
    panic("unknown block type " + repr(t) + ": heading, paragraph, list, table, image or page_break")
  }
}
