"""The dirty export of a shop, built from `produits.csv` alone, deterministic (no randomness, no clock).

    python3 -I generer.py  →  magasin-export-sale.xlsx, produits.json, attendu.json      (needs openpyxl)

The export looks like the bench's `magasin-export-sale.xlsx`: a title and an empty line above the headers, an empty line
and a TOTAL line below the data; prices as numbers or text, with « € » apart or glued; EANs as text or numbers; dates
under five forms (the American one among them); abbreviated aisles; the quantity copied into an uppercase name; an empty cell; a duplicated line. Its
sheet `salissures` counts each defect over the data lines, the truth a normalization is judged against: a line counts
once per kind it carries, counted on the cell as written; every defect is injected here (`origine`), none comes from the
source. `attendu.json` holds the same counts under stable keys, and the expected answer of the
request « céréales sans gluten à moins de 3 € ».
"""
import csv
import json

import openpyxl

SHEET = "Rayons Magasin Centre"
HEADERS = ["EAN", "Désignation", "Marque", "Rayon", "Contenance", "Prix TTC", "Nb mag.", "Dernier relevé"]

# family -> (the aisle's name, its abbreviation in the export)
AISLES = {
    "petit-déjeuner et céréales": ("Petit-déjeuner", "Petit dej"),
    "épicerie (pâtes, conserves, sauces)": ("Épicerie", "EPI"),
    "hygiène et beauté": ("Hygiène", "DPH"),
    "boissons": ("Boissons", "BOISS"),
    "produits laitiers et fromages": ("Crèmerie", "CREM"),
}

# the kinds of defect: stable key, the sheet's label
KINDS = [
    ("price_text", "prix texte"),
    ("currency_glued", "€ collé"),
    ("ean_number", "EAN en nombre"),
    ("date_mixed", "date hors ISO"),
    ("date_dmy", "date jj/mm/aaaa"),
    ("date_dmy_short", "date jj/mm/aa"),
    ("date_month_en", "date au mois en anglais"),
    ("date_us", "date américaine"),
    ("aisle_abbreviated", "rayon abrégé"),
    ("quantity_in_name", "quantité dans le nom"),
    ("empty", "vide"),
    ("duplicate", "doublon"),
]

# the dates of the lines, under five forms; only the ISO form is clean. The French forms take a day above 12, so that they
# read one way only; the American one keeps day and month at most 12: 11/05/2026, the 5th of November, also reads as the
# 11th of May, so that a column declaring both forms must call it ambiguous, never turn it around in silence.
DATES = [("2026-11-05", None), ("15/11/2026", "date_dmy"), ("15/11/26", "date_dmy_short"), ("15 Nov 2026", "date_month_en"), ("11/05/2026", "date_us")]

# the line repeated just after itself
DUPLICATED = 2
# the line whose brand cell is empty
EMPTY_BRAND = 13


def french(price: float) -> str:
    return f"{price:.2f}".replace(".", ",")


def line(i: int, p: dict) -> tuple[list, set]:
    """The export's line of the `i`-th product, and the kinds of defect it carries."""
    kinds = set()
    name, aisle = p["nom"], AISLES[p["famille"]]
    price = float(p["prix"])
    # EAN: text, or a number one line in three
    ean = p["code"]
    if i % 3 == 1:
        ean = int(ean)
        kinds.add("ean_number")
    # the quantity copied into an uppercase name, one line in five
    if i % 5 == 4:
        name = f"{name.upper()} {p['quantite_texte'].upper()}"
        kinds.add("quantity_in_name")
    # the aisle abbreviated, one line in three
    rayon = aisle[0]
    if i % 3 == 0:
        rayon = aisle[1]
        kinds.add("aisle_abbreviated")
    # the price: a number, « 2,20 € », « 2,62€ », a number
    prix = price
    if i % 4 == 1:
        prix = f"{french(price)} €"
        kinds.add("price_text")
    elif i % 4 == 2:
        prix = f"{french(price)}€"
        kinds.add("currency_glued")
    # the date, under one of five forms
    date, form = DATES[i % len(DATES)]
    if form:
        kinds.update({"date_mixed", form})
    marque = p["marques"].split(",")[0].strip()
    if i == EMPTY_BRAND:
        marque = None
        kinds.add("empty")
    return [ean, name, marque, rayon, p["quantite_texte"], prix, str(3 + i % 7), date], kinds


