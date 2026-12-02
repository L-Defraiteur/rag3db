# Sources, licences and attribution

All sources were read on 30 November and 1 December 2026. `scripts/fetch_sources.py` pins the downloaded files by
URL and SHA-256.

## Open Food Facts and Open Prices

- **Open Prices**: `prices.parquet` of the Hugging Face data set `openfoodfacts/open-prices`, revision
  `3104ac0d370421f2f69d548b60234a9f996fd358` (30 November 2026). Database under the **Open Database Licence (ODbL) 1.0**.
  Attribution: « Open Prices, Open Food Facts contributors, ODbL ».
- **Product fiches and front images**: the product APIs of Open Food Facts, Open Beauty Facts, Open Products Facts and
  Open Pet Food Facts. Data **ODbL**; images **CC BY-SA 4.0**, attribution « Open Food Facts contributors » with the
  link to the product page.
- **Not used, licence to settle**: the ingredient and category taxonomies of the `openfoodfacts-server` repository
  (AGPL-3.0, without an explicit data licence for the taxonomies).

## Inside Airbnb

- **Lyon** and **Bordeaux**, snapshots of 17 September 2026: `listings.csv.gz` and `neighbourhoods.geojson` from
  insideairbnb.com/get-the-data. **CC BY 4.0**. Attribution: « Inside Airbnb, Lyon, 17 September 2026,
  https://insideairbnb.com/get-the-data/ » (the same for Bordeaux).
- **The hosts' photos are not covered by the licence**: they are checked by HEAD and never downloaded. The concierge
  workbook keeps no host name and no photo.

## Used cars

- **ADEME Car Labelling** (data.ademe.fr, listed on data.gouv.fr), file of 30 November 2026. **Licence Ouverte 2.0**
  (Etalab). Attribution: « ADEME, Car Labelling, data.gouv.fr ».
- **The listings are made up** by `scripts/cars_listings.py` (fixed seed) on the real specifications; no vehicle is for
  sale.
- **Photos**: Wikimedia Commons, **CC0, CC BY or public domain only** (no CC BY-SA), one per model; each file, author,
  licence and page is written to `cars/commons-photos.json`, to be credited wherever a photo is shown.

## Recipes

- **Wikibooks Cookbook** (en.wikibooks.org) and **Wikilivres, Livre de cuisine** (fr.wikibooks.org), through the
  MediaWiki API. Texts under **CC BY-SA 4.0**: the `attribution` column of `recipes/recipes.csv` credits each recipe
  (title, URL, revision, licence). An adapted recipe is shared under the same licence.
- **Hand-written synonyms** (`ingredient-synonyms.json`): ours, written on 2 December 2026; the Open Food Facts category tags they point to were checked in Open Prices.
- **Wikidata**: one SPARQL query on query.wikidata.org (the foods with an Open Food Facts category ID, P1821). **CC0**.
- **Recipe images**: each one looked at before use (`pumpkin-images-reviewed.json`); Wikimedia Commons files under their own licences (CC BY-SA, CC BY, CC0, public domain), each one
  with its author, licence, page and verdict in `recipes/pumpkin-images.json`. **Most free food photos on Commons are
  CC BY-SA**: share-alike, to state and credit (for instance at the end of a generated recipe book).
- **Set aside**, licence checked on their own page: OpenStove (CC BY-NC-SA 4.0: no commercial use; photos not covered),
  TheMealDB (free key for development and education only; publishing needs a paid subscription), Open Recipes
  (bookmarks of publishers' recipes), and Allrecipes, Marmiton, Food Network, BBC Food, RecipeNLG (no free licence).
