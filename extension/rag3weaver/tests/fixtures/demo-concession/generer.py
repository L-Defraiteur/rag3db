"""The dirty stock export of a car dealer, built from `annonces.csv` and `modeles.csv` alone, the same bytes at every run.

    python3 -I generer.py  →  concession-stock-vo-sale.xlsx, modeles.json, attendu.json      (needs openpyxl)

The export looks like the bench's `concession-stock-vo-sale.xlsx`: a title and an empty line above the headers, an empty
line and a TOTAL line below the data. Each listing is written dirty in a way chosen for it (`DIRT`), so that every true
answer and every trap of the request « diesel à moins de 15 000 € » carries the form that tests it: an energy in a
variant (« D », « Gasoil », « Hybride »), a price as text, with « € TTC », or **before tax** (« 7 500 HT », 9 000 € with
the tax), a mileage as text or in thousands (« 45k km »), a year as « 01/2022 » or « MEC 2021 », a brand in a variant
(« BMW »), a model or a gearbox in another case, the year copied into the version, and a duplicated line. Its sheet
`salissures` counts each kind over the data lines, once per line and per kind, on the cell as written, under a stable
key (`clé`) the cleaning rules declare.
"""
import argparse
import csv
import datetime
import json
import re
import zipfile

import openpyxl

SHEET = "Stock VO"
HEADERS = ["Réf", "Marque", "Modèle", "Version", "Énergie", "BV", "Année/MEC", "Km", "Prix", "État", "Couleur", "Site"]

KINDS = [
    ("price_ht", "prix hors taxes (« … HT ») parmi des prix TTC"),
    ("price_ttc_text", "prix TTC en texte (« 12300€ TTC »)"),
    ("price_text", "prix en texte (« 12 300 € »)"),
    ("km_k", "kilométrage en milliers (« 45k km »)"),
    ("km_text", "kilométrage en texte (« 45 300 km », « 45300 KM »)"),
    ("year_mec", "année en « MEC 2021 »"),
    ("month_year", "année en « 01/2021 »"),
    ("energy_variant", "énergie écrite autrement que dans la base"),
    ("brand_variant", "marque écrite autrement que dans la base"),
    ("case_changed", "modèle ou boîte de vitesses changés de casse"),
    ("year_in_version", "année recopiée dans la version"),
    ("duplicate", "ligne en double (copie exacte, juste après)"),
]

# listing -> how it is written: energy, price, mileage, year, and the other defects it carries
DIRT = {
    "VO-00018": {"energy": "D", "price": "number", "km": "k", "year": "mec", "model_lower": True},
    "VO-00025": {"energy": "Gasoil", "price": "ttc", "km": "text", "year": "month", "duplicate": True},
    "VO-00051": {"energy": "Diesel", "price": "text", "km": "number", "year": "plain"},
    "VO-00053": {"energy": "GAZOLE", "price": "number", "km": "upper", "year": "mec", "year_in_version": True},
    "VO-00072": {"energy": "D", "price": "ht", "km": "text", "year": "month"},
    "VO-00081": {"energy": "Diesel", "price": "text", "km": "text", "year": "plain", "gearbox_lower": True},
    "VO-00068": {"energy": "Gasoil", "price": "ht", "km": "number", "year": "mec"},
    "VO-00137": {"energy": "GAZOLE", "price": "ttc", "km": "text", "year": "plain"},
    "VO-00001": {"energy": "Hybride", "price": "text", "km": "number", "year": "month", "brand": "BMW"},
    "VO-00022": {"energy": "Hybride diesel", "price": "number", "km": "text", "year": "plain", "brand": "Bmw"},
    "VO-00002": {"energy": "Hybride", "price": "ttc", "km": "text", "year": "month"},
    "VO-00016": {"energy": "ESS", "price": "text", "km": "k", "year": "plain", "model_lower": True},
    "VO-00021": {"energy": "essence", "price": "number", "km": "upper", "year": "month", "gearbox_lower": True},
}


def spaced(n: int) -> str:
    return f"{n:,}".replace(",", " ")


