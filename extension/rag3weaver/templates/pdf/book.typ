// The generic book (the PDF brick, 30 November 2026): a cover, the contents with page numbers, a chapter per entry,
// the sources at the end. The data come from `data.json`; their keys are described in book.md, beside this file.
#let data = json("data.json")
#let opt(d, key) = d.at(key, default: none)
#let lang = data.at("language", default: "en")
#let words = if lang == "fr" { (contents: "Sommaire", sources: "Sources") } else { (contents: "Contents", sources: "Sources") }
// Plain text, a blank line starting a new paragraph.
#let paras(s) = for p in str(s).split("\n\n") { par(p) }

#set document(title: data.title, author: data.at("author", default: ()))
#set text(font: "Noto Serif", size: 11pt, lang: lang)
#set par(justify: true)
#show heading: set text(font: "Noto Sans")
#show raw: set text(font: "Noto Sans Mono")
// A theme is data (2 December 2026): `theme: {paper, ink, accent, heading}`, colours in hex; none, the book as it was.
#let theme = data.at("theme", default: (:))
#let colour(key, fallback) = { let v = theme.at(key, default: none); if v == none { fallback } else { rgb(v) } }
#set page(paper: data.at("paper", default: "a4"), margin: (x: 2.2cm, y: 2.5cm), fill: colour("paper", none))
#set text(fill: colour("ink", black))
#show heading: set text(fill: colour("heading", black))

// The cover.
#page(numbering: none)[
  #set align(center)
  #v(1fr)
  #text(font: "Noto Sans", size: 28pt, weight: "bold", fill: colour("accent", colour("ink", black)), data.title)
  #if opt(data, "subtitle") != none [
    #v(0.6em)
    #text(size: 16pt, style: "italic", data.subtitle)
  ]
  #if opt(data, "cover_image") != none [
    #v(1.5em)
    #image(data.cover_image, width: 70%, height: 10cm, fit: "contain")
  ]
  #v(1fr)
  #if opt(data, "author") != none [ #text(size: 13pt, data.author) \ ]
  #if opt(data, "date") != none [ #text(size: 11pt, data.date) ]
]

#set page(numbering: "1")
#outline(title: words.contents, depth: 1)

#if opt(data, "intro") != none {
  pagebreak()
  paras(data.intro)
}

// One chapter per entry.
#for entry in data.entries {
  pagebreak(weak: true)
  heading(level: 1, entry.title)
  if opt(entry, "subtitle") != none { text(style: "italic", entry.subtitle) }
  if opt(entry, "image") != none {
    figure(image(entry.image, width: 100%, height: 9cm, fit: "contain"), caption: if opt(entry, "image_caption") != none { entry.image_caption })
  }
  if opt(entry, "summary") != none { paras(entry.summary) }
  if opt(entry, "facts") != none {
    table(columns: 2, stroke: none, align: (left, left), ..entry.facts.map(f => (strong(f.label), str(f.value))).flatten())
  }
  for section in entry.at("sections", default: ()) {
    heading(level: 2, outlined: false, section.heading)
    if opt(section, "text") != none { paras(section.text) }
    if opt(section, "items") != none {
      if section.at("numbered", default: false) { enum(..section.items) } else { list(..section.items) }
    }
  }
}

// The sources: each entry's attribution, then the book's own.
#let credited = data.entries.filter(e => opt(e, "attribution") != none)
#let extra = data.at("attributions", default: ())
#if credited.len() > 0 or extra.len() > 0 {
  pagebreak()
  heading(level: 1, words.sources)
  for e in credited [ *#e.title* — #e.attribution #parbreak() ]
  for a in extra [ #a #parbreak() ]
}
