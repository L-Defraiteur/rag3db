# Demo data: catalogue → search site

Scripts that rebuild the demo data sets of rag3weaver's « catalogue → search site » demo, and the recipe showcase that
goes with it. **The data are not in the repository**: the scripts download pinned snapshots of open sources and derive
the extracts from them, so that anyone can regenerate the same sets. Sources, licences and attribution:
[`SOURCES.md`](SOURCES.md).

| Set | Extract | Source licence |
|---|---|---|
| **Groceries**: Open Food Facts + Open Prices (the main demo) | 2,196 French products in twelve families, 37,988 price records, front images, 8 demo queries with their expected answers | ODbL (data), CC BY-SA 4.0 (images) |
| **Holiday rentals**: Inside Airbnb, Lyon and Bordeaux | 2,096 listings over 71 neighbourhoods and the four room types; photos checked by HEAD, never copied | CC BY 4.0 (data); photos not covered |
| **Used cars**: made-up listings on ADEME Car Labelling | 2,000 listings, 37 makes, 171 models; one free photo per model | Licence Ouverte 2.0; photos CC0 / CC BY / public domain |
| **Recipes**: Wikibooks Cookbook (en) and Wikilivres (fr), with Wikidata | 2,000 recipes with structured ingredients; fridges; pumpkin recipes with free images | CC BY-SA 4.0; Wikidata CC0 |

Each catalogue also gets a **dirty spreadsheet**, like the file a shop, a concierge service or a car dealer would send:
French headers, prices as text, units and makes in variants, mixed date formats, duplicates, a title row and a TOTAL row.
Each one has a `salissures` sheet that counts every flaw drawn: the ground truth that judges a normalisation.

## Run

Python 3.11 or later, with `duckdb` and `openpyxl`:

```sh
uv venv .venv && uv pip install --python .venv/bin/python duckdb openpyxl
export DEMO_DATA_DIR=~/Documents/rag3weaver-demo-data   # where the sources and extracts go (default: the current directory)
cd scripts
../.venv/bin/python fetch_sources.py        # ~92 MB, each file checked against the SHA-256 of the study
../.venv/bin/python food_extract.py         # offline from here …
../.venv/bin/python food_expected_queries.py
../.venv/bin/python rentals_extract.py
../.venv/bin/python cars_listings.py        # … to here
../.venv/bin/python food_images.py          # Open Food Facts product APIs, ≤ 90 calls a minute: about 30 min
../.venv/bin/python rentals_measures.py     # HEAD on the 2,096 photos
../.venv/bin/python cars_photos.py          # Wikimedia Commons, one call every 3 s: about 10 min
../.venv/bin/python recipes_harvest.py      # Wikibooks and Wikilivres, 50 pages a call
../.venv/bin/python wikidata_foods.py       # one SPARQL query
../.venv/bin/python recipes_structure.py
../.venv/bin/python recipes_extract.py
../.venv/bin/python recipes_fridges.py
../.venv/bin/python recipes_wikidata.py
../.venv/bin/python recipes_pumpkin_images.py
../.venv/bin/python dirty_xlsx.py
../.venv/bin/python check_dirty_xlsx.py   # recounts every flaw from the cells; exit status 1 on a difference
```

`test_dirty_xlsx.py` is the witness of the flaw counts, in plain Python (no duckdb, no openpyxl): it draws the three
workbooks on small fixtures and checks that each `salissures` sheet counts what its cells show.

`DEMO_LIMIT=n` caps the network calls of a script, for a quick trial. Every call sends a generic User-Agent and no
personal detail. Wikimedia answers 429 to parallel callers: its scripts call one at a time, and back off on `Retry-After`.

## Two hand-made tables

- **`ingredient-synonyms.json`**: synonyms written by hand, in French and English, for the ingredients Wikidata does not
  link to an Open Food Facts category (sugar, crème fraîche, beef, lardons). `recipes_wikidata.py` reads it after
  Wikidata: it fills, it never overrides. With it, 81 % of the French ingredient occurrences reach a category (71 %
  with Wikidata alone). No third-party taxonomy is used: the Open Food Facts taxonomies carry no explicit data licence.
  The same table is the one the **fridge rules** read (`recipes_fridges.py`, below); `keep_plural` lists the words that
  keep their plural (« pâtes », pasta, is not « pâte », a dough).
