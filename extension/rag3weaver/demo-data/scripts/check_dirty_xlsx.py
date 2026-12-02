"""Recount every flaw of the three dirty workbooks **from the cells written**, against the clean extracts, and compare
with their `salissures` sheet. Exit status 1 when a count differs: the sheet is the ground truth of a normalisation test,
so it must tell the truth. The recount itself (`recount`) is plain Python, played by `test_dirty_xlsx.py`."""
import collections
import csv
import re
import sys

from common import path


def not_iso(v):
    return not re.fullmatch(r"\d{4}-\d\d-\d\d", str(v))


# book: (sheet, clean extract, key of a clean row, key of a written row, [(flaw name prefix, rule(row, clean row))])
BOOKS = {
    "food/store-export-dirty.xlsx": ("Rayons Magasin Centre", "food/products.csv", lambda p: p["code"], lambda r: str(r[0]), [
        ("EAN en nombre", lambda r, p: isinstance(r[0], int)),
        ("rayon abrégé", lambda r, p: r[3] != p["family"]),
        ("prix en texte, virgule décimale, « € » séparé", lambda r, p: isinstance(r[5], str) and r[5].endswith(" €")),
        ("prix en texte, virgule décimale, « € » collé", lambda r, p: isinstance(r[5], str) and not r[5].endswith(" €")),
        ("date au format", lambda r, p: not_iso(r[7])),
        ("cellule vidée", lambda r, p: sum(1 for i, s in ((2, p["brands"]), (4, p["quantity_text"]), (5, p["price_median"])) if r[i] is None and s)),
        ("contenance recopiée", lambda r, p: bool(p["quantity_text"]) and (r[1] or "") == f"{p['name'] or ''} {p['quantity_text']}".upper()),
        ("marque absente", lambda r, p: not p["brands"]),
        ("contenance absente", lambda r, p: not p["quantity_text"]),
        ("désignation absente", lambda r, p: not p["name"])]),
    "rentals/concierge-dirty.xlsx": ("Suivi logements", "rentals/listings.csv", lambda p: f"https://www.airbnb.fr/rooms/{p['id']}", lambda r: r[0], [
        ("type de logement traduit", lambda r, p: r[3] != p["room_type"]),
        ("quartier en majuscules", lambda r, p: r[2] != p["neighbourhood_cleansed"]),
        ("date au format", lambda r, p: not_iso(r[11])),
        ("prix absent", lambda r, p: not r[7]),
        ("prix en dollars", lambda r, p: bool(r[7])),
        ("salles de bain en texte", lambda r, p: bool(r[6])),
        ("salles de bain absentes", lambda r, p: not r[6]),
        ("numéro d'enregistrement absent", lambda r, p: not r[10])]),
    "cars/dealer-stock-dirty.xlsx": ("Stock VO", "cars/listings.csv", lambda p: p["listing"], lambda r: r[0], [
        ("marque écrite autrement", lambda r, p: r[1] != p["make"]),
        ("énergie en variantes", lambda r, p: r[4] != p["energy"]),
        ("modèle et boîte", lambda r, p: r[2] != p["model"] or r[5] != p["gearbox"]),
        ("kilométrage en texte", lambda r, p: isinstance(r[7], str)),
        ("prix hors taxes", lambda r, p: isinstance(r[8], str) and r[8].endswith("HT")),
        ("prix TTC en texte", lambda r, p: isinstance(r[8], str) and not r[8].endswith("HT")),
        ("année recopiée dans la version", lambda r, p: r[3] != p["version"]),
        ("année de mise en circulation en texte", lambda r, p: str(r[6]) != p["year"])]),
}


def recount(rows, clean_rows, key, cell_key, rules):
    """{flaw name prefix: count} recounted from the written rows (an exact copy right after a row is a duplicate)."""
    clean = {key(p): p for p in clean_rows}
    stripped = {k.lstrip("0"): v for k, v in clean.items()}
    got, previous = collections.Counter(), None
    for r in rows:
        if r == previous:
            got["ligne en double"] += 1
            previous = None
            continue
        previous = r
        p = clean.get(cell_key(r)) or stripped[cell_key(r).lstrip("0")]
        for name, rule in rules:
            got[name] += rule(r, p)
    return got


def differences(book, got, truth):
    """[(prefix, recounted, sheet)] where the sheet (`truth`: {flaw: count}) does not say what the cells say."""
    rules = BOOKS[book][4]
    out = []
    for name in [n for n, _ in rules] + ["ligne en double"]:
        expected = sum(v for k, v in truth.items() if k.startswith(name))
        if expected != got[name]:
            out.append((name, got[name], expected))
    return out


if __name__ == "__main__":
    from openpyxl import load_workbook

    total = 0
    for book, (sheet, clean_csv, key, cell_key, rules) in BOOKS.items():
        wb = load_workbook(path(*book.split("/")))
        rows = [list(r) for r in wb[sheet].iter_rows(min_row=4, values_only=True)][:-2]  # the blank and TOTAL rows end the table
        truth = collections.Counter()
        for kind, n, _origin in wb["salissures"].iter_rows(min_row=2, values_only=True):
            truth[kind] += n
        diff = differences(book, recount(rows, csv.DictReader(open(path(*clean_csv.split("/")))), key, cell_key, rules), truth)
        for name, got, expected in diff:
            print(f"{book}: {name}: recounted {got}, sheet {expected}")
        print(f"{book}: {'ok' if not diff else f'{len(diff)} difference(s)'}")
        total += len(diff)
    sys.exit(1 if total else 0)
