# The dirty export of a shop: the fixture of the data demo

The witness `backend_demo_shop_tests::a_dirty_shop_export_answers_a_customer_and_foils_its_traps` plays the demo end to
end on these files: the export read sheet by sheet, cleaned by declared rules, ingested as products and shop lines
linked by their EAN, then the request « céréales sans gluten à moins de 3 € » answered without its traps.

## The files

- `produits.csv`: the sixteen products, each with its role in the witness (`réponse`, `piège du rayon`, `piège du prix`,
  `piège du label`, `autre`), its family, name, brand, quantity, categories, labels and price. **The only file of
  third-party shape**: everything else is built from it.
- `generer.py`: builds `magasin-export-sale.xlsx`, `produits.json` and `attendu.json` from `produits.csv`, with the same
  bytes at every run (`python3 -I generer.py`, needs openpyxl). The export carries a title and an empty line above its
  headers, an empty line and a TOTAL line below its data, and every defect at least once; its sheet `salissures` counts
  them over the data lines, once per line and per kind, on the cell as written.
- `attendu.json`: the counts under stable keys, the expected answers in price order, and the traps.
- `backend/`: the demo's declarations laid over a backend — the entities `Produit` and `Releve`, the relation
  `releve_de` (matched by the EAN as written, 8 or 13 digits), the cleaning rules, the table of the abbreviated aisles
  and the script that turns the cleaned rows into records.

## Where the products come from

**For now, `produits.csv` is synthetic**: the names, brands and codes are invented; the roles, categories, labels,
quantities and prices are those of real products of Open Food Facts and Open Prices, so that the traps are the real
ones (a breakfast filed among the cereals, a cereal too dear, a cereal without the label). It was made by
`synthetiser.py` from the real lines.

The real lines, under **ODbL 1.0** (Open Food Facts and Open Prices, © their contributors), are taken by
`extraire.py <extrait-produits.csv>` from the bench's extract. Putting them here is a decision on the licence of this
folder: if it is taken, `produits.csv` is replaced by them, a notice of the ODbL and its attribution is added beside
it, and `generer.py` is run again. Nothing else changes.
