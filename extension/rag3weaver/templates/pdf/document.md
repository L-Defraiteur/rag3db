# The document template (`builtin:pdf/document.typ`)

A generic document, rendered to PDF by `RenderPdfNode`: a title, an author, then a sequence of blocks. It serves a
report, a quotation, a summary of findings: the agent fills the blocks, it does not write Typst. The same blocks are
written as docx and ODT by `WriteDocumentNode`; their JSON Schema is `documents/document.schema.json`.

```
p["RenderPdfNode(template='builtin:pdf/document.typ', output='out/report.pdf')"]
data_source -->|value:data| p
```

The images are paths **relative to `root`** (by default the folder of `output`), already on disk: the render fetches
nothing from the network. Text is set in the shipped fonts (Noto Serif, headings in Noto Sans); pages are numbered.

## The data

| Key | What |
|---|---|
| `title` | **required**, at the top of the first page |
| `author` | under the title |
| `language` | `"en"` (default), `"fr"`…: hyphenation and quotes |
| `paper` | `"a4"` (default), `"us-letter"`, `"a5"`… |
| `blocks` | **required**, the blocks, in order, each below |

## The blocks

| `type` | Keys |
|---|---|
| `heading` | `text`, `level` (1 to 6, default 1) |
| `paragraph` | `text`; a blank line (`\n\n`) starts a new paragraph |
| `list` | `items` (texts or numbers), `numbered` (default false) |
| `table` | `columns` (`[{key, label}]`, the spreadsheet's columns), `rows` (objects by key; a missing key is an empty cell) |
| `image` | `path`, `caption`, `width` (a percentage of the line, default `"100%"`) |
| `page_break` | nothing else |

A block of another type is said at its line of `document.typ`, with its type.

## An example

```json
{"title": "Rapport du catalogue", "author": "L'équipe", "language": "fr",
 "blocks": [
   {"type": "heading", "level": 1, "text": "Synthèse"},
   {"type": "paragraph", "text": "Dix véhicules, dont trois électriques.\n\nLes prix vont de 9 900 à 31 000 euros."},
   {"type": "list", "items": ["Deux marques françaises", "Un seul diesel"]},
   {"type": "table", "columns": [{"key": "brand", "label": "Marque"}, {"key": "model", "label": "Modèle"}, {"key": "price", "label": "Prix"}],
    "rows": [{"brand": "Renault", "model": "Clio", "price": 12500}, {"brand": "Kia", "model": "Ceed", "price": 9900}]},
   {"type": "page_break"},
   {"type": "heading", "level": 2, "text": "Méthode"},
   {"type": "paragraph", "text": "Le catalogue est lu, nettoyé, puis résumé."}
 ]}
```
