# The dirty stock export of a car dealer: the fixture of the second data demo

The witness `backend_demo_dealer_tests::a_dirty_dealer_export_answers_a_customer_through_the_ademe_models` plays it end
to end: the export read and cleaned by declared rules (a price before tax brought to the price with tax by its declared
factor), the ADEME versions and the listings ingested and linked by a key made the same way on both sides, then the
request « diesel à moins de 15 000 € » answered through that link — the export writes « Hybride » for a diesel hybrid as
for a petrol one, and only the related model says which.

## The files

- `annonces.csv`: thirteen listings, each with its role in the witness (`réponse`, `piège du prix`, `piège de
  l'énergie`). They are **generated**: invented by the bench's scripts on the real characteristics of the ADEME base.
- `modeles.csv`: the ADEME versions these listings are of, one line per version (several ADEME lines of a version —
  trims, years — share its energy; the most frequent body and the lowest new price are kept).
- `extraire.py`: takes both from the bench's data, once.
- `generer.py`: builds `concession-stock-vo-sale.xlsx`, `modeles.json` and `attendu.json` from the two CSV files, with
  the same bytes at every run (`python3 -I generer.py`, needs openpyxl). Each listing is written dirty in a way chosen
  for it, so that each true answer and each trap carries the form that tests it; the sheet `salissures` counts each
  kind over the data lines, once per line and per kind, under the key the cleaning rules declare.
- `attendu.json`: the counts, the six true answers and the seven traps.
- `backend/`: the demo's declarations — the entities `Modele` and `Annonce`, the relation `annonce_de`, the cleaning
  rules, the table of the brands written otherwise, the script that makes the key on both sides, and the script that
  turns the cleaned rows into listings.

## Attribution

The lines of `modeles.csv`, and the versions, energies, bodies, ranges and prices the listings rest on, come from the
base « Car Labelling » of the **ADEME** (Agence de l'environnement et de la maîtrise de l'énergie), published on
data.gouv.fr under the **Licence Ouverte / Open Licence 2.0** (Etalab). They are reused here with this mention of their
source; the listings themselves are invented.

## Two-agent variant (scripted doubles only)

`python3 -I generer.py --with-on-request` produces the separate
`concession-stock-vo-sur-demande.xlsx` and `attendu-sur-demande.json`, with
one extra listing whose price is literally `sur demande`. The six known
answers stay the same; the unknown price is never zero and must be excluded
from a numeric price filter. The historical export and oracle stay unchanged.

Give agents only the workbook, the model data and the goal. The oracle is
judge-only; do not copy this folder's `backend/` into their workspace. The
executable checks are `python3 -I test_generer.py` (openpyxl3.1.5).