def fix_the_bytes(path: str) -> None:
    """The same bytes at every run: openpyxl writes the time of the save in `docProps/core.xml`, and the zip dates its
    entries; both are set to the export's day, the entries kept in their order."""
    import re
    import zipfile

    day = "2026-11-28T00:00:00Z"
    with zipfile.ZipFile(path) as z:
        entries = [(i.filename, z.read(i.filename)) for i in z.infolist()]
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        for name, data in entries:
            if name == "docProps/core.xml":
                data = re.sub(rb"(<dcterms:(?:created|modified)[^>]*>)[^<]*", lambda m: m.group(1) + day.encode(), data)
            info = zipfile.ZipInfo(name, date_time=(2026, 11, 28, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(info, data)


def main() -> None:
    with open("produits.csv", encoding="utf-8") as f:
        products = list(csv.DictReader(f))
    lines, counts = [], {k: 0 for k, _ in KINDS}
    for i, p in enumerate(products):
        row, kinds = line(i, p)
        repeats = 2 if i == DUPLICATED else 1
        for n in range(repeats):
            lines.append(row)
            for k in kinds:
                counts[k] += 1
            if n == 1:
                counts["duplicate"] += 1

    wb = openpyxl.Workbook()
    ws = wb.active
    ws.title = SHEET
    ws.append(["Export Rayons Magasin Centre — généré le 28/11/2026 — ne pas modifier les colonnes"])
    ws.append([])
    ws.append(HEADERS)
    for row in lines:
        ws.append(row)
    ws.append([])
    ws.append(["TOTAL", None, None, f"{len(lines)} lignes"])
    dirt = wb.create_sheet("salissures")
    dirt.append(["salissure", "lignes touchées", "clé", "origine"])
    for key, label in KINDS:
        dirt.append([label, counts[key], key, "injectée"])
    wb.save("magasin-export-sale.xlsx")
    fix_the_bytes("magasin-export-sale.xlsx")

    # the products as records of the entity Produit, for the ingestion
    records = [{"code": p["code"], "nom": p["nom"], "marque": p["marques"].split(",")[0].strip(), "quantite_texte": p["quantite_texte"],
                "categories": p["categories"].split("|"), "labels": p["labels"].split("|")} for p in products]
    with open("produits.json", "w", encoding="utf-8") as f:
        json.dump(records, f, ensure_ascii=False, indent=1)
        f.write("\n")

    answers = sorted((p for p in products if p["role"] == "réponse"), key=lambda p: float(p["prix"]))
    expected = {
        "data_lines": len(lines),
        "products": len(products),
        "distinct_lines": len(products),
        "salissures": counts,
        # a column declaring DD/MM/YYYY and MM/DD/YYYY reads the American dates both ways: they are ambiguous, kept as written
        "dates_ambiguous_when_both_declared": counts["date_us"],
        "request": "céréales sans gluten à moins de 3 €",
        "filter": {"categories": "en:breakfast-cereals", "labels": "en:no-gluten", "price_below": 3},
        "answers": [{"code": p["code"], "nom": p["nom"], "prix": float(p["prix"])} for p in answers],
        "traps": {p["code"]: p["role"] for p in products if p["role"].startswith("piège")},
    }
    with open("attendu.json", "w", encoding="utf-8") as f:
        json.dump(expected, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print(f"magasin-export-sale.xlsx : {len(lines)} lignes ; salissures {counts}")


if __name__ == "__main__":
    main()