def line(a: dict, d: dict) -> tuple[list, set]:
    kinds = set()
    brand = d.get("brand", a["marque"])
    if brand != a["marque"]:
        kinds.add("brand_variant")
    model = a["modele"].lower() if d.get("model_lower") else a["modele"]
    gearbox = a["boite"].lower() if d.get("gearbox_lower") else a["boite"]
    if d.get("model_lower") or d.get("gearbox_lower"):
        kinds.add("case_changed")
    version = a["version"]
    if d.get("year_in_version"):
        version = f"{version} {a['annee']}"
        kinds.add("year_in_version")
    if d["energy"] != a["energie"]:
        kinds.add("energy_variant")
    ttc = int(a["prix_ttc"]) if d["price"] != "on_request" else 0
    price = {"number": ttc, "text": f"{spaced(ttc)} €", "ttc": f"{ttc}€ TTC"}.get(d["price"])
    if d["price"] == "on_request":
        price = "sur demande"
        kinds.add("price_on_request")
    elif d["price"] == "ht":
        ht = ttc / 1.2
        assert ht == int(ht), f"{a['ref']}: {ttc} € has no whole price before tax"
        price = f"{spaced(int(ht))} HT"
        kinds.add("price_ht")
    elif d["price"] == "ttc":
        kinds.add("price_ttc_text")
    elif d["price"] == "text":
        kinds.add("price_text")
    km = int(a["km"])
    if d["km"] == "k":
        assert km % 1000 == 0, f"{a['ref']}: {km} km is no whole thousand"
        mileage = f"{km // 1000}k km"
        kinds.add("km_k")
    elif d["km"] == "text":
        mileage = f"{spaced(km)} km"
        kinds.add("km_text")
    elif d["km"] == "upper":
        mileage = f"{km} KM"
        kinds.add("km_text")
    else:
        mileage = km
    year = {"plain": a["annee"], "mec": f"MEC {a['annee']}", "month": f"01/{a['annee']}"}[d["year"]]
    if d["year"] == "mec":
        kinds.add("year_mec")
    elif d["year"] == "month":
        kinds.add("month_year")
    return [a["ref"], brand, model, version, d["energy"], gearbox, year, mileage, price, a["etat"], a["couleur"], a["ville"]], kinds


def fix_the_bytes(path: str) -> None:
    """The same bytes at every run: the time of the save in `docProps/core.xml`, and the zip's dates, set to the export's
    day."""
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
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--with-on-request", action="store_true", help="Separate team-demo pieces with an unknown price; historical outputs are untouched")
    args = parser.parse_args()
    listings = list(csv.DictReader(open("annonces.csv", encoding="utf-8")))
    models = list(csv.DictReader(open("modeles.csv", encoding="utf-8")))
    dirt = dict(DIRT)
    kind_labels = list(KINDS)
    if args.with_on_request:
        extra = dict(listings[0], ref="VO-SUR-DEMANDE", prix_ttc="", role="piège du prix sur demande")
        dirt[extra["ref"]] = dict(dirt[listings[0]["ref"]], price="on_request", duplicate=False)
        listings.append(extra)
        kind_labels.append(("price_on_request", "prix sur demande, inconnu : jamais zéro"))
    export = "concession-stock-vo-sur-demande.xlsx" if args.with_on_request else "concession-stock-vo-sale.xlsx"
    oracle = "attendu-sur-demande.json" if args.with_on_request else "attendu.json"
    lines, counts = [], {k: 0 for k, _ in kind_labels}
    for a in listings:
        row, kinds = line(a, dirt[a["ref"]])
        repeats = 2 if dirt[a["ref"]].get("duplicate") else 1
        for n in range(repeats):
            lines.append(row)
            for k in kinds:
                counts[k] += 1
            if n == 1:
                counts["duplicate"] += 1

    wb = openpyxl.Workbook()
    ws = wb.active
    ws.title = SHEET
    ws.append(["Export Stock VO — généré le 28/11/2026 — ne pas modifier les colonnes"])
    ws.append([])
    ws.append(HEADERS)
    for row in lines:
        ws.append(row)
    ws.append([])
    ws.append(["TOTAL", None, None, f"{len(lines)} lignes"])
    dirt = wb.create_sheet("salissures")
    dirt.append(["salissure", "lignes touchées", "clé", "origine"])
    for key, label in kind_labels:
        dirt.append([label, counts[key], key, "injectée"])
    wb.save(export)
    fix_the_bytes(export)

    records = [{"cle": m["cle"], "marque": m["marque"], "modele": m["modele"], "version": m["version"], "energie": m["energie"],
                "carrosserie": m["carrosserie"], "gamme": m["gamme"], "prix_neuf": float(m["prix_neuf"])} for m in models]
    with open("modeles.json", "w", encoding="utf-8") as f:
        json.dump(records, f, ensure_ascii=False, indent=1)
        f.write("\n")
    answers = sorted((a for a in listings if a["role"] == "réponse"), key=lambda a: int(a["prix_ttc"]))
    expected = {
        "data_lines": len(lines),
        "listings": len(listings),
        "models": len(models),
        "salissures": counts,
        "request": "diesel à moins de 15 000 €",
        "filter": {"models.energie": "GAZOLE", "listings.prix_ttc_below": 15000},
        "answers": [{"ref": a["ref"], "prix_ttc": int(a["prix_ttc"])} for a in answers],
        "traps": {a["ref"]: a["role"] for a in listings if a["role"].startswith("piège")},
    }
    if args.with_on_request:
        expected["unknown_prices"] = ["VO-SUR-DEMANDE"]
    with open(oracle, "w", encoding="utf-8") as f:
        json.dump(expected, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print(f"{export} : {len(lines)} lignes ; {len(models)} modèles ; salissures {counts}")


if __name__ == "__main__":
    main()
