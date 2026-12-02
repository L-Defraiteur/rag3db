# The book template (`builtin:pdf/book.typ`)

A generic book, rendered to PDF by `RenderPdfNode`: a cover, a table of contents with page numbers, one chapter per
entry (a title, an image, a short summary, a table of facts, sections of text or lists), and the sources at the end. It
serves a recipe book, a catalogue, a report of findings, a travel guide: the agent fills the data, it does not write
Typst.

```
p["RenderPdfNode(template='builtin:pdf/book.typ', output='out/book.pdf')"]
data_source -->|value:data| p
```

The images are paths **relative to `root`** (by default the folder of `output`), already on disk: the render fetches
nothing from the network. Text is set in the shipped fonts (Noto Serif, headings in Noto Sans).

## The data

Every key is optional unless marked **required**. Text values are plain text; a blank line (`\n\n`) starts a new
paragraph.

| Key | What |
|---|---|
| `title` | **required**, the book's title, on the cover |
| `subtitle`, `author`, `date` | under the title, on the cover |
| `cover_image` | an image on the cover |
| `language` | `"en"` (default) or `"fr"`: hyphenation and the words « Contents » / « Sources » |
| `paper` | `"a4"` (default), `"us-letter"`, `"a5"`… |
| `theme` | colours in hex, each optional: `paper` (the pages' background), `ink` (the text), `heading` (the titles), `accent` (the cover's title). Halloween: `{"paper": "#1b1b1b", "ink": "#f5f0e6", "heading": "#ff7518", "accent": "#ff7518"}`. A colour that is not one is said at its line of `book.typ`. |
| `intro` | text on its own page, after the contents |
| `entries` | **required**, a list of chapters, each below |
| `attributions` | a list of texts added to the sources page (licences, credits that belong to no entry) |

An entry:

| Key | What |
|---|---|
| `title` | **required**, the chapter's title, in the contents |
| `subtitle` | in italics under the title |
| `image`, `image_caption` | a figure under the title |
| `summary` | text before the facts |
| `facts` | a list of `{"label", "value"}`: a small table (servings, duration, price…) |
| `sections` | a list of `{"heading", "text", "items", "numbered"}`: a sub-heading, then text, then a list (`numbered: true` for steps) |
| `attribution` | where the entry comes from (an author, a URL, a licence): listed on the sources page |

## An example

```json
{
  "title": "Autumn soups",
  "subtitle": "Six recipes for cold evenings",
  "author": "The kitchen agent",
  "date": "30 November 2026",
  "language": "en",
  "intro": "Soups for the season.\n\nEach serves four.",
  "entries": [
    {
      "title": "Pumpkin soup",
      "subtitle": "Velvety and quick",
      "summary": "A classic, ready in forty minutes.",
      "facts": [{"label": "Serves", "value": 4}, {"label": "Time", "value": "40 min"}],
      "sections": [
        {"heading": "Ingredients", "items": ["1 kg pumpkin", "1 onion", "1 l stock"]},
        {"heading": "Steps", "numbered": true, "items": ["Cut the pumpkin.", "Simmer 30 min.", "Blend."]}
      ],
      "attribution": "Adapted from a family recipe."
    },
    {
      "title": "Leek and potato soup",
      "sections": [{"heading": "Method", "text": "Sweat the leeks, add the potatoes and the stock.\n\nSimmer, then blend."}]
    }
  ],
  "attributions": ["Photographs: none in this example."]
}
```

## Errors

A missing **required** key or a wrong type is said at the line of `book.typ` that reads it, for example
`book.typ:<line>:<column>: dictionary does not contain key "title"`. An image that is not on disk is said as a file not found.
