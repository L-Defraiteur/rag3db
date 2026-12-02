"""Recount every flaw of the three dirty workbooks **from the cells written**, against the clean extracts, and compare
with their `salissures` sheet. Exit status 1 when a count differs: the sheet is the ground truth of a normalisation test,
so it must tell the truth. Kinds are matched by their stable key (the `clé` column; `date` covers the four `date_…`
keys, `blank` the three `blank_…`). The recount itself (`recount`) is plain Python, played by `test_dirty_xlsx.py`."""
import collections
import csv
import re
import sys

from common import path


def not_iso(v):
    return not re.fullmatch(r"\d{4}-\d\d-\d\d", str(v))


MOJIBAKE = re.compile("Ã[\x80-\xbf]|Â[\xa0-\xbf]|â€")


def mojibake(r, p):
    return any(isinstance(c, str) and MOJIBAKE.search(c) for c in r)


# book: (sheet, clean extract, key of a clean row, key of a written row, [(flaw name prefix, rule(row, clean row))])
BOOKS = {
    "food/store-export-dirty.xlsx": ("Rayons Magasin Centre", "food/products.csv", lambda p: p["code"], lambda r: str(r[0]), [
        ("ean_number", lambda r, p: isinstance(r[0], int)),
        ("aisle_renamed", lambda r, p: r[3] != p["family"]),
        ("price_text", lambda r, p: isinstance(r[5], str) and r[5].endswith(" €")),
        ("currency_glued", lambda r, p: isinstance(r[5], str) and not r[5].endswith(" €")),
        ("date", lambda r, p: not_iso(r[7])),
        ("blank", lambda r, p: sum(1 for i, s in ((2, p["brands"]), (4, p["quantity_text"]), (5, p["price_median"])) if r[i] is None and s)),
        ("quantity_in_name", lambda r, p: bool(p["quantity_text"]) and (r[1] or "") == f"{p['name'] or ''} {p['quantity_text']}".upper()),
        ("missing_brand", lambda r, p: not p["brands"]),
        ("missing_quantity", lambda r, p: not p["quantity_text"]),
        ("missing_name", lambda r, p: not p["name"]),
        ("mojibake", mojibake)]),
    "rentals/concierge-dirty.xlsx": ("Suivi logements", "rentals/listings.csv", lambda p: f"https://www.airbnb.fr/rooms/{p['id']}", lambda r: r[0], [
        ("room_type_translated", lambda r, p: r[3] != p["room_type"]),
        ("neighbourhood_upper", lambda r, p: r[2] != p["neighbourhood_cleansed"]),
        ("date", lambda r, p: not_iso(r[11])),
        ("missing_price", lambda r, p: not r[7]),
        ("price_dollars_text", lambda r, p: bool(r[7])),
        ("bathrooms_text", lambda r, p: bool(r[6])),
        ("missing_bathrooms", lambda r, p: not r[6]),
        ("missing_licence", lambda r, p: not r[10]),
        ("mojibake", mojibake)]),
    "cars/dealer-stock-dirty.xlsx": ("Stock VO", "cars/listings.csv", lambda p: p["listing"], lambda r: r[0], [
        ("make_variant", lambda r, p: r[1] != p["make"]),
        ("energy_variant", lambda r, p: r[4] != p["energy"]),
        ("model_gearbox_case", lambda r, p: r[2] != p["model"] or r[5] != p["gearbox"]),
        ("mileage_text", lambda r, p: isinstance(r[7], str)),
        ("price_net", lambda r, p: isinstance(r[8], str) and r[8].endswith("HT")),
        ("price_text", lambda r, p: isinstance(r[8], str) and not r[8].endswith("HT")),
        ("year_in_version", lambda r, p: r[3] != p["version"]),
        ("registration_year_text", lambda r, p: str(r[6]) != p["year"]),
        ("mojibake", mojibake)]),
}


def recount(rows, clean_rows, key, cell_key, rules):
    """{flaw key: count} recounted from the written rows (an exact copy right after a row is a duplicate)."""
    clean = {key(p): p for p in clean_rows}
    stripped = {k.lstrip("0"): v for k, v in clean.items()}
    got, previous = collections.Counter(), None
    for r in rows:
        if r == previous:
            got["duplicate_row"] += 1
            previous = None
            continue
        previous = r
        p = clean.get(cell_key(r)) or stripped[cell_key(r).lstrip("0")]
        for name, rule in rules:
            got[name] += rule(r, p)
    return got


def differences(book, got, truth):
    """[(key, recounted, sheet)] where the sheet (`truth`: {key: count}) does not say what the cells say."""
    rules = BOOKS[book][4]
    out = []
    for name in [n for n, _ in rules] + ["duplicate_row"]:
        expected = sum(v for k, v in truth.items() if k == name or k.startswith(name + "_"))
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
        for _label, n, _origin, flaw_key in wb["salissures"].iter_rows(min_row=2, values_only=True):
            truth[flaw_key] += n
        diff = differences(book, recount(rows, csv.DictReader(open(path(*clean_csv.split("/")))), key, cell_key, rules), truth)
        for name, got, expected in diff:
            print(f"{book}: {name}: recounted {got}, sheet {expected}")
        print(f"{book}: {'ok' if not diff else f'{len(diff)} difference(s)'}")
        total += len(diff)
    sys.exit(1 if total else 0)