- **`pumpkin-images-reviewed.json`**: every Commons image the pumpkin-recipe script picked, **looked at one by one**
  (2 December 2026), kept only when it clearly shows the recipe's dish: 35 kept, 19 set aside (a crate label, an
  engraving, the front of a bar, raw ingredients, another dish…). `recipes_pumpkin_images.py` applies it: an image
  nobody has looked at is never usable, and a kept image serves one recipe only. A new image needs a new review.

## The fridge rules

`recipes_fridges.py` answers « what can I cook with what is in my fridge? ». Its rules are the contract a fridge witness
applies, and `test_recipes_fridges.py` holds them:

1. **Normalisation**, for tags, lines, the table and fridge terms alike: lower case, « œ » → « oe », accents removed,
   apostrophes split, then the singular word by word, except the table's `keep_plural`.
2. **Reading a recipe**: its `{{i|…}}` tags, then its lines against the vocabulary (all tags, the table, the pantry, the
   fridge), **the longest expression first** (« pommes de terre » is not also « pomme »).
3. **Matching**: two ingredients are the same when the table gives them the same Open Food Facts category, else when
   their normalised forms are equal. Ingredients count by identity (« ail » and « gousse d'ail » are one).
4. **Missing**: what the recipe needs that the fridge lacks, except **the pantry** (salt, pepper, oil, olive oil, water,
   butter, sugar, flour, vinegar), **plus every line where nothing is recognised**, under its own text.
5. **Ranking**: missing ascending, then used descending, then title ascending; a recipe has at least 3 ingredients and
   uses at least 2 of the fridge.

## What regenerates identically

- **Identical**, given the same sources (checked by `fetch_sources.py`): the grocery products and price records, the
  expected answers, the rental listings, the car listings, the recipe extract (for the same harvest) and the three
  dirty workbooks (fixed seeds).
- **Live, may differ later**: the image checks and the product fiches (Open Food Facts changes daily), the Commons
  photos (search results change), the recipe harvest (pages get new revisions; each recipe keeps its revision and URL),
  the Wikidata query, and the Inside Airbnb photo checks.

The study of 30 November 2026 measured, on these extracts:

- groceries: 2,132 front images of 2,196 answer (2.9 % missing); quantities in more than 25 written shapes, store
  names in several spellings, categories that mislead (Nutella in « breakfast »);
- rentals: price missing in 40 % of the listings, in dollars as text otherwise; 953 distinct amenities; 99 % of the
  photos answer;
- cars: 102 of 171 models have a free photo, covering 1,208 listings of 2,000;
- recipes: ingredients tagged in both books; Wikidata links 71 % (fr) and 77 % (en) of the ingredient occurrences to
  an Open Food Facts category; 82 pumpkin or squash recipes, 47 with a sure or likely free image (31 of them CC BY-SA).

## The demo queries (groceries)

Each query has true answers beside its traps; the boosts of `food_extract.py` make sure of it. `food_expected_queries.py`
writes the expected answers.

| Query | True answers | First expected | Traps |
|---|---|---|---|
| Q1 gluten-free breakfast cereals under 3 € | 5 (all of France) | Tartines craquantes maïs et riz, Carrefour, 1.79 € | Benco, Nutella, Nesquik: filed under breakfast, not cereals |
| Q2 yoghurts with a Nutri-Score A or B | 33 | Yaourt nature Délisse, 4 × 125 g, 0.65 € | 14 flavoured yoghurts (C to E) |
| Q3 the same product at Lidl and at Carrefour | 61 | Prince de Lu, cheaper at Carrefour | Volvic at 0.53 € vs 3.29 €: a bottle and a pack |
| Q4 pasta, the cheapest per kilo | 85 | Coquillettes Éco+, 0.89 €/kg | The cheapest on the shelf (0.64 € for 500 g) is 1.28 €/kg |
| Q5 organic coffee under 15 €/kg | 8 (all of France) | Biodyssée 100 % arabica beans, 1 kg, 13.08 € | A 250 g pack at 3.43 € is 13.72 €/kg |
| Q6 organic dark chocolate | 39 | Ivoria organic tasting bar, 100 g, 1.06 € | — |
| Q7 sugar-free sodas under 2 € | 37 | Jean's cola zéro, 1.5 l, 0.47 € | Sugared colas; Red Bull Sans Sucre is miscategorised and only its name says it |
| Q8 plant-based milk without added sugar | 45 | Bio Village organic soy drink, 1 l, 0.88 € | Coconut milks; plain soy drinks without the label |
